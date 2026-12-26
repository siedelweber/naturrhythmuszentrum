// SPDX-License-Identifier: AGPL-3.0-only
//! Public-contract checks for proofs.

use nrz_cas::limits::{Budget, BudgetKind, Limits};
use nrz_cas::proof::{GuardKind, Judgment, Primitive, Statement, VerifiedWitness};
use nrz_cas::syntax::{
    AtomicSort, Branch, Declaration, Draft, ExpressionDraft, Field, Operator, Sort, Substitution,
};
use nrz_cas::{Cas, Fault, FaultKind, InvalidCode, Rational, Reference};

use crate::testing::budgets::proof_budget as budget;
use crate::testing::builders::at;
use crate::testing::common::{TestResult, real};
use crate::testing::proofs::{Fixture, cancellation};
use crate::testing::wire::canonical_fixture;
use crate::testing::witness::{derivative, equality};

/// Cancellation retains its guard and publishes both application and proof graph vertices.
/// ´test:integration:conditional-cancellation´
#[test]
fn conditional_cancellation() -> TestResult {
    let (mut fixture, _, step) = cancellation()?;
    let before = fixture.cas.counts();
    let witness = fixture.cas.check_proof(
        &fixture.context,
        &[step],
        &mut Budget::new(Limits::default())?,
    )?;
    assert!(!witness.is_discharged());
    assert_eq!(
        witness.judgment().residuals,
        vec![crate::testing::witness::guarded(
            &mut fixture.cas,
            &fixture.context,
            GuardKind::NonZero,
            &(fixture.x)
        )?],
    );
    let no_hypotheses: &[nrz_cas::domain::HypothesisRef] = &[];
    assert_eq!(witness.hypotheses(), no_hypotheses);
    assert!(fixture.cas.counts().vertices >= before.vertices + 3);
    assert_eq!(
        witness.proof().logical_id().kind,
        nrz_cas::syntax::VertexKind::Proof
    );
    Ok(())
}

/// A false equality cannot publish any candidate record or consume a logical serial.
/// ´test:integration:false-proof-rollback´
#[test]
fn false_proof_rollback() -> TestResult {
    let (mut fixture, quotient, _) = cancellation()?;
    let before = fixture.cas.canonical_snapshot(&mut budget()?)?;
    let bad = equality(
        &fixture.context,
        &fixture.domain,
        Primitive::Cancel,
        &quotient,
        &fixture.zero,
    );
    let fault = fixture
        .cas
        .check_proof(&fixture.context, &[bad], &mut budget()?)
        .err()
        .ok_or("accepted false cancellation")?;
    assert_eq!(fault.kind, FaultKind::Invalid(InvalidCode::Rule));
    assert_eq!(fixture.cas.canonical_snapshot(&mut budget()?)?, before);
    Ok(())
}

/// A zero product cannot erase the undefined quotient that appears in its original operand.
/// ´test:integration:proof-retains-partial-operands´
#[test]
fn proof_retains_partial_operands() -> TestResult {
    let mut fixture = Fixture::new()?;
    let bad = fixture.term(Operator::Div, &[fixture.one.clone(), fixture.zero.clone()])?;
    let product = fixture.term(Operator::Mul, &[bad, fixture.zero.clone()])?;
    let before = fixture.cas.canonical_snapshot(&mut budget()?)?;
    let fault = fixture
        .cas
        .check_proof(
            &fixture.context,
            &[equality(
                &fixture.context,
                &fixture.domain,
                Primitive::MulZero,
                &product,
                &fixture.zero,
            )],
            &mut budget()?,
        )
        .err()
        .ok_or("accepted an undefined original operand")?;
    assert_eq!(fault.kind, FaultKind::Invalid(InvalidCode::RefutedDomain));
    assert_eq!(fixture.cas.canonical_snapshot(&mut budget()?)?, before);
    Ok(())
}

/// Exact rational arithmetic is recomputed, and an altered result is refused.
/// ´test:integration:exact-proof-arithmetic´
#[test]
fn exact_proof_arithmetic() -> TestResult {
    let mut fixture = Fixture::new()?;
    let sum = fixture.term(Operator::Add, &[fixture.one.clone(), fixture.two.clone()])?;
    let three = fixture.term(
        Operator::Rational(Rational::from_ratio(3, 1, &mut budget()?)?),
        &[],
    )?;
    let witness = fixture.cas.check_proof(
        &fixture.context,
        &[equality(
            &fixture.context,
            &fixture.domain,
            Primitive::Exact,
            &sum,
            &three,
        )],
        &mut budget()?,
    )?;
    assert!(witness.is_discharged());
    assert!(
        fixture
            .cas
            .check_proof(
                &fixture.context,
                &[equality(
                    &fixture.context,
                    &fixture.domain,
                    Primitive::Exact,
                    &sum,
                    &fixture.two
                )],
                &mut budget()?
            )
            .is_err()
    );
    Ok(())
}

/// The finite-jet identity uses exact coefficients and independently retains the quotient guard.
/// ´test:integration:finite-jet-difference-quotient´
#[test]
fn finite_jet_difference_quotient() -> TestResult {
    let mut fixture = Fixture::new()?;
    let sum = fixture.term(Operator::Add, &[fixture.x.clone(), fixture.y.clone()])?;
    let square = fixture.term(Operator::IntegerPower(2), &[sum])?;
    let x_square = fixture.term(Operator::IntegerPower(2), &[fixture.x.clone()])?;
    let difference = fixture.term(Operator::Sub, &[square, x_square])?;
    let quotient = fixture.term(Operator::Div, &[difference, fixture.y.clone()])?;
    let twice_x = fixture.term(Operator::Mul, &[fixture.two.clone(), fixture.x.clone()])?;
    let target = fixture.term(Operator::Add, &[twice_x, fixture.y.clone()])?;
    let witness = fixture.cas.check_proof(
        &fixture.context,
        &[equality(
            &fixture.context,
            &fixture.domain,
            Primitive::RationalIdentity,
            &quotient,
            &target,
        )],
        &mut budget()?,
    )?;
    assert_eq!(
        witness.judgment().residuals,
        vec![crate::testing::witness::guarded(
            &mut fixture.cas,
            &fixture.context,
            GuardKind::NonZero,
            &(fixture.y.clone())
        )?],
    );
    assert!(
        fixture
            .cas
            .check_proof(
                &fixture.context,
                &[equality(
                    &fixture.context,
                    &fixture.domain,
                    Primitive::Jets,
                    &quotient,
                    &target
                )],
                &mut budget()?
            )
            .is_err()
    );
    assert!(
        fixture
            .cas
            .check_proof(
                &fixture.context,
                &[equality(
                    &fixture.context,
                    &fixture.domain,
                    Primitive::Jets,
                    &fixture.x,
                    &fixture.y
                )],
                &mut budget()?
            )
            .is_err()
    );
    Ok(())
}

/// Strict zero-power differentiation retains nonzero, while the one-power case adds no guard.
/// ´test:integration:derivative-power-domain-cases´
#[test]
fn derivative_power_domain_cases() -> TestResult {
    let mut fixture = Fixture::new()?;
    let power_zero = fixture.term(Operator::IntegerPower(0), &[fixture.x.clone()])?;
    let power_one = fixture.term(Operator::IntegerPower(1), &[fixture.x.clone()])?;
    let variable = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateVariable,
        &fixture.x,
        &fixture.one,
        &[],
    );
    let zero_steps = [
        variable.clone(),
        derivative(
            &fixture.context,
            &fixture.domain,
            Primitive::DifferentiatePower,
            &power_zero,
            &fixture.zero,
            &[0],
        ),
    ];
    let zero = fixture
        .cas
        .check_proof(&fixture.context, &zero_steps, &mut budget()?)?;
    assert_eq!(
        zero.judgment().residuals,
        vec![crate::testing::witness::guarded(
            &mut fixture.cas,
            &fixture.context,
            GuardKind::NonZero,
            &(fixture.x.clone())
        )?],
    );
    let one_steps = [
        variable,
        derivative(
            &fixture.context,
            &fixture.domain,
            Primitive::DifferentiatePower,
            &power_one,
            &fixture.one,
            &[0],
        ),
    ];
    let one = fixture
        .cas
        .check_proof(&fixture.context, &one_steps, &mut budget()?)?;
    assert!(one.is_discharged());
    Ok(())
}

/// A checked half-power derivative retains both guards and rejects a changed root factor.
/// ´test:integration:derivative-sqrt-raw-identity´
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one original fixture checks residual guards, altered premises and fresh replay"
)]
fn derivative_sqrt_raw_identity() -> TestResult {
    let mut fixture = Fixture::new()?;
    let half = fixture.term(
        Operator::Rational(Rational::parse("1/2", &mut budget()?)?),
        &[],
    )?;
    let root = fixture.term(
        Operator::GeneralPower(Branch::StrictReal),
        &[fixture.x.clone(), half.clone()],
    )?;
    let twice = fixture.term(Operator::Mul, &[fixture.two.clone(), root.clone()])?;
    let partial = fixture.term(Operator::Div, &[fixture.one.clone(), twice])?;
    let result = fixture.term(Operator::Mul, &[partial.clone(), fixture.one.clone()])?;
    let variable = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateVariable,
        &fixture.x,
        &fixture.one,
        &[],
    );
    let exponent = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateConstant,
        &half,
        &fixture.zero,
        &[],
    );
    let root_step = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateSquareRoot,
        &root,
        &result,
        &[0, 1],
    );
    let proof = fixture.cas.check_proof(
        &fixture.context,
        &[variable.clone(), exponent.clone(), root_step],
        &mut budget()?,
    )?;
    assert!(!proof.is_discharged());
    let residuals = proof.judgment().residuals.clone();
    for kind in [GuardKind::Defined, GuardKind::NonZero] {
        let guard =
            crate::testing::witness::guarded(&mut fixture.cas, &fixture.context, kind, &root)?;
        assert!(residuals.contains(&guard));
    }
    let wrong = fixture.term(Operator::Mul, &[fixture.two.clone(), fixture.x.clone()])?;
    let wrong_partial = fixture.term(Operator::Div, &[fixture.one.clone(), wrong])?;
    let wrong_result = fixture.term(Operator::Mul, &[wrong_partial, fixture.one.clone()])?;
    let forged = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateSquareRoot,
        &root,
        &wrong_result,
        &[0, 1],
    );
    let fault = fixture
        .cas
        .check_proof(
            &fixture.context,
            &[variable.clone(), exponent.clone(), forged],
            &mut budget()?,
        )
        .err()
        .ok_or("accepted changed root factor")?;
    assert_eq!(fault.kind, FaultKind::Invalid(InvalidCode::Rule));
    for (numerator, coefficient) in [
        (fixture.two.clone(), fixture.two.clone()),
        (fixture.one.clone(), fixture.one.clone()),
    ] {
        let changed_twice = fixture.term(Operator::Mul, &[coefficient, root.clone()])?;
        let changed_partial = fixture.term(Operator::Div, &[numerator, changed_twice])?;
        let changed_result =
            fixture.term(Operator::Mul, &[changed_partial, fixture.one.clone()])?;
        let changed_step = derivative(
            &fixture.context,
            &fixture.domain,
            Primitive::DifferentiateSquareRoot,
            &root,
            &changed_result,
            &[0, 1],
        );
        let refusal = fixture.cas.check_proof(
            &fixture.context,
            &[variable.clone(), exponent.clone(), changed_step],
            &mut budget()?,
        );
        assert!(matches!(
            refusal,
            Err(Fault {
                kind: FaultKind::Invalid(InvalidCode::Rule),
                ..
            })
        ));
    }
    let wrong_derivative = fixture.term(Operator::Mul, &[partial, fixture.zero.clone()])?;
    let wrong_child = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateSquareRoot,
        &root,
        &wrong_derivative,
        &[0, 1],
    );
    let variable = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateVariable,
        &fixture.x,
        &fixture.one,
        &[],
    );
    let exponent = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateConstant,
        &half,
        &fixture.zero,
        &[],
    );
    let fault = fixture
        .cas
        .check_proof(
            &fixture.context,
            &[variable, exponent, wrong_child],
            &mut budget()?,
        )
        .err()
        .ok_or("accepted changed child derivative")?;
    assert_eq!(fault.kind, FaultKind::Invalid(InvalidCode::Rule));
    let other_branch = fixture.term(
        Operator::GeneralPower(Branch::Declared("other".into())),
        &[fixture.x.clone(), half.clone()],
    )?;
    let other_twice = fixture.term(Operator::Mul, &[fixture.two.clone(), other_branch.clone()])?;
    let other_partial = fixture.term(Operator::Div, &[fixture.one.clone(), other_twice])?;
    let other_result = fixture.term(Operator::Mul, &[other_partial, fixture.one.clone()])?;
    let wrong_branch = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateSquareRoot,
        &other_branch,
        &other_result,
        &[0, 1],
    );
    let variable = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateVariable,
        &fixture.x,
        &fixture.one,
        &[],
    );
    let exponent = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateConstant,
        &half,
        &fixture.zero,
        &[],
    );
    let fault = fixture
        .cas
        .check_proof(
            &fixture.context,
            &[variable, exponent, wrong_branch],
            &mut budget()?,
        )
        .err()
        .ok_or("accepted changed power branch")?;
    assert_eq!(fault.kind, FaultKind::Invalid(InvalidCode::Rule));
    let third = fixture.term(
        Operator::Rational(Rational::parse("1/3", &mut budget()?)?),
        &[],
    )?;
    let other_power = fixture.term(
        Operator::GeneralPower(Branch::StrictReal),
        &[fixture.x.clone(), third.clone()],
    )?;
    let other_twice = fixture.term(Operator::Mul, &[fixture.two.clone(), other_power.clone()])?;
    let other_partial = fixture.term(Operator::Div, &[fixture.one.clone(), other_twice])?;
    let other_result = fixture.term(Operator::Mul, &[other_partial, fixture.one.clone()])?;
    let variable = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateVariable,
        &fixture.x,
        &fixture.one,
        &[],
    );
    let exponent = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateConstant,
        &third,
        &fixture.zero,
        &[],
    );
    let wrong_exponent = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateSquareRoot,
        &other_power,
        &other_result,
        &[0, 1],
    );
    let fault = fixture
        .cas
        .check_proof(
            &fixture.context,
            &[variable, exponent, wrong_exponent],
            &mut budget()?,
        )
        .err()
        .ok_or("accepted one-third power as square root")?;
    assert_eq!(fault.kind, FaultKind::Invalid(InvalidCode::Rule));
    let bytes = fixture.cas.export_witness(&proof, &mut budget()?)?;
    let mut receiver = Fixture::new()?;
    let receiver_half = receiver.term(
        Operator::Rational(Rational::parse("1/2", &mut budget()?)?),
        &[],
    )?;
    let receiver_root = receiver.term(
        Operator::GeneralPower(Branch::StrictReal),
        &[receiver.x.clone(), receiver_half],
    )?;
    let receiver_twice = receiver.term(
        Operator::Mul,
        &[receiver.two.clone(), receiver_root.clone()],
    )?;
    let receiver_partial = receiver.term(Operator::Div, &[receiver.one.clone(), receiver_twice])?;
    let receiver_result =
        receiver.term(Operator::Mul, &[receiver_partial, receiver.one.clone()])?;
    let expected_residuals = [GuardKind::Defined, GuardKind::NonZero]
        .into_iter()
        .map(|kind| {
            crate::testing::witness::guarded(
                &mut receiver.cas,
                &receiver.context,
                kind,
                &receiver_root,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let expected = Judgment {
        context: receiver.context.clone(),
        layer: nrz_cas::domain::Layer::Pointwise,
        space: None,
        statement: Statement::DerivativeOn {
            function: receiver_root,
            derivative: receiver_result,
            coordinate: "x".into(),
            domain: receiver.domain.clone(),
        },
        residuals: expected_residuals,
    };
    for position in 0..expected.residuals.len() {
        let mut missing = expected.clone();
        missing.residuals.remove(position);
        assert!(
            receiver
                .cas
                .replay(&bytes, &missing, &mut budget()?)
                .is_err()
        );
    }
    assert!(
        receiver
            .cas
            .replay(&bytes, &expected, &mut budget()?)
            .is_ok()
    );
    Ok(())
}

fn sqrt_source_setup() -> TestResult<(
    Fixture,
    nrz_cas::Handle,
    nrz_cas::jacobians::SourceJacobianKey,
)> {
    use nrz_cas::domain::AssumptionDraft;
    use nrz_cas::jacobians::SourceCoordinates;
    use nrz_cas::syntax::PredicateKind;

    let mut fixture = Fixture::new()?;
    let half = fixture.term(
        Operator::Rational(Rational::parse("1/2", &mut budget()?)?),
        &[],
    )?;
    let root = fixture.term(
        Operator::GeneralPower(Branch::StrictReal),
        &[fixture.x.clone(), half],
    )?;
    let header = fixture
        .cas
        .context_header(&fixture.context, &mut budget()?)?;
    let mut assumptions = Vec::new();
    for (key, kind) in [
        ("root-defined", PredicateKind::Defined),
        ("root-nonzero", PredicateKind::NonZero),
    ] {
        let predicate = crate::testing::builders::admit(
            &mut fixture.cas,
            Draft::Condition {
                kind,
                header: Reference::Existing(header.clone()),
                scope: Vec::new(),
                arguments: vec![Reference::Existing(root.clone())],
            },
            &mut budget()?,
        )?;
        assumptions.push(AssumptionDraft {
            key: key.into(),
            condition: Reference::Existing(predicate),
        });
    }
    fixture.context = crate::testing::builders::core_context(
        &mut fixture.cas,
        fixture.environment.clone(),
        assumptions,
        &mut budget()?,
    )?;
    let contract = SourceCoordinates {
        sources: vec!["x".into()],
        fixed: vec!["y".into()],
    };
    let key =
        fixture
            .cas
            .source_jacobian_key(&fixture.context, &root, &contract, &mut budget()?)?;
    Ok((fixture, root, key))
}

/// A guarded source request keeps the raw root derivative, because the simplifier refuses a root.
/// ´test:integration:source-derivative-sqrt-raw´
#[test]
fn source_derivative_sqrt_raw() -> TestResult {
    let (mut fixture, root, key) = sqrt_source_setup()?;
    let result = fixture.cas.source_jacobian(&key, &mut budget()?)?;
    assert!(result.witness().is_discharged());
    let twice = fixture.term(Operator::Mul, &[fixture.two.clone(), root])?;
    let partial = fixture.term(Operator::Div, &[fixture.one.clone(), twice])?;
    let raw = fixture.term(Operator::Mul, &[partial, fixture.one.clone()])?;
    let expected = crate::testing::builders::expression(
        &mut fixture.cas,
        &fixture.context,
        Operator::Matrix {
            rows: 1,
            columns: 1,
        },
        crate::testing::readings::matrix(1, 1),
        &[raw],
        &mut budget()?,
    )?;
    assert_eq!(result.matrix(), &expected);
    Ok(())
}

fn sqrt_source_with_limit(
    bound: Option<(BudgetKind, u64)>,
) -> TestResult<(Result<(), Fault>, u64)> {
    let (mut fixture, _, key) = sqrt_source_setup()?;
    let mut limits = budget()?.limits().clone();
    if let Some((kind, ceiling)) = bound {
        match kind {
            BudgetKind::Work => limits.work = ceiling,
            BudgetKind::StagedPayloadBytes => limits.staged_payload_bytes = ceiling,
            _ => return Err("unexpected square-root source limit".into()),
        }
    }
    let mut meter = Budget::new(limits)?;
    let result = fixture.cas.source_jacobian(&key, &mut meter).map(|_| ());
    Ok((result, meter.usage().work))
}

/// A root source request succeeds at exact Work and staged-byte ceilings and refuses one below.
/// ´test:integration:source-derivative-sqrt-boundaries´
#[test]
fn source_derivative_sqrt_boundaries() -> TestResult {
    let (result, work) = sqrt_source_with_limit(None)?;
    result?;
    assert_eq!(work, 181_406);
    let (at_work, _) = sqrt_source_with_limit(Some((BudgetKind::Work, work)))?;
    assert!(at_work.is_ok());
    let (below_work, _) = sqrt_source_with_limit(Some((BudgetKind::Work, work - 1)))?;
    assert!(matches!(
        below_work,
        Err(Fault {
            kind: FaultKind::Exhausted {
                budget: BudgetKind::Work,
                ..
            },
            ..
        })
    ));
    let mut low = 0;
    let mut high = budget()?.limits().staged_payload_bytes;
    while low < high {
        let middle = low + (high - low) / 2;
        let (attempt, _) = sqrt_source_with_limit(Some((BudgetKind::StagedPayloadBytes, middle)))?;
        match attempt {
            Ok(()) => high = middle,
            Err(Fault {
                kind:
                    FaultKind::Exhausted {
                        budget: BudgetKind::StagedPayloadBytes,
                        ..
                    },
                ..
            }) => low = middle + 1,
            Err(error) => return Err(error.into()),
        }
    }
    assert_eq!(high, 34_600);
    let (at_bytes, _) = sqrt_source_with_limit(Some((BudgetKind::StagedPayloadBytes, high)))?;
    assert!(at_bytes.is_ok());
    let (below_bytes, _) =
        sqrt_source_with_limit(Some((BudgetKind::StagedPayloadBytes, high - 1)))?;
    assert!(matches!(
        below_bytes,
        Err(Fault {
            kind: FaultKind::Exhausted {
                budget: BudgetKind::StagedPayloadBytes,
                ..
            },
            ..
        })
    ));
    Ok(())
}

/// Shared Real-field admission refuses the Complex coordinate before the root rule.
/// ´test:integration:derivative-sqrt-real-field-only´
#[test]
fn derivative_sqrt_real_field_only() -> TestResult {
    let environment = crate::testing::builders::environment(Field::Complex, &["x"]);
    let mut cas = Cas::new(budget()?.limits().clone())?;
    let context =
        crate::testing::builders::core_context(&mut cas, environment, Vec::new(), &mut budget()?)?;
    let domain = cas.admissible_region(&context, &mut budget()?)?;
    let sort = Sort::Value(AtomicSort::Scalar(Field::Complex));
    let mut term = |operator, operands: &[nrz_cas::Handle]| {
        crate::testing::builders::expression(
            &mut cas,
            &context,
            operator,
            sort.clone(),
            operands,
            &mut budget()?,
        )
    };
    let x = term(Operator::Free("x".into()), &[])?;
    let zero = term(Operator::Rational(Rational::zero()), &[])?;
    let one = term(Operator::Rational(Rational::one()), &[])?;
    let two = term(
        Operator::Rational(Rational::from_ratio(2, 1, &mut budget()?)?),
        &[],
    )?;
    let half = term(
        Operator::Rational(Rational::parse("1/2", &mut budget()?)?),
        &[],
    )?;
    let root = term(
        Operator::GeneralPower(Branch::StrictReal),
        &[x.clone(), half.clone()],
    )?;
    let twice = term(Operator::Mul, &[two, root.clone()])?;
    let partial = term(Operator::Div, &[one.clone(), twice])?;
    let result = term(Operator::Mul, &[partial, one.clone()])?;
    let proof = [
        derivative(
            &context,
            &domain,
            Primitive::DifferentiateVariable,
            &x,
            &one,
            &[],
        ),
        derivative(
            &context,
            &domain,
            Primitive::DifferentiateConstant,
            &half,
            &zero,
            &[],
        ),
        derivative(
            &context,
            &domain,
            Primitive::DifferentiateSquareRoot,
            &root,
            &result,
            &[0, 1],
        ),
    ];
    let fault = cas
        .check_proof(&context, &proof, &mut budget()?)
        .err()
        .ok_or("accepted strict-real root differentiation in Complex")?;
    assert_eq!(
        fault.kind,
        FaultKind::Invalid(InvalidCode::UnsupportedFragment)
    );
    Ok(())
}

/// Simultaneous equality instantiation transports every old guard before discharging it.
/// ´test:integration:substituted-proof-guards´
#[test]
fn substituted_proof_guards() -> TestResult {
    let (mut fixture, _, first) = cancellation()?;
    let two_over_two = fixture.term(Operator::Div, &[fixture.two.clone(), fixture.two.clone()])?;
    let mut second = equality(
        &fixture.context,
        &fixture.domain,
        Primitive::Substitute,
        &two_over_two,
        &fixture.one,
    );
    second.premises = vec![0];
    second.substitutions = vec![Substitution {
        key: "x".into(),
        replacement: fixture.two.clone(),
    }];
    let witness =
        fixture
            .cas
            .check_proof(&fixture.context, &[first.clone(), second], &mut budget()?)?;
    assert!(witness.is_discharged());
    let zero_over_zero =
        fixture.term(Operator::Div, &[fixture.zero.clone(), fixture.zero.clone()])?;
    let mut bad = equality(
        &fixture.context,
        &fixture.domain,
        Primitive::Substitute,
        &zero_over_zero,
        &fixture.one,
    );
    bad.premises = vec![0];
    bad.substitutions = vec![Substitution {
        key: "x".into(),
        replacement: fixture.zero.clone(),
    }];
    let before = fixture.cas.canonical_snapshot(&mut budget()?)?;
    let fault = fixture
        .cas
        .check_proof(&fixture.context, &[first, bad], &mut budget()?)
        .err()
        .ok_or("accepted zero substitution")?;
    assert_eq!(fault.kind, FaultKind::Invalid(InvalidCode::RefutedDomain));
    assert_eq!(fixture.cas.canonical_snapshot(&mut budget()?)?, before);
    Ok(())
}

/// Every truncation and trailing suffix refuses without publishing its decoded prefix.
/// ´test:integration:canonical-wire-refusals´
#[test]
fn canonical_wire_refusals() -> TestResult {
    let (mut fixture, _, step) = cancellation()?;
    let witness = fixture
        .cas
        .check_proof(&fixture.context, &[step], &mut budget()?)?;
    let bytes = fixture.cas.export_witness(&witness, &mut budget()?)?;
    let mut receiver = Cas::new(budget()?.limits().clone())?;
    let before = receiver.canonical_snapshot(&mut budget()?)?;
    for length in 0..bytes.len() {
        assert!(
            receiver
                .inspect(bytes.get(..length).ok_or("bad test slice")?, &mut budget()?,)
                .is_err()
        );
        assert_eq!(receiver.counts().vertices, 0);
    }
    let mut extended = bytes.clone();
    extended.push(0);
    assert!(receiver.inspect(&extended, &mut budget()?).is_err());
    let mut version = bytes.clone();
    let version_position = 16_usize
        .checked_add(Primitive::Cancel.specification().key.len())
        .ok_or("position overflow")?;
    *version.get_mut(version_position).ok_or("missing version")? = 2;
    let fault = receiver
        .inspect(&version, &mut budget()?)
        .err()
        .ok_or("accepted unknown rule version")?;
    assert_eq!(
        fault.kind,
        FaultKind::Invalid(InvalidCode::UnsupportedVersion)
    );
    assert_eq!(receiver.canonical_snapshot(&mut budget()?)?, before);
    Ok(())
}

/// Explicit forward premises, unused proof nodes and wrong-store inputs all refuse.
/// ´test:integration:proof-reference-refusals´
#[test]
fn proof_reference_refusals() -> TestResult {
    let (mut fixture, _, step) = cancellation()?;
    let before = fixture.cas.canonical_snapshot(&mut budget()?)?;
    let mut recursive = step.clone();
    recursive.premises = vec![0];
    assert!(
        fixture
            .cas
            .check_proof(&fixture.context, &[recursive], &mut budget()?)
            .is_err()
    );
    assert!(
        fixture
            .cas
            .check_proof(
                &fixture.context,
                &[step.clone(), step.clone()],
                &mut budget()?,
            )
            .is_err()
    );
    let foreign = Fixture::new()?;
    let mut bad = step;
    let Statement::Equality { right, .. } = &mut bad.conclusion else {
        return Err("expected equality proposal".into());
    };
    *right = foreign.one;
    assert!(
        fixture
            .cas
            .check_proof(&fixture.context, &[bad], &mut budget()?)
            .is_err()
    );
    assert_eq!(fixture.cas.canonical_snapshot(&mut budget()?)?, before);
    Ok(())
}

/// Shortcut admission requires a positive strict improvement and preserves the older proof.
/// ´test:integration:derived-shortcut-improvement´
#[test]
fn derived_shortcut_improvement() -> TestResult {
    let mut fixture = Fixture::new()?;
    let sum = fixture.term(Operator::Add, &[fixture.x.clone(), fixture.x.clone()])?;
    let product = fixture.term(Operator::Mul, &[fixture.two.clone(), fixture.x.clone()])?;
    let witness = fixture.cas.check_proof(
        &fixture.context,
        &[equality(
            &fixture.context,
            &fixture.domain,
            Primitive::Jets,
            &sum,
            &product,
        )],
        &mut budget()?,
    )?;
    let handle = fixture
        .cas
        .register_derived(&witness, witness.judgment(), 1, &mut budget()?)?;
    assert_eq!(
        handle.logical_id().kind,
        nrz_cas::syntax::VertexKind::Application
    );
    let before = fixture.cas.canonical_snapshot(&mut budget()?)?;
    assert!(
        fixture
            .cas
            .register_derived(&witness, witness.judgment(), 1, &mut budget()?)
            .is_err()
    );
    assert!(
        fixture
            .cas
            .register_derived(&witness, witness.judgment(), 0, &mut budget()?)
            .is_err()
    );
    assert_eq!(fixture.cas.canonical_snapshot(&mut budget()?)?, before);
    Ok(())
}

fn derived_discovery_fixture(extra: bool) -> TestResult<(Fixture, VerifiedWitness)> {
    let mut fixture = Fixture::new()?;
    let sum = fixture.term(Operator::Add, &[fixture.x.clone(), fixture.x.clone()])?;
    let product = fixture.term(Operator::Mul, &[fixture.two.clone(), fixture.x.clone()])?;
    let witness = fixture.cas.check_proof(
        &fixture.context,
        &[equality(
            &fixture.context,
            &fixture.domain,
            Primitive::Jets,
            &sum,
            &product,
        )],
        &mut budget()?,
    )?;
    fixture
        .cas
        .register_derived(&witness, witness.judgment(), 3, &mut budget()?)?;
    fixture
        .cas
        .register_derived(&witness, witness.judgment(), 2, &mut budget()?)?;
    fixture.cas.admit(
        &[Draft::Source {
            key: "derived-capacity-base".into(),
            text: "x".repeat(8_192),
        }],
        &mut budget()?,
    )?;
    if extra {
        let other_sum = fixture.term(Operator::Add, &[fixture.y.clone(), fixture.y.clone()])?;
        let other_product =
            fixture.term(Operator::Mul, &[fixture.two.clone(), fixture.y.clone()])?;
        let other = fixture.cas.check_proof(
            &fixture.context,
            &[equality(
                &fixture.context,
                &fixture.domain,
                Primitive::Jets,
                &other_sum,
                &other_product,
            )],
            &mut budget()?,
        )?;
        fixture
            .cas
            .register_derived(&other, other.judgment(), 1, &mut budget()?)?;
        let mut unrelated = fixture.y.clone();
        for _ in 0..8 {
            unrelated = fixture.term(Operator::Add, &[unrelated, fixture.zero.clone()])?;
            fixture.cas.check_proof(
                &fixture.context,
                &[equality(
                    &fixture.context,
                    &fixture.domain,
                    Primitive::Reflexivity,
                    &unrelated,
                    &unrelated,
                )],
                &mut budget()?,
            )?;
        }
        let mut denominator = fixture.y.clone();
        for _ in 0..12 {
            denominator = fixture.term(Operator::Add, &[denominator, fixture.x.clone()])?;
            unrelated = fixture.term(Operator::Div, &[unrelated, denominator.clone()])?;
        }
        let large = fixture.cas.check_proof(
            &fixture.context,
            &[equality(
                &fixture.context,
                &fixture.domain,
                Primitive::Reflexivity,
                &unrelated,
                &unrelated,
            )],
            &mut budget()?,
        )?;
        assert!(large.judgment().residuals.len() >= 8);
    }
    Ok((fixture, witness))
}

struct DerivedAttempt {
    admitted: bool,
    work: u64,
    before_payload: u64,
    candidate_increment: u64,
    registered_adjustment: u64,
    fault: Option<Fault>,
}

fn derived_discovery_attempt(extra: bool, stage: u64, work: u64) -> TestResult<DerivedAttempt> {
    let (mut fixture, witness) = derived_discovery_fixture(extra)?;
    let before = fixture.cas.counts();
    let mut limits = budget()?.limits().clone();
    limits.staged_payload_bytes = stage;
    limits.work = work;
    let mut ledger = Budget::new(limits)?;
    ledger.work(7, nrz_cas::Location::new("derived discovery spent prefix"))?;
    let result = fixture
        .cas
        .register_derived(&witness, witness.judgment(), 1, &mut ledger);
    let after = fixture.cas.counts();
    if result.is_err() {
        assert_eq!(before.vertices, after.vertices);
        assert_eq!(before.payload_bytes, after.payload_bytes);
    }
    Ok(DerivedAttempt {
        admitted: result.is_ok(),
        work: ledger.usage().work,
        before_payload: before.payload_bytes,
        candidate_increment: after.payload_bytes - before.payload_bytes,
        registered_adjustment: ledger.registered_judgment_bytes(),
        fault: result.err(),
    })
}

/// Discovery Work is fixed by the requested shortcut after witness recheck.
/// ´test:integration:derived-shortcut-discovery-work´
#[test]
fn derived_shortcut_discovery_work() -> TestResult {
    let sufficient = 16_777_216;
    let small = derived_discovery_attempt(false, sufficient, u64::MAX / 2)?;
    let large = derived_discovery_attempt(true, sufficient, u64::MAX / 2)?;
    assert!(small.admitted && large.admitted);
    assert_eq!(small.work, large.work);
    assert_eq!(small.work, 51_160);
    assert_eq!(small.candidate_increment, large.candidate_increment);
    for extra in [false, true] {
        let exact = derived_discovery_attempt(extra, sufficient, small.work)?;
        assert!(exact.admitted);
        assert_eq!(exact.work, small.work);
        let short = derived_discovery_attempt(extra, sufficient, small.work - 1)?;
        assert!(!short.admitted);
        assert!(matches!(
            short.fault.as_ref().map(|fault| &fault.kind),
            Some(FaultKind::Exhausted {
                budget: BudgetKind::Work,
                ..
            })
        ));
    }
    Ok(())
}

/// A shortcut must strictly improve every matching incumbent and retain failed spend.
/// ´test:integration:derived-shortcut-discovery-refusals´
#[test]
fn derived_shortcut_discovery_refusals() -> TestResult {
    let (mut fixture, witness) = derived_discovery_fixture(true)?;
    let before = fixture.cas.counts();
    let mut late = budget()?;
    late.work(7, nrz_cas::Location::new("derived refusal spent prefix"))?;
    let fault = fixture
        .cas
        .register_derived(&witness, witness.judgment(), 2, &mut late)
        .err()
        .ok_or("equal incumbent accepted")?;
    assert_eq!(fault.kind, FaultKind::Invalid(InvalidCode::Policy));
    assert!(late.usage().work > 7);
    for rejected in [3, 0, 1_000_001] {
        let fault = fixture
            .cas
            .register_derived(&witness, witness.judgment(), rejected, &mut budget()?)
            .err()
            .ok_or("non-improving or out-of-range shortcut accepted")?;
        assert_eq!(fault.kind, FaultKind::Invalid(InvalidCode::Policy));
    }
    assert_eq!(fixture.cas.counts().vertices, before.vertices);
    assert_eq!(fixture.cas.counts().payload_bytes, before.payload_bytes);
    fixture
        .cas
        .register_derived(&witness, witness.judgment(), 1, &mut budget()?)?;
    let after = fixture.cas.counts();
    let fault = fixture
        .cas
        .register_derived(&witness, witness.judgment(), 1, &mut budget()?)
        .err()
        .ok_or("equal cheapest shortcut accepted")?;
    assert_eq!(fault.kind, FaultKind::Invalid(InvalidCode::Policy));
    assert_eq!(fixture.cas.counts().vertices, after.vertices);
    assert_eq!(fixture.cas.counts().payload_bytes, after.payload_bytes);
    Ok(())
}

/// Each store admits the same candidate increment at its own exact staged boundary.
/// ´test:integration:derived-shortcut-staged-increment´
#[test]
fn derived_shortcut_staged_increment() -> TestResult {
    let mut increments = Vec::new();
    let mut exact_work = Vec::new();
    for extra in [false, true] {
        let mut low = 0;
        let mut high = 16_777_216;
        while low < high {
            let middle = low + (high - low) / 2;
            if derived_discovery_attempt(extra, middle, u64::MAX / 2)?.admitted {
                high = middle;
            } else {
                low = middle + 1;
            }
        }
        let exact = derived_discovery_attempt(extra, high, u64::MAX / 2)?;
        let short = derived_discovery_attempt(extra, high - 1, u64::MAX / 2)?;
        assert!(exact.admitted);
        exact_work.push(exact.work);
        assert_eq!(exact.registered_adjustment, 0);
        let reservation = if extra { 576 } else { 512 };
        assert_eq!(
            high,
            exact.before_payload + reservation + exact.candidate_increment
        );
        assert!(!short.admitted);
        let fault = short.fault.ok_or("missing staged refusal")?;
        assert!(matches!(
            fault.kind,
            FaultKind::Exhausted {
                budget: BudgetKind::StagedPayloadBytes,
                ..
            }
        ));
        assert_eq!(fault.location.operation, "vertex admission");
        increments.push(exact.candidate_increment);
    }
    assert_eq!(increments[0], increments[1]);
    assert_eq!(exact_work[0], exact_work[1]);
    assert_eq!(exact_work[0], 51_160);
    Ok(())
}

/// Witness bytes are reproducible, and exact byte/proof/replay ceilings refuse before publication.
/// ´test:integration:proof-resource-boundaries´
#[test]
fn proof_resource_boundaries() -> TestResult {
    let (mut a, _, first) = cancellation()?;
    let (mut b, _, second) = cancellation()?;
    let x = a.cas.check_proof(&a.context, &[first], &mut budget()?)?;
    let y = b
        .cas
        .check_proof(&b.context, std::slice::from_ref(&second), &mut budget()?)?;
    let bytes = a.cas.export_witness(&x, &mut budget()?)?;
    assert_eq!(bytes, b.cas.export_witness(&y, &mut budget()?)?);
    let length = u64::try_from(bytes.len())?;
    let mut exact = Budget::new(Limits {
        witness_bytes: length,
        ..Limits::default()
    })?;
    assert_eq!(a.cas.export_witness(&x, &mut exact)?, bytes);
    let mut short = Budget::new(Limits {
        witness_bytes: length.checked_sub(1).ok_or("empty witness")?,
        ..Limits::default()
    })?;
    assert!(a.cas.export_witness(&x, &mut short).is_err());
    let before = b.cas.canonical_snapshot(&mut budget()?)?;
    let mut no_proofs = Budget::new(Limits {
        proof_nodes: 0,
        work: 100_000_000,
        ..Limits::default()
    })?;
    assert!(
        b.cas
            .check_proof(&b.context, &[second], &mut no_proofs)
            .is_err()
    );
    let mut no_replay = Budget::new(Limits {
        replay_work: 0,
        work: 100_000_000,
        ..Limits::default()
    })?;
    let fault = b
        .cas
        .inspect(&bytes, &mut no_replay)
        .err()
        .ok_or("unmetered replay")?;
    assert!(matches!(
        fault.kind,
        FaultKind::Exhausted {
            budget: BudgetKind::ReplayWork,
            ..
        }
    ));
    assert_eq!(b.cas.canonical_snapshot(&mut budget()?)?, before);
    Ok(())
}

/// Field schemas preserve operand order except at the one explicitly checked law.
/// ´test:integration:closed-field-schemas´
#[test]
fn closed_field_schemas() -> TestResult {
    let mut fixture = Fixture::new()?;
    let xy = fixture.term(Operator::Add, &[fixture.x.clone(), fixture.y.clone()])?;
    let yx = fixture.term(Operator::Add, &[fixture.y.clone(), fixture.x.clone()])?;
    let product = fixture.term(Operator::Mul, &[fixture.x.clone(), xy.clone()])?;
    let xx = fixture.term(Operator::Mul, &[fixture.x.clone(), fixture.x.clone()])?;
    let times_y = fixture.term(Operator::Mul, &[fixture.x.clone(), fixture.y.clone()])?;
    let distributed = fixture.term(Operator::Add, &[xx, times_y])?;
    let x_zero = fixture.term(Operator::Add, &[fixture.x.clone(), fixture.zero.clone()])?;
    let x_one = fixture.term(Operator::Mul, &[fixture.x.clone(), fixture.one.clone()])?;
    let negative = fixture.term(Operator::Neg, &[fixture.x.clone()])?;
    let opposite = fixture.term(Operator::Add, &[fixture.x.clone(), negative])?;
    for step in [
        equality(
            &fixture.context,
            &fixture.domain,
            Primitive::AddCommute,
            &xy,
            &yx,
        ),
        equality(
            &fixture.context,
            &fixture.domain,
            Primitive::Distribute,
            &product,
            &distributed,
        ),
        equality(
            &fixture.context,
            &fixture.domain,
            Primitive::AddZero,
            &x_zero,
            &fixture.x,
        ),
        equality(
            &fixture.context,
            &fixture.domain,
            Primitive::MulOne,
            &x_one,
            &fixture.x,
        ),
        equality(
            &fixture.context,
            &fixture.domain,
            Primitive::AddInverse,
            &opposite,
            &fixture.zero,
        ),
    ] {
        let witness = fixture
            .cas
            .check_proof(&fixture.context, &[step], &mut budget()?)?;
        assert!(witness.is_discharged());
    }
    Ok(())
}

/// Congruence changes one ordered operand, and transitivity requires the exact middle term.
/// ´test:integration:proof-composition-paths´
#[test]
fn proof_composition_paths() -> TestResult {
    let mut fixture = Fixture::new()?;
    let xy = fixture.term(Operator::Add, &[fixture.x.clone(), fixture.y.clone()])?;
    let yx = fixture.term(Operator::Add, &[fixture.y.clone(), fixture.x.clone()])?;
    let left = fixture.term(Operator::Mul, &[fixture.two.clone(), xy.clone()])?;
    let right = fixture.term(Operator::Mul, &[fixture.two.clone(), yx.clone()])?;
    let first = equality(
        &fixture.context,
        &fixture.domain,
        Primitive::AddCommute,
        &xy,
        &yx,
    );
    let mut second = equality(
        &fixture.context,
        &fixture.domain,
        Primitive::Congruence,
        &left,
        &right,
    );
    second.certificate = nrz_cas::proof::Certificate::Congruence(vec![1]);
    second.premises = vec![0];
    let mut reverse = equality(
        &fixture.context,
        &fixture.domain,
        Primitive::Symmetry,
        &right,
        &left,
    );
    reverse.premises = vec![1];
    let mut final_step = equality(
        &fixture.context,
        &fixture.domain,
        Primitive::Transitivity,
        &left,
        &left,
    );
    final_step.premises = vec![1, 2];
    let steps = [first, second, reverse, final_step];
    assert!(
        fixture
            .cas
            .check_proof(&fixture.context, &steps, &mut budget()?)?
            .is_discharged()
    );
    let mut bad = steps.to_vec();
    bad.get_mut(1).ok_or("missing congruence")?.certificate =
        nrz_cas::proof::Certificate::Congruence(vec![0]);
    assert!(
        fixture
            .cas
            .check_proof(&fixture.context, &bad, &mut budget()?)
            .is_err()
    );
    Ok(())
}

/// Rational subexpression guards discharge after exact evaluation, including nominal sums.
/// ´test:integration:rational-condition-closure´
#[test]
fn rational_condition_closure() -> TestResult {
    let mut fixture = Fixture::new()?;
    let one_plus_zero =
        fixture.term(Operator::Add, &[fixture.one.clone(), fixture.zero.clone()])?;
    let ratio = fixture.term(Operator::Div, &[one_plus_zero.clone(), one_plus_zero])?;
    assert!(
        fixture
            .cas
            .check_proof(
                &fixture.context,
                &[equality(
                    &fixture.context,
                    &fixture.domain,
                    Primitive::Cancel,
                    &ratio,
                    &fixture.one
                )],
                &mut budget()?
            )?
            .is_discharged()
    );
    let difference = fixture.term(Operator::Sub, &[fixture.two.clone(), fixture.two.clone()])?;
    let false_ratio = fixture.term(Operator::Div, &[difference.clone(), difference])?;
    let fault = fixture
        .cas
        .check_proof(
            &fixture.context,
            &[equality(
                &fixture.context,
                &fixture.domain,
                Primitive::Cancel,
                &false_ratio,
                &fixture.one,
            )],
            &mut budget()?,
        )
        .err()
        .ok_or("accepted a rational zero denominator")?;
    assert_eq!(fault.kind, FaultKind::Invalid(InvalidCode::RefutedDomain));
    Ok(())
}

/// A variable ceiling covers the union of a polynomial's monomials, and degree is finite.
/// ´test:integration:coefficient-view-limits´
#[test]
fn coefficient_view_limits() -> TestResult {
    let mut fixture = Fixture::new()?;
    let sum = fixture.term(Operator::Add, &[fixture.x.clone(), fixture.y.clone()])?;
    let step = equality(
        &fixture.context,
        &fixture.domain,
        Primitive::Jets,
        &sum,
        &sum,
    );
    let before = fixture.cas.canonical_snapshot(&mut budget()?)?;
    let mut one_variable = Budget::new(Limits {
        polynomial_variables: 1,
        work: 100_000_000,
        ..Limits::default()
    })?;
    let fault = fixture
        .cas
        .check_proof(&fixture.context, &[step], &mut one_variable)
        .err()
        .ok_or("ignored distinct-variable ceiling")?;
    assert!(matches!(
        fault.kind,
        FaultKind::Exhausted {
            budget: BudgetKind::PolynomialVariables,
            ..
        },
    ));
    assert_eq!(fixture.cas.canonical_snapshot(&mut budget()?)?, before);
    let square = fixture.term(Operator::IntegerPower(2), &[fixture.x.clone()])?;
    let before = fixture.cas.canonical_snapshot(&mut budget()?)?;
    let mut degree_one = Budget::new(Limits {
        polynomial_degree: 1,
        work: 100_000_000,
        ..Limits::default()
    })?;
    assert!(
        fixture
            .cas
            .check_proof(
                &fixture.context,
                &[equality(
                    &fixture.context,
                    &fixture.domain,
                    Primitive::Jets,
                    &square,
                    &square
                )],
                &mut degree_one
            )
            .is_err()
    );
    assert_eq!(fixture.cas.canonical_snapshot(&mut budget()?)?, before);
    Ok(())
}

/// The expected-claim boundary rejects a caller's mismatched branch interpretation.
/// ´test:integration:expected-context-mismatch´
#[test]
fn expected_context_mismatch() -> TestResult {
    let (mut fixture, quotient, step) = cancellation()?;
    let witness = fixture
        .cas
        .check_proof(&fixture.context, &[step], &mut budget()?)?;
    let bytes = fixture.cas.export_witness(&witness, &mut budget()?)?;
    let mut environment = fixture.environment.clone();
    environment.branch = nrz_cas::syntax::Branch::Declared("different-powers".into());
    let handles = fixture.cas.admit(
        &[
            Draft::Header(nrz_cas::domain::HeaderDraft::Core(environment)),
            Draft::Region(nrz_cas::domain::RegionDraft {
                header: Reference::Local(0),
                scope: Vec::new(),
                ambient: nrz_cas::domain::AmbientDomain::Assignments,
                expression: nrz_cas::domain::RegionExpr::Ambient,
            }),
            Draft::Context(nrz_cas::domain::ContextDraft::Root {
                header: Reference::Local(0),
                admissible: Reference::Local(1),
                assumptions: Vec::new(),
            }),
            Draft::Expression(ExpressionDraft {
                space: None,
                operator: Operator::Free("x".into()),
                sort: real(),
                header: Reference::Local(0),
                scope: Vec::new(),
                binding: None,
                operands: Vec::new(),
            }),
        ],
        &mut budget()?,
    )?;
    let wrong = Judgment {
        context: fixture.context.clone(),
        layer: nrz_cas::domain::Layer::Pointwise,
        space: None,
        statement: Statement::Equality {
            left: quotient,
            right: fixture.one.clone(),
            domain: fixture.domain.clone(),
            domain_contract: nrz_cas::proof::DomainContract::DefinedAndEqual,
        },
        residuals: vec![crate::testing::witness::guarded(
            &mut fixture.cas,
            &fixture.context,
            GuardKind::NonZero,
            &(at(&handles, 3)?),
        )?],
    };
    let fault = fixture
        .cas
        .replay(&bytes, &wrong, &mut budget()?)
        .err()
        .ok_or("reinterpreted an expected guard")?;
    assert_eq!(fault.kind, FaultKind::Invalid(InvalidCode::Context));
    Ok(())
}

/// A supplied Jacobian proves each ordered cell and refuses an altered variable order.
/// ´test:integration:checked-jacobian-assembly´
#[test]
fn checked_jacobian_assembly() -> TestResult {
    let mut fixture = Fixture::new()?;
    let syntax_header = fixture.cas.context_header(
        &fixture.context,
        &mut crate::testing::budgets::graph_budget()?,
    )?;
    let matrix = |rows, columns, operands: Vec<Reference>| {
        Draft::Expression(ExpressionDraft {
            space: None,
            operator: Operator::Matrix { rows, columns },
            sort: Sort::Value(AtomicSort::Matrix {
                field: Field::Real,
                rows: nrz_cas::syntax::Extent::Literal(rows),
                columns: nrz_cas::syntax::Extent::Literal(columns),
            }),
            header: Reference::Existing(syntax_header.clone()),
            scope: Vec::new(),
            binding: None,
            operands,
        })
    };
    let handles = fixture.cas.admit(
        &[
            matrix(1, 1, vec![Reference::Existing(fixture.x.clone())]),
            matrix(
                1,
                2,
                vec![
                    Reference::Existing(fixture.one.clone()),
                    Reference::Existing(fixture.zero.clone()),
                ],
            ),
        ],
        &mut budget()?,
    )?;
    let first = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateVariable,
        &fixture.x,
        &fixture.one,
        &[],
    );
    let mut second = derivative(
        &fixture.context,
        &fixture.domain,
        Primitive::DifferentiateVariable,
        &fixture.x,
        &fixture.zero,
        &[],
    );
    second.conclusion = Statement::DerivativeOn {
        function: fixture.x.clone(),
        derivative: fixture.zero.clone(),
        coordinate: "y".into(),
        domain: fixture.domain.clone(),
    };
    let mut assembly = equality(
        &fixture.context,
        &fixture.domain,
        Primitive::Jacobian,
        &at(&handles, 0)?,
        &at(&handles, 1)?,
    );
    assembly.conclusion = Statement::Jacobian {
        input: at(&handles, 0)?,
        output: at(&handles, 1)?,
        domain: fixture.domain.clone(),
        variables: vec!["x".into(), "y".into()],
    };
    assembly.premises = vec![0, 1];
    let witness = fixture.cas.check_proof(
        &fixture.context,
        &[first.clone(), second.clone(), assembly.clone()],
        &mut budget()?,
    )?;
    assert!(witness.is_discharged());
    assembly.conclusion = Statement::Jacobian {
        input: at(&handles, 0)?,
        output: at(&handles, 1)?,
        domain: fixture.domain.clone(),
        variables: vec!["y".into(), "x".into()],
    };
    assert!(
        fixture
            .cas
            .check_proof(&fixture.context, &[first, second, assembly], &mut budget()?,)
            .is_err()
    );
    Ok(())
}

/// Changes to a guard, coefficient, denominator operand or forward reference cannot become proof.
/// ´test:integration:witness-payload-tampering´
#[test]
fn witness_payload_tampering() -> TestResult {
    let original = canonical_fixture()?;
    let mut receiver = Cas::new(budget()?.limits().clone())?;
    // NRZCAS05 records 4 and 6 are x and one; the latter is a forbidden forward operand reference.
    for (position, prior, byte) in [(338, 1, 0), (302, 1, 2), (259, 4, 6), (395, 7, 255)] {
        assert_eq!(original.get(position), Some(&prior));
        assert_ne!(prior, byte);
        let mut changed = original.clone();
        *changed
            .get_mut(position)
            .ok_or("bad independent wire offset")? = byte;
        assert!(receiver.inspect(&changed, &mut budget()?).is_err());
        assert_eq!(receiver.counts().vertices, 0);
    }
    let mut unreduced = original;
    *unreduced.get_mut(302).ok_or("missing numerator")? = 2;
    *unreduced.get_mut(307).ok_or("missing denominator")? = 2;
    let fault = receiver
        .inspect(&unreduced, &mut budget()?)
        .err()
        .ok_or("normalized noncanonical wire")?;
    assert_eq!(fault.kind, FaultKind::Invalid(InvalidCode::Encoding));
    assert_eq!(receiver.counts().vertices, 0);
    Ok(())
}

/// A well-typed earlier denominator reference reaches the cancellation checker, not a decode refusal.
/// ´test:integration:witness-denominator-payload-tampering´
#[test]
fn witness_denominator_payload_tampering() -> TestResult {
    let mut changed = canonical_fixture()?;
    // Move the 50-byte one record ahead of the 47-byte quotient record, making one an earlier operand.
    changed
        .get_mut(222..319)
        .ok_or("missing quotient and one records")?
        .rotate_left(47);
    // The quotient is now record 6 and one is record 5; update the operand and both statement subjects.
    for (position, prior, replacement) in [(309, 4, 5), (415, 5, 6), (419, 6, 5)] {
        let field = changed
            .get_mut(position)
            .ok_or("missing denominator mutation field")?;
        assert_eq!(*field, prior);
        *field = replacement;
    }
    let mut receiver = Cas::new(budget()?.limits().clone())?;
    let fault = receiver
        .inspect(&changed, &mut budget()?)
        .expect_err("x/one = one accepted");
    assert_eq!(fault.kind, FaultKind::Invalid(InvalidCode::Rule));
    assert_eq!(fault.location.operation, "primitive schema");
    assert_eq!(receiver.counts().vertices, 0);
    Ok(())
}

/// Permanent name ceilings and a lowered expression-depth limit also constrain proof APIs.
/// ´test:integration:proof-permanent-limits´
#[test]
fn proof_permanent_limits() -> TestResult {
    let mut small = Cas::new(Limits {
        name_bytes: 3,
        ..Limits::default()
    })?;
    let mut ledger = budget()?;
    let fault = small
        .inspect(&canonical_fixture()?, &mut ledger)
        .err()
        .ok_or("ignored store name limit")?;
    assert!(matches!(
        fault.kind,
        FaultKind::Exhausted {
            budget: BudgetKind::NameBytes,
            ..
        }
    ));
    assert_eq!(small.counts().vertices, 0);
    assert_eq!(ledger.limits().name_bytes, Limits::default().name_bytes);
    let mut fixture = Fixture::new()?;
    let negative = fixture.term(Operator::Neg, &[fixture.x.clone()])?;
    let mut shallow = Budget::new(Limits {
        depth: 1,
        work: 100_000_000,
        ..Limits::default()
    })?;
    let before = fixture.cas.canonical_snapshot(&mut budget()?)?;
    let fault = fixture
        .cas
        .check_proof(
            &fixture.context,
            &[equality(
                &fixture.context,
                &fixture.domain,
                Primitive::Reflexivity,
                &negative,
                &negative,
            )],
            &mut shallow,
        )
        .err()
        .ok_or("ignored expression depth during proof")?;
    assert!(matches!(
        fault.kind,
        FaultKind::Exhausted {
            budget: BudgetKind::Depth,
            ..
        }
    ));
    assert_eq!(fixture.cas.canonical_snapshot(&mut budget()?)?, before);
    Ok(())
}

/// The scalar commutativity checker cannot be reused for ordered matrix multiplication.
/// ´test:integration:matrix-proof-boundary´
#[test]
fn matrix_proof_boundary() -> TestResult {
    let mut fixture = Fixture::new()?;
    let syntax_header = fixture.cas.context_header(
        &fixture.context,
        &mut crate::testing::budgets::graph_budget()?,
    )?;
    let sort = Sort::Value(AtomicSort::Matrix {
        field: Field::Real,
        rows: nrz_cas::syntax::Extent::Literal(1),
        columns: nrz_cas::syntax::Extent::Literal(1),
    });
    let matrix = |operator, operands| {
        Draft::Expression(ExpressionDraft {
            space: None,
            operator,
            sort: sort.clone(),
            header: Reference::Existing(syntax_header.clone()),
            scope: Vec::new(),
            binding: None,
            operands,
        })
    };
    let handles = fixture.cas.admit(
        &[
            matrix(
                Operator::Matrix {
                    rows: 1,
                    columns: 1,
                },
                vec![Reference::Existing(fixture.x.clone())],
            ),
            matrix(
                Operator::Matrix {
                    rows: 1,
                    columns: 1,
                },
                vec![Reference::Existing(fixture.y.clone())],
            ),
            matrix(
                Operator::MatrixMultiply,
                vec![Reference::Local(0), Reference::Local(1)],
            ),
            matrix(
                Operator::MatrixMultiply,
                vec![Reference::Local(1), Reference::Local(0)],
            ),
        ],
        &mut budget()?,
    )?;
    let fault = fixture
        .cas
        .check_proof(
            &fixture.context,
            &[equality(
                &fixture.context,
                &fixture.domain,
                Primitive::MulCommute,
                &at(&handles, 2)?,
                &at(&handles, 3)?,
            )],
            &mut budget()?,
        )
        .err()
        .ok_or("used scalar commutativity on matrices")?;
    assert_eq!(
        fault.kind,
        FaultKind::Invalid(InvalidCode::UnsupportedFragment)
    );
    Ok(())
}

/// A valid unknown function call stays outside the admitted derivative schemas even with a child
/// proof.
/// ´test:integration:unknown-function-derivative-refusal´
#[test]
fn unknown_function_derivative_refusal() -> TestResult {
    let mut fixture = Fixture::new()?;
    let mut environment = fixture.environment.clone();
    environment.declarations.push(Declaration {
        key: "f".into(),
        display_name: "f".into(),
        sort: Sort::Function {
            inputs: vec![AtomicSort::Scalar(Field::Real)],
            output: AtomicSort::Scalar(Field::Real),
        },
    });
    let handles = fixture.cas.admit(
        &[
            Draft::Header(nrz_cas::domain::HeaderDraft::Core(environment)),
            Draft::Region(nrz_cas::domain::RegionDraft {
                header: Reference::Local(0),
                scope: Vec::new(),
                ambient: nrz_cas::domain::AmbientDomain::Assignments,
                expression: nrz_cas::domain::RegionExpr::Ambient,
            }),
            Draft::Context(nrz_cas::domain::ContextDraft::Root {
                header: Reference::Local(0),
                admissible: Reference::Local(1),
                assumptions: Vec::new(),
            }),
            Draft::Expression(ExpressionDraft {
                space: None,
                operator: Operator::Free("x".into()),
                sort: real(),
                header: Reference::Local(0),
                scope: Vec::new(),
                binding: None,
                operands: Vec::new(),
            }),
            Draft::Expression(ExpressionDraft {
                space: None,
                operator: Operator::Rational(Rational::one()),
                sort: real(),
                header: Reference::Local(0),
                scope: Vec::new(),
                binding: None,
                operands: Vec::new(),
            }),
            Draft::Expression(ExpressionDraft {
                space: None,
                operator: Operator::Rational(Rational::zero()),
                sort: real(),
                header: Reference::Local(0),
                scope: Vec::new(),
                binding: None,
                operands: Vec::new(),
            }),
            Draft::Expression(ExpressionDraft {
                space: None,
                operator: Operator::Call("f".into()),
                sort: real(),
                header: Reference::Local(0),
                scope: Vec::new(),
                binding: None,
                operands: vec![Reference::Local(3)],
            }),
        ],
        &mut budget()?,
    )?;
    let steps = [
        derivative(
            &at(&handles, 2)?,
            &fixture.cas.admissible_region(
                &at(&handles, 2)?,
                &mut crate::testing::budgets::graph_budget()?,
            )?,
            Primitive::DifferentiateVariable,
            &at(&handles, 3)?,
            &at(&handles, 4)?,
            &[],
        ),
        derivative(
            &at(&handles, 2)?,
            &fixture.cas.admissible_region(
                &at(&handles, 2)?,
                &mut crate::testing::budgets::graph_budget()?,
            )?,
            Primitive::DifferentiateConstant,
            &at(&handles, 6)?,
            &at(&handles, 5)?,
            &[0],
        ),
    ];
    let before = fixture.cas.canonical_snapshot(&mut budget()?)?;
    let fault = fixture
        .cas
        .check_proof(&at(&handles, 2)?, &steps, &mut budget()?)
        .err()
        .ok_or("manufactured an unknown-function derivative")?;
    assert_eq!(fault.kind, FaultKind::Invalid(InvalidCode::Rule));
    assert_eq!(fixture.cas.canonical_snapshot(&mut budget()?)?, before);
    Ok(())
}

/// Reflexivity remains unregistered as a checker for square-free judgments: a complete
/// multiplicity certificate is required by the dedicated schema.
/// ´test:integration:square-free-checker-remains-unregistered´
#[test]
fn square_free_checker_remains_unregistered() -> TestResult {
    let mut fixture = Fixture::new()?;
    let mut step = equality(
        &fixture.context,
        &fixture.domain,
        Primitive::Reflexivity,
        &fixture.x,
        &fixture.x,
    );
    step.conclusion = Statement::SquareFree {
        input: fixture.x.clone(),
        output: fixture.x.clone(),
        domain: fixture.domain.clone(),
        variable: "x".into(),
        field: Field::Rational,
    };
    let before = fixture.cas.canonical_snapshot(&mut budget()?)?;
    let fault = fixture
        .cas
        .check_proof(&fixture.context, &[step], &mut budget()?)
        .err()
        .ok_or("accepted square-free judgment by reflexivity")?;
    assert_eq!(
        fault.kind,
        FaultKind::Invalid(InvalidCode::UnsupportedFragment)
    );
    assert_eq!(fixture.cas.canonical_snapshot(&mut budget()?)?, before);
    Ok(())
}

/// Scalar and native proof checks charge the same touched work in a padded store.
/// ´test:integration:proof-transaction-work-locality´
#[test]
fn proof_transaction_work_locality() -> TestResult {
    let (mut small, _, scalar) = cancellation()?;
    let (mut large, _, padded_scalar) = cancellation()?;
    let unrelated: Vec<_> = (0..256)
        .map(|index| Draft::Source {
            key: format!("unrelated-{index}"),
            text: "x".repeat(128),
        })
        .collect();
    large.cas.admit(&unrelated, &mut budget()?)?;
    let native = native_region_step(&small);
    let padded_native = native_region_step(&large);
    for (first, second) in [(scalar, padded_scalar), (native, padded_native)] {
        let mut baseline = budget()?;
        let mut padded = budget()?;
        let expected = small
            .cas
            .check_proof(&small.context, &[first], &mut baseline)?;
        let actual = large
            .cas
            .check_proof(&large.context, &[second], &mut padded)?;
        assert_eq!(baseline.usage(), padded.usage());
        assert_eq!(expected.is_discharged(), actual.is_discharged());
        assert_eq!(
            small.cas.export_witness(&expected, &mut budget()?)?,
            large.cas.export_witness(&actual, &mut budget()?)?
        );
    }
    Ok(())
}

/// Structural region reflexivity selects the native publisher without arithmetic dependencies.
fn native_region_step(fixture: &Fixture) -> nrz_cas::proof::ApplicationDraft {
    nrz_cas::proof::ApplicationDraft {
        context: fixture.context.clone(),
        rule: Primitive::RegionConstruct,
        conclusion: Statement::Subset {
            subset: fixture.domain.clone(),
            superset: fixture.domain.clone(),
        },
        premises: Vec::new(),
        substitutions: Vec::new(),
        certificate: nrz_cas::proof::Certificate::None,
    }
}

/// Exhaustion one work unit before completion cannot retain either proof publisher's prefix.
/// ´test:integration:proof-transaction-exact-work-boundary´
#[test]
fn proof_transaction_exact_work_boundary() -> TestResult {
    for native in [false, true] {
        let (mut control, _, scalar) = cancellation()?;
        let (mut fixture, _, other_scalar) = cancellation()?;
        let step = if native {
            native_region_step(&control)
        } else {
            scalar
        };
        let proposal = if native {
            native_region_step(&fixture)
        } else {
            other_scalar
        };
        let mut measured = budget()?;
        let expected = control
            .cas
            .check_proof(&control.context, &[step], &mut measured)?;
        let before = fixture.cas.canonical_snapshot(&mut budget()?)?;
        let counts = fixture.cas.counts();
        let mut short = Budget::new(Limits {
            work: measured
                .usage()
                .work
                .checked_sub(1)
                .ok_or("empty proof work")?,
            ..budget()?.limits().clone()
        })?;
        let fault = fixture
            .cas
            .check_proof(
                &fixture.context,
                std::slice::from_ref(&proposal),
                &mut short,
            )
            .err()
            .ok_or("accepted short proof budget")?;
        assert!(matches!(
            fault.kind,
            FaultKind::Exhausted {
                budget: BudgetKind::Work,
                ..
            }
        ));
        assert_eq!(fixture.cas.counts(), counts);
        assert_eq!(fixture.cas.canonical_snapshot(&mut budget()?)?, before);
        let mut exact = Budget::new(Limits {
            work: measured.usage().work,
            ..budget()?.limits().clone()
        })?;
        let actual = fixture
            .cas
            .check_proof(&fixture.context, &[proposal], &mut exact)?;
        assert_eq!(
            actual.proof().logical_id().kind,
            expected.proof().logical_id().kind
        );
        // The prepaid one-below refusal occurs before allocating a proof serial.
        assert_eq!(
            actual.proof().logical_id().serial,
            expected.proof().logical_id().serial
        );
        assert_eq!(
            fixture.cas.export_witness(&actual, &mut budget()?)?,
            control.cas.export_witness(&expected, &mut budget()?)?
        );
    }
    Ok(())
}

/// Substituting a checked guarded theorem reads only reached syntax, even in a padded store.
/// ´test:integration:substituted-proof-work-locality´
#[test]
fn substituted_proof_work_locality() -> TestResult {
    let (mut small, _, first) = cancellation()?;
    let (mut large, _, second) = cancellation()?;
    let original = substitution_steps(&mut small, first)?;
    let padded = substitution_steps(&mut large, second)?;
    let unrelated: Vec<_> = (0..256)
        .map(|index| Draft::Source {
            key: format!("substitution-padding-{index}"),
            text: "x".repeat(128),
        })
        .collect();
    large.cas.admit(&unrelated, &mut budget()?)?;
    let mut baseline = budget()?;
    let mut ledger = budget()?;
    let expected = small
        .cas
        .check_proof(&small.context, &original, &mut baseline)?;
    let actual = large
        .cas
        .check_proof(&large.context, &padded, &mut ledger)?;
    assert!(expected.is_discharged() && actual.is_discharged());
    assert_eq!(baseline.usage(), ledger.usage());
    assert_eq!(
        small.cas.export_witness(&expected, &mut budget()?)?,
        large.cas.export_witness(&actual, &mut budget()?)?
    );
    Ok(())
}

/// The nonzero replacement discharges the original cancellation guard through explicit substitution.
fn substitution_steps(
    fixture: &mut Fixture,
    first: nrz_cas::proof::ApplicationDraft,
) -> TestResult<[nrz_cas::proof::ApplicationDraft; 2]> {
    let quotient = fixture.term(Operator::Div, &[fixture.two.clone(), fixture.two.clone()])?;
    let mut second = equality(
        &fixture.context,
        &fixture.domain,
        Primitive::Substitute,
        &quotient,
        &fixture.one,
    );
    second.premises = vec![0];
    second.substitutions = vec![Substitution {
        key: "x".into(),
        replacement: fixture.two.clone(),
    }];
    Ok([first, second])
}

/// Two syntactically distinct regions form an exact constructor cover in the same context.
fn replay_cover(fixture: &mut Fixture) -> TestResult<Statement> {
    use nrz_cas::domain::{AmbientDomain, RegionDraft, RegionExpr};
    let header = fixture.cas.context_header(
        &fixture.context,
        &mut crate::testing::budgets::graph_budget()?,
    )?;
    let empty = crate::testing::builders::admit(
        &mut fixture.cas,
        Draft::Region(RegionDraft {
            header: Reference::Existing(header.clone()),
            scope: Vec::new(),
            ambient: AmbientDomain::Assignments,
            expression: RegionExpr::Empty,
        }),
        &mut budget()?,
    )?;
    let domain = crate::testing::builders::admit(
        &mut fixture.cas,
        Draft::Region(RegionDraft {
            header: Reference::Existing(header),
            scope: Vec::new(),
            ambient: AmbientDomain::Assignments,
            expression: RegionExpr::Union(vec![
                Reference::Existing(fixture.domain.clone()),
                Reference::Existing(empty.clone()),
            ]),
        }),
        &mut budget()?,
    )?;
    Ok(Statement::Cover {
        domain,
        members: vec![fixture.domain.clone(), empty],
    })
}

/// Portable comparison accepts a permuted cover but still rejects an omitted exact member.
/// ´test:integration:replay-preserves-unordered-cover-comparison´
#[test]
fn replay_preserves_unordered_cover_comparison() -> TestResult {
    let mut fixture = Fixture::new()?;
    let conclusion = replay_cover(&mut fixture)?;
    let step = nrz_cas::proof::ApplicationDraft {
        rule: Primitive::RegionConstruct,
        context: fixture.context.clone(),
        conclusion,
        premises: Vec::new(),
        substitutions: Vec::new(),
        certificate: nrz_cas::proof::Certificate::None,
    };
    let proof = fixture
        .cas
        .check_proof(&fixture.context, &[step], &mut budget()?)?;
    let bytes = fixture.cas.export_witness(&proof, &mut budget()?)?;
    let canonical = fixture.cas.inspect(&bytes, &mut budget()?)?;
    let mut expected = canonical.judgment().clone();
    let Statement::Cover { members, .. } = &mut expected.statement else {
        return Err("cover claim".into());
    };
    members.reverse();
    assert_ne!(&expected, canonical.judgment());
    let checked = fixture.cas.replay(&bytes, &expected, &mut budget()?)?;
    assert!(checked.is_discharged());
    assert_eq!(fixture.cas.export_witness(&checked, &mut budget()?)?, bytes);
    let Statement::Cover { members, .. } = &mut expected.statement else {
        return Err("cover claim".into());
    };
    members.pop().ok_or("cover member")?;
    let before = fixture.cas.counts();
    let fault = fixture
        .cas
        .replay(&bytes, &expected, &mut budget()?)
        .err()
        .ok_or("omitted cover member accepted")?;
    assert_eq!(
        fault.kind,
        FaultKind::Invalid(InvalidCode::EndpointMismatch)
    );
    assert_eq!(fixture.cas.counts(), before);
    Ok(())
}
