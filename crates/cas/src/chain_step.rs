// SPDX-License-Identifier: AGPL-3.0-only
//! One checked local derivative identity over selected, ordered graph premises.

use std::collections::BTreeSet;

use crate::budget::{Budget, BudgetKind};
use crate::error::{Fault, InvalidCode, Location};
use crate::graph::{Cas, Handle, size};
use crate::model::{Branch, Operator};
use crate::proof_model::{
    ApplicationDraft, Certificate, ChainCell, CheckedApplication, ScopedConditions, Statement,
    VerifiedWitness,
};
use crate::rule::Primitive;
use crate::scalar_model::{CheckedStep, Relation};

/// Location of local composition refusals and resource charges.
const AT: Location = Location::new("derivative chain step");

/// The typed refusal for a mismatched cited cell or local identity.
const fn mismatch() -> Fault {
    Fault::invalid(InvalidCode::EndpointMismatch, AT)
}

impl Cas {
    /// Check one local derivative step over ordered, already checked graph judgments.
    ///
    /// Each selected cell must name exactly the corresponding operand and coordinate.
    /// The conclusion remains a graph-owned one-cell derivative judgment; its portable
    /// witness includes every cited premise and its retained domain conditions.
    ///
    /// # Errors
    /// Refuses foreign proofs, wrong cells or coordinates, aliases, false local
    /// identities and exhausted proof, Work or byte limits.
    pub fn check_chain_step(
        &mut self,
        context: &Handle,
        function: &Handle,
        derivative: &Handle,
        coordinate: &str,
        premises: &[(&VerifiedWitness, ChainCell)],
        budget: &mut Budget,
    ) -> Result<VerifiedWitness, Fault> {
        let count = size(premises.len(), AT)?;
        budget.check(BudgetKind::ProofNodes, count, AT)?;
        if premises.is_empty() {
            return Err(mismatch());
        }
        let domain = self.admissible_region(context, budget)?;
        let mut proofs = Vec::new();
        let mut cells = Vec::new();
        let mut indices = Vec::new();
        proofs
            .try_reserve_exact(premises.len())
            .map_err(|_| Fault::allocation(AT))?;
        cells
            .try_reserve_exact(premises.len())
            .map_err(|_| Fault::allocation(AT))?;
        indices
            .try_reserve_exact(premises.len())
            .map_err(|_| Fault::allocation(AT))?;
        for (index, (witness, cell)) in premises.iter().enumerate() {
            proofs.push(witness.proof().clone());
            cells.push(*cell);
            indices.push(u32::try_from(index).map_err(|_| mismatch())?);
        }
        let draft = ApplicationDraft {
            rule: Primitive::ChainStep,
            context: context.clone(),
            conclusion: Statement::DerivativeOn {
                function: function.clone(),
                derivative: derivative.clone(),
                coordinate: coordinate.into(),
                domain,
            },
            premises: indices,
            substitutions: Vec::new(),
            certificate: Certificate::ChainCells(cells),
        };
        self.proof_limits(budget, |cas, budget| {
            cas.transaction(budget, |candidate, budget| {
                let proof =
                    crate::scoped_check::check_supplied(candidate, &draft, &proofs, budget)?;
                candidate.seal_scoped(&proof, budget)
            })
        })
    }
}

/// Verify cell meaning before using the existing scalar local-identity checker.
pub(crate) fn check(
    cas: &mut Cas,
    draft: &ApplicationDraft,
    premises: &[CheckedApplication],
    budget: &mut Budget,
) -> Result<(ScopedConditions, CheckedStep), Fault> {
    let Certificate::ChainCells(cells) = &draft.certificate else {
        return Err(mismatch());
    };
    let Statement::DerivativeOn {
        function,
        coordinate,
        ..
    } = &draft.conclusion
    else {
        return Err(mismatch());
    };
    if !draft.substitutions.is_empty() || cells.len() != premises.len() {
        return Err(mismatch());
    }
    let children = cas.operands(function, budget)?;
    if children.len() != premises.len() {
        return Err(mismatch());
    }
    let mut distinct = BTreeSet::new();
    for child in &children {
        budget.work(size(distinct.len(), AT)?.saturating_add(1), AT)?;
        if !distinct.insert(child.logical_id()) {
            return Err(mismatch());
        }
    }
    let local_rule = match cas.expression(function, budget)?.0 {
        Operator::IntegerPower(_) => Primitive::DifferentiatePower,
        Operator::GeneralPower(Branch::StrictReal) => Primitive::DifferentiateSquareRoot,
        Operator::Neg => Primitive::DifferentiateNeg,
        Operator::Add => Primitive::DifferentiateAdd,
        Operator::Sub => Primitive::DifferentiateSub,
        Operator::Mul => Primitive::DifferentiateProduct,
        Operator::Div => Primitive::ChainStep,
        _ => return Err(mismatch()),
    };
    let mut earlier = Vec::new();
    earlier
        .try_reserve_exact(premises.len())
        .map_err(|_| Fault::allocation(AT))?;
    for ((premise, cell), child) in premises.iter().zip(cells).zip(&children) {
        if premise.judgment.context != draft.context {
            return Err(mismatch());
        }
        let (source, partial, variable) =
            selected_cell(cas, &premise.judgment.statement, *cell, budget)?;
        if source != *child || variable != *coordinate {
            return Err(mismatch());
        }
        let mut checked = crate::proof_view::scalar_application(cas, premise, budget)?;
        checked.relation = Relation::Derivative {
            variable: coordinate.clone(),
        };
        checked.left = cas.checked(&source, budget)?;
        checked.right = cas.checked(&partial, budget)?;
        earlier.push(checked);
    }
    let local = ApplicationDraft {
        rule: local_rule,
        context: draft.context.clone(),
        conclusion: draft.conclusion.clone(),
        premises: draft.premises.clone(),
        substitutions: Vec::new(),
        certificate: Certificate::None,
    };
    let step = crate::proof_view::scalar_step(cas, &local, budget)?;
    let context = cas.checked(&draft.context, budget)?;
    let checked = crate::proof_check::compile_step(cas, context, &step, &earlier, budget)?;
    let mut conditions = crate::proof_view::scalar_conditions(cas, &checked, budget)?;
    for premise in premises {
        crate::statement::merge(cas, &mut conditions, &premise.conditions, budget)?;
    }
    Ok((conditions, checked))
}

/// Resolve a cited derivative cell without inventing a projection theorem.
fn selected_cell(
    cas: &Cas,
    statement: &Statement,
    cell: ChainCell,
    budget: &mut Budget,
) -> Result<(Handle, Handle, String), Fault> {
    match statement {
        Statement::DerivativeOn {
            function,
            derivative,
            coordinate,
            ..
        } if cell.row == 0 && cell.column == 0 => {
            Ok((function.clone(), derivative.clone(), coordinate.clone()))
        }
        Statement::Jacobian {
            input,
            output,
            variables,
            ..
        } => {
            let Operator::Matrix { rows, columns: 1 } = cas.expression(input, budget)?.0 else {
                return Err(mismatch());
            };
            let columns = u32::try_from(variables.len()).map_err(|_| mismatch())?;
            if cas.expression(output, budget)?.0
                != &(Operator::Matrix {
                    rows: *rows,
                    columns,
                })
                || cell.row >= *rows
                || cell.column >= columns
            {
                return Err(mismatch());
            }
            let row = usize::try_from(cell.row).map_err(|_| mismatch())?;
            let column = usize::try_from(cell.column).map_err(|_| mismatch())?;
            let index = row
                .checked_mul(variables.len())
                .and_then(|value| value.checked_add(column))
                .ok_or_else(mismatch)?;
            let inputs = cas.operands(input, budget)?;
            let outputs = cas.operands(output, budget)?;
            Ok((
                inputs.get(row).ok_or_else(mismatch)?.clone(),
                outputs.get(index).ok_or_else(mismatch)?.clone(),
                variables.get(column).ok_or_else(mismatch)?.clone(),
            ))
        }
        _ => Err(mismatch()),
    }
}
