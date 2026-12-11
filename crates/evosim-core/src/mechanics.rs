//! Minimal deterministic transverse-bending response calculation.
//!
//! Converts a structure-specific share of an applied bending moment into
//! local outer-fibre stress using profile-pinned section modulus. This is not
//! a general-purpose physics engine and does not mutate organism state.

use crate::{
    environment::PatchMaterialPhase,
    identity::{EventId, OperationRequestId, SnapshotId},
    material::{MechanicalFailureMode, MechanicalFailureStrengthProperty},
    organism::{MaterialDefinitionReference, StructuralFunction, StructuralIntegrity, StructureKind},
    profile::ProfileMechanicalDamageYield,
    quantity::{BendingMomentNewtonMetre, BendingSectionModulusCubicMetre, MaterialQuantity, StressPascal},
    transformation::{
        RegionalStructureMaterialChange, TransformationAccountingLocation, TransformationAtpEffect,
        TransformationDefinition, TransformationInputDisposition, TransformationInputEffect,
        TransformationOutputEffect, TransformationOutputKind, TransformationProposal,
        TransformationProposalError, TransformationRegionalStructureEffect,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BendingStressError {
    InvalidLoadShare,
    NonPositiveSectionModulus,
    NonFiniteResult,
}

/// Which side of the bent body region is under the selected axial stress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BendingStressSide { Tensile, Compressive }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransverseBendingEventError {
    EmptyRegionId,
}

/// One discrete, deterministic mechanical disturbance request.
/// Magnitude and affected region are explicit inputs; no ambient abrasion,
/// random collision or continuous environmental damage is implied.
#[derive(Debug, Clone, PartialEq)]
pub struct TransverseBendingEvent {
    id: EventId,
    tick: u64,
    region_id: String,
    applied_moment: BendingMomentNewtonMetre,
    stress_side: BendingStressSide,
}

impl TransverseBendingEvent {
    pub fn new(
        id: EventId,
        tick: u64,
        region_id: impl Into<String>,
        applied_moment: BendingMomentNewtonMetre,
        stress_side: BendingStressSide,
    ) -> Result<Self, TransverseBendingEventError> {
        let region_id = region_id.into();
        if region_id.trim().is_empty() { return Err(TransverseBendingEventError::EmptyRegionId); }
        Ok(Self { id, tick, region_id, applied_moment, stress_side })
    }
    pub fn id(&self) -> &EventId { &self.id }
    pub const fn tick(&self) -> u64 { self.tick }
    pub fn region_id(&self) -> &str { &self.region_id }
    pub const fn applied_moment(&self) -> BendingMomentNewtonMetre { self.applied_moment }
    pub const fn stress_side(&self) -> BendingStressSide { self.stress_side }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrientedStructureBendingResponse {
    response: StructureBendingResponse,
    stress_side: BendingStressSide,
}
impl OrientedStructureBendingResponse {
    pub const fn response(&self) -> StructureBendingResponse { self.response }
    pub const fn stress_side(&self) -> BendingStressSide { self.stress_side }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MechanicalDamageError {
    MaterialReferenceMismatch,
    QuantityBasisMismatch,
    QuantityScalingFailed,
}

/// A requested proportional material deficit and the portion bounded by
/// available regional material. This is a damage proposal, not a state commit.
#[derive(Debug, Clone, PartialEq)]
pub struct LocalizedMechanicalDamageDeficit {
    structure_kind: crate::organism::StructureKind,
    material: MaterialDefinitionReference,
    region_id: String,
    excess_stress: StressPascal,
    requested_deficit: MaterialQuantity,
    bounded_deficit: MaterialQuantity,
}
impl LocalizedMechanicalDamageDeficit {
    pub const fn structure_kind(&self) -> crate::organism::StructureKind { self.structure_kind }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub fn region_id(&self) -> &str { &self.region_id }
    pub const fn excess_stress(&self) -> StressPascal { self.excess_stress }
    pub const fn requested_deficit(&self) -> MaterialQuantity { self.requested_deficit }
    pub const fn bounded_deficit(&self) -> MaterialQuantity { self.bounded_deficit }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureAssessmentError { FailureModeMismatch }

/// Comparison of a derived local stress with the exact profile-selected
/// material failure strength. Excess stress is retained in stress units and
/// is not itself converted into a material quantity or damage debit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MechanicalFailureAssessment {
    failure_mode: MechanicalFailureMode,
    applied_stress: StressPascal,
    failure_strength: StressPascal,
    excess_stress: StressPascal,
    exceeded: bool,
}
impl MechanicalFailureAssessment {
    pub const fn failure_mode(&self) -> MechanicalFailureMode { self.failure_mode }
    pub const fn applied_stress(&self) -> StressPascal { self.applied_stress }
    pub const fn failure_strength(&self) -> StressPascal { self.failure_strength }
    pub const fn excess_stress(&self) -> StressPascal { self.excess_stress }
    pub const fn exceeded(&self) -> bool { self.exceeded }
}

/// Compare stress only with a strength property for the matching failure mode.
/// Tensile and compressive values are not interchangeable.
pub fn assess_mechanical_failure(
    response: OrientedStructureBendingResponse,
    property: &MechanicalFailureStrengthProperty,
) -> Result<MechanicalFailureAssessment, FailureAssessmentError> {
    let mode = match response.stress_side() {
        BendingStressSide::Tensile => MechanicalFailureMode::Tensile,
        BendingStressSide::Compressive => MechanicalFailureMode::Compressive,
    };
    if property.failure_mode() != mode {
        return Err(FailureAssessmentError::FailureModeMismatch);
    }
    let applied_stress = response.response().outer_fibre_stress();
    let strength = property.strength();
    let exceeded = applied_stress.value() > strength.value();
    let excess_stress = StressPascal::new(if exceeded { applied_stress.value() - strength.value() } else { 0.0 })
        .expect("nonnegative finite stress difference");
    Ok(MechanicalFailureAssessment {
        failure_mode: mode, applied_stress, failure_strength: strength, excess_stress, exceeded,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructureBendingResponse {
    applied_moment: BendingMomentNewtonMetre,
    load_share: f64,
    local_moment: BendingMomentNewtonMetre,
    section_modulus: BendingSectionModulusCubicMetre,
    outer_fibre_stress: StressPascal,
}

impl StructureBendingResponse {
    pub const fn applied_moment(&self) -> BendingMomentNewtonMetre { self.applied_moment }
    pub const fn load_share(&self) -> f64 { self.load_share }
    pub const fn local_moment(&self) -> BendingMomentNewtonMetre { self.local_moment }
    pub const fn section_modulus(&self) -> BendingSectionModulusCubicMetre { self.section_modulus }
    pub const fn outer_fibre_stress(&self) -> StressPascal { self.outer_fibre_stress }
}

/// Stress = |M_local| / Z. Load share is explicit input; equal sharing is
/// never presumed. Tension/compression orientation is assigned by the event
/// contract, not by this magnitude-only calculation.
pub fn derive_structure_bending_response(
    applied_moment: BendingMomentNewtonMetre,
    load_share: f64,
    section_modulus: BendingSectionModulusCubicMetre,
) -> Result<StructureBendingResponse, BendingStressError> {
    if !load_share.is_finite() || !(0.0..=1.0).contains(&load_share) {
        return Err(BendingStressError::InvalidLoadShare);
    }
    if section_modulus.value() <= 0.0 {
        return Err(BendingStressError::NonPositiveSectionModulus);
    }
    let local_moment_value = applied_moment.value() * load_share;
    let stress_value = local_moment_value / section_modulus.value();
    if !local_moment_value.is_finite() || !stress_value.is_finite() {
        return Err(BendingStressError::NonFiniteResult);
    }
    Ok(StructureBendingResponse {
        applied_moment,
        load_share,
        local_moment: BendingMomentNewtonMetre::new(local_moment_value)
            .map_err(|_| BendingStressError::NonFiniteResult)?,
        section_modulus,
        outer_fibre_stress: StressPascal::new(stress_value)
            .map_err(|_| BendingStressError::NonFiniteResult)?,
    })
}

/// Derive the response for one exact structure/region load-share under an
/// explicit discrete event. Event orientation is carried through unchanged.
pub fn derive_event_structure_response(
    event: &TransverseBendingEvent,
    load_share: f64,
    section_modulus: BendingSectionModulusCubicMetre,
) -> Result<OrientedStructureBendingResponse, BendingStressError> {
    let response = derive_structure_bending_response(event.applied_moment(), load_share, section_modulus)?;
    Ok(OrientedStructureBendingResponse { response, stress_side: event.stress_side() })
}

/// Convert positive excess stress into a proportional material deficit
/// using the profile's evidence-backed reference pair. The result is capped
/// at the available quantity in the exact material/region. It never treats
/// pascals as a mass or molar debit.
pub fn derive_localized_mechanical_damage_deficit(
    assessment: MechanicalFailureAssessment,
    yield_property: &ProfileMechanicalDamageYield,
    structure_kind: crate::organism::StructureKind,
    region_id: &str,
    material: &MaterialDefinitionReference,
    available_material: MaterialQuantity,
) -> Result<LocalizedMechanicalDamageDeficit, MechanicalDamageError> {
    if yield_property.structure_kind() != structure_kind
        || yield_property.region_id() != region_id
        || yield_property.material() != material {
        return Err(MechanicalDamageError::MaterialReferenceMismatch);
    }
    let reference = yield_property.reference_deficit();
    if reference.basis() != available_material.basis() {
        return Err(MechanicalDamageError::QuantityBasisMismatch);
    }
    let scale = assessment.excess_stress().value() / yield_property.reference_excess_stress().value();
    let requested_deficit = reference.checked_scale_nonnegative(scale)
        .map_err(|_| MechanicalDamageError::QuantityScalingFailed)?;
    let bounded_deficit = min_material_quantity(requested_deficit, available_material)?;
    Ok(LocalizedMechanicalDamageDeficit {
        structure_kind, material: material.clone(), region_id: region_id.to_owned(),
        excess_stress: assessment.excess_stress(), requested_deficit, bounded_deficit,
    })
}

fn min_material_quantity(
    requested: MaterialQuantity,
    available: MaterialQuantity,
) -> Result<MaterialQuantity, MechanicalDamageError> {
    match (requested, available) {
        (MaterialQuantity::Amount(a), MaterialQuantity::Amount(b)) =>
            Ok(MaterialQuantity::Amount(if a.value() <= b.value() { a } else { b })),
        (MaterialQuantity::Mass(a), MaterialQuantity::Mass(b)) =>
            Ok(MaterialQuantity::Mass(if a.value() <= b.value() { a } else { b })),
        (MaterialQuantity::Count(a), MaterialQuantity::Count(b)) =>
            Ok(MaterialQuantity::Count(a.min(b))),
        _ => Err(MechanicalDamageError::QuantityBasisMismatch),
    }
}


/// Errors returned while adapting a calculated deficit to the shared
/// regional-structure transformation contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MechanicalDamageProposalError {
    UnsupportedStructureKind,
    UnsupportedPriorCondition,
    MissingAssembledMaterialInput,
    AmbiguousAssembledMaterialInput,
    MissingAqueousWasteOutput,
    AmbiguousAqueousWasteOutput,
    Proposal(TransformationProposalError),
}

impl From<TransformationProposalError> for MechanicalDamageProposalError {
    fn from(value: TransformationProposalError) -> Self {
        Self::Proposal(value)
    }
}

/// Adapt one calculated PG-region deficit into the ordinary typed operation
/// proposal. The exact profile-pinned definition supplies the material ports:
/// one required consumed AssembledStructure input and one required aqueous
/// Waste output for the same material version and quantity basis.
///
/// A zero deficit is a no-op. Internal assemblies are rejected until they
/// have authoritative regional material-allocation support. Degraded and
/// nonfunctional prior states are not silently reset.
#[allow(clippy::too_many_arguments)]
pub fn build_regional_mechanical_damage_proposal(
    deficit: &LocalizedMechanicalDamageDeficit,
    definition: &TransformationDefinition,
    request_id: OperationRequestId,
    snapshot_id: SnapshotId,
    structure_id: &str,
    aqueous_patch_owner_ref: &str,
    expected_integrity: StructuralIntegrity,
    expected_function: StructuralFunction,
) -> Result<Option<TransformationProposal>, MechanicalDamageProposalError> {
    if deficit.bounded_deficit().is_zero() {
        return Ok(None);
    }
    if deficit.structure_kind() != StructureKind::PeptidoglycanSacculus {
        return Err(MechanicalDamageProposalError::UnsupportedStructureKind);
    }
    if !matches!(
        (expected_integrity, expected_function),
        (StructuralIntegrity::Intact, StructuralFunction::Functional)
            | (StructuralIntegrity::Damaged, StructuralFunction::Impaired)
    ) {
        return Err(MechanicalDamageProposalError::UnsupportedPriorCondition);
    }

    let quantity = deficit.bounded_deficit();
    let material = deficit.material().clone();
    let matching_inputs: Vec<_> = definition.inputs().iter().filter(|port| {
        port.required()
            && port.location() == TransformationAccountingLocation::AssembledStructure
            && port.disposition() == TransformationInputDisposition::Consumed
            && port.material() == &material
            && port.quantity_basis() == quantity.basis()
    }).collect();
    let input_port = match matching_inputs.as_slice() {
        [] => return Err(MechanicalDamageProposalError::MissingAssembledMaterialInput),
        [port] => *port,
        _ => return Err(MechanicalDamageProposalError::AmbiguousAssembledMaterialInput),
    };

    let matching_outputs: Vec<_> = definition.outputs().iter().filter(|port| {
        port.required()
            && port.location() == TransformationAccountingLocation::EnvironmentalMaterialInPhase(
                PatchMaterialPhase::Aqueous,
            )
            && port.kind() == TransformationOutputKind::Waste
            && port.material() == &material
            && port.quantity_basis() == quantity.basis()
    }).collect();
    let output_port = match matching_outputs.as_slice() {
        [] => return Err(MechanicalDamageProposalError::MissingAqueousWasteOutput),
        [port] => *port,
        _ => return Err(MechanicalDamageProposalError::AmbiguousAqueousWasteOutput),
    };

    let region_owner_ref = format!("{}/{}", structure_id, deficit.region_id());
    let input = TransformationInputEffect::new(
        input_port.id(),
        region_owner_ref,
        material.clone(),
        quantity,
    )?;
    let output = TransformationOutputEffect::new(
        output_port.id(),
        aqueous_patch_owner_ref,
        material.clone(),
        quantity,
    )?;
    let regional_effect = TransformationRegionalStructureEffect::new(
        structure_id,
        deficit.region_id(),
        material.material_id().clone(),
        material.material_version(),
        quantity,
        RegionalStructureMaterialChange::Remove,
        expected_integrity,
        expected_function,
        StructuralIntegrity::Damaged,
        StructuralFunction::Impaired,
    )?;

    let proposal = TransformationProposal::new_with_port_effects(
        request_id,
        definition.id().clone(),
        definition.version(),
        snapshot_id,
        quantity,
        vec![input],
        vec![output],
        Vec::new(),
        TransformationAtpEffect::neutral(),
    )?
    .with_regional_structure_effects(vec![regional_effect]);

    Ok(Some(proposal))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        identity::{ProfileId, TransformationDefinitionId},
        quantity::MaterialQuantityBasis,
        transformation::{
            TransformationAccountingRule, TransformationAtpSpecification,
            TransformationFunctionalCategory, TransformationInputPort,
            TransformationKineticSpecification, TransformationOutputPort,
        },
    };


    fn damage_deficit(kind: StructureKind, quantity: MaterialQuantity) -> LocalizedMechanicalDamageDeficit {
        LocalizedMechanicalDamageDeficit {
            structure_kind: kind,
            material: MaterialDefinitionReference::new(
                crate::identity::MaterialDefinitionId::new("material:pg-test").unwrap(), 2,
            ).unwrap(),
            region_id: "surface:midpoint".to_owned(),
            excess_stress: StressPascal::new(2.0e6).unwrap(),
            requested_deficit: quantity,
            bounded_deficit: quantity,
        }
    }

    fn damage_definition(material: MaterialDefinitionReference, basis: MaterialQuantityBasis) -> TransformationDefinition {
        let input = TransformationInputPort::new(
            "pg-material-input",
            TransformationAccountingLocation::AssembledStructure,
            material.clone(),
            basis,
            true,
            TransformationInputDisposition::Consumed,
        ).unwrap();
        let output = TransformationOutputPort::new(
            "aqueous-waste-output",
            TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
            material,
            basis,
            true,
            TransformationOutputKind::Waste,
        ).unwrap();
        TransformationDefinition::new(
            TransformationDefinitionId::new("transformation:regional-damage").unwrap(),
            1,
            ProfileId::new("profile:m1-damage-test").unwrap(),
            TransformationFunctionalCategory::TurnoverRecyclingAndRepair,
            "localized mechanical damage",
            vec![input],
            vec![output],
            Vec::new(),
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap()
    }

    #[test]
    fn regional_damage_adapter_uses_exact_profile_ports_and_accounts_matching_aqueous_waste() {
        let quantity = MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(3.0e-18).unwrap());
        let deficit = damage_deficit(StructureKind::PeptidoglycanSacculus, quantity);
        let definition = damage_definition(deficit.material().clone(), quantity.basis());
        let proposal = build_regional_mechanical_damage_proposal(
            &deficit,
            &definition,
            crate::identity::OperationRequestId::new("request:damage-adapter").unwrap(),
            crate::identity::SnapshotId::new("snapshot:damage-adapter").unwrap(),
            "structure:pg",
            "patch:lake-1",
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap().unwrap();

        assert_eq!(proposal.extent(), quantity);
        assert_eq!(proposal.definition_id(), definition.id());
        assert_eq!(proposal.definition_version(), definition.version());
        assert_eq!(proposal.input_effects().len(), 1);
        assert_eq!(proposal.output_effects().len(), 1);
        assert_eq!(proposal.input_effects()[0].port_id(), "pg-material-input");
        assert_eq!(proposal.input_effects()[0].owner_ref(), "structure:pg/surface:midpoint");
        assert_eq!(proposal.input_effects()[0].material(), deficit.material());
        assert_eq!(proposal.input_effects()[0].quantity(), quantity);
        assert_eq!(proposal.output_effects()[0].port_id(), "aqueous-waste-output");
        assert_eq!(proposal.output_effects()[0].owner_ref(), "patch:lake-1");
        assert_eq!(proposal.output_effects()[0].material(), deficit.material());
        assert_eq!(proposal.output_effects()[0].quantity(), quantity);

        let effects = proposal.regional_structure_effects();
        assert_eq!(effects.len(), 1);
        assert_eq!(effects[0].structure_id(), "structure:pg");
        assert_eq!(effects[0].region_id(), "surface:midpoint");
        assert_eq!(effects[0].material_id(), deficit.material().material_id());
        assert_eq!(effects[0].material_version(), 2);
        assert_eq!(effects[0].quantity(), quantity);
        assert_eq!(effects[0].material_change(), RegionalStructureMaterialChange::Remove);
        assert_eq!(effects[0].expected_integrity(), StructuralIntegrity::Intact);
        assert_eq!(effects[0].expected_function(), StructuralFunction::Functional);
        assert_eq!(effects[0].next_integrity(), StructuralIntegrity::Damaged);
        assert_eq!(effects[0].next_function(), StructuralFunction::Impaired);
        assert!(proposal.atp_effect().is_neutral());
    }

    #[test]
    fn regional_damage_adapter_is_noop_for_zero_deficit() {
        let quantity = MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(0.0).unwrap());
        let deficit = damage_deficit(StructureKind::PeptidoglycanSacculus, quantity);
        let definition = damage_definition(deficit.material().clone(), quantity.basis());
        let result = build_regional_mechanical_damage_proposal(
            &deficit,
            &definition,
            crate::identity::OperationRequestId::new("request:damage-noop").unwrap(),
            crate::identity::SnapshotId::new("snapshot:damage-noop").unwrap(),
            "structure:pg",
            "patch:lake-1",
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn regional_damage_adapter_fails_closed_for_unsupported_structure_and_prior_condition() {
        let quantity = MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(1.0e-18).unwrap());
        let scaffold = damage_deficit(StructureKind::InternalAssembly, quantity);
        let scaffold_definition = damage_definition(scaffold.material().clone(), quantity.basis());
        assert_eq!(
            build_regional_mechanical_damage_proposal(
                &scaffold, &scaffold_definition,
                crate::identity::OperationRequestId::new("request:damage-scaffold-guard").unwrap(),
                crate::identity::SnapshotId::new("snapshot:damage-scaffold-guard").unwrap(),
                "structure:mreb", "patch:lake-1",
                StructuralIntegrity::Intact, StructuralFunction::Functional,
            ),
            Err(MechanicalDamageProposalError::UnsupportedStructureKind),
        );

        let pg = damage_deficit(StructureKind::PeptidoglycanSacculus, quantity);
        let pg_definition = damage_definition(pg.material().clone(), quantity.basis());
        assert_eq!(
            build_regional_mechanical_damage_proposal(
                &pg, &pg_definition,
                crate::identity::OperationRequestId::new("request:damage-condition-guard").unwrap(),
                crate::identity::SnapshotId::new("snapshot:damage-condition-guard").unwrap(),
                "structure:pg", "patch:lake-1",
                StructuralIntegrity::Degraded, StructuralFunction::Nonfunctional,
            ),
            Err(MechanicalDamageProposalError::UnsupportedPriorCondition),
        );
    }

    #[test]
    fn regional_damage_adapter_rejects_a_profile_definition_without_exact_aqueous_waste_port() {
        let quantity = MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(1.0e-18).unwrap());
        let deficit = damage_deficit(StructureKind::PeptidoglycanSacculus, quantity);
        let input = TransformationInputPort::new(
            "pg-material-input",
            TransformationAccountingLocation::AssembledStructure,
            deficit.material().clone(),
            quantity.basis(),
            true,
            TransformationInputDisposition::Consumed,
        ).unwrap();
        let wrong_output = TransformationOutputPort::new(
            "non-aqueous-output",
            TransformationAccountingLocation::EnvironmentalOutput,
            deficit.material().clone(),
            quantity.basis(),
            true,
            TransformationOutputKind::Waste,
        ).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("transformation:regional-damage-wrong-output").unwrap(),
            1,
            ProfileId::new("profile:m1-damage-test").unwrap(),
            TransformationFunctionalCategory::TurnoverRecyclingAndRepair,
            "invalid localized damage definition",
            vec![input], vec![wrong_output], Vec::new(),
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        assert_eq!(
            build_regional_mechanical_damage_proposal(
                &deficit, &definition,
                crate::identity::OperationRequestId::new("request:damage-port-guard").unwrap(),
                crate::identity::SnapshotId::new("snapshot:damage-port-guard").unwrap(),
                "structure:pg", "patch:lake-1",
                StructuralIntegrity::Intact, StructuralFunction::Functional,
            ),
            Err(MechanicalDamageProposalError::MissingAqueousWasteOutput),
        );
    }

    #[test]
    fn excess_stress_maps_proportionally_to_localized_deficit_and_caps_at_available_material() {
        let property = ProfileMechanicalDamageYield::new(
            crate::organism::StructureKind::PeptidoglycanSacculus,
            MaterialDefinitionReference::new(crate::identity::MaterialDefinitionId::new("material:pg").unwrap(), 1).unwrap(),
            "pg-midpoint", StressPascal::new(2.0e6).unwrap(),
            MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(4.0e-18).unwrap()),
            crate::material::FailureStrengthEvidenceClass::Estimated,
            vec!["source:analogue".to_owned()], "hydrated wall analogue",
            "proportional material-yield calibration from excess stress",
            vec!["calibration applies to this structure and region".to_owned()],
        ).unwrap();
        let assessment = MechanicalFailureAssessment {
            failure_mode: MechanicalFailureMode::Tensile,
            applied_stress: StressPascal::new(3.0e6).unwrap(),
            failure_strength: StressPascal::new(1.0e6).unwrap(),
            excess_stress: StressPascal::new(2.0e6).unwrap(),
            exceeded: true,
        };
        let material = property.material().clone();
        let result = derive_localized_mechanical_damage_deficit(
            assessment, &property, crate::organism::StructureKind::PeptidoglycanSacculus,
            "pg-midpoint", &material,
            MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(3.0e-18).unwrap()),
        ).unwrap();
        assert!((match result.requested_deficit() { MaterialQuantity::Amount(v) => v.value(), _ => 0.0 } - 4.0e-18).abs() < 1.0e-30);
        assert!((match result.bounded_deficit() { MaterialQuantity::Amount(v) => v.value(), _ => 0.0 } - 3.0e-18).abs() < 1.0e-30);
    }

    #[test]
    fn failure_assessment_uses_matching_mode_and_reports_excess_stress_only() {
        let event = TransverseBendingEvent::new(
            crate::identity::EventId::new("event:bend:failure-test").unwrap(),
            4, "pg-region", BendingMomentNewtonMetre::new(4.0e-15).unwrap(),
            BendingStressSide::Tensile,
        ).unwrap();
        let response = derive_event_structure_response(
            &event, 1.0, BendingSectionModulusCubicMetre::new(2.0e-21).unwrap(),
        ).unwrap();
        let property = MechanicalFailureStrengthProperty::new(
            crate::identity::MaterialDefinitionId::new("material:pg").unwrap(), 1,
            MechanicalFailureMode::Tensile, StressPascal::new(1.0e6).unwrap(),
            crate::material::FailureStrengthEvidenceClass::Inferred,
            vec!["source:test".to_owned()], "test analogue", "test transfer",
            vec!["test assumption".to_owned()],
            crate::material::FailureStrengthUncertainty::NotEstablished { rationale: "fixture".to_owned() },
        ).unwrap();
        let assessment = assess_mechanical_failure(response, &property).unwrap();
        assert!(assessment.exceeded());
        assert!((assessment.excess_stress().value() - 1.0e6).abs() < 1.0e-6);

        let compressive = MechanicalFailureStrengthProperty::new(
            crate::identity::MaterialDefinitionId::new("material:pg").unwrap(), 1,
            MechanicalFailureMode::Compressive, StressPascal::new(1.0e6).unwrap(),
            crate::material::FailureStrengthEvidenceClass::Direct,
            vec!["source:test".to_owned()], "test analogue", "direct",
            vec!["test assumption".to_owned()],
            crate::material::FailureStrengthUncertainty::NotEstablished { rationale: "fixture".to_owned() },
        ).unwrap();
        assert_eq!(assess_mechanical_failure(response, &compressive), Err(FailureAssessmentError::FailureModeMismatch));
    }

    #[test]
    fn discrete_event_pins_tick_region_moment_and_stress_side() {
        let event = TransverseBendingEvent::new(
            crate::identity::EventId::new("event:bend:1").unwrap(),
            12, "wall-midpoint", BendingMomentNewtonMetre::new(2.0e-15).unwrap(),
            BendingStressSide::Tensile,
        ).unwrap();
        assert_eq!(event.tick(), 12);
        assert_eq!(event.region_id(), "wall-midpoint");
        assert_eq!(event.stress_side(), BendingStressSide::Tensile);
        let response = derive_event_structure_response(
            &event, 0.6, BendingSectionModulusCubicMetre::new(2.0e-21).unwrap(),
        ).unwrap();
        assert_eq!(response.stress_side(), BendingStressSide::Tensile);
        assert!((response.response().outer_fibre_stress().value() - 6.0e5).abs() < 1.0e-6);
        assert_eq!(
            TransverseBendingEvent::new(
                crate::identity::EventId::new("event:bad").unwrap(), 0, " ",
                BendingMomentNewtonMetre::new(1.0).unwrap(), BendingStressSide::Compressive,
            ).unwrap_err(),
            TransverseBendingEventError::EmptyRegionId,
        );
    }

    #[test]
    fn derives_distinct_structure_stress_from_explicit_load_share_and_geometry() {
        let moment = BendingMomentNewtonMetre::new(4.0e-15).unwrap();
        let pg = derive_structure_bending_response(moment, 0.7, BendingSectionModulusCubicMetre::new(2.0e-21).unwrap()).unwrap();
        let scaffold = derive_structure_bending_response(moment, 0.3, BendingSectionModulusCubicMetre::new(1.0e-21).unwrap()).unwrap();
        assert!((pg.local_moment().value() - 2.8e-15).abs() < 1.0e-28);
        assert!((pg.outer_fibre_stress().value() - 1.4e6).abs() < 1.0e-6);
        assert!((scaffold.outer_fibre_stress().value() - 1.2e6).abs() < 1.0e-6);
        assert_ne!(pg.outer_fibre_stress(), scaffold.outer_fibre_stress());
    }

    #[test]
    fn rejects_invalid_load_share_and_zero_section_modulus() {
        let moment = BendingMomentNewtonMetre::new(1.0).unwrap();
        let section = BendingSectionModulusCubicMetre::new(1.0).unwrap();
        assert_eq!(derive_structure_bending_response(moment, 1.1, section), Err(BendingStressError::InvalidLoadShare));
        assert_eq!(derive_structure_bending_response(moment, 1.0, BendingSectionModulusCubicMetre::new(0.0).unwrap()), Err(BendingStressError::NonPositiveSectionModulus));
    }
}
