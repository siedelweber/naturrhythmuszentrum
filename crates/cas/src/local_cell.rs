// SPDX-License-Identifier: AGPL-3.0-only
//! Store-owned cells and weak, chain-scoped citations for local proofs.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::{Arc, Weak};

use crate::budget::{Budget, BudgetKind};
use crate::conditions::{
    ConditionClosure, ConditionSource, Evidence, GuardKind, Obligation, Reduction, ReductionResult,
};
use crate::encoding::{self, Encoder};
use crate::error::{Fault, InvalidCode, Location};
use crate::graph::{Cas, Handle, LogicalId, Vertex, size};
use crate::model::{AtomicSort, Branch, Field, Operator, PredicateKind, Scope, Sort};
use crate::number::Rational;
use crate::proof_model::{GuardedObligation, Judgment, Statement, VerifiedWitness};
use crate::rule::Primitive;
use crate::rule_check::{BorrowedTerm, TermReader};
use crate::scalar_model::Relation;

/// Local validation and ownership refusal site.
const AT: Location = Location::new("local checked cell");

/// Non-reused identity within one chain, excluded from portable meaning.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct CellId(pub(crate) u64);

/// A checked cell kind carried by its weak citation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CellKind {
    /// Checked real scalar expression.
    Expression,
    /// Checked one-cell derivative judgment.
    Derivative,
}

/// A weak authority into a single chain's graph-owned cells.
#[derive(Clone)]
pub struct LocalHandle {
    /// Store-local authority independent of the indexed handle token.
    store_token: Arc<()>,
    /// The indexed store whose graph owns the cell, checked without its index.
    pub(crate) store: Handle,
    /// Store-local chain identity, distinct even between chains in one Cas.
    token: Arc<()>,
    /// The graph record is the only retained strong owner.
    cell: Weak<Cell>,
    /// Never-reused identity for export gathering, not lookup authority.
    pub(crate) id: CellId,
    /// Checked kind, verified again on upgrade.
    kind: CellKind,
}

/// A residual whose expression remains a local checked cell until export.
#[derive(Clone, Debug)]
pub(crate) struct LocalGuard {
    /// Predicate kind retained by the local condition closure.
    pub(crate) kind: GuardKind,
    /// Exact checked expression cited by the predicate.
    pub(crate) term: LocalHandle,
    /// Home of the fixed full context.
    pub(crate) home: Handle,
    /// Region of the fixed full context.
    pub(crate) region: Handle,
}

/// Complete local conclusion prepared by an explicit, budgeted export request.
#[derive(Clone, Debug)]
pub(crate) struct LocalConclusion {
    /// Checked local proof root.
    pub(crate) proof: LocalHandle,
    /// Deduplicated complete residual guard tuples.
    pub(crate) residuals: Vec<ExportGuard>,
    /// Checked hypothesis provenance in canonical frame and slot order.
    pub(crate) hypotheses: Vec<(Handle, u32)>,
}

/// A checked residual from either the imported root or a local layer.
#[derive(Clone, Debug)]
pub(crate) enum ExportGuard {
    /// Guard already held by the indexed root witness.
    Indexed(GuardedObligation),
    /// Guard produced by a local expression cell.
    Local(LocalGuard),
}

impl fmt::Debug for LocalHandle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LocalHandle")
            .field("id", &self.id)
            .field("kind", &self.kind)
            .finish_non_exhaustive()
    }
}

/// Immutable cell content; dependency citations are weak and acyclic.
#[derive(Clone, Debug)]
pub(crate) enum CellContent {
    /// A locally checked scalar expression with one fixed-context outcome.
    Expression {
        /// Checked operator and payload.
        operator: Operator,
        /// Checked scalar result sort.
        sort: Sort,
        /// Already checked ordered operands.
        operands: Vec<LocalHandle>,
        /// Same ordered identities for a borrowed term view.
        operand_ids: Vec<CellId>,
        /// Local domain delta; child closures remain in their own records.
        conditions: ConditionClosure<CellId, LogicalId>,
        /// Cached nonzero result for the fixed context.
        nonzero: Evidence<LogicalId>,
        /// Checked definedness from the fixed context's prepared subject classes.
        defined: Evidence<LogicalId>,
        /// Exact rational result when every operand was rational.
        numerical: Option<Rational>,
        /// Reduced residual closure for an Unknown reducible node.
        reduction: Option<Reduction<CellId, LogicalId>>,
    },
    /// One checked local identity over ordered cited derivative cells.
    Derivative {
        /// Checked value endpoint.
        function: LocalHandle,
        /// Checked derivative endpoint.
        derivative: LocalHandle,
        /// Coordinate declaration in the fixed context.
        coordinate: String,
        /// Ordered incoming checked cells.
        premises: Vec<LocalHandle>,
        /// Checked indexed root retained only at the one-time import boundary.
        imported: Option<VerifiedWitness>,
    },
}

/// The immutable checked payload held strongly only in the authoritative graph.
#[derive(Clone, Debug)]
pub(crate) struct Cell {
    /// Never-reused runtime identity.
    pub(crate) id: CellId,
    /// Longest immediate-dependency path, checked against the request limit.
    depth: u64,
    /// Exact chain authority; this does not retain another cell.
    chain: Arc<()>,
    /// Exact prepared subject-subterm class, or zero when no subject matches.
    class: u64,
    /// Fixed semantic header of this checked local cell.
    pub(crate) header: LogicalId,
    /// Registered Real scalar ambient of the fixed header.
    pub(crate) ambient: Option<LogicalId>,
    /// One of the checked local payloads.
    pub(crate) content: CellContent,
    /// Explicit logical retained footprint, charged before publication.
    bytes: u64,
}

impl Cell {
    /// Retained payload already measured from this cell's bounded inventory.
    pub(crate) const fn payload_bytes(&self) -> u64 {
        self.bytes
    }
}

/// A bounded borrowed neighborhood of graph-owned cells under a store guard.
/// It contains only the new layer and immediate checked dependencies.
struct LocalSource {
    /// Immediate graph-owned cells lent under the store guard.
    cells: BTreeMap<CellId, Arc<Cell>>,
}

impl LocalSource {
    /// Borrow the new bounded layer and stop at cited premise endpoints.
    fn for_step(
        chain: &LocalChain,
        roots: &[LocalHandle],
        endpoints: &BTreeSet<CellId>,
        budget: &mut Budget,
    ) -> Result<Self, Fault> {
        let mut cells = BTreeMap::new();
        let mut pending = Vec::new();
        pending
            .try_reserve_exact(roots.len())
            .map_err(|_| Fault::allocation(AT))?;
        pending.extend(roots.iter().cloned());
        while let Some(handle) = pending.pop() {
            budget.work(1, AT)?;
            let cell = chain.checked(&handle, CellKind::Expression)?;
            if cells.contains_key(&cell.id) {
                continue;
            }
            if !endpoints.contains(&cell.id) {
                let CellContent::Expression { operands, .. } = &cell.content else {
                    return Err(Fault::invalid(InvalidCode::Reference, AT));
                };
                pending
                    .try_reserve(operands.len())
                    .map_err(|_| Fault::allocation(AT))?;
                pending.extend(operands.iter().cloned());
            }
            cells.insert(cell.id, cell);
        }
        Ok(Self { cells })
    }
}

/// A checked derivative premise borrowed by the shared formula matcher.
struct Prior {
    /// Checked derivative relation supplied by this ordered premise.
    relation: Relation,
    /// Exact predecessor value cell.
    left: CellId,
    /// Exact predecessor derivative cell.
    right: CellId,
}

/// Preserve the cited order without reinterpreting a predecessor's graph.
struct LocalPremises<'a>(&'a [Prior]);

impl crate::derivative_check::DerivativePremises<CellId> for LocalPremises<'_> {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn get(
        &self,
        position: usize,
    ) -> Result<crate::derivative_check::DerivativePremise<'_, CellId>, Fault> {
        let prior = self
            .0
            .get(position)
            .ok_or_else(|| Fault::invalid(InvalidCode::Rule, AT))?;
        Ok(crate::derivative_check::DerivativePremise {
            relation: &prior.relation,
            left: &prior.left,
            right: &prior.right,
        })
    }
}

impl TermReader for LocalSource {
    type Node = CellId;

    fn term(&self, id: CellId, _budget: &mut Budget) -> Result<BorrowedTerm<'_, CellId>, Fault> {
        let cell = self
            .cells
            .get(&id)
            .ok_or_else(|| Fault::invalid(InvalidCode::Reference, AT))?;
        let CellContent::Expression {
            operator,
            operand_ids,
            ..
        } = &cell.content
        else {
            return Err(Fault::invalid(InvalidCode::Reference, AT));
        };
        Ok(BorrowedTerm {
            operator,
            operands: operand_ids,
        })
    }
}

impl ConditionSource for LocalSource {
    type Frame = LogicalId;

    fn nonzero(
        &self,
        node: CellId,
        _budget: &mut Budget,
    ) -> Result<Cow<'_, Evidence<LogicalId>>, Fault> {
        let cell = self
            .cells
            .get(&node)
            .ok_or_else(|| Fault::invalid(InvalidCode::Reference, AT))?;
        let CellContent::Expression { nonzero, .. } = &cell.content else {
            return Err(Fault::invalid(InvalidCode::Reference, AT));
        };
        Ok(Cow::Borrowed(nonzero))
    }

    fn assumption(
        &self,
        obligation: Obligation<CellId>,
        _budget: &mut Budget,
    ) -> Result<Cow<'_, Evidence<LogicalId>>, Fault> {
        let cell = self
            .cells
            .get(&obligation.term)
            .ok_or_else(|| Fault::invalid(InvalidCode::Reference, AT))?;
        let CellContent::Expression {
            defined, nonzero, ..
        } = &cell.content
        else {
            return Err(Fault::invalid(InvalidCode::Reference, AT));
        };
        Ok(Cow::Borrowed(match obligation.kind {
            GuardKind::Defined => defined,
            GuardKind::NonZero => nonzero,
        }))
    }

    fn reduction(
        &self,
        node: CellId,
        _budget: &mut Budget,
    ) -> ReductionResult<'_, CellId, LogicalId> {
        let cell = self
            .cells
            .get(&node)
            .ok_or_else(|| Fault::invalid(InvalidCode::Reference, AT))?;
        let CellContent::Expression { reduction, .. } = &cell.content else {
            return Err(Fault::invalid(InvalidCode::Reference, AT));
        };
        Ok(reduction.as_ref())
    }
}

/// A fixed-context local owner; its published cells stay in the Cas graph.
#[derive(Clone, Debug)]
pub struct LocalChain {
    /// Fixed local store identity, distinct after a full store copy.
    store_token: Arc<()>,
    /// Distinct authority for this chain, including when another chain shares a Cas.
    token: Arc<()>,
    /// The immutable full context selected before root import.
    context: Handle,
    /// Fixed semantic header, prepared before root import.
    header: LogicalId,
    /// Registered Real scalar space, prepared before root import.
    ambient: Option<LogicalId>,
    /// Request-owned declaration signatures fixed before local graph construction.
    declarations: BTreeMap<String, Sort>,
    /// Prepared exact constructor transitions of the fixed context.
    classes: BTreeMap<Vec<u8>, u64>,
    /// Prepared facts keyed by exact subject class and requirement kind.
    subjects: BTreeMap<(GuardKind, u64), Evidence<LogicalId>>,
    /// Direct membership restriction for previously prepared subjects.
    subject_classes: BTreeSet<u64>,
    /// Root ancestor that owns every inherited named assumption.
    root_context: LogicalId,
    /// Prepared root-assumption slots, indexed by their exact keys.
    root_slots: BTreeMap<String, u32>,
}

/// A checked member layer and its derivative, published together.
#[derive(Clone, Debug)]
pub struct LocalMemberStep {
    /// Checked value of the new layer.
    pub value: LocalHandle,
    /// Checked derivative expression of the new layer.
    pub derivative: LocalHandle,
    /// Checked one-cell derivative judgment.
    pub judgment: LocalHandle,
}

/// A checked derivative's coordinate and its closed admission mode.
enum DerivativeAdmission<'a> {
    /// Existing derivative entry with its original admitted operators.
    Ordinary(&'a str),
    /// Rational constant premise checked inside a member transaction.
    LiteralPremise(&'a str),
}

/// Expression builder available only while one member step is being checked.
#[derive(Debug)]
pub struct LocalMemberBuilder<'a> {
    /// Fixed-context authority for candidate expressions.
    chain: &'a LocalChain,
    /// Store receiving candidate cells in the enclosing transaction.
    cas: &'a mut Cas,
    /// Caller-owned resource allowance for the candidate step.
    budget: &'a mut Budget,
    /// Literal premises added by this candidate step, in operand order.
    literal_premises: Vec<LocalHandle>,
    /// Coordinate shared by the candidate step and its constant premises.
    coordinate: &'a str,
}

impl LocalMemberBuilder<'_> {
    /// Append one checked expression in the candidate member layer.
    ///
    /// # Errors
    /// Refuses an invalid expression, foreign operand or exhausted resource.
    pub fn expression(
        &mut self,
        operator: Operator,
        operands: &[LocalHandle],
    ) -> Result<LocalHandle, Fault> {
        self.chain
            .append_expression(self.cas, operator, operands, self.budget)
    }

    /// Append the checked zero derivative of a rational literal in this step.
    ///
    /// The returned cell becomes an ordered premise after the caller's premises.
    /// All cells are rolled back if the enclosing member step refuses.
    ///
    /// # Errors
    /// Refuses a foreign or nonliteral expression, or exhausted resources.
    pub fn literal_derivative(&mut self, literal: &LocalHandle) -> Result<LocalHandle, Fault> {
        let cell = self.chain.checked(literal, CellKind::Expression)?;
        if !matches!(
            &cell.content,
            CellContent::Expression {
                operator: Operator::Rational(_),
                ..
            }
        ) {
            return Err(Fault::invalid(InvalidCode::UnsupportedFragment, AT));
        }
        let zero = self.expression(Operator::Rational(Rational::zero()), &[])?;
        let premise = self.chain.append_derivative_inner(
            self.cas,
            literal,
            &zero,
            &DerivativeAdmission::LiteralPremise(self.coordinate),
            &[],
            self.budget,
        )?;
        self.literal_premises
            .try_reserve_exact(1)
            .map_err(|_| Fault::allocation(AT))?;
        self.literal_premises.push(premise.clone());
        Ok(premise)
    }
}

impl LocalChain {
    /// Authenticate the three live cells of a sealed member result and their conclusion.
    ///
    /// # Errors
    /// Refuses a foreign or retired cell, a wrong kind, or changed endpoints.
    pub fn authenticate_member_step(
        &self,
        step: &LocalMemberStep,
        budget: &mut Budget,
    ) -> Result<(), Fault> {
        budget.work(3, AT)?;
        let value = self.checked(&step.value, CellKind::Expression)?;
        let derivative = self.checked(&step.derivative, CellKind::Expression)?;
        let judgment = self.checked(&step.judgment, CellKind::Derivative)?;
        let CellContent::Derivative {
            function,
            derivative: concluded,
            ..
        } = &judgment.content
        else {
            return Err(Fault::invalid(InvalidCode::Reference, AT));
        };
        if function.id != value.id || concluded.id != derivative.id {
            return Err(Fault::invalid(InvalidCode::EndpointMismatch, AT));
        }
        Ok(())
    }

    /// Check and publish a complete member layer in one CAS transaction.
    ///
    /// The builder appends expressions and optional checked rational-literal
    /// premises. Its result is checked against the ordered premises before
    /// any candidate cell commits.
    ///
    /// # Errors
    /// Refuses a foreign premise, invalid local identity or exhausted resource;
    /// every candidate cell is rolled back on refusal while spent Work remains.
    pub fn append_member_step(
        &self,
        cas: &mut Cas,
        coordinate: &str,
        premises: &[LocalHandle],
        budget: &mut Budget,
        build: impl FnOnce(&mut LocalMemberBuilder<'_>) -> Result<(LocalHandle, LocalHandle), Fault>,
    ) -> Result<LocalMemberStep, Fault> {
        budget.with_work_phase("cas-local-chain", "local.member", |budget| {
            cas.transaction(budget, |cas, budget| {
                let (value, derivative, added) = {
                    let mut builder = LocalMemberBuilder {
                        chain: self,
                        cas,
                        budget,
                        literal_premises: Vec::new(),
                        coordinate,
                    };
                    let (value, derivative) = build(&mut builder)?;
                    (value, derivative, builder.literal_premises)
                };
                let judgment = if added.is_empty() {
                    self.append_derivative_inner(
                        cas,
                        &value,
                        &derivative,
                        &DerivativeAdmission::Ordinary(coordinate),
                        premises,
                        budget,
                    )?
                } else {
                    let mut ordered = Vec::new();
                    ordered
                        .try_reserve_exact(premises.len().saturating_add(added.len()))
                        .map_err(|_| Fault::allocation(AT))?;
                    ordered.extend_from_slice(premises);
                    ordered.extend(added);
                    self.append_derivative_inner(
                        cas,
                        &value,
                        &derivative,
                        &DerivativeAdmission::Ordinary(coordinate),
                        &ordered,
                        budget,
                    )?
                };
                Ok(LocalMemberStep {
                    value,
                    derivative,
                    judgment,
                })
            })
        })
    }

    /// Authenticate a live cell by chain token, weak upgrade and checked kind only.
    fn checked(&self, handle: &LocalHandle, kind: CellKind) -> Result<Arc<Cell>, Fault> {
        if !Arc::ptr_eq(&self.token, &handle.token)
            || !Arc::ptr_eq(&self.store_token, &handle.store_token)
        {
            return Err(Fault::invalid(InvalidCode::ForeignHandle, AT));
        }
        if handle.store != self.context {
            return Err(Fault::invalid(InvalidCode::Context, AT));
        }
        if handle.kind != kind {
            return Err(Fault::invalid(InvalidCode::Reference, AT));
        }
        let cell = handle
            .cell
            .upgrade()
            .ok_or_else(|| Fault::invalid(InvalidCode::Reference, AT))?;
        if cell.id != handle.id || cell.kind() != kind || !Arc::ptr_eq(&cell.chain, &self.token) {
            return Err(Fault::invalid(InvalidCode::Reference, AT));
        }
        Ok(cell)
    }

    /// Borrow the two checked endpoints of a one-cell derivative judgment.
    ///
    /// # Errors
    /// Refuses a foreign or retired cell, or a cell of the wrong kind.
    pub fn derivative_endpoints(
        &self,
        handle: &LocalHandle,
    ) -> Result<(LocalHandle, LocalHandle), Fault> {
        let cell = self.checked(handle, CellKind::Derivative)?;
        let CellContent::Derivative {
            function,
            derivative,
            ..
        } = &cell.content
        else {
            return Err(Fault::invalid(InvalidCode::Reference, AT));
        };
        Ok((function.clone(), derivative.clone()))
    }

    /// Check only a bounded new scalar layer and its immediate checked operands.
    ///
    /// # Errors
    /// Refuses a foreign or retired cell, invalid scalar syntax, a refuted domain,
    /// or exhausted Work and storage limits.
    pub fn append_expression(
        &self,
        cas: &mut Cas,
        operator: Operator,
        operands: &[LocalHandle],
        budget: &mut Budget,
    ) -> Result<LocalHandle, Fault> {
        budget.with_work_phase("cas-local-chain", "local.expression", |budget| {
            self.append_expression_with_mode(cas, operator, operands, false, budget)
        })
    }

    /// Root import alone may reconstruct a prepared assumption subject.
    #[expect(
        clippy::too_many_lines,
        reason = "one local expression admission keeps validation and publication ordered"
    )]
    fn append_expression_with_mode(
        &self,
        cas: &mut Cas,
        operator: Operator,
        operands: &[LocalHandle],
        importing: bool,
        budget: &mut Budget,
    ) -> Result<LocalHandle, Fault> {
        if !cas.owns_handle_token(&self.context) || !Arc::ptr_eq(&cas.memo_owner, &self.store_token)
        {
            return Err(Fault::invalid(InvalidCode::ForeignHandle, AT));
        }
        let mut children = Vec::new();
        children
            .try_reserve_exact(operands.len())
            .map_err(|_| Fault::allocation(AT))?;
        for handle in operands {
            budget.work(1, AT)?;
            let child = self.checked(handle, CellKind::Expression)?;
            if child.header != self.header || child.ambient != self.ambient {
                return Err(Fault::invalid(InvalidCode::Context, AT));
            }
            children.push(child);
        }
        let real = Sort::Value(AtomicSort::Scalar(Field::Real));
        let valid = match &operator {
            Operator::Rational(value) => {
                value.check(budget, AT)?;
                children.is_empty()
            }
            Operator::Free(key) => children.is_empty() && self.declarations.get(key) == Some(&real),
            Operator::Neg
            | Operator::Add
            | Operator::Sub
            | Operator::Mul
            | Operator::Div
            | Operator::IntegerPower(_)
            | Operator::GeneralPower(Branch::StrictReal) => {
                let shape = crate::validation::arithmetic_sorts_from(
                    &operator,
                    &real,
                    children.len(),
                    |index| match &children.get(index)?.content {
                        CellContent::Expression { sort, .. } => Some(sort),
                        CellContent::Derivative { .. } => None,
                    },
                );
                shape
                    && (!matches!(operator, Operator::GeneralPower(_))
                        || children.get(1).is_some_and(|exponent| {
                            matches!(&exponent.content, CellContent::Expression { operator: Operator::Rational(value), .. } if value.is_half())
                        }))
            }
            _ => false,
        };
        if !valid {
            return Err(Fault::invalid(InvalidCode::UnsupportedFragment, AT));
        }
        let child_classes: Vec<_> = children.iter().map(|child| child.class).collect();
        let class = if self.classes.is_empty() || child_classes.contains(&0) {
            0
        } else {
            let key = class_key(
                &operator,
                &real,
                self.header,
                self.ambient,
                &Scope::new(),
                &child_classes,
                budget,
            )?;
            self.classes.get(&key).copied().unwrap_or(0)
        };
        if !importing && class != 0 && self.subject_classes.contains(&class) {
            return Err(Fault::invalid(InvalidCode::Rule, AT));
        }
        let id = CellId(cas.local_serial()?);
        let depth = children
            .iter()
            .map(|child| child.depth)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or_else(|| Fault::capacity(BudgetKind::Depth, AT))?;
        budget.check(BudgetKind::Depth, depth, AT)?;
        let mut source = LocalSource {
            cells: BTreeMap::new(),
        };
        let mut ids = Vec::new();
        ids.try_reserve_exact(children.len())
            .map_err(|_| Fault::allocation(AT))?;
        let mut numbers = BTreeMap::new();
        let mut facts = BTreeMap::new();
        for child in &children {
            ids.push(child.id);
            if let CellContent::Expression {
                numerical, nonzero, ..
            } = &child.content
            {
                if let Some(value) = numerical {
                    numbers.insert(child.id, value.clone());
                }
                facts.insert(child.id, nonzero.clone());
            }
            source.cells.insert(child.id, Arc::clone(child));
        }
        let numerical = crate::conditions::numerical_value(&operator, &ids, &numbers, budget)?;
        let mut nonzero = if let Some(value) = &numerical {
            Evidence {
                truth: Some(!value.is_zero()),
                hypotheses: BTreeSet::default(),
                qualified: BTreeSet::default(),
            }
        } else {
            crate::conditions::intrinsic_nonzero(&operator, &ids, &facts, budget)?
        };
        if nonzero.truth.is_none() {
            nonzero = self
                .subjects
                .get(&(GuardKind::NonZero, class))
                .cloned()
                .unwrap_or_default();
        }
        let defined = self
            .subjects
            .get(&(GuardKind::Defined, class))
            .cloned()
            .unwrap_or_default();
        let reduction = Self::reduction_for(&operator, &ids, &children, &nonzero, budget)?;
        let provisional = Arc::new(Cell {
            id,
            depth,
            chain: Arc::clone(&self.token),
            class,
            header: self.header,
            ambient: self.ambient,
            content: CellContent::Expression {
                operator: operator.clone(),
                sort: real.clone(),
                operands: Vec::new(),
                operand_ids: ids.clone(),
                conditions: ConditionClosure::default(),
                nonzero: nonzero.clone(),
                defined: defined.clone(),
                numerical: numerical.clone(),
                reduction: reduction.clone(),
            },
            bytes: 0,
        });
        source.cells.insert(id, provisional);
        let mut conditions = ConditionClosure::default();
        let term = source.term(id, budget)?;
        conditions.layer_with(&source, id, &term, budget)?;
        let dynamic = operator_payload(&operator, budget)?
            .checked_add(
                size(operands.len(), AT)?
                    .checked_mul(
                        u64::try_from(
                            std::mem::size_of::<LocalHandle>() + std::mem::size_of::<CellId>(),
                        )
                        .map_err(|_| Fault::capacity(BudgetKind::PayloadBytes, AT))?,
                    )
                    .ok_or_else(|| Fault::capacity(BudgetKind::PayloadBytes, AT))?,
            )
            .ok_or_else(|| Fault::capacity(BudgetKind::PayloadBytes, AT))?;
        let cached = conditions
            .retained_bytes()
            .checked_add(crate::conditions::evidence_bytes(&nonzero))
            .and_then(|n| n.checked_add(crate::conditions::evidence_bytes(&defined)))
            .and_then(|n| {
                n.checked_add(
                    reduction
                        .as_ref()
                        .map_or(0, crate::conditions::reduction_bytes),
                )
            })
            .ok_or_else(|| Fault::capacity(BudgetKind::PayloadBytes, AT))?;
        let numerical_bytes = numerical.as_ref().map_or(Ok(0), |value| {
            operator_payload(&Operator::Rational(value.clone()), budget)
        })?;
        let bytes = u64::try_from(std::mem::size_of::<Cell>())
            .map_err(|_| Fault::capacity(BudgetKind::PayloadBytes, AT))?
            .checked_add(dynamic)
            .and_then(|n| n.checked_add(cached))
            .and_then(|n| n.checked_add(numerical_bytes))
            .ok_or_else(|| Fault::capacity(BudgetKind::PayloadBytes, AT))?;
        let mut owned_operands = Vec::new();
        owned_operands
            .try_reserve_exact(operands.len())
            .map_err(|_| Fault::allocation(AT))?;
        owned_operands.extend(operands.iter().cloned());
        let cell = Arc::new(Cell {
            id,
            depth,
            chain: Arc::clone(&self.token),
            class,
            header: self.header,
            ambient: self.ambient,
            content: CellContent::Expression {
                operator,
                sort: real,
                operands: owned_operands,
                operand_ids: ids,
                conditions,
                nonzero,
                defined,
                numerical,
                reduction,
            },
            bytes,
        });
        cas.publish_local(Arc::clone(&cell), budget)?;
        Ok(LocalHandle {
            store_token: Arc::clone(&self.store_token),
            store: self.context.clone(),
            token: Arc::clone(&self.token),
            cell: Arc::downgrade(&cell),
            id,
            kind: CellKind::Expression,
        })
    }

    /// Check one local derivative identity over ordered, already checked cells.
    ///
    /// This checks the same formula seam as the indexed route and retains only
    /// weak immediate dependencies. The cited cell and its (0, 0) position are
    /// the complete premise form for the one-cell derivative judgment.
    ///
    /// # Errors
    /// Refuses a foreign or retired cell, wrong context or coordinate,
    /// mismatched premise, invalid local identity or exhausted resources.
    pub fn append_derivative(
        &self,
        cas: &mut Cas,
        function: &LocalHandle,
        derivative: &LocalHandle,
        coordinate: &str,
        premises: &[LocalHandle],
        budget: &mut Budget,
    ) -> Result<LocalHandle, Fault> {
        budget.with_work_phase("cas-local-chain", "local.derivative", |budget| {
            self.append_derivative_inner(
                cas,
                function,
                derivative,
                &DerivativeAdmission::Ordinary(coordinate),
                premises,
                budget,
            )
        })
    }

    /// Check the one-layer derivative under the caller's observed ledger.
    #[expect(
        clippy::too_many_lines,
        reason = "one local derivative admission keeps identity and publication ordered"
    )]
    fn append_derivative_inner(
        &self,
        cas: &mut Cas,
        function: &LocalHandle,
        derivative: &LocalHandle,
        admission: &DerivativeAdmission<'_>,
        premises: &[LocalHandle],
        budget: &mut Budget,
    ) -> Result<LocalHandle, Fault> {
        let (coordinate, literal_premise) = match admission {
            DerivativeAdmission::Ordinary(coordinate) => (*coordinate, false),
            DerivativeAdmission::LiteralPremise(coordinate) => (*coordinate, true),
        };
        if !cas.owns_handle_token(&self.context)
            || !Arc::ptr_eq(&cas.memo_owner, &self.store_token)
            || self.declarations.get(coordinate)
                != Some(&Sort::Value(AtomicSort::Scalar(Field::Real)))
        {
            return Err(Fault::invalid(InvalidCode::Context, AT));
        }
        let value = self.checked(function, CellKind::Expression)?;
        let result = self.checked(derivative, CellKind::Expression)?;
        let mut prior = Vec::new();
        let mut maximal_depth = value.depth.max(result.depth);
        let mut roots = Vec::new();
        prior
            .try_reserve_exact(premises.len())
            .map_err(|_| Fault::allocation(AT))?;
        roots
            .try_reserve_exact(premises.len().saturating_mul(2).saturating_add(2))
            .map_err(|_| Fault::allocation(AT))?;
        roots.push(function.clone());
        roots.push(derivative.clone());
        let mut endpoints = BTreeSet::new();
        for handle in premises {
            budget.work(1, AT)?;
            let cell = self.checked(handle, CellKind::Derivative)?;
            maximal_depth = maximal_depth.max(cell.depth);
            let CellContent::Derivative {
                function,
                derivative,
                coordinate: earlier,
                ..
            } = &cell.content
            else {
                return Err(Fault::invalid(InvalidCode::Reference, AT));
            };
            prior.push(Prior {
                relation: Relation::Derivative {
                    variable: earlier.clone(),
                },
                left: function.id,
                right: derivative.id,
            });
            endpoints.insert(function.id);
            endpoints.insert(derivative.id);
            roots.push(function.clone());
            roots.push(derivative.clone());
        }
        let source = LocalSource::for_step(self, &roots, &endpoints, budget)?;
        let term = source.term(value.id, budget)?;
        let mut distinct = BTreeSet::new();
        for child in term.operands {
            budget.work(size(distinct.len(), AT)?.saturating_add(1), AT)?;
            if !distinct.insert(*child) {
                return Err(Fault::invalid(InvalidCode::EndpointMismatch, AT));
            }
        }
        let rule = match term.operator {
            // Only the member builder admits a constant premise inside its transaction.
            Operator::Rational(_) if literal_premise => Primitive::DifferentiateConstant,
            Operator::IntegerPower(_) => Primitive::DifferentiatePower,
            Operator::GeneralPower(Branch::StrictReal) => Primitive::DifferentiateSquareRoot,
            Operator::Neg => Primitive::DifferentiateNeg,
            Operator::Add => Primitive::DifferentiateAdd,
            Operator::Sub => Primitive::DifferentiateSub,
            Operator::Mul => Primitive::DifferentiateProduct,
            Operator::Div => Primitive::ChainStep,
            _ => return Err(Fault::invalid(InvalidCode::UnsupportedFragment, AT)),
        };
        let relation = Relation::Derivative {
            variable: coordinate.into(),
        };
        let derivatives = crate::derivative_check::ordered_derivatives(
            &source,
            value.id,
            &relation,
            &LocalPremises(&prior),
            budget,
        )?;
        if !crate::derivative_check::formula(
            &source,
            rule,
            &value.id,
            result.id,
            coordinate,
            &derivatives,
            budget,
        )? {
            return Err(Fault::invalid(InvalidCode::Rule, AT));
        }
        let id = CellId(cas.local_serial()?);
        let depth = maximal_depth
            .checked_add(1)
            .ok_or_else(|| Fault::capacity(BudgetKind::Depth, AT))?;
        budget.check(BudgetKind::Depth, depth, AT)?;
        let mut owned_premises = Vec::new();
        owned_premises
            .try_reserve_exact(premises.len())
            .map_err(|_| Fault::allocation(AT))?;
        owned_premises.extend(premises.iter().cloned());
        let bytes = u64::try_from(std::mem::size_of::<Cell>())
            .map_err(|_| Fault::capacity(BudgetKind::PayloadBytes, AT))?
            .checked_add(size(coordinate.len(), AT)?)
            .and_then(|n| {
                size(premises.len(), AT)
                    .ok()?
                    .checked_mul(u64::try_from(std::mem::size_of::<LocalHandle>()).ok()?)?
                    .checked_add(n)
            })
            .ok_or_else(|| Fault::capacity(BudgetKind::PayloadBytes, AT))?;
        let cell = Arc::new(Cell {
            id,
            depth,
            chain: Arc::clone(&self.token),
            class: 0,
            header: self.header,
            ambient: self.ambient,
            content: CellContent::Derivative {
                function: function.clone(),
                derivative: derivative.clone(),
                coordinate: coordinate.into(),
                premises: owned_premises,
                imported: None,
            },
            bytes,
        });
        cas.publish_local(Arc::clone(&cell), budget)?;
        Ok(LocalHandle {
            store_token: Arc::clone(&self.store_token),
            store: self.context.clone(),
            token: Arc::clone(&self.token),
            cell: Arc::downgrade(&cell),
            id,
            kind: CellKind::Derivative,
        })
    }

    /// Import one checked indexed derivative or one-cell Jacobian at the chain boundary.
    ///
    /// # Errors
    /// Refuses a foreign or changed claim, unsupported root syntax, or exhausted
    /// request resources without publishing a local judgment.
    pub fn import_derivative(
        &self,
        cas: &mut Cas,
        witness: &VerifiedWitness,
        budget: &mut Budget,
    ) -> Result<LocalHandle, Fault> {
        budget.with_work_phase("cas-local-chain", "local.import", |budget| {
            cas.transaction(budget, |cas, budget| {
                self.import_derivative_inner(cas, witness, budget)
            })
        })
    }

    /// Export a local checked root and replay its canonical bytes against one expected claim.
    ///
    /// # Errors
    /// Refuses a foreign or retired cell, incomplete conditions, mismatched
    /// expected theorem, or exhausted export and replay resources.
    pub fn export(
        &self,
        cas: &mut Cas,
        root: &LocalHandle,
        expected: &Judgment,
        budget: &mut Budget,
    ) -> Result<VerifiedWitness, Fault> {
        budget.with_work_phase("cas-local-chain", "local.export", |budget| {
            self.export_inner(cas, root, expected, budget)
        })
    }

    /// Materialize and replay one selected local proof under the observed ledger.
    #[expect(
        clippy::too_many_lines,
        reason = "export gathers one complete local proof before portable replay"
    )]
    fn export_inner(
        &self,
        cas: &mut Cas,
        root: &LocalHandle,
        expected: &Judgment,
        budget: &mut Budget,
    ) -> Result<VerifiedWitness, Fault> {
        let _root = self.checked(root, CellKind::Derivative)?;
        if !cas.owns_handle_token(&self.context) || !Arc::ptr_eq(&cas.memo_owner, &self.store_token)
        {
            return Err(Fault::invalid(InvalidCode::ForeignHandle, AT));
        }
        let mut reached = BTreeMap::new();
        let mut pending = vec![root.clone()];
        while let Some(handle) = pending.pop() {
            budget.work(1, AT)?;
            let cell = cas.local_cell(&handle)?;
            if !Arc::ptr_eq(&handle.token, &self.token) {
                return Err(Fault::invalid(InvalidCode::ForeignHandle, AT));
            }
            if reached.contains_key(&cell.id) {
                continue;
            }
            match &cell.content {
                CellContent::Expression { operands, .. } => {
                    pending
                        .try_reserve(operands.len())
                        .map_err(|_| Fault::allocation(AT))?;
                    pending.extend(operands.iter().cloned());
                }
                CellContent::Derivative {
                    function,
                    derivative,
                    premises,
                    ..
                } => {
                    pending
                        .try_reserve(premises.len().saturating_add(2))
                        .map_err(|_| Fault::allocation(AT))?;
                    pending.push(function.clone());
                    pending.push(derivative.clone());
                    pending.extend(premises.iter().cloned());
                }
            }
            reached.insert(cell.id, cell);
        }
        budget.check(BudgetKind::Vertices, size(reached.len(), AT)?, AT)?;
        let mut source = LocalSource {
            cells: BTreeMap::new(),
        };
        let mut closure = ConditionClosure::default();
        let mut indexed = Vec::new();
        let mut used = BTreeSet::new();
        for cell in reached.values() {
            budget.work(cell.payload_bytes(), AT)?;
            match &cell.content {
                CellContent::Expression { conditions, .. } => {
                    source.cells.insert(cell.id, Arc::clone(cell));
                    closure.extend(conditions, budget)?;
                }
                CellContent::Derivative { imported, .. } => {
                    if let Some(witness) = imported {
                        indexed.extend(witness.judgment().residuals.iter().cloned());
                        for hypothesis in witness.hypotheses() {
                            used.insert((hypothesis.context.logical_id(), hypothesis.slot));
                        }
                    }
                }
            }
        }
        let complete = closure.materialized(&source, budget)?;
        for (frame, slot) in complete.qualified {
            used.insert((frame, slot));
        }
        for key in &complete.hypotheses {
            budget.condition(1, AT)?;
            let slot = self
                .root_slots
                .get(key)
                .ok_or_else(|| Fault::invalid(InvalidCode::ConditionMismatch, AT))?;
            used.insert((self.root_context, *slot));
        }
        let region = cas.admissible_region(&self.context, budget)?;
        let mut residuals = Vec::new();
        residuals
            .try_reserve_exact(indexed.len().saturating_add(complete.residuals.len()))
            .map_err(|_| Fault::allocation(AT))?;
        residuals.extend(indexed.into_iter().map(ExportGuard::Indexed));
        for obligation in complete.residuals {
            let cell = reached
                .get(&obligation.term)
                .ok_or_else(|| Fault::invalid(InvalidCode::Reference, AT))?;
            if cell.kind() != CellKind::Expression {
                return Err(Fault::invalid(InvalidCode::Reference, AT));
            }
            residuals.push(ExportGuard::Local(LocalGuard {
                kind: obligation.kind,
                term: LocalHandle {
                    store_token: Arc::clone(&self.store_token),
                    store: self.context.clone(),
                    token: Arc::clone(&self.token),
                    cell: Arc::downgrade(cell),
                    id: cell.id,
                    kind: CellKind::Expression,
                },
                home: self.context.clone(),
                region: region.clone(),
            }));
        }
        let mut hypotheses = Vec::new();
        hypotheses
            .try_reserve_exact(used.len())
            .map_err(|_| Fault::allocation(AT))?;
        for (frame, slot) in used {
            hypotheses.push((cas.handle(frame), slot));
        }
        drop(source);
        drop(reached);
        let bytes = crate::wire_build::encode_local(
            cas,
            LocalConclusion {
                proof: root.clone(),
                residuals,
                hypotheses,
            },
            budget,
        )?;
        cas.replay(&bytes, expected, budget)
    }

    /// Keep a failed root import wholly inside the existing graph transaction.
    #[expect(
        clippy::too_many_lines,
        reason = "root import checks and publishes one indexed derivative ancestry"
    )]
    fn import_derivative_inner(
        &self,
        cas: &mut Cas,
        witness: &VerifiedWitness,
        budget: &mut Budget,
    ) -> Result<LocalHandle, Fault> {
        if !Arc::ptr_eq(&cas.memo_owner, &self.store_token) {
            return Err(Fault::invalid(InvalidCode::ForeignHandle, AT));
        }
        let _proof = cas.checked(witness.proof(), budget)?;
        if witness.judgment().context != self.context {
            return Err(Fault::invalid(InvalidCode::Context, AT));
        }
        let (function, derivative, coordinate, domain) = match &witness.judgment().statement {
            Statement::DerivativeOn {
                function,
                derivative,
                coordinate,
                domain,
            } => (
                function.clone(),
                derivative.clone(),
                coordinate.clone(),
                domain,
            ),
            Statement::Jacobian {
                input,
                output,
                variables,
                domain,
            } if variables.len() == 1 => {
                let shape = Operator::Matrix {
                    rows: 1,
                    columns: 1,
                };
                if cas.expression(input, budget)?.0 != &shape
                    || cas.expression(output, budget)?.0 != &shape
                {
                    return Err(Fault::invalid(InvalidCode::EndpointMismatch, AT));
                }
                let values = cas.operands(input, budget)?;
                let derivatives = cas.operands(output, budget)?;
                let (Some(value), Some(derivative)) = (values.first(), derivatives.first()) else {
                    return Err(Fault::invalid(InvalidCode::EndpointMismatch, AT));
                };
                (
                    value.clone(),
                    derivative.clone(),
                    variables[0].clone(),
                    domain,
                )
            }
            _ => return Err(Fault::invalid(InvalidCode::Rule, AT)),
        };
        if *domain != cas.admissible_region(&self.context, budget)? {
            return Err(Fault::invalid(InvalidCode::Context, AT));
        }
        let mut imported = BTreeMap::new();
        let mut pending = vec![(function.clone(), false), (derivative.clone(), false)];
        while let Some((handle, expanded)) = pending.pop() {
            let id = cas.checked(&handle, budget)?;
            if imported.contains_key(&id) {
                continue;
            }
            let expression = cas.state.expression(id, budget)?;
            if expression.header != self.header
                || expression.ambient != self.ambient
                || expression.sort != Sort::Value(AtomicSort::Scalar(Field::Real))
                || !expression.scope.is_empty()
                || expression.binding.is_some()
                || expression.space.is_some()
                || expression.domain.is_some()
                || expression.attachment.is_some()
            {
                return Err(Fault::invalid(InvalidCode::UnsupportedFragment, AT));
            }
            if !expanded {
                pending
                    .try_reserve(expression.operands.len().saturating_add(1))
                    .map_err(|_| Fault::allocation(AT))?;
                pending.push((handle, true));
                for child in expression.operands.iter().rev() {
                    pending.push((cas.handle(*child), false));
                }
                continue;
            }
            let operator = expression.operator.clone();
            let children = expression.operands.clone();
            let mut operands = Vec::new();
            operands
                .try_reserve_exact(children.len())
                .map_err(|_| Fault::allocation(AT))?;
            for child in children {
                operands.push(
                    imported
                        .get(&child)
                        .cloned()
                        .ok_or_else(|| Fault::invalid(InvalidCode::Reference, AT))?,
                );
            }
            let local = self.append_expression_with_mode(cas, operator, &operands, true, budget)?;
            imported.insert(id, local);
        }
        let function = imported
            .get(&cas.checked(&function, budget)?)
            .cloned()
            .ok_or_else(|| Fault::invalid(InvalidCode::Reference, AT))?;
        let derivative = imported
            .get(&cas.checked(&derivative, budget)?)
            .cloned()
            .ok_or_else(|| Fault::invalid(InvalidCode::Reference, AT))?;
        let id = CellId(cas.local_serial()?);
        let depth = cas
            .local_cell(&function)?
            .depth
            .max(cas.local_cell(&derivative)?.depth)
            .checked_add(1)
            .ok_or_else(|| Fault::capacity(BudgetKind::Depth, AT))?;
        budget.check(BudgetKind::Depth, depth, AT)?;
        let bytes = u64::try_from(std::mem::size_of::<Cell>())
            .map_err(|_| Fault::capacity(BudgetKind::PayloadBytes, AT))?
            .checked_add(size(witness.exported_byte_len(), AT)?)
            .and_then(|n| n.checked_add(size(coordinate.len(), AT).ok()?))
            .ok_or_else(|| Fault::capacity(BudgetKind::PayloadBytes, AT))?;
        let cell = Arc::new(Cell {
            id,
            depth,
            chain: Arc::clone(&self.token),
            class: 0,
            header: self.header,
            ambient: self.ambient,
            content: CellContent::Derivative {
                function,
                derivative,
                coordinate,
                premises: Vec::new(),
                imported: Some(witness.clone()),
            },
            bytes,
        });
        cas.publish_local(Arc::clone(&cell), budget)?;
        Ok(LocalHandle {
            store_token: Arc::clone(&self.store_token),
            store: self.context.clone(),
            token: Arc::clone(&self.token),
            cell: Arc::downgrade(&cell),
            id,
            kind: CellKind::Derivative,
        })
    }

    /// Reduce only an Unknown wrapper by immediate cached child identities.
    fn reduction_for(
        operator: &Operator,
        ids: &[CellId],
        children: &[Arc<Cell>],
        evidence: &Evidence<LogicalId>,
        budget: &mut Budget,
    ) -> Result<Option<Reduction<CellId, LogicalId>>, Fault> {
        if evidence.truth.is_some()
            || !matches!(
                operator,
                Operator::Neg | Operator::Mul | Operator::Div | Operator::IntegerPower(_)
            )
        {
            return Ok(None);
        }
        let mut reduction = Reduction {
            requirements: BTreeSet::default(),
            residuals: BTreeSet::default(),
            hypotheses: BTreeSet::default(),
            qualified: BTreeSet::default(),
            children: Vec::new(),
        };
        for (id, child) in ids.iter().zip(children) {
            budget.condition(1, AT)?;
            let CellContent::Expression {
                nonzero,
                reduction: child_reduction,
                ..
            } = &child.content
            else {
                return Err(Fault::invalid(InvalidCode::Reference, AT));
            };
            let obligation = Obligation {
                kind: GuardKind::NonZero,
                term: *id,
            };
            reduction.requirements.insert(obligation);
            match nonzero.truth {
                Some(false) => return Err(Fault::invalid(InvalidCode::RefutedDomain, AT)),
                Some(true) => {
                    reduction
                        .hypotheses
                        .extend(nonzero.hypotheses.iter().cloned());
                    reduction
                        .qualified
                        .extend(nonzero.qualified.iter().copied());
                }
                None => {
                    if let Some(child_reduction) = child_reduction {
                        reduction.children.push(*id);
                        if let Some(residual) = child_reduction.residuals.first() {
                            reduction.residuals.insert(*residual);
                        }
                    } else {
                        reduction.residuals.insert(obligation);
                    }
                }
            }
        }
        if reduction.residuals.is_empty() && reduction.children.is_empty() {
            return Err(Fault::invalid(InvalidCode::Rule, AT));
        }
        Ok(Some(reduction))
    }
}

/// Bound the payload of the supported local scalar constructors.
fn operator_payload(operator: &Operator, budget: &Budget) -> Result<u64, Fault> {
    let bytes = match operator {
        Operator::Free(key) => size(key.len(), AT)?,
        Operator::Rational(value) => {
            let (numerator, denominator) = value.component_bits();
            numerator
                .checked_add(denominator)
                .ok_or_else(|| Fault::capacity(BudgetKind::PayloadBytes, AT))?
                .div_ceil(8)
        }
        _ => 0,
    };
    budget.check(BudgetKind::StagedPayloadBytes, bytes, AT)?;
    Ok(bytes)
}

/// Encode one bounded constructor transition, never its ancestry or a runtime token.
fn class_key(
    operator: &Operator,
    sort: &Sort,
    header: LogicalId,
    ambient: Option<LogicalId>,
    scope: &Scope,
    children: &[u64],
    budget: &mut Budget,
) -> Result<Vec<u8>, Fault> {
    let mut out = Encoder::new(budget, AT);
    crate::graph::encode_id(header, &mut out)?;
    out.byte(u8::from(ambient.is_some()))?;
    if let Some(ambient) = ambient {
        crate::graph::encode_id(ambient, &mut out)?;
    }
    encoding::scope(scope, &mut out)?;
    encoding::sort(sort, &mut out)?;
    encoding::operator(operator, &mut out)?;
    out.count(children.len())?;
    for child in children {
        out.unsigned(*child)?;
    }
    Ok(out.finish())
}

/// Enumerate exactly the context assumptions and local-frame predicates the indexed route reads.
fn prepared_facts(
    cas: &Cas,
    context: LogicalId,
    budget: &mut Budget,
) -> Result<PreparedFacts, Fault> {
    let mut result = Vec::new();
    let assumptions = cas.state.context(context, budget)?.assumptions.clone();
    let mut root_slots = BTreeMap::new();
    for (slot, (key, _)) in assumptions.iter().enumerate() {
        budget.condition(1, AT)?;
        root_slots.insert(
            key.clone(),
            u32::try_from(slot).map_err(|_| Fault::capacity(BudgetKind::ConditionAtoms, AT))?,
        );
    }
    for (key, id) in assumptions {
        let Vertex::Condition(condition) = cas.state.node(id, budget)? else {
            return Err(Fault::invalid(InvalidCode::Reference, AT));
        };
        let mut pending = vec![(condition.kind.clone(), condition.arguments.clone(), false)];
        while let Some((kind, arguments, negative)) = pending.pop() {
            budget.condition(1, AT)?;
            if kind == PredicateKind::And && !negative {
                for id in arguments.into_iter().rev() {
                    let expression = cas.state.expression(id, budget)?;
                    if let Operator::Predicate(child) = &expression.operator {
                        pending.push((child.clone(), expression.operands.clone(), false));
                    }
                }
                continue;
            }
            if kind == PredicateKind::Not {
                if let Some(id) = arguments.first() {
                    let expression = cas.state.expression(*id, budget)?;
                    if let Operator::Predicate(child) = &expression.operator {
                        pending.push((child.clone(), expression.operands.clone(), !negative));
                    }
                }
                continue;
            }
            let guard = match kind {
                PredicateKind::NonZero => Some(GuardKind::NonZero),
                PredicateKind::Defined => Some(GuardKind::Defined),
                PredicateKind::Positive if !negative => Some(GuardKind::NonZero),
                _ => None,
            };
            if let (Some(guard), [subject]) = (guard, arguments.as_slice()) {
                result.push((
                    guard,
                    *subject,
                    Evidence {
                        truth: Some(!negative),
                        hypotheses: BTreeSet::from([key.clone()]),
                        qualified: BTreeSet::new(),
                    },
                ));
            }
        }
    }
    let header = cas.state.context(context, budget)?.header_id;
    let mut current = context;
    while let Some(parent) = cas.state.context(current, budget)?.parent {
        let context_frame = cas.state.context(current, budget)?;
        budget.check(BudgetKind::HypothesisDepth, context_frame.depth, AT)?;
        let frame = context_frame.frame.clone();
        for (index, (_, id)) in frame.iter().enumerate() {
            budget.condition(1, AT)?;
            let Vertex::Condition(condition) = cas.state.node(*id, budget)? else {
                return Err(Fault::invalid(InvalidCode::Reference, AT));
            };
            if condition.header != header {
                continue;
            }
            let guard = match condition.kind {
                PredicateKind::NonZero => Some(GuardKind::NonZero),
                PredicateKind::Defined => Some(GuardKind::Defined),
                _ => None,
            };
            if let (Some(guard), [subject]) = (guard, condition.arguments.as_slice()) {
                let slot = u32::try_from(index)
                    .ok()
                    .and_then(|value| value.checked_add(1))
                    .ok_or_else(|| Fault::capacity(BudgetKind::ConditionAtoms, AT))?;
                result.push((
                    guard,
                    *subject,
                    Evidence {
                        truth: Some(true),
                        hypotheses: BTreeSet::new(),
                        qualified: BTreeSet::from([(current, slot)]),
                    },
                ));
            }
        }
        current = parent;
    }
    Ok((result, current, root_slots))
}

/// Prepared assumptions and their single root-frame provenance.
type PreparedFacts = (
    Vec<(GuardKind, LogicalId, Evidence<LogicalId>)>,
    LogicalId,
    BTreeMap<String, u32>,
);

/// Prepare exact subject-subterm classes once, before the first local root.
fn prepared_classes(
    cas: &Cas,
    context: LogicalId,
    header: LogicalId,
    ambient: Option<LogicalId>,
    budget: &mut Budget,
) -> Result<PreparedClasses, Fault> {
    let (facts, root_context, root_slots) = prepared_facts(cas, context, budget)?;
    let mut classes = BTreeMap::new();
    let mut assigned = BTreeMap::new();
    for (_, subject, _) in &facts {
        let mut pending = vec![(*subject, false)];
        while let Some((id, expanded)) = pending.pop() {
            if assigned.contains_key(&id) {
                continue;
            }
            let expression = cas.state.expression(id, budget)?;
            if !expanded {
                pending
                    .try_reserve(expression.operands.len().saturating_add(1))
                    .map_err(|_| Fault::allocation(AT))?;
                pending.push((id, true));
                pending.extend(
                    expression
                        .operands
                        .iter()
                        .rev()
                        .map(|child| (*child, false)),
                );
                continue;
            }
            let class = if expression.header != header
                || expression.ambient != ambient
                || expression.sort != Sort::Value(AtomicSort::Scalar(Field::Real))
                || !expression.scope.is_empty()
                || expression.binding.is_some()
                || expression.space.is_some()
                || expression.domain.is_some()
                || expression.attachment.is_some()
            {
                0
            } else {
                let children: Vec<_> = expression
                    .operands
                    .iter()
                    .map(|child| assigned.get(child).copied().unwrap_or(0))
                    .collect();
                if children.contains(&0) {
                    0
                } else {
                    let key = class_key(
                        &expression.operator,
                        &expression.sort,
                        expression.header,
                        expression.ambient,
                        &expression.scope,
                        &children,
                        budget,
                    )?;
                    if let Some(class) = classes.get(&key) {
                        *class
                    } else {
                        let class = size(classes.len(), AT)?
                            .checked_add(1)
                            .ok_or_else(|| Fault::capacity(BudgetKind::Vertices, AT))?;
                        classes.insert(key, class);
                        class
                    }
                }
            };
            assigned.insert(id, class);
        }
    }
    let mut subjects = BTreeMap::new();
    let mut subject_classes = BTreeSet::new();
    for (kind, id, evidence) in facts {
        let class = assigned.get(&id).copied().unwrap_or(0);
        if class != 0 {
            subject_classes.insert(class);
            subjects.entry((kind, class)).or_insert(evidence);
        }
    }
    Ok((classes, subjects, subject_classes, root_context, root_slots))
}

/// Fixed context-owned transition and subject inventory.
type PreparedClasses = (
    BTreeMap<Vec<u8>, u64>,
    BTreeMap<(GuardKind, u64), Evidence<LogicalId>>,
    BTreeSet<u64>,
    LogicalId,
    BTreeMap<String, u32>,
);

impl Cell {
    /// Recheck the payload kind after a weak upgrade.
    const fn kind(&self) -> CellKind {
        match self.content {
            CellContent::Expression { .. } => CellKind::Expression,
            CellContent::Derivative { .. } => CellKind::Derivative,
        }
    }
}

impl Cas {
    /// Validate one local citation using only token comparison and weak upgrade.
    pub(crate) fn local_cell(&self, handle: &LocalHandle) -> Result<Arc<Cell>, Fault> {
        if !self.owns_handle_token(&handle.store) {
            return Err(Fault::invalid(InvalidCode::ForeignHandle, AT));
        }
        if !Arc::ptr_eq(&self.memo_owner, &handle.store_token) {
            return Err(Fault::invalid(InvalidCode::ForeignHandle, AT));
        }
        let cell = handle
            .cell
            .upgrade()
            .ok_or_else(|| Fault::invalid(InvalidCode::Reference, AT))?;
        if cell.id != handle.id
            || cell.kind() != handle.kind
            || !Arc::ptr_eq(&cell.chain, &handle.token)
        {
            return Err(Fault::invalid(InvalidCode::Reference, AT));
        }
        Ok(cell)
    }

    /// Fix the full context of one local chain before importing any root.
    ///
    /// # Errors
    /// Refuses a foreign or retired context and exhausted checking Work.
    pub fn local_chain(&self, context: &Handle, budget: &mut Budget) -> Result<LocalChain, Fault> {
        budget.with_work_phase("cas-local-chain", "local.prepare", |budget| {
            self.local_chain_inner(context, budget)
        })
    }

    /// Prepare one fixed context and its exact assumption transitions.
    fn local_chain_inner(
        &self,
        context: &Handle,
        budget: &mut Budget,
    ) -> Result<LocalChain, Fault> {
        let id = self.checked(context, budget)?;
        let checked = self.state.context(id, budget)?;
        let header = checked.header_id;
        let declarations = checked
            .environment
            .declarations
            .iter()
            .map(|declaration| (declaration.key.clone(), declaration.sort.clone()))
            .collect();
        let ambient = crate::solving::sorts::ambient(
            &self.state,
            header,
            &Sort::Value(AtomicSort::Scalar(Field::Real)),
            budget,
        )?;
        let (classes, subjects, subject_classes, root_context, root_slots) =
            prepared_classes(self, id, header, ambient, budget)?;
        budget.work(1, AT)?;
        Ok(LocalChain {
            store_token: Arc::clone(&self.memo_owner),
            token: Arc::new(()),
            context: context.clone(),
            header,
            ambient,
            declarations,
            classes,
            subjects,
            subject_classes,
            root_context,
            root_slots,
        })
    }
}

/// Remint a test copy's local graph and weak edges under a distinct local authority.
#[cfg(test)]
pub(crate) fn copy_graph_cells(
    graph: &mut petgraph::graph::DiGraph<Vertex, crate::graph::Edge, u32>,
    store_token: &Arc<()>,
) {
    fn remap(
        old: &LocalHandle,
        copied: &BTreeMap<CellId, Arc<Cell>>,
        chains: &mut BTreeMap<usize, Arc<()>>,
        store_token: &Arc<()>,
    ) -> LocalHandle {
        let token = Arc::clone(
            chains
                .entry(Arc::as_ptr(&old.token) as usize)
                .or_insert_with(|| Arc::new(())),
        );
        LocalHandle {
            store_token: Arc::clone(store_token),
            store: old.store.clone(),
            token,
            cell: copied.get(&old.id).map_or_else(Weak::new, Arc::downgrade),
            id: old.id,
            kind: old.kind,
        }
    }

    let mut copied = BTreeMap::new();
    let mut chains = BTreeMap::new();
    for position in 0..graph.node_count() {
        let index = petgraph::graph::NodeIndex::new(position);
        let Some(Vertex::LocalCell(old)) = graph.node_weight(index) else {
            continue;
        };
        let old = Arc::clone(old);
        let token = Arc::clone(
            chains
                .entry(Arc::as_ptr(&old.chain) as usize)
                .or_insert_with(|| Arc::new(())),
        );
        let content = match &old.content {
            CellContent::Expression {
                operator,
                sort,
                operands,
                operand_ids,
                conditions,
                nonzero,
                defined,
                numerical,
                reduction,
            } => CellContent::Expression {
                operator: operator.clone(),
                sort: sort.clone(),
                operands: operands
                    .iter()
                    .map(|handle| remap(handle, &copied, &mut chains, store_token))
                    .collect(),
                operand_ids: operand_ids.clone(),
                conditions: conditions.clone(),
                nonzero: nonzero.clone(),
                defined: defined.clone(),
                numerical: numerical.clone(),
                reduction: reduction.clone(),
            },
            CellContent::Derivative {
                function,
                derivative,
                coordinate,
                premises,
                imported,
            } => CellContent::Derivative {
                function: remap(function, &copied, &mut chains, store_token),
                derivative: remap(derivative, &copied, &mut chains, store_token),
                coordinate: coordinate.clone(),
                premises: premises
                    .iter()
                    .map(|handle| remap(handle, &copied, &mut chains, store_token))
                    .collect(),
                imported: imported.clone(),
            },
        };
        let cell = Arc::new(Cell {
            id: old.id,
            depth: old.depth,
            chain: token,
            class: old.class,
            header: old.header,
            ambient: old.ambient,
            content,
            bytes: old.bytes,
        });
        if let Some(weight) = graph.node_weight_mut(index) {
            *weight = Vertex::LocalCell(Arc::clone(&cell));
        }
        copied.insert(cell.id, cell);
    }
}

#[cfg(test)]
mod tests {
    use super::{CellKind, LocalHandle, LocalMemberStep};
    use crate::domain::{AmbientDomain, ContextDraft, HeaderDraft, RegionDraft, RegionExpr};
    use crate::error::{Fault, InvalidCode, Location};
    use crate::graph::{Cas, Reference};
    use crate::limits::Limits;
    use crate::model::Operator;
    use crate::model::{AtomicSort, Declaration, Environment, Field, Sort};
    use crate::proof_model::{ApplicationDraft, Certificate, Statement};
    use crate::rule::Primitive;
    use crate::syntax::{Draft, ExpressionDraft};
    use crate::testing::common::TestResult;
    use crate::testing::common::default_budget as budget;

    /// Rolled-back cells cannot revive through a reused graph slot or a test copy.
    /// ´test:unit:cas-local-cell-rollback-authority´
    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "one root import and nested rollback lifecycle checks the local authority"
    )]
    fn local_cell_rollback_authority() -> TestResult {
        let mut cas = Cas::new(Limits::default())?;
        let roots = cas.admit(
            &[
                Draft::Header(HeaderDraft::Core(Environment {
                    field: Field::Real,
                    declarations: vec![Declaration {
                        key: "x".into(),
                        display_name: "x".into(),
                        sort: Sort::Value(AtomicSort::Scalar(Field::Real)),
                    }],
                    ..Environment::default()
                })),
                Draft::Region(RegionDraft {
                    header: Reference::Local(0),
                    scope: Vec::new(),
                    ambient: AmbientDomain::Real("x".into()),
                    expression: RegionExpr::Ambient,
                }),
                Draft::Context(ContextDraft::Root {
                    header: Reference::Local(0),
                    admissible: Reference::Local(1),
                    assumptions: Vec::new(),
                }),
            ],
            &mut budget()?,
        )?;
        let context = roots.get(2).ok_or("context")?;
        let header = roots.first().ok_or("header")?.clone();
        let region = roots.get(1).ok_or("region")?.clone();
        let mut endpoints = Vec::new();
        for operator in [
            Operator::Free("x".into()),
            Operator::Rational(crate::Rational::one()),
        ] {
            endpoints.push(
                cas.admit(
                    &[Draft::Expression(ExpressionDraft {
                        space: None,
                        header: Reference::Existing(header.clone()),
                        scope: Vec::new(),
                        sort: Sort::Value(AtomicSort::Scalar(Field::Real)),
                        operator,
                        binding: None,
                        operands: Vec::new(),
                    })],
                    &mut budget()?,
                )?
                .pop()
                .ok_or("endpoint")?,
            );
        }
        let proof = cas.check_proof(
            context,
            &[ApplicationDraft {
                rule: Primitive::DifferentiateVariable,
                context: context.clone(),
                conclusion: Statement::DerivativeOn {
                    function: endpoints[0].clone(),
                    derivative: endpoints[1].clone(),
                    coordinate: "x".into(),
                    domain: region,
                },
                premises: Vec::new(),
                substitutions: Vec::new(),
                certificate: Certificate::None,
            }],
            &mut budget()?,
        )?;
        let chain = cas.local_chain(context, &mut budget()?)?;
        let root = chain.import_derivative(&mut cas, &proof, &mut budget()?)?;
        crate::graph::checked_in_calls(true);
        crate::graph::retained_find_calls(true);
        let (variable, incoming) = chain.derivative_endpoints(&root)?;
        let square = chain.append_expression(
            &mut cas,
            Operator::IntegerPower(2),
            std::slice::from_ref(&variable),
            &mut budget()?,
        )?;
        let two = chain.append_expression(
            &mut cas,
            Operator::Rational(crate::Rational::parse("2", &mut budget()?)?),
            &[],
            &mut budget()?,
        )?;
        let power = chain.append_expression(
            &mut cas,
            Operator::IntegerPower(1),
            &[variable],
            &mut budget()?,
        )?;
        let partial =
            chain.append_expression(&mut cas, Operator::Mul, &[two, power], &mut budget()?)?;
        let derivative = chain.append_expression(
            &mut cas,
            Operator::Mul,
            &[partial, incoming],
            &mut budget()?,
        )?;
        let step = chain.append_derivative(
            &mut cas,
            &square,
            &derivative,
            "x",
            &[root],
            &mut budget()?,
        )?;
        assert_eq!(crate::graph::checked_in_calls(true), 0);
        assert_eq!(crate::graph::retained_find_calls(true), 0);
        let mut escaped: Option<LocalHandle> = None;
        let refusal: Result<(), Fault> = cas.transaction(&mut budget()?, |cas, budget| {
            let cell = chain.append_expression(cas, Operator::Free("x".into()), &[], budget)?;
            escaped = Some(cell);
            Err(Fault::invalid(
                InvalidCode::Rule,
                Location::new("test rollback"),
            ))
        });
        assert!(refusal.is_err());
        assert!(chain.checked(&square, CellKind::Expression).is_ok());
        assert!(chain.checked(&step, CellKind::Derivative).is_ok());
        let escaped = escaped.ok_or("missing escaped handle")?;
        assert!(chain.checked(&escaped, CellKind::Expression).is_err());
        let retired_step = LocalMemberStep {
            value: escaped.clone(),
            derivative: derivative.clone(),
            judgment: step.clone(),
        };
        assert!(matches!(
            chain.authenticate_member_step(&retired_step, &mut budget()?),
            Err(Fault {
                kind: crate::error::FaultKind::Invalid(InvalidCode::Reference),
                ..
            })
        ));
        let swapped_step = LocalMemberStep {
            value: derivative.clone(),
            derivative: square.clone(),
            judgment: step.clone(),
        };
        assert!(matches!(
            chain.authenticate_member_step(&swapped_step, &mut budget()?),
            Err(Fault {
                kind: crate::error::FaultKind::Invalid(InvalidCode::EndpointMismatch),
                ..
            })
        ));
        let replacement =
            chain.append_expression(&mut cas, Operator::Free("x".into()), &[], &mut budget()?)?;
        assert_ne!(escaped.id, replacement.id);
        assert!(chain.checked(&replacement, CellKind::Expression).is_ok());

        let mut inner: Option<LocalHandle> = None;
        let outer: Result<(), Fault> = cas.transaction(&mut budget()?, |cas, budget| {
            cas.transaction(budget, |cas, budget| {
                inner = Some(chain.append_expression(
                    cas,
                    Operator::Rational(crate::Rational::one()),
                    &[],
                    budget,
                )?);
                Ok(())
            })?;
            Err(Fault::invalid(
                InvalidCode::Rule,
                Location::new("test outer rollback"),
            ))
        });
        assert!(outer.is_err());
        assert!(chain.checked(&square, CellKind::Expression).is_ok());
        assert!(chain.checked(&step, CellKind::Derivative).is_ok());
        assert!(
            chain
                .checked(&inner.ok_or("missing inner handle")?, CellKind::Expression)
                .is_err()
        );

        let copy = cas.full_copy_for_test();
        assert!(copy.local_cell(&replacement).is_err());
        assert!(cas.local_cell(&replacement).is_ok());
        Ok(())
    }
}
