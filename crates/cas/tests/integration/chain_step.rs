// SPDX-License-Identifier: AGPL-3.0-only
//! Public checked chain-step identities and refusal boundaries.

use crate::test_api::Handle;
use crate::test_api::Rational;
use crate::test_api::domain::Layer;
use crate::test_api::domain::{AssumptionDraft, ContextDraft};
use crate::test_api::jacobians::SourceCoordinates;
use crate::test_api::limits::{Budget, BudgetKind};
use crate::test_api::proof::{ChainCell, VerifiedWitness};
use crate::test_api::proof::{GuardKind, Primitive};
use crate::test_api::proof::{Judgment, LocalChain, LocalHandle, Statement};
use crate::test_api::syntax::PredicateKind;
use crate::test_api::syntax::{AtomicSort, Draft, ExpressionDraft, Field, Sort};
use crate::test_api::syntax::{Branch, Operator};
use crate::test_api::{FaultKind, InvalidCode, Reference};
use crate::testing::budgets::derivation_budget as budget;
use crate::testing::common::TestResult;
use crate::testing::requests::Fixture;
use crate::testing::witness;

const FIRST: ChainCell = ChainCell { row: 0, column: 0 };

fn local_square_case() -> TestResult<(Fixture, LocalChain, LocalHandle, Judgment)> {
    let mut fixture = Fixture::new(&["x"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let root = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let (local_x, local_one) = chain.derivative_endpoints(&root)?;
    let two = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("2", &mut budget()?)?),
        &[],
        &mut budget()?,
    )?;
    let square = chain.append_expression(
        &mut fixture.cas,
        Operator::IntegerPower(2),
        std::slice::from_ref(&local_x),
        &mut budget()?,
    )?;
    let power = chain.append_expression(
        &mut fixture.cas,
        Operator::IntegerPower(1),
        std::slice::from_ref(&local_x),
        &mut budget()?,
    )?;
    let partial = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[two, power],
        &mut budget()?,
    )?;
    let derivative = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[partial, local_one],
        &mut budget()?,
    )?;
    let checked = chain.append_derivative(
        &mut fixture.cas,
        &square,
        &derivative,
        "x",
        &[root],
        &mut budget()?,
    )?;
    let (indexed_square, indexed_derivative) =
        power_formula(&mut fixture, &x, &derivative_of(&seed)?, 2)?;
    let expected = Judgment {
        context: fixture.context.clone(),
        layer: Layer::Pointwise,
        space: None,
        statement: Statement::DerivativeOn {
            function: indexed_square,
            derivative: indexed_derivative,
            coordinate: "x".into(),
            domain: fixture.domain.clone(),
        },
        residuals: Vec::new(),
    };
    Ok((fixture, chain, checked, expected))
}

/// Local cells check a Square layer and export its exact ordinary theorem.
/// ´test:integration:cas-local-chain-square-export´
#[test]
fn cas_local_chain_square_export() -> TestResult {
    let (mut fixture, chain, checked, expected) = local_square_case()?;
    let mut meter = budget()?;
    let exported = chain.export(&mut fixture.cas, &checked, &expected, &mut meter)?;
    assert_eq!(exported.judgment(), &expected);
    assert_eq!(meter.usage().work, 19_786);
    assert_eq!(exported.exported_byte_len(), 737);
    Ok(())
}

/// A member's candidate expressions and derivative publish as one unit.
/// ´test:integration:cas-local-member-step-atomic´
#[test]
fn cas_local_member_step_atomic() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let (_, seed) = variable_derivative(&mut fixture, "x")?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let root = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let (value, partial) = chain.derivative_endpoints(&root)?;
    let two = Rational::parse("2", &mut budget()?)?;
    let before = fixture.cas.counts().payload_bytes;
    let mut escaped = None;
    let refused = chain.append_member_step(
        &mut fixture.cas,
        "x",
        std::slice::from_ref(&root),
        &mut budget()?,
        |member| {
            let square =
                member.expression(Operator::IntegerPower(2), std::slice::from_ref(&value))?;
            escaped = Some(square);
            let invalid = member.expression(Operator::Div, std::slice::from_ref(&value))?;
            Ok((invalid, partial.clone()))
        },
    );
    assert!(refused.is_err());
    assert_eq!(fixture.cas.counts().payload_bytes, before);
    let escaped = escaped.ok_or("candidate expression")?;
    assert!(
        chain
            .append_expression(&mut fixture.cas, Operator::Neg, &[escaped], &mut budget()?)
            .is_err()
    );
    let accepted =
        chain.append_member_step(&mut fixture.cas, "x", &[root], &mut budget()?, |member| {
            let square =
                member.expression(Operator::IntegerPower(2), std::slice::from_ref(&value))?;
            let coefficient = member.expression(Operator::Rational(two), &[])?;
            let power =
                member.expression(Operator::IntegerPower(1), std::slice::from_ref(&value))?;
            let local = member.expression(Operator::Mul, &[coefficient, power])?;
            let derivative = member.expression(Operator::Mul, &[local, partial])?;
            Ok((square, derivative))
        })?;
    assert!(chain.derivative_endpoints(&accepted.judgment).is_ok());
    Ok(())
}

fn jacobian_witness(
    fixture: &mut Fixture,
    original: &Handle,
    sources: &[&str],
) -> TestResult<VerifiedWitness> {
    let coordinates = SourceCoordinates {
        sources: sources.iter().map(|source| (*source).into()).collect(),
        fixed: Vec::new(),
    };
    let key = fixture.cas.source_jacobian_key(
        &fixture.context,
        original,
        &coordinates,
        &mut budget()?,
    )?;
    Ok(fixture
        .cas
        .source_jacobian(&key, &mut budget()?)?
        .witness()
        .clone())
}

/// A checked scalar Jacobian becomes a local premise and exports after one Square.
/// ´test:integration:cas-local-chain-jacobian-root´
#[test]
fn cas_local_chain_jacobian_root() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let x = fixture.variable("x")?;
    let seed = jacobian_witness(&mut fixture, &x, &["x"])?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let root = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let (value, incoming) = chain.derivative_endpoints(&root)?;
    let (square, derivative) = local_power_formula(&chain, &mut fixture, &value, &incoming)?;
    let checked = chain.append_derivative(
        &mut fixture.cas,
        &square,
        &derivative,
        "x",
        &[root],
        &mut budget()?,
    )?;
    let one = fixture.number("1")?;
    let (indexed_square, indexed_derivative) = power_formula(&mut fixture, &x, &one, 2)?;
    let expected = fixture.cas.check_chain_step(
        &fixture.context,
        &indexed_square,
        &indexed_derivative,
        "x",
        &[(&seed, FIRST)],
        &mut budget()?,
    )?;
    let exported = chain.export(
        &mut fixture.cas,
        &checked,
        expected.judgment(),
        &mut budget()?,
    )?;
    assert_eq!(exported.judgment(), expected.judgment());
    Ok(())
}

/// A guarded root may enter as the checked start, while appending that assumed subject refuses.
/// ´test:integration:cas-local-chain-assumed-root-import´
#[test]
fn cas_local_chain_assumed_root_import() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let x = fixture.variable("x")?;
    let half = fixture.number("1/2")?;
    let rooted = fixture.term(
        Operator::GeneralPower(Branch::StrictReal),
        &[x, half.clone()],
    )?;
    let header = fixture
        .cas
        .context_header(&fixture.context, &mut budget()?)?;
    let mut assumptions = Vec::new();
    for (key, kind) in [
        ("root-defined", PredicateKind::Defined),
        ("root-nonzero", PredicateKind::NonZero),
    ] {
        let condition = crate::testing::builders::admit(
            &mut fixture.cas,
            Draft::Condition {
                kind,
                header: Reference::Existing(header.clone()),
                scope: Vec::new(),
                arguments: vec![Reference::Existing(rooted.clone())],
            },
            &mut budget()?,
        )?;
        assumptions.push(AssumptionDraft {
            key: key.into(),
            condition: Reference::Existing(condition),
        });
    }
    fixture.context = crate::testing::builders::core_context(
        &mut fixture.cas,
        crate::testing::builders::environment(Field::Real, &["x"]),
        assumptions,
        &mut budget()?,
    )?;
    fixture.domain = fixture
        .cas
        .admissible_region(&fixture.context, &mut budget()?)?;
    let seed = jacobian_witness(&mut fixture, &rooted, &["x"])?;
    assert!(seed.is_discharged());
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let local_root = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let (value, incoming) = chain.derivative_endpoints(&local_root)?;
    let (square, derivative) = local_power_formula(&chain, &mut fixture, &value, &incoming)?;
    let checked = chain.append_derivative(
        &mut fixture.cas,
        &square,
        &derivative,
        "x",
        std::slice::from_ref(&local_root),
        &mut budget()?,
    )?;
    let Statement::Jacobian { output, .. } = &seed.judgment().statement else {
        return Err("expected scalar Jacobian".into());
    };
    let incoming = fixture.cas.operands(output, &mut budget()?)?[0].clone();
    let (indexed_square, indexed_derivative) = power_formula(&mut fixture, &rooted, &incoming, 2)?;
    let expected = fixture.cas.check_chain_step(
        &fixture.context,
        &indexed_square,
        &indexed_derivative,
        "x",
        &[(&seed, FIRST)],
        &mut budget()?,
    )?;
    let exported = chain.export(
        &mut fixture.cas,
        &checked,
        expected.judgment(),
        &mut budget()?,
    )?;
    assert_eq!(exported.judgment().residuals, Vec::new());
    assert_eq!(exported.hypotheses().len(), 2);
    let (_, variable) = variable_derivative(&mut fixture, "x")?;
    let exponent = constant_derivative(&mut fixture, &half)?;
    let local_variable = chain.import_derivative(&mut fixture.cas, &variable, &mut budget()?)?;
    let local_exponent = chain.import_derivative(&mut fixture.cas, &exponent, &mut budget()?)?;
    let (base, _) = chain.derivative_endpoints(&local_variable)?;
    let (local_half, _) = chain.derivative_endpoints(&local_exponent)?;
    let refused = chain.append_expression(
        &mut fixture.cas,
        Operator::GeneralPower(Branch::StrictReal),
        &[base, local_half],
        &mut budget()?,
    );
    assert!(matches!(refused, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::Rule)));
    Ok(())
}

/// Jacobian roots require one variable and a one-cell input and output.
/// ´test:integration:cas-local-chain-jacobian-shape-refusals´
#[test]
fn cas_local_chain_jacobian_shape_refusals() -> TestResult {
    let mut two_variables = Fixture::new(&["x", "y"])?;
    let x = two_variables.variable("x")?;
    let witness = jacobian_witness(&mut two_variables, &x, &["x", "y"])?;
    let chain = two_variables
        .cas
        .local_chain(&two_variables.context, &mut budget()?)?;
    let refused = chain.import_derivative(&mut two_variables.cas, &witness, &mut budget()?);
    assert!(matches!(refused, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::Rule)));

    let mut two_cells = Fixture::new(&["x"])?;
    let x = two_cells.variable("x")?;
    let original = crate::testing::builders::expression(
        &mut two_cells.cas,
        &two_cells.context,
        Operator::Matrix {
            rows: 2,
            columns: 1,
        },
        crate::testing::readings::matrix(2, 1),
        &[x.clone(), x],
        &mut budget()?,
    )?;
    let witness = jacobian_witness(&mut two_cells, &original, &["x"])?;
    let chain = two_cells
        .cas
        .local_chain(&two_cells.context, &mut budget()?)?;
    let refused = chain.import_derivative(&mut two_cells.cas, &witness, &mut budget()?);
    assert!(
        matches!(refused, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::EndpointMismatch))
    );
    Ok(())
}

fn local_export_attempt(
    work: Option<u64>,
    witness_bytes: Option<u64>,
) -> TestResult<(Result<usize, crate::test_api::Fault>, u64)> {
    let (mut fixture, chain, checked, expected) = local_square_case()?;
    let mut limits = budget()?.limits().clone();
    if let Some(work) = work {
        limits.work = work;
    }
    if let Some(witness_bytes) = witness_bytes {
        limits.witness_bytes = witness_bytes;
    }
    let mut ledger = Budget::new(limits)?;
    let result = chain
        .export(&mut fixture.cas, &checked, &expected, &mut ledger)
        .map(|witness| witness.exported_byte_len());
    Ok((result, ledger.usage().work))
}

/// Local export checks the complete Work and portable-byte limits before authority escapes.
/// ´test:integration:cas-local-chain-export-boundaries´
#[test]
fn cas_local_chain_export_boundaries() -> TestResult {
    const EXPORT_WORK: u64 = 19_786;
    const WITNESS_BYTES: u64 = 737;
    let (ordinary, work) = local_export_attempt(None, None)?;
    let bytes = u64::try_from(ordinary?).map_err(|_| "witness size")?;
    assert_eq!(work, EXPORT_WORK);
    assert_eq!(bytes, WITNESS_BYTES);
    let (exact, charged) = local_export_attempt(Some(EXPORT_WORK), Some(WITNESS_BYTES))?;
    assert_eq!(
        u64::try_from(exact?).map_err(|_| "witness size")?,
        WITNESS_BYTES
    );
    assert_eq!(charged, EXPORT_WORK);
    let (below_work, charged) = local_export_attempt(Some(EXPORT_WORK - 1), None)?;
    assert!(
        matches!(below_work, Err(error) if matches!(error.kind, FaultKind::Exhausted { budget: BudgetKind::Work, .. }))
    );
    assert!(charged > 0);
    let (below_bytes, _) = local_export_attempt(None, Some(WITNESS_BYTES - 1))?;
    assert!(
        matches!(below_bytes, Err(error) if matches!(error.kind, FaultKind::Exhausted { budget: BudgetKind::WitnessBytes, .. }))
    );
    Ok(())
}

/// Each failed export leaves the same local root available for a later replay.
/// ´test:integration:cas-local-chain-export-refusal-retains-root´
#[test]
fn cas_local_chain_export_refusal_retains_root() -> TestResult {
    let (mut fixture, chain, root, expected) = local_square_case()?;
    let (ordinary, work) = local_export_attempt(None, None)?;
    let bytes = u64::try_from(ordinary?).map_err(|_| "witness size")?;
    let mut limits = budget()?.limits().clone();
    limits.work = work - 1;
    let refused_work = chain.export(
        &mut fixture.cas,
        &root,
        &expected,
        &mut Budget::new(limits)?,
    );
    assert!(
        matches!(refused_work, Err(error) if matches!(error.kind, FaultKind::Exhausted { budget: BudgetKind::Work, .. }))
    );
    let mut limits = budget()?.limits().clone();
    limits.witness_bytes = bytes - 1;
    let refused_bytes = chain.export(
        &mut fixture.cas,
        &root,
        &expected,
        &mut Budget::new(limits)?,
    );
    assert!(
        matches!(refused_bytes, Err(error) if matches!(error.kind, FaultKind::Exhausted { budget: BudgetKind::WitnessBytes, .. }))
    );
    let mut wrong = expected.clone();
    if let Statement::DerivativeOn {
        function,
        derivative,
        ..
    } = &mut wrong.statement
    {
        *derivative = function.clone();
    }
    let refused_expected = chain.export(&mut fixture.cas, &root, &wrong, &mut budget()?);
    assert!(
        matches!(refused_expected, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::EndpointMismatch))
    );
    let accepted = chain.export(&mut fixture.cas, &root, &expected, &mut budget()?)?;
    assert_eq!(accepted.judgment(), &expected);
    Ok(())
}

fn local_power_formula(
    chain: &LocalChain,
    fixture: &mut Fixture,
    base: &LocalHandle,
    incoming: &LocalHandle,
) -> TestResult<(LocalHandle, LocalHandle)> {
    let function = chain.append_expression(
        &mut fixture.cas,
        Operator::IntegerPower(2),
        std::slice::from_ref(base),
        &mut budget()?,
    )?;
    let coefficient = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("2", &mut budget()?)?),
        &[],
        &mut budget()?,
    )?;
    let power = chain.append_expression(
        &mut fixture.cas,
        Operator::IntegerPower(1),
        std::slice::from_ref(base),
        &mut budget()?,
    )?;
    let local = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[coefficient, power],
        &mut budget()?,
    )?;
    let derivative = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[local, incoming.clone()],
        &mut budget()?,
    )?;
    Ok((function, derivative))
}

fn local_square_step(
    chain: &LocalChain,
    fixture: &mut Fixture,
    predecessor: LocalHandle,
    ledger: &mut Budget,
) -> Result<LocalHandle, crate::test_api::Fault> {
    let (value, incoming) = chain.derivative_endpoints(&predecessor)?;
    let square = chain.append_expression(
        &mut fixture.cas,
        Operator::IntegerPower(2),
        std::slice::from_ref(&value),
        ledger,
    )?;
    let two = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("2", ledger)?),
        &[],
        ledger,
    )?;
    let power = chain.append_expression(
        &mut fixture.cas,
        Operator::IntegerPower(1),
        &[value],
        ledger,
    )?;
    let partial =
        chain.append_expression(&mut fixture.cas, Operator::Mul, &[two, power], ledger)?;
    let derivative = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[partial, incoming],
        ledger,
    )?;
    chain.append_derivative(
        &mut fixture.cas,
        &square,
        &derivative,
        "x",
        &[predecessor],
        ledger,
    )
}

fn local_depth_work(
    depth: usize,
    limit: Option<u64>,
) -> TestResult<(Result<LocalHandle, crate::test_api::Fault>, u64)> {
    let mut fixture = Fixture::new(&["x"])?;
    let (_, seed) = variable_derivative(&mut fixture, "x")?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let mut predecessor = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    for _ in 1..depth {
        predecessor = local_square_step(&chain, &mut fixture, predecessor, &mut budget()?)?;
    }
    let mut limits = budget()?.limits().clone();
    if let Some(limit) = limit {
        limits.work = limit;
    }
    let mut ledger = Budget::new(limits)?;
    let result = local_square_step(&chain, &mut fixture, predecessor, &mut ledger);
    Ok((result, ledger.usage().work))
}

/// A checked Square step pays the same Work after one or five local predecessors.
/// ´test:integration:cas-local-chain-depth-work´
#[test]
fn cas_local_chain_depth_work() -> TestResult {
    const LOCAL_STEP_WORK: u64 = 4_476;
    let (shallow_result, shallow) = local_depth_work(2, None)?;
    shallow_result?;
    let (deep_result, deep) = local_depth_work(6, None)?;
    deep_result?;
    assert_eq!(shallow, deep);
    assert_eq!(shallow, LOCAL_STEP_WORK);
    let (exact, charged) = local_depth_work(2, Some(LOCAL_STEP_WORK))?;
    exact?;
    assert_eq!(charged, shallow);
    let (below, charged) = local_depth_work(2, Some(LOCAL_STEP_WORK - 1))?;
    assert!(
        matches!(below, Err(error) if matches!(error.kind, FaultKind::Exhausted { budget: BudgetKind::Work, .. }))
    );
    assert!(charged > 0);
    Ok(())
}

/// A checked next-layer partial may precede the predecessor's proof cell.
/// ´test:integration:cas-local-chain-out-of-order-partial´
#[test]
fn cas_local_chain_out_of_order_partial() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let root = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let (local_x, local_one) = chain.derivative_endpoints(&root)?;
    let (first_value, first_derivative) =
        local_power_formula(&chain, &mut fixture, &local_x, &local_one)?;
    let next_value = chain.append_expression(
        &mut fixture.cas,
        Operator::IntegerPower(2),
        std::slice::from_ref(&first_value),
        &mut budget()?,
    )?;
    let two = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("2", &mut budget()?)?),
        &[],
        &mut budget()?,
    )?;
    let next_power = chain.append_expression(
        &mut fixture.cas,
        Operator::IntegerPower(1),
        std::slice::from_ref(&first_value),
        &mut budget()?,
    )?;
    let next_partial = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[two, next_power],
        &mut budget()?,
    )?;
    let first = chain.append_derivative(
        &mut fixture.cas,
        &first_value,
        &first_derivative,
        "x",
        &[root],
        &mut budget()?,
    )?;
    let next_derivative = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[next_partial, first_derivative],
        &mut budget()?,
    )?;
    let mut second_meter = budget()?;
    let second = chain.append_derivative(
        &mut fixture.cas,
        &next_value,
        &next_derivative,
        "x",
        &[first],
        &mut second_meter,
    )?;
    assert_eq!(
        second_meter.usage().work,
        in_order_second_derivative_work()?
    );
    let (indexed_first_value, indexed_first_derivative) =
        power_formula(&mut fixture, &x, &derivative_of(&seed)?, 2)?;
    let indexed_first = fixture.cas.check_chain_step(
        &fixture.context,
        &indexed_first_value,
        &indexed_first_derivative,
        "x",
        &[(&seed, FIRST)],
        &mut budget()?,
    )?;
    let (indexed_next_value, indexed_next_derivative) = power_formula(
        &mut fixture,
        &indexed_first_value,
        &indexed_first_derivative,
        2,
    )?;
    let indexed_second = fixture.cas.check_chain_step(
        &fixture.context,
        &indexed_next_value,
        &indexed_next_derivative,
        "x",
        &[(&indexed_first, FIRST)],
        &mut budget()?,
    )?;
    let exported = chain.export(
        &mut fixture.cas,
        &second,
        indexed_second.judgment(),
        &mut budget()?,
    )?;
    assert_eq!(exported.judgment(), indexed_second.judgment());
    Ok(())
}

/// The same depth-two proof cell with its syntax appended after the first proof.
fn in_order_second_derivative_work() -> TestResult<u64> {
    let mut fixture = Fixture::new(&["x"])?;
    let (_, seed) = variable_derivative(&mut fixture, "x")?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let root = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let (value, incoming) = chain.derivative_endpoints(&root)?;
    let (first_value, first_derivative) =
        local_power_formula(&chain, &mut fixture, &value, &incoming)?;
    let first = chain.append_derivative(
        &mut fixture.cas,
        &first_value,
        &first_derivative,
        "x",
        &[root],
        &mut budget()?,
    )?;
    let (second_value, second_derivative) =
        local_power_formula(&chain, &mut fixture, &first_value, &first_derivative)?;
    let mut meter = budget()?;
    chain.append_derivative(
        &mut fixture.cas,
        &second_value,
        &second_derivative,
        "x",
        &[first],
        &mut meter,
    )?;
    Ok(meter.usage().work)
}

fn local_step_with_unrelated_cells(count: usize) -> TestResult<u64> {
    let mut fixture = Fixture::new(&["x"])?;
    let (_, seed) = variable_derivative(&mut fixture, "x")?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let root = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    for index in 0..count {
        let value = Rational::parse(&(index + 10).to_string(), &mut budget()?)?;
        chain.append_expression(
            &mut fixture.cas,
            Operator::Rational(value),
            &[],
            &mut budget()?,
        )?;
    }
    let mut ledger = budget()?;
    local_square_step(&chain, &mut fixture, root, &mut ledger)?;
    Ok(ledger.usage().work)
}

/// A citation pays the same Work beside unrelated local graph cells.
/// ´test:integration:cas-local-chain-unrelated-cells´
#[test]
fn cas_local_chain_unrelated_cells() -> TestResult {
    assert_eq!(
        local_step_with_unrelated_cells(0)?,
        local_step_with_unrelated_cells(32)?
    );
    Ok(())
}

fn local_diamond_work(shared: bool) -> TestResult<(u64, u64)> {
    let mut fixture = Fixture::new(&["x"])?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let x = chain.append_expression(
        &mut fixture.cas,
        Operator::Free("x".into()),
        &[],
        &mut budget()?,
    )?;
    let two = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("2", &mut budget()?)?),
        &[],
        &mut budget()?,
    )?;
    let mut ledger = budget()?;
    let source = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[x.clone(), two.clone()],
        &mut ledger,
    )?;
    let before_extra = ledger.usage().work;
    let second = if shared {
        source.clone()
    } else {
        chain.append_expression(&mut fixture.cas, Operator::Mul, &[x, two], &mut ledger)?
    };
    let extra = ledger.usage().work - before_extra;
    let square = chain.append_expression(
        &mut fixture.cas,
        Operator::IntegerPower(2),
        &[source],
        &mut ledger,
    )?;
    let negative =
        chain.append_expression(&mut fixture.cas, Operator::Neg, &[second], &mut ledger)?;
    chain.append_expression(
        &mut fixture.cas,
        Operator::Add,
        &[square, negative],
        &mut ledger,
    )?;
    Ok((ledger.usage().work, extra))
}

/// A shared diamond pays one checked source cell and both cited edges.
/// ´test:integration:cas-local-chain-shared-diamond´
#[test]
fn cas_local_chain_shared_diamond() -> TestResult {
    let (shared, _) = local_diamond_work(true)?;
    let (split, extra_source) = local_diamond_work(false)?;
    assert!(extra_source > 0);
    assert_eq!(split, shared + extra_source);
    Ok(())
}

/// Equal-syntax binary sources refuse before encoding; another root still exports.
/// ´test:integration:cas-local-chain-repeated-source-export´
#[test]
fn cas_local_chain_repeated_source_export() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let (_, seed) = variable_derivative(&mut fixture, "x")?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let first = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let second = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let (left, left_derivative) = chain.derivative_endpoints(&first)?;
    let (right, right_derivative) = chain.derivative_endpoints(&second)?;
    let product = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[left.clone(), right.clone()],
        &mut budget()?,
    )?;
    let first_part = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[left_derivative, right],
        &mut budget()?,
    )?;
    let second_part = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[left, right_derivative],
        &mut budget()?,
    )?;
    let derivative = chain.append_expression(
        &mut fixture.cas,
        Operator::Add,
        &[first_part, second_part],
        &mut budget()?,
    )?;
    let binary = chain.append_derivative(
        &mut fixture.cas,
        &product,
        &derivative,
        "x",
        &[first.clone(), second],
        &mut budget()?,
    )?;
    let duplicate = chain.export(&mut fixture.cas, &binary, seed.judgment(), &mut budget()?);
    assert!(
        matches!(duplicate, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::EndpointMismatch) && error.location.operation == "typed witness DAG")
    );
    let unaffected = chain.export(&mut fixture.cas, &first, seed.judgment(), &mut budget()?)?;
    assert_eq!(unaffected.judgment(), seed.judgment());
    Ok(())
}

/// A checked false denominator refuses through the local condition layer.
/// ´test:integration:cas-local-chain-refuted-denominator´
#[test]
fn cas_local_chain_refuted_denominator() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let one = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("1", &mut budget()?)?),
        &[],
        &mut budget()?,
    )?;
    let zero = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("0", &mut budget()?)?),
        &[],
        &mut budget()?,
    )?;
    let local = chain.append_expression(
        &mut fixture.cas,
        Operator::Div,
        &[one, zero],
        &mut budget()?,
    );
    assert!(
        matches!(local, Err(ref error) if error.kind == FaultKind::Invalid(InvalidCode::RefutedDomain)),
        "{local:?}"
    );
    let indexed_zero = fixture.number("0")?;
    let checked_zero = fixture.cas.check_proof(
        &fixture.context,
        &[witness::derivative(
            &fixture.context,
            &fixture.domain,
            Primitive::DifferentiateConstant,
            &indexed_zero,
            &indexed_zero,
            &[],
        )],
        &mut budget()?,
    )?;
    let (value, derivative, checked_one) =
        reciprocal_formula(&mut fixture, &indexed_zero, &indexed_zero, "x")?;
    let indexed = fixture.cas.check_chain_step(
        &fixture.context,
        &value,
        &derivative,
        "x",
        &[(&checked_one, FIRST), (&checked_zero, FIRST)],
        &mut budget()?,
    );
    assert!(
        matches!(indexed, Err(ref error) if error.kind == FaultKind::Invalid(InvalidCode::RefutedDomain)),
        "{indexed:?}"
    );
    Ok(())
}

/// A checked cell cannot cross either store authority or fixed context.
/// ´test:integration:cas-local-chain-foreign-cells´
#[test]
fn cas_local_chain_foreign_cells() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let x = chain.append_expression(
        &mut fixture.cas,
        Operator::Free("x".into()),
        &[],
        &mut budget()?,
    )?;
    let mut other = Fixture::new(&["x"])?;
    let other_chain = other.cas.local_chain(&other.context, &mut budget()?)?;
    let other_x = other_chain.append_expression(
        &mut other.cas,
        Operator::Free("x".into()),
        &[],
        &mut budget()?,
    )?;
    let foreign =
        chain.append_expression(&mut fixture.cas, Operator::Neg, &[other_x], &mut budget()?);
    assert!(
        matches!(foreign, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::ForeignHandle))
    );
    let wrong_kind = chain.append_derivative(
        &mut fixture.cas,
        &x,
        &x,
        "x",
        std::slice::from_ref(&x),
        &mut budget()?,
    );
    assert!(
        matches!(wrong_kind, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::Reference))
    );

    let child = fixture
        .cas
        .admit(
            &[Draft::Context(ContextDraft::Local {
                parent: Reference::Existing(fixture.context.clone()),
                region: Reference::Existing(fixture.domain.clone()),
                hypotheses: Vec::new(),
            })],
            &mut budget()?,
        )?
        .into_iter()
        .next()
        .ok_or("local context")?;
    let child_chain = fixture.cas.local_chain(&child, &mut budget()?)?;
    let wrong_context =
        child_chain.append_expression(&mut fixture.cas, Operator::Neg, &[x], &mut budget()?);
    assert!(
        matches!(wrong_context, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::ForeignHandle))
    );
    let (_, seed) = variable_derivative(&mut fixture, "x")?;
    let base_premise = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let child_x = child_chain.append_expression(
        &mut fixture.cas,
        Operator::Free("x".into()),
        &[],
        &mut budget()?,
    )?;
    let foreign_premise = child_chain.append_derivative(
        &mut fixture.cas,
        &child_x,
        &child_x,
        "x",
        &[base_premise],
        &mut budget()?,
    );
    assert!(
        matches!(foreign_premise, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::ForeignHandle))
    );
    Ok(())
}

/// A local Reciprocal after Square agrees on a reduced nonzero guard or its discharge.
#[derive(Clone, Copy, Eq, PartialEq)]
enum AssumptionMode {
    None,
    Root,
    RootChild,
    RootPositive,
    RootDoubleNot,
    RootConjunction,
    Local,
    TwinFrames,
}

fn predicate_term(
    fixture: &mut Fixture,
    header: &Handle,
    kind: PredicateKind,
    operands: Vec<Handle>,
) -> TestResult<Handle> {
    fixture
        .cas
        .admit(
            &[Draft::Expression(ExpressionDraft {
                space: None,
                header: Reference::Existing(header.clone()),
                scope: Vec::new(),
                sort: Sort::Value(AtomicSort::Boolean),
                operator: Operator::Predicate(kind),
                binding: None,
                operands: operands.into_iter().map(Reference::Existing).collect(),
            })],
            &mut budget()?,
        )?
        .pop()
        .ok_or_else(|| "predicate expression".into())
}

#[expect(
    clippy::too_many_lines,
    reason = "one reciprocal and re-export proof lifecycle"
)]
fn reciprocal_guard_parity(mode: AssumptionMode) -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let mut root_assumption = None;
    let mut twin_frames = None;
    if mode != AssumptionMode::None {
        let subject = fixture.variable("x")?;
        let header = fixture
            .cas
            .context_header(&fixture.context, &mut budget()?)?;
        let (kind, arguments) = match mode {
            AssumptionMode::RootPositive => (PredicateKind::Positive, vec![subject]),
            AssumptionMode::RootDoubleNot => {
                let inner =
                    predicate_term(&mut fixture, &header, PredicateKind::NonZero, vec![subject])?;
                let outer = predicate_term(&mut fixture, &header, PredicateKind::Not, vec![inner])?;
                (PredicateKind::Not, vec![outer])
            }
            AssumptionMode::RootConjunction => {
                let nonzero = predicate_term(
                    &mut fixture,
                    &header,
                    PredicateKind::NonZero,
                    vec![subject.clone()],
                )?;
                let defined =
                    predicate_term(&mut fixture, &header, PredicateKind::Defined, vec![subject])?;
                (PredicateKind::And, vec![nonzero, defined])
            }
            _ => (PredicateKind::NonZero, vec![subject]),
        };
        let condition = fixture
            .cas
            .admit(
                &[Draft::Condition {
                    header: Reference::Existing(header.clone()),
                    scope: Vec::new(),
                    kind,
                    arguments: arguments.into_iter().map(Reference::Existing).collect(),
                }],
                &mut budget()?,
            )?
            .pop()
            .ok_or("nonzero condition")?;
        let twin_condition = condition.clone();
        let assumption = AssumptionDraft {
            key: "x-nonzero".into(),
            condition: Reference::Existing(condition),
        };
        let context = match mode {
            AssumptionMode::Root
            | AssumptionMode::RootChild
            | AssumptionMode::RootPositive
            | AssumptionMode::RootDoubleNot
            | AssumptionMode::RootConjunction => ContextDraft::Root {
                header: Reference::Existing(header),
                admissible: Reference::Existing(fixture.domain.clone()),
                assumptions: vec![assumption],
            },
            AssumptionMode::Local | AssumptionMode::TwinFrames => ContextDraft::Local {
                parent: Reference::Existing(fixture.context.clone()),
                region: Reference::Existing(fixture.domain.clone()),
                hypotheses: vec![assumption],
            },
            AssumptionMode::None => return Err("assumption context only".into()),
        };
        fixture.context = fixture
            .cas
            .admit(&[Draft::Context(context)], &mut budget()?)?
            .pop()
            .ok_or("assumed context")?;
        fixture.domain = fixture
            .cas
            .admissible_region(&fixture.context, &mut budget()?)?;
        if mode == AssumptionMode::RootChild {
            root_assumption = Some(fixture.context.clone());
            fixture.context = fixture
                .cas
                .admit(
                    &[Draft::Context(ContextDraft::Local {
                        parent: Reference::Existing(fixture.context.clone()),
                        region: Reference::Existing(fixture.domain.clone()),
                        hypotheses: Vec::new(),
                    })],
                    &mut budget()?,
                )?
                .pop()
                .ok_or("local child")?;
            fixture.domain = fixture
                .cas
                .admissible_region(&fixture.context, &mut budget()?)?;
        }
        if mode == AssumptionMode::TwinFrames {
            let outer = fixture.context.clone();
            fixture.context = fixture
                .cas
                .admit(
                    &[Draft::Context(ContextDraft::Local {
                        parent: Reference::Existing(outer.clone()),
                        region: Reference::Existing(fixture.domain.clone()),
                        hypotheses: vec![AssumptionDraft {
                            key: "inner-nonzero".into(),
                            condition: Reference::Existing(twin_condition),
                        }],
                    })],
                    &mut budget()?,
                )?
                .pop()
                .ok_or("inner local frame")?;
            twin_frames = Some((outer, fixture.context.clone()));
            fixture.domain = fixture
                .cas
                .admissible_region(&fixture.context, &mut budget()?)?;
        }
    }
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let local_seed = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    if mode != AssumptionMode::None {
        let duplicate = chain.append_expression(
            &mut fixture.cas,
            Operator::Free("x".into()),
            &[],
            &mut budget()?,
        );
        assert!(
            matches!(duplicate, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::Rule))
        );
    }
    let (local_x, local_one) = chain.derivative_endpoints(&local_seed)?;
    let (local_square, local_first_derivative) =
        local_power_formula(&chain, &mut fixture, &local_x, &local_one)?;
    let local_first = chain.append_derivative(
        &mut fixture.cas,
        &local_square,
        &local_first_derivative,
        "x",
        &[local_seed],
        &mut budget()?,
    )?;
    let (indexed_square, indexed_first_derivative) =
        power_formula(&mut fixture, &x, &derivative_of(&seed)?, 2)?;
    let indexed_first = fixture.cas.check_chain_step(
        &fixture.context,
        &indexed_square,
        &indexed_first_derivative,
        "x",
        &[(&seed, FIRST)],
        &mut budget()?,
    )?;
    let (indexed_reciprocal, indexed_derivative, constant) = reciprocal_formula(
        &mut fixture,
        &indexed_square,
        &indexed_first_derivative,
        "x",
    )?;
    let local_constant = chain.import_derivative(&mut fixture.cas, &constant, &mut budget()?)?;
    let (local_one, _) = chain.derivative_endpoints(&local_constant)?;
    let local_reciprocal = chain.append_expression(
        &mut fixture.cas,
        Operator::Div,
        &[local_one, local_square],
        &mut budget()?,
    )?;
    let squared_reciprocal = chain.append_expression(
        &mut fixture.cas,
        Operator::IntegerPower(2),
        std::slice::from_ref(&local_reciprocal),
        &mut budget()?,
    )?;
    let negative = chain.append_expression(
        &mut fixture.cas,
        Operator::Neg,
        &[squared_reciprocal],
        &mut budget()?,
    )?;
    let local_derivative = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[negative, local_first_derivative],
        &mut budget()?,
    )?;
    if mode == AssumptionMode::None {
        let missing_numerator = chain.append_derivative(
            &mut fixture.cas,
            &local_reciprocal,
            &local_derivative,
            "x",
            std::slice::from_ref(&local_first),
            &mut budget()?,
        );
        assert!(missing_numerator.is_err());
    }
    let local_second = chain.append_derivative(
        &mut fixture.cas,
        &local_reciprocal,
        &local_derivative,
        "x",
        &[local_constant, local_first],
        &mut budget()?,
    )?;
    let indexed_second = fixture.cas.check_chain_step(
        &fixture.context,
        &indexed_reciprocal,
        &indexed_derivative,
        "x",
        &[(&constant, FIRST), (&indexed_first, FIRST)],
        &mut budget()?,
    )?;
    if mode == AssumptionMode::None {
        let mut missing_guard = indexed_second.judgment().clone();
        missing_guard.residuals.clear();
        let refused_guard = chain.export(
            &mut fixture.cas,
            &local_second,
            &missing_guard,
            &mut budget()?,
        );
        assert!(
            matches!(refused_guard, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::EndpointMismatch))
        );
    }
    let exported = chain.export(
        &mut fixture.cas,
        &local_second,
        indexed_second.judgment(),
        &mut budget()?,
    )?;
    assert_eq!(exported.judgment(), indexed_second.judgment());
    if let Some(root) = root_assumption {
        assert!(
            exported
                .hypotheses()
                .iter()
                .any(|entry| entry.context == root && entry.slot == 0)
        );
    }
    if let Some((outer, inner)) = twin_frames {
        assert!(
            exported
                .hypotheses()
                .iter()
                .any(|entry| entry.context == inner && entry.slot == 1)
        );
        assert!(
            !exported
                .hypotheses()
                .iter()
                .any(|entry| entry.context == outer && entry.slot == 1)
        );
    }
    assert_eq!(
        exported.judgment().residuals.is_empty(),
        mode != AssumptionMode::None
    );

    // Importing the guarded result retains its indexed residual. The next
    // local Square rebuilds the same guard through separate local syntax;
    // structural export must keep only the complete equal tuple.
    let next_chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let imported =
        next_chain.import_derivative(&mut fixture.cas, &indexed_second, &mut budget()?)?;
    let next_local = local_square_step(&next_chain, &mut fixture, imported, &mut budget()?)?;
    let (next_value, next_derivative) =
        power_formula(&mut fixture, &indexed_reciprocal, &indexed_derivative, 2)?;
    let next_indexed = fixture.cas.check_chain_step(
        &fixture.context,
        &next_value,
        &next_derivative,
        "x",
        &[(&indexed_second, FIRST)],
        &mut budget()?,
    )?;
    let replayed = next_chain.export(
        &mut fixture.cas,
        &next_local,
        next_indexed.judgment(),
        &mut budget()?,
    )?;
    assert_eq!(replayed.judgment(), next_indexed.judgment());
    Ok(())
}

/// A local Reciprocal after Square exports the same reduced unknown guard.
/// ´test:integration:cas-local-chain-reciprocal-guard´
#[test]
fn cas_local_chain_reciprocal_guard() -> TestResult {
    reciprocal_guard_parity(AssumptionMode::None)
}

/// The same local guard discharges through exactly the fixed context assumption.
/// ´test:integration:cas-local-chain-assumption-parity´
#[test]
fn cas_local_chain_assumption_parity() -> TestResult {
    reciprocal_guard_parity(AssumptionMode::Root)
}

/// A qualified local-frame guard agrees with ordinary indexed replay.
/// ´test:integration:cas-local-chain-frame-parity´
#[test]
fn cas_local_chain_frame_parity() -> TestResult {
    reciprocal_guard_parity(AssumptionMode::Local)
}

/// A child-context chain exports the root assumption at its root slot.
/// ´test:integration:cas-local-chain-root-child-parity´
#[test]
fn cas_local_chain_root_child_parity() -> TestResult {
    reciprocal_guard_parity(AssumptionMode::RootChild)
}

/// Positivity supplies the same discharged nonzero guard to local and indexed proofs.
/// ´test:integration:cas-local-chain-positive-parity´
#[test]
fn cas_local_chain_positive_parity() -> TestResult {
    reciprocal_guard_parity(AssumptionMode::RootPositive)
}

/// A double negation retains its named root provenance through export and replay.
/// ´test:integration:cas-local-chain-negated-parity´
#[test]
fn cas_local_chain_negated_parity() -> TestResult {
    reciprocal_guard_parity(AssumptionMode::RootDoubleNot)
}

/// A single negated nonzero assumption refutes Reciprocal in both proof routes.
/// ´test:integration:cas-local-chain-negated-refusal´
#[test]
fn cas_local_chain_negated_refusal() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let x = fixture.variable("x")?;
    let header = fixture
        .cas
        .context_header(&fixture.context, &mut budget()?)?;
    let nonzero = predicate_term(
        &mut fixture,
        &header,
        PredicateKind::NonZero,
        vec![x.clone()],
    )?;
    let negated = fixture
        .cas
        .admit(
            &[Draft::Condition {
                header: Reference::Existing(header.clone()),
                scope: Vec::new(),
                kind: PredicateKind::Not,
                arguments: vec![Reference::Existing(nonzero)],
            }],
            &mut budget()?,
        )?
        .pop()
        .ok_or("negated condition")?;
    fixture.context = fixture
        .cas
        .admit(
            &[Draft::Context(ContextDraft::Root {
                header: Reference::Existing(header),
                admissible: Reference::Existing(fixture.domain.clone()),
                assumptions: vec![AssumptionDraft {
                    key: "x-zero".into(),
                    condition: Reference::Existing(negated),
                }],
            })],
            &mut budget()?,
        )?
        .pop()
        .ok_or("negated context")?;
    fixture.domain = fixture
        .cas
        .admissible_region(&fixture.context, &mut budget()?)?;
    let (_, seed) = variable_derivative(&mut fixture, "x")?;
    let (function, derivative, constant) =
        reciprocal_formula(&mut fixture, &x, &derivative_of(&seed)?, "x")?;
    let indexed = fixture.cas.check_chain_step(
        &fixture.context,
        &function,
        &derivative,
        "x",
        &[(&constant, FIRST), (&seed, FIRST)],
        &mut budget()?,
    );
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let root = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let numerator = chain.import_derivative(&mut fixture.cas, &constant, &mut budget()?)?;
    let (local_x, _) = chain.derivative_endpoints(&root)?;
    let (local_one, _) = chain.derivative_endpoints(&numerator)?;
    let local = chain.append_expression(
        &mut fixture.cas,
        Operator::Div,
        &[local_one, local_x],
        &mut budget()?,
    );
    assert!(
        matches!(indexed, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::RefutedDomain))
    );
    assert!(
        matches!(local, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::RefutedDomain))
    );
    Ok(())
}

/// Conjunction projection discharges the same guard through both proof routes.
/// ´test:integration:cas-local-chain-conjunction-parity´
#[test]
fn cas_local_chain_conjunction_parity() -> TestResult {
    reciprocal_guard_parity(AssumptionMode::RootConjunction)
}

/// Equal frame predicates retain only the innermost qualified hypothesis slot.
/// ´test:integration:cas-local-chain-frame-twins´
#[test]
fn cas_local_chain_frame_twins() -> TestResult {
    reciprocal_guard_parity(AssumptionMode::TwinFrames)
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum ReciprocalGuard {
    Unknown,
    Discharged,
    Refuted,
}

fn reciprocal_depth_seed(
    fixture: &mut Fixture,
    guard: ReciprocalGuard,
) -> TestResult<VerifiedWitness> {
    if guard == ReciprocalGuard::Refuted {
        let zero = fixture.number("0")?;
        Ok(fixture.cas.check_proof(
            &fixture.context,
            &[witness::derivative(
                &fixture.context,
                &fixture.domain,
                Primitive::DifferentiateConstant,
                &zero,
                &zero,
                &[],
            )],
            &mut budget()?,
        )?)
    } else if guard == ReciprocalGuard::Unknown {
        Ok(variable_derivative(fixture, "x")?.1)
    } else {
        let x = fixture.variable("x")?;
        let header = fixture
            .cas
            .context_header(&fixture.context, &mut budget()?)?;
        let condition = fixture
            .cas
            .admit(
                &[Draft::Condition {
                    header: Reference::Existing(header.clone()),
                    scope: Vec::new(),
                    kind: PredicateKind::NonZero,
                    arguments: vec![Reference::Existing(x)],
                }],
                &mut budget()?,
            )?
            .pop()
            .ok_or("nonzero condition")?;
        fixture.context = fixture
            .cas
            .admit(
                &[Draft::Context(ContextDraft::Root {
                    header: Reference::Existing(header),
                    admissible: Reference::Existing(fixture.domain.clone()),
                    assumptions: vec![AssumptionDraft {
                        key: "x-nonzero".into(),
                        condition: Reference::Existing(condition),
                    }],
                })],
                &mut budget()?,
            )?
            .pop()
            .ok_or("assumed context")?;
        fixture.domain = fixture
            .cas
            .admissible_region(&fixture.context, &mut budget()?)?;
        Ok(variable_derivative(fixture, "x")?.1)
    }
}

/// A Reciprocal layer pays the same Work with a distant Square predecessor.
fn reciprocal_depth_work(depth: usize, guard: ReciprocalGuard) -> TestResult<u64> {
    let mut fixture = Fixture::new(&["x"])?;
    let seed = reciprocal_depth_seed(&mut fixture, guard)?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let mut previous = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    for _ in 0..depth {
        previous = local_square_step(&chain, &mut fixture, previous, &mut budget()?)?;
    }
    let (value, incoming) = chain.derivative_endpoints(&previous)?;
    let one = fixture.number("1")?;
    let zero = fixture.number("0")?;
    let constant = fixture.cas.check_proof(
        &fixture.context,
        &[witness::derivative(
            &fixture.context,
            &fixture.domain,
            Primitive::DifferentiateConstant,
            &one,
            &zero,
            &[],
        )],
        &mut budget()?,
    )?;
    let local_constant = chain.import_derivative(&mut fixture.cas, &constant, &mut budget()?)?;
    let (local_one, _) = chain.derivative_endpoints(&local_constant)?;
    let mut meter = budget()?;
    let reciprocal = chain.append_expression(
        &mut fixture.cas,
        Operator::Div,
        &[local_one, value],
        &mut meter,
    );
    if guard == ReciprocalGuard::Refuted {
        assert!(
            matches!(reciprocal, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::RefutedDomain))
        );
        return Ok(meter.usage().work);
    }
    let reciprocal = reciprocal?;
    let square = chain.append_expression(
        &mut fixture.cas,
        Operator::IntegerPower(2),
        std::slice::from_ref(&reciprocal),
        &mut meter,
    )?;
    let negative =
        chain.append_expression(&mut fixture.cas, Operator::Neg, &[square], &mut meter)?;
    let derivative = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[negative, incoming],
        &mut meter,
    )?;
    chain.append_derivative(
        &mut fixture.cas,
        &reciprocal,
        &derivative,
        "x",
        &[local_constant, previous],
        &mut meter,
    )?;
    Ok(meter.usage().work)
}

/// Unknown, discharged and refuted Reciprocal guards keep depth-independent local Work.
/// ´test:integration:cas-local-chain-reciprocal-depth-work´
#[test]
fn cas_local_chain_reciprocal_depth_work() -> TestResult {
    assert_eq!(
        reciprocal_depth_work(2, ReciprocalGuard::Unknown)?,
        reciprocal_depth_work(6, ReciprocalGuard::Unknown)?
    );
    assert_eq!(
        reciprocal_depth_work(2, ReciprocalGuard::Discharged)?,
        reciprocal_depth_work(6, ReciprocalGuard::Discharged)?
    );
    assert_eq!(
        reciprocal_depth_work(2, ReciprocalGuard::Refuted)?,
        reciprocal_depth_work(6, ReciprocalGuard::Refuted)?
    );
    Ok(())
}

fn variable_derivative(fixture: &mut Fixture, key: &str) -> TestResult<(Handle, VerifiedWitness)> {
    let variable = fixture.variable(key)?;
    let one = fixture.number("1")?;
    let premise = witness::derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateVariable,
        &variable,
        &one,
        &[],
    );
    let checked = fixture
        .cas
        .check_proof(&fixture.context, &[premise], &mut budget()?)?;
    Ok((variable, checked))
}

fn power_formula(
    fixture: &mut Fixture,
    base: &Handle,
    incoming: &Handle,
    exponent: i64,
) -> TestResult<(Handle, Handle)> {
    let function = fixture.term(Operator::IntegerPower(exponent), std::slice::from_ref(base))?;
    let coefficient = fixture.number(&exponent.to_string())?;
    let power = fixture.term(
        Operator::IntegerPower(exponent - 1),
        std::slice::from_ref(base),
    )?;
    let local = fixture.term(Operator::Mul, &[coefficient, power])?;
    let derivative = fixture.term(Operator::Mul, &[local, incoming.clone()])?;
    Ok((function, derivative))
}

fn reciprocal_formula(
    fixture: &mut Fixture,
    base: &Handle,
    incoming: &Handle,
    coordinate: &str,
) -> TestResult<(Handle, Handle, VerifiedWitness)> {
    let one = fixture.number("1")?;
    let zero = fixture.number("0")?;
    let mut draft = witness::derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateConstant,
        &one,
        &zero,
        &[],
    );
    if let crate::test_api::proof::Statement::DerivativeOn {
        coordinate: key, ..
    } = &mut draft.conclusion
    {
        *key = coordinate.into();
    }
    let constant = fixture
        .cas
        .check_proof(&fixture.context, &[draft], &mut budget()?)?;
    let function = fixture.term(Operator::Div, &[one, base.clone()])?;
    let square = fixture.term(Operator::IntegerPower(2), std::slice::from_ref(&function))?;
    let local = fixture.term(Operator::Neg, &[square])?;
    let derivative = fixture.term(Operator::Mul, &[local, incoming.clone()])?;
    Ok((function, derivative, constant))
}

fn derivative_of(witness: &VerifiedWitness) -> TestResult<Handle> {
    let crate::test_api::proof::Statement::DerivativeOn { derivative, .. } =
        &witness.judgment().statement
    else {
        return Err("expected derivative judgment".into());
    };
    Ok(derivative.clone())
}

fn constant_derivative(fixture: &mut Fixture, original: &Handle) -> TestResult<VerifiedWitness> {
    let zero = fixture.number("0")?;
    let draft = witness::derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateConstant,
        original,
        &zero,
        &[],
    );
    Ok(fixture
        .cas
        .check_proof(&fixture.context, &[draft], &mut budget()?)?)
}

fn square_root_after(
    fixture: &mut Fixture,
    chain: &LocalChain,
    local_prior: &LocalHandle,
    indexed_prior: &VerifiedWitness,
) -> TestResult<(LocalHandle, VerifiedWitness, Handle)> {
    let (base, incoming) = chain.derivative_endpoints(local_prior)?;
    let Statement::DerivativeOn {
        function: indexed_base,
        derivative: indexed_incoming,
        ..
    } = &indexed_prior.judgment().statement
    else {
        return Err("expected derivative premise".into());
    };
    let indexed_base = indexed_base.clone();
    let indexed_incoming = indexed_incoming.clone();
    let half = fixture.number("1/2")?;
    let exponent = constant_derivative(fixture, &half)?;
    let local_exponent = chain.import_derivative(&mut fixture.cas, &exponent, &mut budget()?)?;
    let (local_half, _) = chain.derivative_endpoints(&local_exponent)?;
    let root = chain.append_expression(
        &mut fixture.cas,
        Operator::GeneralPower(Branch::StrictReal),
        &[base, local_half],
        &mut budget()?,
    )?;
    let one = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("1", &mut budget()?)?),
        &[],
        &mut budget()?,
    )?;
    let two = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("2", &mut budget()?)?),
        &[],
        &mut budget()?,
    )?;
    let twice = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[two, root.clone()],
        &mut budget()?,
    )?;
    let partial = chain.append_expression(
        &mut fixture.cas,
        Operator::Div,
        &[one, twice],
        &mut budget()?,
    )?;
    let derivative = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[partial, incoming],
        &mut budget()?,
    )?;
    let checked = chain.append_derivative(
        &mut fixture.cas,
        &root,
        &derivative,
        "x",
        &[local_prior.clone(), local_exponent],
        &mut budget()?,
    )?;
    let indexed_root = fixture.term(
        Operator::GeneralPower(Branch::StrictReal),
        &[indexed_base, half],
    )?;
    let indexed_two = fixture.number("2")?;
    let indexed_twice = fixture.term(Operator::Mul, &[indexed_two, indexed_root.clone()])?;
    let indexed_one = fixture.number("1")?;
    let indexed_partial = fixture.term(Operator::Div, &[indexed_one, indexed_twice])?;
    let indexed_derivative = fixture.term(Operator::Mul, &[indexed_partial, indexed_incoming])?;
    let expected = fixture.cas.check_chain_step(
        &fixture.context,
        &indexed_root,
        &indexed_derivative,
        "x",
        &[(indexed_prior, FIRST), (&exponent, FIRST)],
        &mut budget()?,
    )?;
    let exported = chain.export(
        &mut fixture.cas,
        &checked,
        expected.judgment(),
        &mut budget()?,
    )?;
    assert_eq!(exported.judgment(), expected.judgment());
    Ok((checked, exported, indexed_root))
}

fn assert_root_guards(
    fixture: &mut Fixture,
    checked: &VerifiedWitness,
    roots: &[Handle],
    expected: usize,
) -> TestResult {
    assert_eq!(checked.judgment().residuals.len(), expected);
    for root in roots {
        for kind in [GuardKind::Defined, GuardKind::NonZero] {
            let guard = witness::guarded(&mut fixture.cas, &fixture.context, kind, root)?;
            assert!(checked.judgment().residuals.contains(&guard));
        }
    }
    Ok(())
}

/// A root uses the checked half exponent as its second ordered premise.
/// ´test:integration:cas-local-chain-square-root-export´
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one checked fixture keeps root identity, guard and both following members together"
)]
fn cas_local_chain_square_root_export() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let half = fixture.number("1/2")?;
    let exponent = constant_derivative(&mut fixture, &half)?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let local_seed = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let local_exponent = chain.import_derivative(&mut fixture.cas, &exponent, &mut budget()?)?;
    let (base, incoming) = chain.derivative_endpoints(&local_seed)?;
    let (local_half, _) = chain.derivative_endpoints(&local_exponent)?;
    let third = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("1/3", &mut budget()?)?),
        &[],
        &mut budget()?,
    )?;
    let wrong_exponent = chain.append_expression(
        &mut fixture.cas,
        Operator::GeneralPower(Branch::StrictReal),
        &[base.clone(), third],
        &mut budget()?,
    );
    assert!(
        matches!(wrong_exponent, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::UnsupportedFragment))
    );
    let wrong_branch = chain.append_expression(
        &mut fixture.cas,
        Operator::GeneralPower(Branch::PrincipalComplex),
        &[base.clone(), local_half.clone()],
        &mut budget()?,
    );
    assert!(
        matches!(wrong_branch, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::UnsupportedFragment))
    );
    let root = chain.append_expression(
        &mut fixture.cas,
        Operator::GeneralPower(Branch::StrictReal),
        &[base.clone(), local_half.clone()],
        &mut budget()?,
    )?;
    let one = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("1", &mut budget()?)?),
        &[],
        &mut budget()?,
    )?;
    let two = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("2", &mut budget()?)?),
        &[],
        &mut budget()?,
    )?;
    let twice = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[two, root.clone()],
        &mut budget()?,
    )?;
    let partial = chain.append_expression(
        &mut fixture.cas,
        Operator::Div,
        &[one, twice],
        &mut budget()?,
    )?;
    let derivative = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[partial, incoming.clone()],
        &mut budget()?,
    )?;
    let foreign_root = chain.append_expression(
        &mut fixture.cas,
        Operator::GeneralPower(Branch::StrictReal),
        &[base, local_half],
        &mut budget()?,
    )?;
    let foreign_two = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("2", &mut budget()?)?),
        &[],
        &mut budget()?,
    )?;
    let foreign_twice = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[foreign_two, foreign_root],
        &mut budget()?,
    )?;
    let foreign_one = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("1", &mut budget()?)?),
        &[],
        &mut budget()?,
    )?;
    let foreign_partial = chain.append_expression(
        &mut fixture.cas,
        Operator::Div,
        &[foreign_one, foreign_twice],
        &mut budget()?,
    )?;
    let foreign_derivative = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[foreign_partial, incoming],
        &mut budget()?,
    )?;
    let foreign = chain.append_derivative(
        &mut fixture.cas,
        &root,
        &foreign_derivative,
        "x",
        &[local_seed.clone(), local_exponent.clone()],
        &mut budget()?,
    );
    assert!(matches!(foreign, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::Rule)));
    let missing = chain.append_derivative(
        &mut fixture.cas,
        &root,
        &derivative,
        "x",
        std::slice::from_ref(&local_seed),
        &mut budget()?,
    );
    assert!(
        matches!(missing, Err(ref error) if error.kind == FaultKind::Invalid(InvalidCode::Rule)),
        "{missing:?}"
    );
    let swapped = chain.append_derivative(
        &mut fixture.cas,
        &root,
        &derivative,
        "x",
        &[local_exponent.clone(), local_seed.clone()],
        &mut budget()?,
    );
    assert!(matches!(swapped, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::Rule)));
    let checked = chain.append_derivative(
        &mut fixture.cas,
        &root,
        &derivative,
        "x",
        &[local_seed, local_exponent],
        &mut budget()?,
    )?;
    let indexed_root = fixture.term(Operator::GeneralPower(Branch::StrictReal), &[x, half])?;
    let indexed_two = fixture.number("2")?;
    let indexed_twice = fixture.term(Operator::Mul, &[indexed_two, indexed_root.clone()])?;
    let indexed_one = fixture.number("1")?;
    let indexed_partial = fixture.term(Operator::Div, &[indexed_one, indexed_twice])?;
    let indexed_incoming = derivative_of(&seed)?;
    let indexed_derivative = fixture.term(Operator::Mul, &[indexed_partial, indexed_incoming])?;
    let expected = fixture.cas.check_chain_step(
        &fixture.context,
        &indexed_root,
        &indexed_derivative,
        "x",
        &[(&seed, FIRST), (&exponent, FIRST)],
        &mut budget()?,
    )?;
    assert_eq!(expected.judgment().residuals.len(), 2);
    for kind in [GuardKind::Defined, GuardKind::NonZero] {
        let guard = witness::guarded(&mut fixture.cas, &fixture.context, kind, &indexed_root)?;
        assert!(expected.judgment().residuals.contains(&guard));
    }
    let mut unguarded = expected.judgment().clone();
    unguarded.residuals.clear();
    assert!(
        chain
            .export(&mut fixture.cas, &checked, &unguarded, &mut budget()?)
            .is_err()
    );
    let exported = chain.export(
        &mut fixture.cas,
        &checked,
        expected.judgment(),
        &mut budget()?,
    )?;
    assert_eq!(exported.judgment(), expected.judgment());
    let (local_value, local_incoming) = chain.derivative_endpoints(&checked)?;
    let bytes = fixture.cas.export_witness(&exported, &mut budget()?)?;
    let mut receiver = Fixture::new(&["x"])?;
    let (receiver_x, receiver_seed) = variable_derivative(&mut receiver, "x")?;
    let receiver_half = receiver.number("1/2")?;
    let receiver_exponent = constant_derivative(&mut receiver, &receiver_half)?;
    let receiver_root = receiver.term(
        Operator::GeneralPower(Branch::StrictReal),
        &[receiver_x, receiver_half],
    )?;
    let receiver_two = receiver.number("2")?;
    let receiver_twice = receiver.term(Operator::Mul, &[receiver_two, receiver_root.clone()])?;
    let receiver_one = receiver.number("1")?;
    let receiver_partial = receiver.term(Operator::Div, &[receiver_one, receiver_twice])?;
    let receiver_derivative = receiver.term(
        Operator::Mul,
        &[receiver_partial, derivative_of(&receiver_seed)?],
    )?;
    let receiver_expected = receiver.cas.check_chain_step(
        &receiver.context,
        &receiver_root,
        &receiver_derivative,
        "x",
        &[(&receiver_seed, FIRST), (&receiver_exponent, FIRST)],
        &mut budget()?,
    )?;
    let replayed = receiver
        .cas
        .replay(&bytes, receiver_expected.judgment(), &mut budget()?)?;
    assert_eq!(replayed.judgment(), receiver_expected.judgment());
    let (local_square, local_derivative) =
        local_power_formula(&chain, &mut fixture, &local_value, &local_incoming)?;
    let local_next = chain.append_derivative(
        &mut fixture.cas,
        &local_square,
        &local_derivative,
        "x",
        std::slice::from_ref(&checked),
        &mut budget()?,
    )?;
    let (indexed_square, indexed_square_derivative) =
        power_formula(&mut fixture, &indexed_root, &indexed_derivative, 2)?;
    let indexed_next = fixture.cas.check_chain_step(
        &fixture.context,
        &indexed_square,
        &indexed_square_derivative,
        "x",
        &[(&exported, FIRST)],
        &mut budget()?,
    )?;
    assert_eq!(
        chain
            .export(
                &mut fixture.cas,
                &local_next,
                indexed_next.judgment(),
                &mut budget()?
            )?
            .judgment(),
        indexed_next.judgment()
    );
    let (indexed_reciprocal, indexed_reciprocal_derivative, constant) =
        reciprocal_formula(&mut fixture, &indexed_root, &indexed_derivative, "x")?;
    let local_constant = chain.import_derivative(&mut fixture.cas, &constant, &mut budget()?)?;
    let (local_one, _) = chain.derivative_endpoints(&local_constant)?;
    let local_reciprocal = chain.append_expression(
        &mut fixture.cas,
        Operator::Div,
        &[local_one, local_value],
        &mut budget()?,
    )?;
    let squared = chain.append_expression(
        &mut fixture.cas,
        Operator::IntegerPower(2),
        std::slice::from_ref(&local_reciprocal),
        &mut budget()?,
    )?;
    let negative =
        chain.append_expression(&mut fixture.cas, Operator::Neg, &[squared], &mut budget()?)?;
    let local_reciprocal_derivative = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[negative, local_incoming],
        &mut budget()?,
    )?;
    let local_reciprocal_step = chain.append_derivative(
        &mut fixture.cas,
        &local_reciprocal,
        &local_reciprocal_derivative,
        "x",
        &[local_constant, checked],
        &mut budget()?,
    )?;
    let indexed_reciprocal_step = fixture.cas.check_chain_step(
        &fixture.context,
        &indexed_reciprocal,
        &indexed_reciprocal_derivative,
        "x",
        &[(&constant, FIRST), (&exported, FIRST)],
        &mut budget()?,
    )?;
    assert_eq!(
        chain
            .export(
                &mut fixture.cas,
                &local_reciprocal_step,
                indexed_reciprocal_step.judgment(),
                &mut budget()?
            )?
            .judgment(),
        indexed_reciprocal_step.judgment()
    );
    Ok(())
}

/// A root may follow Square without rebuilding the earlier local layer.
/// ´test:integration:cas-local-chain-root-after-square´
#[test]
fn cas_local_chain_root_after_square() -> TestResult {
    let (mut fixture, chain, square, expected) = local_square_case()?;
    let indexed_square = chain.export(&mut fixture.cas, &square, &expected, &mut budget()?)?;
    let (_, rooted, root) = square_root_after(&mut fixture, &chain, &square, &indexed_square)?;
    assert_root_guards(&mut fixture, &rooted, &[root], 2)?;
    Ok(())
}

/// A root may follow guarded Reciprocal with its incoming condition retained.
/// ´test:integration:cas-local-chain-root-after-reciprocal´
#[test]
fn cas_local_chain_root_after_reciprocal() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let (reciprocal, derivative, constant) =
        reciprocal_formula(&mut fixture, &x, &derivative_of(&seed)?, "x")?;
    let indexed = fixture.cas.check_chain_step(
        &fixture.context,
        &reciprocal,
        &derivative,
        "x",
        &[(&constant, FIRST), (&seed, FIRST)],
        &mut budget()?,
    )?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let local_seed = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let local_constant = chain.import_derivative(&mut fixture.cas, &constant, &mut budget()?)?;
    let (local_x, local_incoming) = chain.derivative_endpoints(&local_seed)?;
    let (local_one, _) = chain.derivative_endpoints(&local_constant)?;
    let local_reciprocal = chain.append_expression(
        &mut fixture.cas,
        Operator::Div,
        &[local_one, local_x],
        &mut budget()?,
    )?;
    let square = chain.append_expression(
        &mut fixture.cas,
        Operator::IntegerPower(2),
        std::slice::from_ref(&local_reciprocal),
        &mut budget()?,
    )?;
    let negative =
        chain.append_expression(&mut fixture.cas, Operator::Neg, &[square], &mut budget()?)?;
    let local_derivative = chain.append_expression(
        &mut fixture.cas,
        Operator::Mul,
        &[negative, local_incoming],
        &mut budget()?,
    )?;
    let local = chain.append_derivative(
        &mut fixture.cas,
        &local_reciprocal,
        &local_derivative,
        "x",
        &[local_constant, local_seed],
        &mut budget()?,
    )?;
    let exported = chain.export(&mut fixture.cas, &local, indexed.judgment(), &mut budget()?)?;
    let (_, rooted, root) = square_root_after(&mut fixture, &chain, &local, &exported)?;
    assert_root_guards(&mut fixture, &rooted, &[root], 3)?;
    let denominator = witness::guarded(&mut fixture.cas, &fixture.context, GuardKind::NonZero, &x)?;
    assert!(rooted.judgment().residuals.contains(&denominator));
    Ok(())
}

/// Five nested roots retain every checked guard through local export and replay.
/// ´test:integration:cas-local-chain-five-square-roots´
#[test]
fn cas_local_chain_five_square_roots() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let (_, seed) = variable_derivative(&mut fixture, "x")?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let mut local = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let mut indexed = seed;
    let mut roots = Vec::new();
    for _ in 0..5 {
        let (next_local, next_indexed, root) =
            square_root_after(&mut fixture, &chain, &local, &indexed)?;
        local = next_local;
        indexed = next_indexed;
        roots.push(root);
    }
    assert_root_guards(&mut fixture, &indexed, &roots, 10)?;
    Ok(())
}

struct RootStepAttempt {
    result: Result<(), crate::test_api::Fault>,
    work: u64,
    bytes: u64,
    registration: Option<Result<(), crate::test_api::Fault>>,
}

fn root_step_attempt(work: Option<u64>, retained: Option<u64>) -> TestResult<RootStepAttempt> {
    let mut fixture = Fixture::new(&["x"])?;
    let (_, seed) = variable_derivative(&mut fixture, "x")?;
    let half = fixture.number("1/2")?;
    let exponent = constant_derivative(&mut fixture, &half)?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let local_seed = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let local_exponent = chain.import_derivative(&mut fixture.cas, &exponent, &mut budget()?)?;
    let (base, incoming) = chain.derivative_endpoints(&local_seed)?;
    let (half, _) = chain.derivative_endpoints(&local_exponent)?;
    let one = Rational::parse("1", &mut budget()?)?;
    let two = Rational::parse("2", &mut budget()?)?;
    let mut limits = budget()?.limits().clone();
    if let Some(work) = work {
        limits.work = work;
    }
    let mut meter = Budget::new(limits)?;
    let result = chain
        .append_member_step(
            &mut fixture.cas,
            "x",
            &[local_seed, local_exponent],
            &mut meter,
            |member| {
                let root =
                    member.expression(Operator::GeneralPower(Branch::StrictReal), &[base, half])?;
                let one = member.expression(Operator::Rational(one), &[])?;
                let two = member.expression(Operator::Rational(two), &[])?;
                let twice = member.expression(Operator::Mul, &[two, root.clone()])?;
                let partial = member.expression(Operator::Div, &[one, twice])?;
                let derivative = member.expression(Operator::Mul, &[partial, incoming])?;
                Ok((root, derivative))
            },
        )
        .map(|_| ());
    let bytes = fixture.cas.counts().payload_bytes;
    let registration = if result.is_ok() {
        let mut limits = budget()?.limits().clone();
        if let Some(retained) = retained {
            limits.staged_payload_bytes = retained;
        }
        let mut registration = Budget::new(limits)?;
        Some(
            fixture
                .cas
                .with_retained_graph(&mut registration, |_| Ok::<(), crate::test_api::Fault>(())),
        )
    } else {
        None
    };
    Ok(RootStepAttempt {
        result,
        work: meter.usage().work,
        bytes,
        registration,
    })
}

/// A checked root member step pins its request Work and registered graph bytes.
/// ´test:integration:cas-local-chain-root-step-boundaries´
#[test]
fn cas_local_chain_root_step_boundaries() -> TestResult {
    const ROOT_WORK: u64 = 14_694;
    const GRAPH_BYTES: u64 = 17_193;
    const REGISTERED_BYTES: u64 = 17_321;
    let ordinary = root_step_attempt(None, None)?;
    ordinary.result?;
    assert_eq!(ordinary.work, ROOT_WORK);
    assert_eq!(ordinary.bytes, GRAPH_BYTES);
    let exact = root_step_attempt(Some(ROOT_WORK), Some(REGISTERED_BYTES))?;
    exact.result?;
    exact.registration.ok_or("missing registration")??;
    let below_work = root_step_attempt(Some(ROOT_WORK - 1), None)?;
    assert!(
        matches!(below_work.result, Err(error) if matches!(error.kind, FaultKind::Exhausted { budget: BudgetKind::Work, .. }))
    );
    let below_bytes = root_step_attempt(None, Some(REGISTERED_BYTES - 1))?;
    below_bytes.result?;
    assert!(
        matches!(below_bytes.registration.ok_or("missing registration")?, Err(error) if matches!(error.kind, FaultKind::Exhausted { budget: BudgetKind::StagedPayloadBytes, .. }))
    );
    Ok(())
}

fn append_root_with_literal_premise(
    fixture: &mut Fixture,
    chain: &LocalChain,
    incoming: LocalHandle,
    half: Rational,
    one: Rational,
    two: Rational,
    meter: &mut Budget,
) -> Result<crate::test_api::proof::LocalMemberStep, crate::test_api::Fault> {
    let (base, incoming_derivative) = chain.derivative_endpoints(&incoming)?;
    chain.append_member_step(&mut fixture.cas, "x", &[incoming], meter, |member| {
        let exponent = member.expression(Operator::Rational(half), &[])?;
        let _premise = member.literal_derivative(&exponent)?;
        let root = member.expression(
            Operator::GeneralPower(Branch::StrictReal),
            &[base, exponent],
        )?;
        let one = member.expression(Operator::Rational(one), &[])?;
        let two = member.expression(Operator::Rational(two), &[])?;
        let twice = member.expression(Operator::Mul, &[two, root.clone()])?;
        let partial = member.expression(Operator::Div, &[one, twice])?;
        let derivative = member.expression(Operator::Mul, &[partial, incoming_derivative])?;
        Ok((root, derivative))
    })
}

fn literal_root_attempt(work: Option<u64>, retained: Option<u64>) -> TestResult<RootStepAttempt> {
    let mut fixture = Fixture::new(&["x"])?;
    let (_, seed) = variable_derivative(&mut fixture, "x")?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let local_seed = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let half = Rational::parse("1/2", &mut budget()?)?;
    let one = Rational::parse("1", &mut budget()?)?;
    let two = Rational::parse("2", &mut budget()?)?;
    let mut limits = budget()?.limits().clone();
    if let Some(work) = work {
        limits.work = work;
    }
    let mut meter = Budget::new(limits)?;
    let result = append_root_with_literal_premise(
        &mut fixture,
        &chain,
        local_seed,
        half,
        one,
        two,
        &mut meter,
    )
    .map(|_| ());
    let bytes = fixture.cas.counts().payload_bytes;
    let registration = if result.is_ok() {
        let mut limits = budget()?.limits().clone();
        if let Some(retained) = retained {
            limits.staged_payload_bytes = retained;
        }
        let mut registration = Budget::new(limits)?;
        Some(
            fixture
                .cas
                .with_retained_graph(&mut registration, |_| Ok::<(), crate::test_api::Fault>(())),
        )
    } else {
        None
    };
    Ok(RootStepAttempt {
        result,
        work: meter.usage().work,
        bytes,
        registration,
    })
}

/// A root creates its literal premise in the member transaction at either depth.
/// ´test:integration:cas-local-chain-literal-premise-boundaries´
#[test]
fn cas_local_chain_literal_premise_boundaries() -> TestResult {
    const ROOT_WORK: u64 = 18_924;
    const GRAPH_BYTES: u64 = 14_900;
    const REGISTERED_BYTES: u64 = 15_028;
    let ordinary = literal_root_attempt(None, None)?;
    ordinary.result?;
    assert_eq!(ordinary.work, ROOT_WORK);
    assert_eq!(ordinary.bytes, GRAPH_BYTES);
    let exact = literal_root_attempt(Some(ROOT_WORK), Some(REGISTERED_BYTES))?;
    exact.result?;
    exact.registration.ok_or("missing registration")??;
    let below_work = literal_root_attempt(Some(ROOT_WORK - 1), None)?;
    assert!(
        matches!(below_work.result, Err(error) if matches!(error.kind, FaultKind::Exhausted { budget: BudgetKind::Work, .. }))
    );
    let below_bytes = literal_root_attempt(None, Some(REGISTERED_BYTES - 1))?;
    below_bytes.result?;
    assert!(
        matches!(below_bytes.registration.ok_or("missing registration")?, Err(error) if matches!(error.kind, FaultKind::Exhausted { budget: BudgetKind::StagedPayloadBytes, .. }))
    );
    let mut fixture = Fixture::new(&["x"])?;
    let (_, seed) = variable_derivative(&mut fixture, "x")?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let local_seed = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let half = Rational::parse("1/2", &mut budget()?)?;
    let one = Rational::parse("1", &mut budget()?)?;
    let two = Rational::parse("2", &mut budget()?)?;
    let mut first_meter = budget()?;
    let first = append_root_with_literal_premise(
        &mut fixture,
        &chain,
        local_seed,
        half.clone(),
        one.clone(),
        two.clone(),
        &mut first_meter,
    )?;
    let first_work = first_meter.usage().work;
    let mut second_meter = budget()?;
    let second = append_root_with_literal_premise(
        &mut fixture,
        &chain,
        first.judgment,
        half,
        one,
        two,
        &mut second_meter,
    )?;
    assert!(chain.derivative_endpoints(&second.judgment).is_ok());
    assert_eq!(second_meter.usage().work, first_work);
    assert_eq!(first_work, ordinary.work);
    Ok(())
}

/// A literal premise created inside a member step survives ordinary export.
/// ´test:integration:cas-local-chain-literal-premise-export´
#[test]
fn cas_local_chain_literal_premise_export() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let local_seed = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let step = append_root_with_literal_premise(
        &mut fixture,
        &chain,
        local_seed,
        Rational::parse("1/2", &mut budget()?)?,
        Rational::parse("1", &mut budget()?)?,
        Rational::parse("2", &mut budget()?)?,
        &mut budget()?,
    )?;
    let half = fixture.number("1/2")?;
    let exponent = constant_derivative(&mut fixture, &half)?;
    let root = fixture.term(Operator::GeneralPower(Branch::StrictReal), &[x, half])?;
    let two = fixture.number("2")?;
    let twice = fixture.term(Operator::Mul, &[two, root.clone()])?;
    let one = fixture.number("1")?;
    let partial = fixture.term(Operator::Div, &[one, twice])?;
    let derivative = fixture.term(Operator::Mul, &[partial, derivative_of(&seed)?])?;
    let expected = fixture.cas.check_chain_step(
        &fixture.context,
        &root,
        &derivative,
        "x",
        &[(&seed, FIRST), (&exponent, FIRST)],
        &mut budget()?,
    )?;
    let exported = chain.export(
        &mut fixture.cas,
        &step.judgment,
        expected.judgment(),
        &mut budget()?,
    )?;
    assert_eq!(exported.judgment(), expected.judgment());
    assert_root_guards(&mut fixture, &exported, &[root], 2)?;
    Ok(())
}

fn indexed_roots(
    fixture: &mut Fixture,
    mut value: Handle,
    mut prior: VerifiedWitness,
    count: usize,
) -> TestResult<(VerifiedWitness, Vec<Handle>)> {
    let mut roots = Vec::new();
    for _ in 0..count {
        let half = fixture.number("1/2")?;
        let exponent = constant_derivative(fixture, &half)?;
        let root = fixture.term(Operator::GeneralPower(Branch::StrictReal), &[value, half])?;
        let two = fixture.number("2")?;
        let twice = fixture.term(Operator::Mul, &[two, root.clone()])?;
        let one = fixture.number("1")?;
        let partial = fixture.term(Operator::Div, &[one, twice])?;
        let derivative = fixture.term(Operator::Mul, &[partial, derivative_of(&prior)?])?;
        prior = fixture.cas.check_chain_step(
            &fixture.context,
            &root,
            &derivative,
            "x",
            &[(&prior, FIRST), (&exponent, FIRST)],
            &mut budget()?,
        )?;
        value = root.clone();
        roots.push(root);
    }
    Ok((prior, roots))
}

/// Five in-step literal premises export and replay in a receiving store.
/// ´test:integration:cas-local-chain-five-literal-roots-replay´
#[test]
fn cas_local_chain_five_literal_roots_replay() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let mut local = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let (expected, roots) = indexed_roots(&mut fixture, x, seed, 5)?;
    for _ in 0..5 {
        local = append_root_with_literal_premise(
            &mut fixture,
            &chain,
            local,
            Rational::parse("1/2", &mut budget()?)?,
            Rational::parse("1", &mut budget()?)?,
            Rational::parse("2", &mut budget()?)?,
            &mut budget()?,
        )?
        .judgment;
    }
    let exported = chain.export(
        &mut fixture.cas,
        &local,
        expected.judgment(),
        &mut budget()?,
    )?;
    assert_root_guards(&mut fixture, &exported, &roots, 10)?;
    let bytes = fixture.cas.export_witness(&exported, &mut budget()?)?;
    let mut receiver = Fixture::new(&["x"])?;
    let (receiver_x, receiver_seed) = variable_derivative(&mut receiver, "x")?;
    let (receiver_expected, _) = indexed_roots(&mut receiver, receiver_x, receiver_seed, 5)?;
    let replayed = receiver
        .cas
        .replay(&bytes, receiver_expected.judgment(), &mut budget()?)?;
    assert_eq!(replayed.judgment(), receiver_expected.judgment());
    Ok(())
}

/// A literal derivative is admitted only inside a member transaction.
/// ´test:integration:cas-local-chain-literal-derivative-route-refusal´
#[test]
fn cas_local_chain_literal_derivative_route_refusal() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let half = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("1/2", &mut budget()?)?),
        &[],
        &mut budget()?,
    )?;
    let zero = chain.append_expression(
        &mut fixture.cas,
        Operator::Rational(Rational::parse("0", &mut budget()?)?),
        &[],
        &mut budget()?,
    )?;
    let refusal = chain.append_derivative(&mut fixture.cas, &half, &zero, "x", &[], &mut budget()?);
    assert!(
        matches!(refusal, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::UnsupportedFragment))
    );
    Ok(())
}

/// A refused member rolls back a literal premise with its candidate expressions.
/// ´test:integration:cas-local-chain-literal-premise-refusals´
#[test]
fn cas_local_chain_literal_premise_refusals() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let (_, seed) = variable_derivative(&mut fixture, "x")?;
    let chain = fixture.cas.local_chain(&fixture.context, &mut budget()?)?;
    let local_seed = chain.import_derivative(&mut fixture.cas, &seed, &mut budget()?)?;
    let (base, incoming) = chain.derivative_endpoints(&local_seed)?;
    let before = fixture.cas.counts().payload_bytes;
    let half = Rational::parse("1/2", &mut budget()?)?;
    let refused = chain.append_member_step(
        &mut fixture.cas,
        "x",
        std::slice::from_ref(&local_seed),
        &mut budget()?,
        |member| {
            let exponent = member.expression(Operator::Rational(half), &[])?;
            member.literal_derivative(&exponent)?;
            let invalid = member.expression(Operator::Div, &[])?;
            Ok((invalid, incoming.clone()))
        },
    );
    assert!(refused.is_err());
    assert_eq!(fixture.cas.counts().payload_bytes, before);
    let refused = chain.append_member_step(
        &mut fixture.cas,
        "x",
        std::slice::from_ref(&local_seed),
        &mut budget()?,
        |member| {
            member.literal_derivative(&base)?;
            Ok((base.clone(), incoming.clone()))
        },
    );
    assert!(
        matches!(refused, Err(error) if matches!(error.kind, FaultKind::Invalid(InvalidCode::UnsupportedFragment)))
    );
    assert_eq!(fixture.cas.counts().payload_bytes, before);
    let half = Rational::parse("1/2", &mut budget()?)?;
    let refused = chain.append_member_step(
        &mut fixture.cas,
        "x",
        &[local_seed],
        &mut budget()?,
        |member| {
            let exponent = member.expression(Operator::Rational(half), &[])?;
            member.literal_derivative(&exponent)?;
            let square = member.expression(Operator::IntegerPower(2), &[base])?;
            Ok((square, incoming))
        },
    );
    assert!(
        matches!(&refused, Err(error) if error.kind == FaultKind::Invalid(InvalidCode::Rule)),
        "{refused:?}"
    );
    assert_eq!(fixture.cas.counts().payload_bytes, before);
    Ok(())
}

fn indexed_root_attempt(work: Option<u64>, retained: Option<u64>) -> TestResult<StepAttempt> {
    let mut fixture = Fixture::new(&["x"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let half = fixture.number("1/2")?;
    let exponent = constant_derivative(&mut fixture, &half)?;
    let root = fixture.term(Operator::GeneralPower(Branch::StrictReal), &[x, half])?;
    let two = fixture.number("2")?;
    let twice = fixture.term(Operator::Mul, &[two, root.clone()])?;
    let one = fixture.number("1")?;
    let partial = fixture.term(Operator::Div, &[one, twice])?;
    let derivative = fixture.term(Operator::Mul, &[partial, derivative_of(&seed)?])?;
    let mut limits = budget()?.limits().clone();
    if let Some(work) = work {
        limits.work = work;
    }
    let mut meter = Budget::new(limits)?;
    let result = fixture.cas.check_chain_step(
        &fixture.context,
        &root,
        &derivative,
        "x",
        &[(&seed, FIRST), (&exponent, FIRST)],
        &mut meter,
    );
    let bytes = fixture.cas.counts().payload_bytes;
    let registration = if result.is_ok() {
        let mut limits = budget()?.limits().clone();
        if let Some(retained) = retained {
            limits.staged_payload_bytes = retained;
        }
        let mut registration = Budget::new(limits)?;
        Some(
            fixture
                .cas
                .with_retained_graph(&mut registration, |_| Ok::<(), crate::test_api::Fault>(())),
        )
    } else {
        None
    };
    Ok(StepAttempt {
        result,
        work: meter.usage().work,
        bytes,
        registration,
    })
}

/// Indexed chain checking admits the same root only within its new Work and bytes.
/// ´test:integration:cas-chain-root-step-boundaries´
#[test]
fn cas_chain_root_step_boundaries() -> TestResult {
    const ROOT_WORK: u64 = 79_703;
    const GRAPH_BYTES: u64 = 11_987;
    const REGISTERED_BYTES: u64 = 12_115;
    let ordinary = indexed_root_attempt(None, None)?;
    ordinary.result?;
    assert_eq!(ordinary.work, ROOT_WORK);
    assert_eq!(ordinary.bytes, GRAPH_BYTES);
    let exact = indexed_root_attempt(Some(ROOT_WORK), Some(REGISTERED_BYTES))?;
    exact.result?;
    exact.registration.ok_or("missing registration")??;
    let below_work = indexed_root_attempt(Some(ROOT_WORK - 1), None)?;
    assert!(
        matches!(below_work.result, Err(error) if matches!(error.kind, FaultKind::Exhausted { budget: BudgetKind::Work, .. }))
    );
    let below_bytes = indexed_root_attempt(None, Some(REGISTERED_BYTES - 1))?;
    below_bytes.result?;
    assert!(
        matches!(below_bytes.registration.ok_or("missing registration")?, Err(error) if matches!(error.kind, FaultKind::Exhausted { budget: BudgetKind::StagedPayloadBytes, .. }))
    );
    Ok(())
}

/// Two local steps prove the expected fourth-power derivative independently.
/// ´test:integration:cas-chain-square-after-square´
#[test]
fn cas_chain_square_after_square() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let one = derivative_of(&seed)?;
    let (square, first_derivative) = power_formula(&mut fixture, &x, &one, 2)?;
    let first = fixture.cas.check_chain_step(
        &fixture.context,
        &square,
        &first_derivative,
        "x",
        &[(&seed, FIRST)],
        &mut budget()?,
    )?;
    let (fourth, fourth_derivative) = power_formula(&mut fixture, &square, &first_derivative, 2)?;
    let second = fixture.cas.check_chain_step(
        &fixture.context,
        &fourth,
        &fourth_derivative,
        "x",
        &[(&first, FIRST)],
        &mut budget()?,
    )?;
    let four = fixture.number("4")?;
    let cube = fixture.term(Operator::IntegerPower(3), &[x])?;
    let expected = fixture.term(Operator::Mul, &[four, cube])?;
    fixture.cas.check_proof(
        &fixture.context,
        &[witness::equality(
            &fixture.context,
            &fixture.domain,
            Primitive::RationalIdentity,
            &fourth_derivative,
            &expected,
        )],
        &mut budget()?,
    )?;
    assert_eq!(second.judgment().residuals, []);
    Ok(())
}

/// A binary local product consumes two cells in operand order.
/// ´test:integration:cas-chain-two-ordered-premises´
#[test]
fn cas_chain_two_ordered_premises() -> TestResult {
    let mut fixture = Fixture::new(&["x", "y"])?;
    let (x, dx) = variable_derivative(&mut fixture, "x")?;
    let y = fixture.variable("y")?;
    let one = derivative_of(&dx)?;
    let zero = fixture.number("0")?;
    let mut draft = witness::derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateVariable,
        &y,
        &zero,
        &[],
    );
    if let crate::test_api::proof::Statement::DerivativeOn { coordinate, .. } =
        &mut draft.conclusion
    {
        *coordinate = "x".into();
    }
    let dy = fixture
        .cas
        .check_proof(&fixture.context, &[draft], &mut budget()?)?;
    let product = fixture.term(Operator::Mul, &[x.clone(), y.clone()])?;
    let first = fixture.term(Operator::Mul, &[one, y])?;
    let second = fixture.term(Operator::Mul, &[x, zero])?;
    let derivative = fixture.term(Operator::Add, &[first, second])?;
    let checked = fixture.cas.check_chain_step(
        &fixture.context,
        &product,
        &derivative,
        "x",
        &[(&dx, FIRST), (&dy, FIRST)],
        &mut budget()?,
    )?;
    assert_eq!(derivative_of(&checked)?, derivative);
    let swapped = fixture.cas.check_chain_step(
        &fixture.context,
        &product,
        &derivative,
        "x",
        &[(&dy, FIRST), (&dx, FIRST)],
        &mut budget()?,
    );
    assert!(
        matches!(swapped, Err(error) if matches!(error.kind, FaultKind::Invalid(InvalidCode::EndpointMismatch)))
    );
    Ok(())
}

/// A truncated ordered-cell certificate cannot replay as a complete theorem.
/// ´test:integration:cas-chain-truncated-cell-list-refusal´
#[test]
fn cas_chain_truncated_cell_list_refusal() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let one = derivative_of(&seed)?;
    let (square, derivative) = power_formula(&mut fixture, &x, &one, 2)?;
    let checked = fixture.cas.check_chain_step(
        &fixture.context,
        &square,
        &derivative,
        "x",
        &[(&seed, FIRST)],
        &mut budget()?,
    )?;
    let mut bytes = fixture.cas.export_witness(&checked, &mut budget()?)?;
    bytes.pop().ok_or("empty chain witness")?;
    assert!(fixture.cas.inspect(&bytes, &mut budget()?).is_err());
    Ok(())
}

/// Reciprocal after Square retains the original nonzero value-node guard.
/// ´test:integration:cas-chain-reciprocal-after-square-guard´
#[test]
fn cas_chain_reciprocal_after_square_guard() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let one = derivative_of(&seed)?;
    let (square, first_derivative) = power_formula(&mut fixture, &x, &one, 2)?;
    let first = fixture.cas.check_chain_step(
        &fixture.context,
        &square,
        &first_derivative,
        "x",
        &[(&seed, FIRST)],
        &mut budget()?,
    )?;
    let (reciprocal, partial, constant) =
        reciprocal_formula(&mut fixture, &square, &first_derivative, "x")?;
    let second = fixture.cas.check_chain_step(
        &fixture.context,
        &reciprocal,
        &partial,
        "x",
        &[(&constant, FIRST), (&first, FIRST)],
        &mut budget()?,
    )?;
    let minus_two = fixture.number("-2")?;
    let cube = fixture.term(Operator::IntegerPower(3), std::slice::from_ref(&x))?;
    let expected = fixture.term(Operator::Div, &[minus_two, cube])?;
    fixture.cas.check_proof(
        &fixture.context,
        &[witness::equality(
            &fixture.context,
            &fixture.domain,
            Primitive::RationalIdentity,
            &partial,
            &expected,
        )],
        &mut budget()?,
    )?;
    let guards = &second.judgment().residuals;
    assert_ne!(guards.as_slice(), &[]);
    // CAS keeps the exact `square != 0` requirement in the proof and reduces
    // the unresolved condition to `x != 0` for this positive integer power.
    let mut retained = false;
    for guard in guards {
        let arguments = fixture
            .cas
            .predicate_arguments(&guard.predicate, &mut budget()?)?;
        retained |= arguments.contains(&x);
    }
    assert!(retained);
    Ok(())
}

/// A zero incoming derivative cannot erase a reciprocal value-domain guard.
/// ´test:integration:cas-chain-zero-seed-keeps-reciprocal-guard´
#[test]
fn cas_chain_zero_seed_keeps_reciprocal_guard() -> TestResult {
    let mut fixture = Fixture::new(&["x", "y"])?;
    let x = fixture.variable("x")?;
    let zero = fixture.number("0")?;
    let mut seed_draft = witness::derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateVariable,
        &x,
        &zero,
        &[],
    );
    if let crate::test_api::proof::Statement::DerivativeOn { coordinate, .. } =
        &mut seed_draft.conclusion
    {
        *coordinate = "y".into();
    }
    let seed = fixture
        .cas
        .check_proof(&fixture.context, &[seed_draft], &mut budget()?)?;
    let (square, first_derivative) = power_formula(&mut fixture, &x, &zero, 2)?;
    let first = fixture.cas.check_chain_step(
        &fixture.context,
        &square,
        &first_derivative,
        "y",
        &[(&seed, FIRST)],
        &mut budget()?,
    )?;
    let (reciprocal, derivative, constant) =
        reciprocal_formula(&mut fixture, &square, &first_derivative, "y")?;
    let second = fixture.cas.check_chain_step(
        &fixture.context,
        &reciprocal,
        &derivative,
        "y",
        &[(&constant, FIRST), (&first, FIRST)],
        &mut budget()?,
    )?;
    assert_ne!(second.judgment().residuals.as_slice(), &[]);
    Ok(())
}

/// A selected cell outside its checked judgment's shape refuses.
/// ´test:integration:cas-chain-premise-out-of-shape-refusal´
#[test]
fn cas_chain_premise_out_of_shape_refusal() -> TestResult {
    let mut fixture = Fixture::new(&["x", "y"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let one = derivative_of(&seed)?;
    let (square, derivative) = power_formula(&mut fixture, &x, &one, 2)?;
    let out_of_shape = fixture.cas.check_chain_step(
        &fixture.context,
        &square,
        &derivative,
        "x",
        &[(&seed, ChainCell { row: 1, column: 0 })],
        &mut budget()?,
    );
    assert!(
        matches!(out_of_shape, Err(error) if matches!(error.kind, FaultKind::Invalid(InvalidCode::EndpointMismatch)))
    );
    Ok(())
}

/// A multi-column Jacobian cannot supply a nonexistent selected column.
/// ´test:integration:cas-chain-jacobian-column-refusal´
#[test]
fn cas_chain_jacobian_column_refusal() -> TestResult {
    let (mut fixture, original, _) = crate::testing::jacobians::product()?;
    let coordinates = crate::testing::jacobians::coordinates();
    let key = fixture.cas.source_jacobian_key(
        &fixture.context,
        &original,
        &coordinates,
        &mut crate::testing::map_inverses::ledger()?,
    )?;
    let jacobian = fixture
        .cas
        .source_jacobian(&key, &mut crate::testing::map_inverses::ledger()?)?;
    let function = fixture.term(
        Operator::IntegerPower(2),
        crate::testing::common::real(),
        std::slice::from_ref(&original),
    )?;
    let refused = fixture.cas.check_chain_step(
        &fixture.context,
        &function,
        &original,
        "x",
        &[(jacobian.witness(), ChainCell { row: 0, column: 2 })],
        &mut budget()?,
    );
    assert!(
        matches!(refused, Err(error) if matches!(error.kind, FaultKind::Invalid(InvalidCode::EndpointMismatch)))
    );
    Ok(())
}

/// An equality cell cannot stand in for a checked derivative.
/// ´test:integration:cas-chain-premise-wrong-kind-refusal´
#[test]
fn cas_chain_premise_wrong_kind_refusal() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let one = derivative_of(&seed)?;
    let (square, derivative) = power_formula(&mut fixture, &x, &one, 2)?;
    let equality = fixture.cas.check_proof(
        &fixture.context,
        &[witness::equality(
            &fixture.context,
            &fixture.domain,
            Primitive::Reflexivity,
            &x,
            &x,
        )],
        &mut budget()?,
    )?;
    let wrong_kind = fixture.cas.check_chain_step(
        &fixture.context,
        &square,
        &derivative,
        "x",
        &[(&equality, FIRST)],
        &mut budget()?,
    );
    assert!(
        matches!(wrong_kind, Err(error) if matches!(error.kind, FaultKind::Invalid(InvalidCode::EndpointMismatch)))
    );
    Ok(())
}

/// The selected cell's variable must match the new local partial by identity.
/// ´test:integration:cas-chain-premise-variable-refusal´
#[test]
fn cas_chain_premise_variable_refusal() -> TestResult {
    let mut fixture = Fixture::new(&["x", "y"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let one = derivative_of(&seed)?;
    let (square, derivative) = power_formula(&mut fixture, &x, &one, 2)?;
    let different_variable = fixture.cas.check_chain_step(
        &fixture.context,
        &square,
        &derivative,
        "y",
        &[(&seed, FIRST)],
        &mut budget()?,
    );
    assert!(
        matches!(different_variable, Err(error) if matches!(error.kind, FaultKind::Invalid(InvalidCode::EndpointMismatch)))
    );
    Ok(())
}

/// Ordered operands cannot alias until an admitted alias contract exists.
/// ´test:integration:cas-chain-repeated-source-refusal´
#[test]
fn cas_chain_repeated_source_refusal() -> TestResult {
    let mut fixture = Fixture::new(&["x"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let one = derivative_of(&seed)?;
    let product = fixture.term(Operator::Mul, &[x.clone(), x])?;
    let two = fixture.number("2")?;
    let derivative = fixture.term(Operator::Mul, &[two, one])?;
    let result = fixture.cas.check_chain_step(
        &fixture.context,
        &product,
        &derivative,
        "x",
        &[(&seed, FIRST), (&seed, FIRST)],
        &mut budget()?,
    );
    assert!(
        matches!(result, Err(error) if matches!(error.kind, FaultKind::Invalid(InvalidCode::EndpointMismatch)))
    );
    Ok(())
}

/// Foreign and changed predecessor evidence cannot authorize a local step.
/// ´test:integration:cas-chain-foreign-and-changed-predecessor-refusal´
#[test]
fn cas_chain_foreign_and_changed_predecessor_refusal() -> TestResult {
    let mut fixture = Fixture::new(&["x", "y"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let one = derivative_of(&seed)?;
    let y = fixture.variable("y")?;
    let (changed, derivative) = power_formula(&mut fixture, &y, &one, 2)?;
    let changed_result = fixture.cas.check_chain_step(
        &fixture.context,
        &changed,
        &derivative,
        "x",
        &[(&seed, FIRST)],
        &mut budget()?,
    );
    assert!(
        matches!(changed_result, Err(error) if matches!(error.kind, FaultKind::Invalid(InvalidCode::EndpointMismatch)))
    );
    let mut foreign = Fixture::new(&["x", "y"])?;
    let (_, foreign_seed) = variable_derivative(&mut foreign, "x")?;
    let (square, derivative) = power_formula(&mut fixture, &x, &one, 2)?;
    let foreign_result = fixture.cas.check_chain_step(
        &fixture.context,
        &square,
        &derivative,
        "x",
        &[(&foreign_seed, FIRST)],
        &mut budget()?,
    );
    assert!(
        matches!(foreign_result, Err(error) if matches!(error.kind, FaultKind::Invalid(InvalidCode::ForeignHandle)))
    );
    Ok(())
}

struct StepAttempt {
    result: Result<VerifiedWitness, crate::test_api::Fault>,
    work: u64,
    bytes: u64,
    registration: Option<Result<(), crate::test_api::Fault>>,
}

fn one_step(work: Option<u64>, retained: Option<u64>) -> TestResult<StepAttempt> {
    let mut fixture = Fixture::new(&["x"])?;
    let (x, seed) = variable_derivative(&mut fixture, "x")?;
    let one = derivative_of(&seed)?;
    let (square, derivative) = power_formula(&mut fixture, &x, &one, 2)?;
    let mut limits = budget()?.limits().clone();
    if let Some(work) = work {
        limits.work = work;
    }
    let mut ledger = Budget::new(limits)?;
    let result = fixture.cas.check_chain_step(
        &fixture.context,
        &square,
        &derivative,
        "x",
        &[(&seed, FIRST)],
        &mut ledger,
    );
    let bytes = fixture.cas.counts().payload_bytes;
    let registration = if result.is_ok() {
        let mut limits = budget()?.limits().clone();
        if let Some(retained) = retained {
            limits.staged_payload_bytes = retained;
        }
        let mut registration = Budget::new(limits)?;
        Some(
            fixture
                .cas
                .with_retained_graph(&mut registration, |_| Ok::<(), crate::test_api::Fault>(())),
        )
    } else {
        None
    };
    Ok(StepAttempt {
        result,
        work: ledger.usage().work,
        bytes,
        registration,
    })
}

/// One local step has exact Work and registered fixture-graph boundaries.
/// ´test:integration:cas-chain-step-work-and-retained-bytes´
#[test]
fn cas_chain_step_work_and_retained_bytes() -> TestResult {
    // One checked local rule: 35,060 Work. The registered fixture graph after
    // one step includes declarations and the seed proof: 7,568 payload bytes
    // plus one 128-byte owner registration header.
    const WORK: u64 = 35_060;
    const GRAPH_BYTES: u64 = 7_568;
    const RETAINED_BYTES: u64 = GRAPH_BYTES + 128;
    let ordinary = one_step(None, None)?;
    ordinary.result?;
    ordinary.registration.ok_or("missing registration")??;
    assert_eq!(ordinary.work, WORK);
    assert_eq!(ordinary.bytes, GRAPH_BYTES);
    let exact = one_step(Some(WORK), Some(RETAINED_BYTES))?;
    exact.result?;
    exact.registration.ok_or("missing exact registration")??;
    assert_eq!(exact.work, WORK);
    assert_eq!(exact.bytes, GRAPH_BYTES);
    let below = one_step(Some(WORK - 1), None)?;
    assert!(
        matches!(below.result, Err(error) if matches!(error.kind, FaultKind::Exhausted { budget: BudgetKind::Work, .. }))
    );
    assert!(below.work > 0);
    let below_bytes = one_step(None, Some(RETAINED_BYTES - 1))?;
    below_bytes.result?;
    assert!(
        matches!(below_bytes.registration.ok_or("missing below registration")?, Err(error) if matches!(error.kind, FaultKind::Exhausted { budget: BudgetKind::StagedPayloadBytes, .. }))
    );
    Ok(())
}
