// SPDX-License-Identifier: AGPL-3.0-only
//! Typed structural record descriptions with symbolic, strictly semantic dependencies.

use crate::budget::{Budget, BudgetKind};
use crate::domain_model::{Layer, RegionExpr};
use crate::encoding::{self, Encoder};
use crate::error::{Fault, Location};
use crate::graph::{Cas, LogicalId, Vertex};
use crate::wire_build::{Entity, Record};
use crate::wire_read::invalid;

/// Measured record encoding location.
const AT: Location = Location::new("typed witness record");

/// Append a measured symbolic reference whose index is assigned only by canonical ordering.
fn reference(
    out: &mut Encoder<'_>,
    references: &mut Vec<(usize, Entity)>,
    value: Entity,
) -> Result<(), Fault> {
    references
        .try_reserve(1)
        .map_err(|_| Fault::allocation(AT))?;
    references.push((out.len(), value));
    crate::wire::index(0, out)
}

/// Append an ordinary semantic graph dependency.
fn object(
    out: &mut Encoder<'_>,
    references: &mut Vec<(usize, Entity)>,
    value: LogicalId,
) -> Result<(), Fault> {
    reference(out, references, Entity::Object(value))
}

/// Build one reachable record without admitting any new mathematics.
#[cfg(test)]
pub(crate) fn describe(cas: &Cas, value: &Entity, budget: &mut Budget) -> Result<Record, Fault> {
    describe_with_charge(cas, value, budget, true)
}

/// Candidate-only record description retains graph checks and checked byte sinks.
#[expect(
    clippy::too_many_lines,
    reason = "record description preserves one typed dispatch over existing kinds"
)]
pub(crate) fn describe_with_charge(
    cas: &Cas,
    value: &Entity,
    budget: &mut Budget,
    charge_work: bool,
) -> Result<Record, Fault> {
    if matches!(
        value,
        Entity::Local(_)
            | Entity::LocalStatement(_)
            | Entity::LocalPredicate(_)
            | Entity::LocalGuard(_)
            | Entity::LocalConclusion(_)
    ) {
        return describe_local(cas, value, budget, charge_work);
    }
    let series = series_entity(cas, value, budget)?;
    if series {
        return crate::series::portable::describe_with_charge(cas, value, budget, charge_work);
    }
    let application = match value {
        Entity::Object(id) if matches!(cas.state.node(*id, budget)?, Vertex::Proof(_)) => Some(
            crate::proof_view::application_with_charge(cas, *id, budget, charge_work)?,
        ),
        _ => None,
    };
    let selection_cover = selection_cover(value, budget, charge_work)?;
    let mut out = Encoder::witness(budget, AT);
    if !charge_work {
        out = out.for_discovery();
    }
    let mut record = Record {
        tag: 0,
        layer: Layer::Logic,
        space: None,
        payload: Vec::new(),
        rational_bits: 0,
        references: Vec::new(),
        sets: Vec::new(),
        row_sets: Vec::new(),
        rule: None,
    };
    if let Some(application) = application {
        record.tag = 11;
        record.layer = application.judgment.layer;
        record.space = application
            .judgment
            .space
            .as_ref()
            .map(|value| Entity::Object(value.logical_id()));
        record.rule = Some(application.rule);
        crate::wire::index(0, &mut out)?;
        reference(
            &mut out,
            &mut record.references,
            Entity::Statement(Box::new(application.judgment.clone())),
        )?;
        out.count(application.premises.len())?;
        for premise in application.premises {
            object(&mut out, &mut record.references, premise)?;
        }
        out.count(application.substitutions.len())?;
        for substitution in application.substitutions {
            out.name(&substitution.key)?;
            let id = cas.checked(&substitution.replacement, out.budget())?;
            object(&mut out, &mut record.references, id)?;
        }
        if let (
            crate::proof_model::Certificate::Region(certificate),
            crate::proof_model::Statement::Cover { members, .. },
        ) = (&application.certificate, &application.judgment.statement)
        {
            out.byte(1)?;
            out.count(certificate.cuts.len())?;
            for cut in &certificate.cuts {
                out.number(cut)?;
            }
            out.count(certificate.membership.len())?;
            let mut start = 0;
            for (index, row) in certificate.membership.iter().enumerate() {
                if index == 1 {
                    start = out.len();
                }
                out.count(row.len())?;
                for value in row {
                    out.byte(u8::from(*value))?;
                }
            }
            let width = certificate
                .membership
                .first()
                .ok_or_else(invalid)?
                .len()
                .checked_add(4)
                .ok_or_else(invalid)?;
            record.row_sets.push((
                start,
                width,
                members
                    .iter()
                    .map(|member| Entity::Object(member.logical_id()))
                    .collect(),
            ));
        } else {
            crate::statement::certificate(&application.certificate, &mut out, |handle, out| {
                let id = cas.checked(handle, out.budget())?;
                object(out, &mut record.references, id)
            })?;
        }
    } else {
        describe_entity(cas, value, selection_cover, &mut record, &mut out)?;
    }
    record.rational_bits = out.rational_bits();
    record.payload = out.finish();
    Ok(record)
}

/// Adapt graph-owned local cells to the existing canonical record vocabulary.
#[expect(
    clippy::too_many_lines,
    reason = "local record variants share the portable descriptor builder"
)]
fn describe_local(
    cas: &Cas,
    value: &Entity,
    budget: &mut Budget,
    charge_work: bool,
) -> Result<Record, Fault> {
    use crate::local_cell::CellContent;
    let mut out = Encoder::witness(budget, AT);
    if !charge_work {
        out = out.for_discovery();
    }
    let mut record = Record {
        tag: 0,
        layer: Layer::Logic,
        space: None,
        payload: Vec::new(),
        rational_bits: 0,
        references: Vec::new(),
        sets: Vec::new(),
        row_sets: Vec::new(),
        rule: None,
    };
    match value {
        Entity::Local(handle) => {
            let cell = cas.local_cell(handle)?;
            match &cell.content {
                CellContent::Expression {
                    operator,
                    sort,
                    operands,
                    ..
                } => {
                    record.tag = 3;
                    record.layer = Layer::Pointwise;
                    object(&mut out, &mut record.references, cell.header)?;
                    encoding::scope(&crate::model::Scope::new(), &mut out)?;
                    out.byte(u8::from(cell.ambient.is_some()))?;
                    if let Some(ambient) = cell.ambient {
                        object(&mut out, &mut record.references, ambient)?;
                    }
                    encoding::sort(sort, &mut out)?;
                    encoding::operator(operator, &mut out)?;
                    encoding::binding(None, &mut out)?;
                    out.count(operands.len())?;
                    for operand in operands {
                        reference(
                            &mut out,
                            &mut record.references,
                            Entity::Local(Box::new(operand.clone())),
                        )?;
                    }
                    out.byte(0)?;
                    out.byte(0)?;
                    out.count(0)?;
                }
                CellContent::Derivative {
                    premises, imported, ..
                } => {
                    if let Some(witness) = imported {
                        return describe_with_charge(
                            cas,
                            &Entity::Object(witness.proof().logical_id()),
                            out.budget(),
                            charge_work,
                        );
                    }
                    record.tag = 11;
                    record.layer = Layer::Pointwise;
                    // A zero-premise local step is the checked derivative of a literal.
                    let constant = premises.is_empty();
                    record.rule = Some(if constant {
                        crate::rule::Primitive::DifferentiateConstant
                    } else {
                        crate::rule::Primitive::ChainStep
                    });
                    crate::wire::index(0, &mut out)?;
                    reference(
                        &mut out,
                        &mut record.references,
                        Entity::LocalStatement(handle.clone()),
                    )?;
                    out.count(premises.len())?;
                    for premise in premises {
                        reference(
                            &mut out,
                            &mut record.references,
                            Entity::Local(Box::new(premise.clone())),
                        )?;
                    }
                    out.count(0)?;
                    let mut cells = Vec::new();
                    cells
                        .try_reserve_exact(premises.len())
                        .map_err(|_| Fault::allocation(AT))?;
                    cells.resize(
                        premises.len(),
                        crate::proof_model::ChainCell { row: 0, column: 0 },
                    );
                    let certificate = if constant {
                        crate::proof_model::Certificate::None
                    } else {
                        crate::proof_model::Certificate::ChainCells(cells)
                    };
                    crate::statement::certificate(&certificate, &mut out, |_handle, _out| {
                        Err(invalid())
                    })?;
                }
            }
        }
        Entity::LocalStatement(handle) => {
            let cell = cas.local_cell(handle)?;
            let CellContent::Derivative {
                function,
                derivative,
                coordinate,
                ..
            } = &cell.content
            else {
                return Err(invalid());
            };
            record.tag = 10;
            record.layer = Layer::Pointwise;
            let context = cas.checked(&handle.store, out.budget())?;
            object(&mut out, &mut record.references, context)?;
            out.byte(12)?;
            reference(
                &mut out,
                &mut record.references,
                Entity::Local(Box::new(function.clone())),
            )?;
            reference(
                &mut out,
                &mut record.references,
                Entity::Local(Box::new(derivative.clone())),
            )?;
            out.name(coordinate)?;
            let region = cas.state.context(context, out.budget())?.admissible;
            object(&mut out, &mut record.references, region)?;
        }
        Entity::LocalPredicate(guard) => {
            let term = cas.local_cell(&guard.term)?;
            record.tag = 7;
            object(&mut out, &mut record.references, term.header)?;
            encoding::scope(&crate::model::Scope::new(), &mut out)?;
            encoding::predicate(&guard.kind.predicate(), &mut out)?;
            out.count(1)?;
            reference(
                &mut out,
                &mut record.references,
                Entity::Local(Box::new(guard.term.clone())),
            )?;
        }
        Entity::LocalGuard(guard) => {
            record.tag = 9;
            record.layer = Layer::Pointwise;
            let home = cas.checked(&guard.home, out.budget())?;
            object(&mut out, &mut record.references, home)?;
            encoding::scope(&crate::model::Scope::new(), &mut out)?;
            let region = cas.checked(&guard.region, out.budget())?;
            object(&mut out, &mut record.references, region)?;
            reference(
                &mut out,
                &mut record.references,
                Entity::LocalPredicate(guard.clone()),
            )?;
        }
        Entity::LocalConclusion(value) => {
            record.tag = 12;
            record.layer = Layer::Pointwise;
            out.byte(1)?;
            reference(
                &mut out,
                &mut record.references,
                Entity::Local(Box::new(value.proof.clone())),
            )?;
            reference(
                &mut out,
                &mut record.references,
                Entity::LocalStatement(Box::new(value.proof.clone())),
            )?;
            out.count(value.residuals.len())?;
            let start = record.references.len();
            for guard in &value.residuals {
                let entity = match guard {
                    crate::local_cell::ExportGuard::Indexed(value) => {
                        Entity::Guard(Box::new(value.clone()))
                    }
                    crate::local_cell::ExportGuard::Local(value) => {
                        Entity::LocalGuard(Box::new(value.clone()))
                    }
                };
                reference(&mut out, &mut record.references, entity)?;
            }
            record.sets.push((start..record.references.len()).collect());
            out.count(value.hypotheses.len())?;
            for (context, slot) in &value.hypotheses {
                let context = cas.checked(context, out.budget())?;
                object(&mut out, &mut record.references, context)?;
                out.unsigned(u64::from(*slot))?;
            }
        }
        _ => return Err(invalid()),
    }
    record.rational_bits = out.rational_bits();
    record.payload = out.finish();
    Ok(record)
}

/// Identify finite-series records without changing ordinary application traversal.
fn series_entity(cas: &Cas, value: &Entity, budget: &mut Budget) -> Result<bool, Fault> {
    Ok(match value {
        Entity::SeriesStatement(_) | Entity::SeriesCertificate(_) => true,
        Entity::Object(id) => crate::series::portable::is_series(cas, *id, budget)?,
        Entity::Statement(value) => {
            matches!(value.statement, crate::proof_model::Statement::Series(_))
        }
        _ => false,
    })
}

/// A lattice selection cites the already retained complete cover proposition once.
fn selection_cover(
    entity: &Entity,
    budget: &mut Budget,
    charge_work: bool,
) -> Result<Option<crate::proof_model::Judgment>, Fault> {
    let Entity::Statement(judgment) = entity else {
        return Ok(None);
    };
    let (crate::proof_model::Statement::LatticeSelection(selection)
    | crate::proof_model::Statement::LatticeNearestSelection(selection)) = &judgment.statement
    else {
        return Ok(None);
    };
    let bytes = crate::lattice::cover::check::payload(&selection.cover, budget)?;
    budget.check(BudgetKind::StagedPayloadBytes, bytes, AT)?;
    if charge_work {
        budget.work(bytes, AT)?;
    }
    Ok(Some(crate::proof_model::Judgment {
        context: selection.cover.index.basis.context.clone(),
        layer: Layer::Logic,
        space: None,
        statement: crate::proof_model::Statement::LatticeCover(Box::new(selection.cover.clone())),
        residuals: Vec::new(),
    }))
}

/// Describe synthetic guarded, statement and conclusion records.
fn describe_entity(
    cas: &Cas,
    entity: &Entity,
    selection_cover: Option<crate::proof_model::Judgment>,
    record: &mut Record,
    out: &mut Encoder<'_>,
) -> Result<(), Fault> {
    match entity {
        Entity::SeriesStatement(_)
        | Entity::SeriesCertificate(_)
        | Entity::Local(_)
        | Entity::LocalStatement(_)
        | Entity::LocalPredicate(_)
        | Entity::LocalGuard(_)
        | Entity::LocalConclusion(_) => Err(invalid()),
        Entity::UnionRoot(value) => describe_union_root(value, record, out),
        Entity::UnionBridge(value) => describe_union_bridge(value, record, out),
        Entity::Object(id) => describe_object(cas, *id, record, out),
        Entity::Guard(value) => {
            record.tag = 9;
            record.layer = value.layer;
            record.space = value
                .space
                .as_ref()
                .map(|value| Entity::Object(value.logical_id()));
            let home = cas.checked(&value.home, out.budget())?;
            object(out, &mut record.references, home)?;
            encoding::scope(&value.scope, out)?;
            let region = cas.checked(&value.region, out.budget())?;
            object(out, &mut record.references, region)?;
            let predicate = cas.checked(&value.predicate, out.budget())?;
            object(out, &mut record.references, predicate)
        }
        Entity::Statement(value) => describe_statement(cas, value, selection_cover, record, out),
        Entity::Conclusion(value) => {
            let crate::wire_build::Conclusion {
                proof,
                judgment,
                hypotheses,
            } = value.as_ref();
            record.tag = 12;
            record.layer = judgment.layer;
            record.space = judgment
                .space
                .as_ref()
                .map(|value| Entity::Object(value.logical_id()));
            out.byte(u8::from(proof.is_some()))?;
            if let Some(proof) = proof {
                object(out, &mut record.references, *proof)?;
            }
            reference(
                out,
                &mut record.references,
                Entity::Statement(Box::new(judgment.clone())),
            )?;
            out.count(judgment.residuals.len())?;
            let start = record.references.len();
            for residual in &judgment.residuals {
                reference(
                    out,
                    &mut record.references,
                    Entity::Guard(Box::new(residual.clone())),
                )?;
            }
            record.sets.push((start..record.references.len()).collect());
            out.count(hypotheses.len())?;
            for hypothesis in hypotheses {
                let context = cas.checked(&hypothesis.context, out.budget())?;
                object(out, &mut record.references, context)?;
                out.unsigned(u64::from(hypothesis.slot))?;
            }
            Ok(())
        }
    }
}

/// Keep the complete ordered question in the same typed record as its source table.
fn describe_union_root(
    value: &crate::wire_build::UnionRootClosure,
    record: &mut Record,
    out: &mut Encoder<'_>,
) -> Result<(), Fault> {
    record.tag = 43;
    record.layer = Layer::Logic;
    object(
        out,
        &mut record.references,
        value.question.context.logical_id(),
    )?;
    for values in [
        &value.question.variables,
        &value.question.constraints,
        &value.question.predicates,
        &value.question.denominators,
        &value.question.queries,
    ] {
        out.count(values.len())?;
        for handle in values {
            object(out, &mut record.references, handle.logical_id())?;
        }
    }
    for optional in [&value.question.solve_problem, &value.question.solve_domain] {
        out.byte(u8::from(optional.is_some()))?;
        if let Some(handle) = optional {
            object(out, &mut record.references, handle.logical_id())?;
        }
    }
    out.count(value.scope.len())?;
    out.raw(&value.scope)?;
    out.count(value.bindings.len())?;
    out.raw(&value.bindings)?;
    out.count(value.children.len())?;
    for child in &value.children {
        object(out, &mut record.references, *child)?;
    }
    Ok(())
}

/// Keep path objects as typed edges of the pending bridge record.
fn describe_union_bridge(
    value: &crate::wire_build::UnionBridgeClosure,
    record: &mut Record,
    out: &mut Encoder<'_>,
) -> Result<(), Fault> {
    record.tag = 44;
    record.layer = Layer::Logic;
    reference(
        out,
        &mut record.references,
        Entity::UnionRoot(std::sync::Arc::clone(&value.root)),
    )?;
    out.count(value.child as usize)?;
    describe_union_bridge_claim(&value.claim, record, out)?;
    out.count(value.transcript.len())?;
    out.raw(&value.transcript)?;
    out.count(value.paths.len())?;
    for path in &value.paths {
        object(out, &mut record.references, *path)?;
    }
    Ok(())
}

/// Emit typed graph references for every attachment role and ordered association.
fn describe_union_bridge_claim(
    claim: &crate::wire_build::UnionBridgeClaim,
    record: &mut Record,
    out: &mut Encoder<'_>,
) -> Result<(), Fault> {
    for handle in [
        &claim.cell,
        &claim.future_time,
        &claim.coordinates.rate,
        &claim.coordinates.initial,
    ] {
        object(out, &mut record.references, handle.logical_id())?;
    }
    for optional in [&claim.coordinates.clock, &claim.coordinates.offset] {
        out.byte(u8::from(optional.is_some()))?;
        if let Some(handle) = optional {
            object(out, &mut record.references, handle.logical_id())?;
        }
    }
    out.count(claim.coordinates.observations.len())?;
    for observation in &claim.coordinates.observations {
        for optional in [&observation.time, &observation.error] {
            out.byte(u8::from(optional.is_some()))?;
            if let Some(handle) = optional {
                object(out, &mut record.references, handle.logical_id())?;
            }
        }
        object(out, &mut record.references, observation.turn.logical_id())?;
    }
    out.count(claim.roles.len())?;
    for role in &claim.roles {
        out.count(*role as usize)?;
    }
    out.count(claim.occurrences.len())?;
    for pair in &claim.occurrences {
        out.count(pair[0] as usize)?;
        out.count(pair[1] as usize)?;
    }
    out.count(claim.leaf_guards.len())?;
    for pair in &claim.leaf_guards {
        out.count(pair[0] as usize)?;
        out.count(pair[1] as usize)?;
    }
    out.count(claim.restrictions.len())?;
    for restriction in &claim.restrictions {
        out.count(restriction.source_position as usize)?;
        out.unsigned(restriction.source_version)?;
        out.count(restriction.initial_role as usize)?;
        out.count(restriction.declaration as usize)?;
        out.count(restriction.root[0] as usize)?;
        out.count(restriction.root[1] as usize)?;
        out.count(restriction.child_occurrence as usize)?;
    }
    out.count(claim.branch[0] as usize)?;
    out.count(claim.branch[1] as usize)?;
    out.number(&claim.start.base)?;
    out.number(&claim.start.pi)?;
    out.byte(claim.direction)
}

/// Selection references share the cover statement but confer no cover proof authority.
fn describe_statement(
    cas: &Cas,
    value: &crate::proof_model::Judgment,
    selection_cover: Option<crate::proof_model::Judgment>,
    record: &mut Record,
    out: &mut Encoder<'_>,
) -> Result<(), Fault> {
    use crate::proof_model::Statement;
    record.tag = 10;
    record.layer = value.layer;
    record.space = value
        .space
        .as_ref()
        .map(|value| Entity::Object(value.logical_id()));
    let context = cas.checked(&value.context, out.budget())?;
    object(out, &mut record.references, context)?;
    let start = record.references.len();
    if let Statement::LatticeSelection(selection) | Statement::LatticeNearestSelection(selection) =
        &value.statement
    {
        out.byte(
            if matches!(value.statement, Statement::LatticeNearestSelection(_)) {
                30
            } else {
                29
            },
        )?;
        reference(
            out,
            &mut record.references,
            Entity::Statement(Box::new(selection_cover.ok_or_else(invalid)?)),
        )?;
        let target = cas.checked(&selection.target, out.budget())?;
        object(out, &mut record.references, target)?;
        out.count(selection.values.len())?;
        for selected in &selection.values {
            let selected = cas.checked(selected, out.budget())?;
            object(out, &mut record.references, selected)?;
        }
    } else {
        crate::statement::encode(&value.statement, out, |value, out| {
            let id = cas.checked(value, out.budget())?;
            object(out, &mut record.references, id)
        })?;
    }
    if let Statement::Cover { members, .. } = &value.statement {
        record
            .sets
            .push((start.checked_add(1).ok_or_else(invalid)?..record.references.len()).collect());
        if members.len().checked_add(1).ok_or_else(invalid)?
            != record
                .references
                .len()
                .checked_sub(start)
                .ok_or_else(invalid)?
        {
            return Err(invalid());
        }
    }
    Ok(())
}

/// Describe headers, exact regions and immutable syntax dependencies.
fn describe_object(
    cas: &Cas,
    id: LogicalId,
    record: &mut Record,
    out: &mut Encoder<'_>,
) -> Result<(), Fault> {
    if matches!(cas.state.node(id, out.budget())?, Vertex::AnonymousLemma(_)) {
        return describe_checked_ray(cas, id, record, out);
    }
    match cas.state.node(id, out.budget())? {
        Vertex::Header(value) => describe_header(value, record, out)?,

        Vertex::Region(value) => describe_region(value, record, out)?,

        Vertex::Space(value) => {
            record.tag = 2;
            out.byte(0)?;
            object(out, &mut record.references, value.header)?;
            out.name(&value.coordinate)?;
            encoding::field(&value.field, out)?;
            object(out, &mut record.references, value.domain)?;
            out.name(&value.test_family)?;
        }
        Vertex::Expression(value) => {
            record.tag = 3;
            record.layer = value.layer;
            record.space = value.space.map(Entity::Object);
            object(out, &mut record.references, value.header)?;
            encoding::scope(&value.scope, out)?;
            out.byte(u8::from(value.ambient.is_some()))?;
            if let Some(ambient) = value.ambient {
                object(out, &mut record.references, ambient)?;
            }
            encoding::sort(&value.sort, out)?;
            encoding::operator(&value.operator, out)?;
            encoding::binding(value.binding.as_ref(), out)?;
            out.count(value.operands.len())?;
            for operand in &value.operands {
                object(out, &mut record.references, *operand)?;
            }
            attachment(value.attachment.as_ref(), record, out)?;
            out.byte(u8::from(value.domain.is_some()))?;
            if let Some(domain) = value.domain {
                object(out, &mut record.references, domain)?;
            }
            out.count(value.arms.len())?;
            let start = record.references.len();
            for arm in &value.arms {
                object(out, &mut record.references, *arm)?;
            }
            record.sets.push((start..record.references.len()).collect());
        }
        _ => return describe_remaining(cas, id, record, out),
    }
    Ok(())
}

/// Carry a checked future ray as a typed record with its exact original inputs.
fn describe_checked_ray(
    cas: &Cas,
    id: LogicalId,
    record: &mut Record,
    out: &mut Encoder<'_>,
) -> Result<(), Fault> {
    let handle = cas.handle(id);
    let (context, request, _, _) = cas.checked_future_ray_handle(&handle, out.budget())?;
    let original = crate::enclosure::lc_future_ray::request_scope(request, out.budget())?;
    let sources = crate::enclosure::lc_future_ray::certificate_scope(request, out.budget())?;
    let certificate = cas.checked_future_ray_certificate_handle(&handle, out.budget())?;
    let proposal = certificate.to_bytes(out.budget())?;
    record.tag = 42;
    record.layer = Layer::Logic;
    object(out, &mut record.references, context.logical_id())?;
    for bytes in [&original, &sources, &proposal] {
        out.count(bytes.len())?;
        out.raw(bytes)?;
    }
    Ok(())
}

/// Describe the remaining typed objects without hiding source order or context restrictions.
fn describe_remaining(
    cas: &Cas,
    id: LogicalId,
    record: &mut Record,
    out: &mut Encoder<'_>,
) -> Result<(), Fault> {
    match cas.state.node(id, out.budget())? {
        Vertex::Solve(value) => describe_solve(cas, value, record, out)?,
        Vertex::SeriesObject(value) => {
            record.tag = 38;
            value.encode(out, &mut |handle, out| {
                object(out, &mut record.references, handle.logical_id())
            })?;
        }
        Vertex::CaseArm(value) => {
            record.tag = 4;
            record.layer = Layer::Pointwise;
            object(out, &mut record.references, value.header)?;
            encoding::scope(&value.scope, out)?;
            object(out, &mut record.references, value.region)?;
            object(out, &mut record.references, value.value)?;
            encoding::sort(&value.sort, out)?;
            out.count(value.placements.len())?;
            for pair in &value.placements {
                object(out, &mut record.references, pair.operand)?;
                object(out, &mut record.references, pair.piece)?;
            }
        }
        Vertex::Boundary(value) => {
            record.tag = 5;
            object(out, &mut record.references, value.header)?;
            encoding::scope(&value.scope, out)?;
            ambient(&value.ambient, record, out)?;
            object(out, &mut record.references, value.location)?;
        }
        Vertex::SourceForm(value) => {
            record.tag = 6;
            record.layer = Layer::Pointwise;
            object(out, &mut record.references, value.header)?;
            encoding::scope(&value.scope, out)?;
            out.byte(crate::domain_encoding::source_kind(value.kind))?;
            object(out, &mut record.references, value.domain)?;
            out.count(value.clauses.len())?;
            for (selector, value) in &value.clauses {
                object(out, &mut record.references, *selector)?;
                object(out, &mut record.references, *value)?;
            }
            out.byte(u8::from(value.otherwise.is_some()))?;
            if let Some(otherwise) = value.otherwise {
                object(out, &mut record.references, otherwise)?;
            }
        }
        Vertex::Condition(value) => {
            record.tag = 7;
            object(out, &mut record.references, value.header)?;
            encoding::scope(&value.scope, out)?;
            encoding::predicate(&value.kind, out)?;
            out.count(value.arguments.len())?;
            for argument in &value.arguments {
                object(out, &mut record.references, *argument)?;
            }
        }
        Vertex::Context(value) => {
            record.tag = if value.introduction.is_some() { 37 } else { 8 };
            if let Some(introduction) = value.introduction {
                object(out, &mut record.references, introduction)?;
            }
            object(out, &mut record.references, value.header_id)?;
            out.byte(u8::from(value.parent.is_some()))?;
            if let Some(parent) = value.parent {
                object(out, &mut record.references, parent)?;
            }
            object(out, &mut record.references, value.admissible)?;
            out.byte(u8::from(value.restriction.is_some()))?;
            if let Some(restriction) = value.restriction {
                object(out, &mut record.references, restriction)?;
            }
            let frame = if value.parent.is_some() {
                &value.frame
            } else {
                &value.assumptions
            };
            out.count(frame.len())?;
            for (name, predicate) in frame {
                out.name(name)?;
                object(out, &mut record.references, *predicate)?;
            }
        }
        _ => return Err(invalid()),
    }
    Ok(())
}

/// Product coordinate identities are ordinary earlier wire dependencies.
fn ambient(
    value: &crate::domain_model::AmbientDomain,
    record: &mut Record,
    out: &mut Encoder<'_>,
) -> Result<(), Fault> {
    if let crate::domain_model::AmbientDomain::Product { coordinates } = value {
        out.byte(4)?;
        object(out, &mut record.references, coordinates.logical_id())
    } else {
        crate::domain_encoding::ambient(value, out)
    }
}

/// Every expression has an explicit attachment byte, including ordinary scalar leaves.
fn attachment(
    value: Option<&crate::graph::ExpressionAttachment>,
    record: &mut Record,
    out: &mut Encoder<'_>,
) -> Result<(), Fault> {
    match value {
        None => out.byte(0),
        Some(crate::graph::ExpressionAttachment::SelectedRoot(selection)) => {
            out.byte(1)?;
            object(out, &mut record.references, *selection)
        }
        Some(crate::graph::ExpressionAttachment::ExactCoefficient { value, map }) => {
            out.byte(2)?;
            object(out, &mut record.references, *value)?;
            object(out, &mut record.references, *map)
        }
    }
}

/// Encode the specified new graph schema and only its explicitly unordered families.
fn describe_solve(
    cas: &Cas,
    value: &crate::solving::SolveDraft<crate::graph::Handle>,
    record: &mut Record,
    out: &mut Encoder<'_>,
) -> Result<(), Fault> {
    use crate::solving::{SolutionBranchKind, SolveDraft};
    record.tag = value.record_tag();
    let start = record.references.len();
    value.encode(out, &mut |handle, out| {
        let id = cas.checked(handle, out.budget())?;
        object(out, &mut record.references, id)
    })?;
    let set_start = match value {
        SolveDraft::SolutionSet(_) => Some(start.checked_add(1).ok_or_else(invalid)?),
        SolveDraft::CoefficientMap(value) => Some(
            start
                .checked_add(3)
                .and_then(|n| n.checked_add(value.images.len()))
                .ok_or_else(invalid)?,
        ),
        SolveDraft::SolutionBranch(value)
            if matches!(value.kind, SolutionBranchKind::Finite { .. }) =>
        {
            Some(start.checked_add(3).ok_or_else(invalid)?)
        }
        _ => None,
    };
    if let Some(start) = set_start {
        record.sets.push((start..record.references.len()).collect());
    }
    Ok(())
}

/// Encode all exact header dependencies in the sole current record layout.
fn describe_header(
    value: &crate::domain_model::Header,
    record: &mut Record,
    out: &mut Encoder<'_>,
) -> Result<(), Fault> {
    record.tag = 0;
    out.byte(u8::from(value.parent.is_some()))?;
    if let Some(parent) = value.parent {
        object(out, &mut record.references, parent)?;
    }
    let mut environment = value.environment.environment().clone();
    if value.parent.is_some() {
        environment.declarations = value.declarations().to_vec();
    }
    encoding::environment(&environment, out)?;
    out.count(value.scalar_spaces.len())?;
    for space in &value.scalar_spaces {
        object(out, &mut record.references, *space)?;
    }
    out.count(value.spaces.len())?;
    for (key, space) in &value.spaces {
        out.name(key)?;
        object(out, &mut record.references, *space)?;
    }

    Ok(())
}

/// Encode all exact region dependencies in the sole current record layout.
fn describe_region(
    value: &crate::domain_model::Region,
    record: &mut Record,
    out: &mut Encoder<'_>,
) -> Result<(), Fault> {
    record.tag = 1;
    object(out, &mut record.references, value.header)?;
    encoding::scope(&value.scope, out)?;
    ambient(&value.ambient, record, out)?;
    let start = record.references.len();
    crate::domain_encoding::region(&value.expression, out, |id, out| {
        object(out, &mut record.references, *id)
    })?;
    if matches!(value.expression, RegionExpr::Meet(_) | RegionExpr::Union(_)) {
        record.sets.push((start..record.references.len()).collect());
    }
    out.byte(u8::from(value.lies_over.is_some()))?;
    if let Some(projection) = &value.lies_over {
        object(out, &mut record.references, projection.family)?;
        object(out, &mut record.references, projection.stratum)?;
    }

    Ok(())
}
