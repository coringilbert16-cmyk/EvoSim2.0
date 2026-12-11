//! Public SimulationState D1 integration regressions.
//!
//! This fixture composes production constructors and the real evaluator. It
//! deliberately enters the runtime through the public atomic commit boundary.

use crate::{
    d3::{D3GradientEnergyReserve, D3ProtonCoupledExportContract, D3ProtonElectrochemicalGradientState, D3ProtonGradientDirection, D3ProtonLactateRatio},
    capability::{
        CapabilityExpressionState, CapabilityInstanceState, evaluate_d1, CapabilityRealizerDefinition,
        CapabilitySubstrateReference, ChemicalActivityGradientState,
        CompartmentFreeSubstrateState, D1AcquisitionProposal, D1EvaluationContext,
        D1EvaluationStatus, EvidenceValue, PatchBoundExternalFreeSubstrate,
        SnapshotBoundInternalFreeSubstrate, SubstrateCompartment,
        TransportResponseLawReference,
    },
    configuration::{
        ConfigurationParameter, EnvironmentConfiguration, EnvironmentConfigurationMetadata,
        MaterialInventoryState, MaterialSourceClass, ParameterProvenance, ParameterStatus,
        PatchConditionField, PatchConditionMetadata, PatchMaterialInventoryMetadata,
        PatchMaterialInventoryMetadataInput, PatchPhaseVolumeField, PatchPhaseVolumeMetadata,
    },
    environment::{
        BoundaryCondition, EnvironmentalConditions, OrganismHeading, OrganismSpatialState,
        Patch, PatchCoordinate, PatchMaterialPhase, PatchPhaseVolumes,
        PhaseMaterialInventoryEntry, SpatialFootprint, World, WorldGeometry, WorldOrigin,
        WorldPosition,
    },
    identity::{
        CatalogVersionId, CapabilityId, ConfigurationId, ConfigurationVersionId,
        GenomeId, GenomeVersionId, MaterialDefinitionId, ModelVersionId, OperationExecutionId,
        OperationRequestId, OrganismId, ParameterId, PatchId, ProfileId, RunId, SchemaVersion,
        SnapshotId, StructureId, TransactionId, TransformationDefinitionId, WorldId,
    },
    material::{ChemicalComposition, ElementalStoichiometricAmount, MaterialCatalog, MaterialComposition, MaterialDefinition, MaterialInventoryEntry},
    operation_execution::OperationExecution,
    organism::{
        AcquiredMaterialContents, AcquiredMaterialInventory, AtpReserve,
        OrganismCytosolicSoluteInventory,
        BiologicalConditionState, CytosolicFreeSubstrateContents, CytosolicFreeSubstrateEntry,
        FunctionalMachineryClass, FunctionalMachineryContents, FunctionalRealizerCondition,
        FunctionalRealizerState, GenomeProfileBinding, HeritableInformationState,
        InformationIntegrity, InternalResourceType, MaterialDefinitionReference,
        OrganismConditionContents, OrganismConditionState, OrganismInformationContents,
        OrganismInformationState, OrganismMachineryState, OrganismMaterialState,
        OrganismProductInventory, OrganismProductInventoryContents, ProductInventoryCapacity,
        OrganismResourceState, OrganismStateAggregate, OrganismStructureContents,
        OrganismStructureState, PeptidoglycanCarrierContents, ResourcePoolContents,
        ResourcePoolState, StructureComposition, StructureKind, StructureState,
        StructuralFunction, StructuralIntegrity, OrganismCytosolState, OrganismLifecycleState,
    },
    profile::{CapabilityRequirement, ProfileCatalog, ProfileDefinition, TransformationRequirement},
    resolution::{CompositionEvidence, MixedResolutionPool},
    quantity::{
        AmountOfSubstanceMol, AreaSquareMetre, EnergyJoule, LengthMetre, MassKg, MaterialQuantity,
        MaterialQuantityBasis, PhValue, PressurePascal, TemperatureKelvin, VolumeCubicMetre,
    },
    request::{OperationRequest, OperationRequestOrigin, OperationRequestOutcome},
    transaction::{
        CommitScopeDomain, CommitScopeReference, StateChangeDomain, StateChangeReference,
        Transaction, VersionedState,
    },
    transformation::{
        TransformationAccountingLocation, TransformationAccountingRule, TransformationAtpEffect,
        TransformationAtpSpecification, TransformationDefinition, TransformationEngine,
        TransformationEvaluationContext, TransformationEvaluationOutcome, TransformationEvaluationReason,
        TransformationFunctionalCategory, TransformationInputDisposition, TransformationInputPort,
        TransformationKineticSpecification, TransformationMaterialTransfer, TransformationInputEffect,
        TransformationOutputEffect, TransformationOutputKind,
        RationalCoefficient, TransformationConstituentBalance, TransformationOutputPort,
        TransformationProposal, TransformationRuleResult, TransformationValidationStatus,
        TransformationPhaseVolumeCategory, TransformationPhaseVolumeDirection, TransformationPhaseVolumeEffect,
    },
    SimulationConfig, SimulationState,
};

const PROFILE: &str = "profile:d1-integration";
const CAPABILITY: &str = "capability:d1-passive-glucose";
const GLUCOSE: &str = "material:glucose";
const LACTATE: &str = "material:lactate-equivalent";
const L_GLUTAMATE: &str = "material:l-glutamate";
const L_GLUTAMINE: &str = "material:l-glutamine";
const D4_GLUTAMINE_TRANSFORMATION: &str = "mvs.glutamine.glnpq_atp_coupled_uptake";
const D_GLUTAMATE: &str = "material:d-glutamate";
const D4_GLUTAMATE_CAPABILITY: &str = "capability:d4-glnpq-glutamate-uptake";
const D4_GLUTAMATE_TRANSFORMATION: &str = "mvs.glutamate.glnpq_atp_coupled_uptake";
const D5_GLUTAMATE_CAPABILITY: &str = "capability:d5-glutamate-racemization";
const D5_GLUTAMATE_TRANSFORMATION: &str = "mvs.pg.l_glutamate_to_d_glutamate";
const L_ASPARTATE: &str = "material:l-aspartate";
const D_ASPARTATE: &str = "material:d-aspartate";
const D5_ASPARTATE_CAPABILITY: &str = "capability:d5-aspartate-racemization";
const D5_ASPARTATE_TRANSFORMATION: &str = "mvs.pg.l_aspartate_to_d_aspartate";
const R6_PRODUCT_CONVERSION: &str = "mvs.test.r6-to-product-conversion";
const PATCH: &str = "patch:d1-source";
const PATCH_2: &str = "patch:d1-destination";
const ORGANISM: &str = "organism:d1-founder";
const HOST: &str = "structure:d1-membrane";

type Parameters = Vec<ConfigurationParameter<()>>;
type TestState = SimulationState<Parameters>;

fn provenance(profile: &ProfileId, unit: &str, rationale: &str) -> ParameterProvenance {
    ParameterProvenance::new(unit, "BCC74 integration fixture", rationale, profile.clone())
        .expect("valid test provenance")
}

fn evidence<T>(
    profile: &ProfileId,
    unit: &str,
    status: ParameterStatus,
    value: T,
) -> EvidenceValue<T> {
    EvidenceValue::new(
        status,
        Some(value),
        provenance(profile, unit, "explicit test-only evidence"),
        profile,
    )
    .expect("valid evidence")
}

fn inventory(id: &str, quantity: MaterialQuantity) -> MaterialInventoryEntry {
    MaterialInventoryEntry::new(MaterialDefinitionId::new(id).unwrap(), 1, quantity).unwrap()
}

fn d1_definition(profile: &ProfileId) -> CapabilityRealizerDefinition {
    CapabilityRealizerDefinition::new(
        CapabilityId::new(CAPABILITY).unwrap(),
        1,
        profile.clone(),
        FunctionalMachineryClass::Fm02GlucoseAcquisition,
        EvidenceValue::new(
            ParameterStatus::Approved,
            Some(vec![CapabilitySubstrateReference::new(
                MaterialDefinitionId::new(GLUCOSE).unwrap(),
                1,
            ).unwrap()]),
            provenance(profile, "material identity/version", "accepted glucose substrate"),
            profile,
        ).unwrap(),
        EvidenceValue::new(
            ParameterStatus::Approved,
            Some(TransportResponseLawReference::new(
                "law:passive-facilitated-glucose",
                1,
                "profile-configured passive glucose transport",
            ).unwrap()),
            provenance(profile, "law reference", "versioned D1 response-law reference"),
            profile,
        ).unwrap(),
    ).unwrap()
}


fn d1_transformation_definition(profile: &ProfileId) -> TransformationDefinition {
    let glucose = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(GLUCOSE).unwrap(), 1,
    ).unwrap();
    TransformationDefinition::new(
        TransformationDefinitionId::new("mvs.glucose.selective_passive_uptake").unwrap(),
        1,
        profile.clone(),
        TransformationFunctionalCategory::AcquisitionAndRelease,
        "Move compatible environmental glucose into R6 without chemical conversion.",
        vec![TransformationInputPort::new(
            "environment-glucose",
            TransformationAccountingLocation::EnvironmentalMaterial,
            glucose.clone(),
            MaterialQuantityBasis::AmountOfSubstance,
            true,
            TransformationInputDisposition::Transferred,
        ).unwrap()],
        vec![TransformationOutputPort::new(
            "r6-glucose",
            TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
            glucose,
            MaterialQuantityBasis::AmountOfSubstance,
            true,
            TransformationOutputKind::TransferredMaterial,
        ).unwrap()],
        vec![(CapabilityId::new(CAPABILITY).unwrap(), 1)],
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::IdentityPreservingTransfer,
        TransformationAtpSpecification::Neutral,
    ).unwrap()
}

fn r6_product_conversion_definition(profile: &ProfileId) -> TransformationDefinition {
    let glucose = MaterialDefinitionReference::new(MaterialDefinitionId::new(GLUCOSE).unwrap(), 1).unwrap();
    let lactate = MaterialDefinitionReference::new(MaterialDefinitionId::new(LACTATE).unwrap(), 1).unwrap();
    TransformationDefinition::new(
        TransformationDefinitionId::new(R6_PRODUCT_CONVERSION).unwrap(),
        1,
        profile.clone(),
        TransformationFunctionalCategory::BreakdownAndConversion,
        "Test-only stoichiometric conversion from R6 glucose-equivalent to product inventory.",
        vec![TransformationInputPort::new(
            "r6-glucose",
            TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
            glucose,
            MaterialQuantityBasis::AmountOfSubstance,
            true,
            TransformationInputDisposition::Consumed,
        ).unwrap()],
        vec![TransformationOutputPort::new(
            "lactate-product",
            TransformationAccountingLocation::OrganismProductInventory,
            lactate,
            MaterialQuantityBasis::AmountOfSubstance,
            true,
            TransformationOutputKind::Product,
        ).unwrap().with_stoichiometric_coefficient(RationalCoefficient::new(2, 1).unwrap()).unwrap()],
        Vec::new(),
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::ConstituentBalancedConversion,
        TransformationAtpSpecification::PerExtent {
            consumed: RationalCoefficient::new(0, 1).unwrap(),
            produced: RationalCoefficient::new(2, 1).unwrap(),
        },
    ).unwrap()
}

fn generic_multi_port_acquisition_definition(profile: &ProfileId) -> TransformationDefinition {
    let lactate = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1,
    ).unwrap();
    TransformationDefinition::new(
        TransformationDefinitionId::new("mvs.test.multi_port_acquisition").unwrap(),
        1,
        profile.clone(),
        TransformationFunctionalCategory::AcquisitionAndRelease,
        "Test-only two-input/two-output transfer using independently identified ports.",
        vec![
            TransformationInputPort::new(
                "lactate-source-a", TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
                lactate.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
                TransformationInputDisposition::Consumed,
            ).unwrap(),
            TransformationInputPort::new(
                "lactate-source-b", TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
                lactate.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
                TransformationInputDisposition::Consumed,
            ).unwrap(),
        ],
        vec![
            TransformationOutputPort::new(
                "lactate-acquired-a", TransformationAccountingLocation::OrganismAcquiredMaterial,
                lactate.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
                TransformationOutputKind::TransferredMaterial,
            ).unwrap(),
            TransformationOutputPort::new(
                "lactate-acquired-b", TransformationAccountingLocation::OrganismAcquiredMaterial,
                lactate, MaterialQuantityBasis::AmountOfSubstance, true,
                TransformationOutputKind::TransferredMaterial,
            ).unwrap(),
        ],
        Vec::new(),
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::ConstituentBalancedConversion,
        TransformationAtpSpecification::Neutral,
    ).unwrap()
}

fn generic_product_to_environment_phase_definition(profile: &ProfileId) -> TransformationDefinition {
    let lactate = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1,
    ).unwrap();
    TransformationDefinition::new(
        TransformationDefinitionId::new("mvs.test.product_to_environment_phase").unwrap(),
        1,
        profile.clone(),
        TransformationFunctionalCategory::AcquisitionAndRelease,
        "Test-only identity-preserving release from product inventory into an explicitly declared environmental phase.",
        vec![TransformationInputPort::new(
            "product-source",
            TransformationAccountingLocation::OrganismProductInventory,
            lactate.clone(),
            MaterialQuantityBasis::AmountOfSubstance,
            true,
            TransformationInputDisposition::Transferred,
        ).unwrap()],
        vec![TransformationOutputPort::new(
            "environmental-output",
            TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
            lactate,
            MaterialQuantityBasis::AmountOfSubstance,
            true,
            TransformationOutputKind::TransferredMaterial,
        ).unwrap()],
        Vec::new(),
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::IdentityPreservingTransfer,
        TransformationAtpSpecification::Neutral,
    ).unwrap()
}

fn generic_product_to_two_environment_phases_definition(profile: &ProfileId) -> TransformationDefinition {
    let lactate = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1,
    ).unwrap();
    TransformationDefinition::new(
        TransformationDefinitionId::new("mvs.test.product_to_two_environment_phases").unwrap(),
        1,
        profile.clone(),
        TransformationFunctionalCategory::AcquisitionAndRelease,
        "Test-only transfer split across two explicitly named environmental patch owners.",
        vec![
            TransformationInputPort::new(
                "product-source-a",
                TransformationAccountingLocation::OrganismProductInventory,
                lactate.clone(),
                MaterialQuantityBasis::AmountOfSubstance,
                true,
                TransformationInputDisposition::Consumed,
            ).unwrap(),
            TransformationInputPort::new(
                "product-source-b",
                TransformationAccountingLocation::OrganismProductInventory,
                lactate.clone(),
                MaterialQuantityBasis::AmountOfSubstance,
                true,
                TransformationInputDisposition::Consumed,
            ).unwrap(),
        ],
        vec![
            TransformationOutputPort::new(
                "environmental-output-a",
                TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
                lactate.clone(),
                MaterialQuantityBasis::AmountOfSubstance,
                true,
                TransformationOutputKind::Product,
            ).unwrap(),
            TransformationOutputPort::new(
                "environmental-output-b",
                TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
                lactate,
                MaterialQuantityBasis::AmountOfSubstance,
                true,
                TransformationOutputKind::Coproduct,
            ).unwrap(),
        ],
        Vec::new(),
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::ConstituentBalancedConversion,
        TransformationAtpSpecification::Neutral,
    ).unwrap()
}

fn d4_glutamate_capability_definition(profile: &ProfileId) -> CapabilityRealizerDefinition {
    CapabilityRealizerDefinition::new(
        CapabilityId::new(D4_GLUTAMATE_CAPABILITY).unwrap(),
        1,
        profile.clone(),
        FunctionalMachineryClass::Fm05DefinedSourceAcquisition,
        evidence(
            profile, "material identity/version", ParameterStatus::Approved,
            vec![
                CapabilitySubstrateReference::new(MaterialDefinitionId::new(L_GLUTAMATE).unwrap(), 1).unwrap(),
                CapabilitySubstrateReference::new(MaterialDefinitionId::new(L_GLUTAMINE).unwrap(), 1).unwrap(),
            ],
        ),
        evidence(
            profile, "law reference", ParameterStatus::Approved,
            TransportResponseLawReference::new(
                "law:glnpq-l-glutamate-uptake", 1,
                "ATP-coupled GlnPQ-like L-glutamate uptake",
            ).unwrap(),
        ),
    ).unwrap()
}

fn d4_glutamate_uptake_definition(profile: &ProfileId) -> TransformationDefinition {
    let l_glutamate = MaterialDefinitionReference::new(MaterialDefinitionId::new(L_GLUTAMATE).unwrap(), 1).unwrap();
    TransformationDefinition::new(
        TransformationDefinitionId::new(D4_GLUTAMATE_TRANSFORMATION).unwrap(),
        1,
        profile.clone(),
        TransformationFunctionalCategory::AcquisitionAndRelease,
        "Acquire exact aqueous L-glutamate into the R2 amino-acid building-block pool while preserving any unresolved pool remainder.",
        vec![TransformationInputPort::new(
            "environment-l-glutamate", TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
            l_glutamate.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationInputDisposition::Transferred,
        ).unwrap()],
        vec![TransformationOutputPort::new(
            "r2-l-glutamate", TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::AminoAcidBuildingBlocks),
            l_glutamate, MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationOutputKind::TransferredMaterial,
        ).unwrap()],
        vec![(CapabilityId::new(D4_GLUTAMATE_CAPABILITY).unwrap(), 1)],
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::IdentityPreservingTransfer,
        TransformationAtpSpecification::PerExtent {
            consumed: RationalCoefficient::new(1, 10).unwrap(),
            produced: RationalCoefficient::new(0, 1).unwrap(),
        },
    ).unwrap()
}

fn d4_glutamine_uptake_definition(profile: &ProfileId) -> TransformationDefinition {
    let l_glutamine = MaterialDefinitionReference::new(MaterialDefinitionId::new(L_GLUTAMINE).unwrap(), 1).unwrap();
    TransformationDefinition::new(
        TransformationDefinitionId::new(D4_GLUTAMINE_TRANSFORMATION).unwrap(),
        1,
        profile.clone(),
        TransformationFunctionalCategory::AcquisitionAndRelease,
        "Acquire exact aqueous L-glutamine into the R2 amino-acid building-block pool while preserving any unresolved pool remainder.",
        vec![TransformationInputPort::new(
            "environment-l-glutamine", TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
            l_glutamine.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationInputDisposition::Transferred,
        ).unwrap()],
        vec![TransformationOutputPort::new(
            "r2-l-glutamine", TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::AminoAcidBuildingBlocks),
            l_glutamine, MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationOutputKind::TransferredMaterial,
        ).unwrap()],
        vec![(CapabilityId::new(D4_GLUTAMATE_CAPABILITY).unwrap(), 1)],
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::IdentityPreservingTransfer,
        TransformationAtpSpecification::PerExtent {
            consumed: RationalCoefficient::new(1, 10).unwrap(),
            produced: RationalCoefficient::new(0, 1).unwrap(),
        },
    ).unwrap()
}

fn d5_glutamate_capability_definition(profile: &ProfileId) -> CapabilityRealizerDefinition {
    CapabilityRealizerDefinition::new(
        CapabilityId::new(D5_GLUTAMATE_CAPABILITY).unwrap(),
        1,
        profile.clone(),
        FunctionalMachineryClass::Fm06ConstituentProcessing,
        evidence(
            profile, "material identity/version", ParameterStatus::Approved,
            vec![CapabilitySubstrateReference::new(MaterialDefinitionId::new(L_GLUTAMATE).unwrap(), 1).unwrap()],
        ),
        evidence(
            profile, "law reference", ParameterStatus::Approved,
            TransportResponseLawReference::new(
                "law:murI-glutamate-racemization", 1,
                "cofactor-independent L-glutamate to D-glutamate racemization",
            ).unwrap(),
        ),
    ).unwrap()
}

fn d5_glutamate_transformation_definition(profile: &ProfileId) -> TransformationDefinition {
    let l_glutamate = MaterialDefinitionReference::new(MaterialDefinitionId::new(L_GLUTAMATE).unwrap(), 1).unwrap();
    let d_glutamate = MaterialDefinitionReference::new(MaterialDefinitionId::new(D_GLUTAMATE).unwrap(), 1).unwrap();
    TransformationDefinition::new(
        TransformationDefinitionId::new(D5_GLUTAMATE_TRANSFORMATION).unwrap(),
        1,
        profile.clone(),
        TransformationFunctionalCategory::BreakdownAndConversion,
        "Convert identified L-glutamate within the mixed-resolution R2 amino-acid pool to its D-form precursor.",
        vec![TransformationInputPort::new(
            "l-glutamate-in", TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::AminoAcidBuildingBlocks),
            l_glutamate, MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationInputDisposition::Consumed,
        ).unwrap()],
        vec![TransformationOutputPort::new(
            "d-glutamate-out",
            TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::AminoAcidBuildingBlocks),
            d_glutamate, MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationOutputKind::Intermediate,
        ).unwrap()],
        vec![(CapabilityId::new(D5_GLUTAMATE_CAPABILITY).unwrap(), 1)],
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::ConstituentBalancedConversion,
        TransformationAtpSpecification::Neutral,
    ).unwrap()
}

fn d5_aspartate_capability_definition(profile: &ProfileId) -> CapabilityRealizerDefinition {
    CapabilityRealizerDefinition::new(
        CapabilityId::new(D5_ASPARTATE_CAPABILITY).unwrap(),
        1,
        profile.clone(),
        FunctionalMachineryClass::Fm06ConstituentProcessing,
        evidence(
            profile, "material identity/version", ParameterStatus::Approved,
            vec![CapabilitySubstrateReference::new(MaterialDefinitionId::new(L_ASPARTATE).unwrap(), 1).unwrap()],
        ),
        evidence(
            profile, "law reference", ParameterStatus::Approved,
            TransportResponseLawReference::new(
                "law:racD-l-aspartate-racemization", 1,
                "cofactor-independent L-aspartate to D-aspartate racemization",
            ).unwrap(),
        ),
    ).unwrap()
}

fn d5_aspartate_transformation_definition(profile: &ProfileId) -> TransformationDefinition {
    let l_aspartate = MaterialDefinitionReference::new(MaterialDefinitionId::new(L_ASPARTATE).unwrap(), 1).unwrap();
    let d_aspartate = MaterialDefinitionReference::new(MaterialDefinitionId::new(D_ASPARTATE).unwrap(), 1).unwrap();
    TransformationDefinition::new(
        TransformationDefinitionId::new(D5_ASPARTATE_TRANSFORMATION).unwrap(),
        1,
        profile.clone(),
        TransformationFunctionalCategory::BreakdownAndConversion,
        "Convert identified L-aspartate within mixed R2 to D-aspartate in a profile-scoped racemization fixture. This product is not treated as meso-diaminopimelate or as a universal peptidoglycan precursor.",
        vec![TransformationInputPort::new(
            "l-aspartate-in", TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::AminoAcidBuildingBlocks),
            l_aspartate, MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationInputDisposition::Consumed,
        ).unwrap()],
        vec![TransformationOutputPort::new(
            "d-aspartate-out", TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::AminoAcidBuildingBlocks),
            d_aspartate, MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationOutputKind::Intermediate,
        ).unwrap()],
        vec![(CapabilityId::new(D5_ASPARTATE_CAPABILITY).unwrap(), 1)],
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::ConstituentBalancedConversion,
        TransformationAtpSpecification::Neutral,
    ).unwrap()
}

fn generic_environment_to_acquired_identity_with_atp(
    profile: &ProfileId,
) -> TransformationDefinition {
    let material = MaterialDefinitionReference::new(MaterialDefinitionId::new(LACTATE).unwrap(), 1).unwrap();
    TransformationDefinition::new(
        TransformationDefinitionId::new("mvs.test.environment_to_acquired_identity_atp").unwrap(),
        1,
        profile.clone(),
        TransformationFunctionalCategory::AcquisitionAndRelease,
        "Test-only identity-preserving environmental uptake with an explicit ATP debit.",
        vec![TransformationInputPort::new(
            "environment-source",
            TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
            material.clone(),
            MaterialQuantityBasis::AmountOfSubstance,
            true,
            TransformationInputDisposition::Transferred,
        ).unwrap()],
        vec![TransformationOutputPort::new(
            "acquired-destination",
            TransformationAccountingLocation::OrganismAcquiredMaterial,
            material,
            MaterialQuantityBasis::AmountOfSubstance,
            true,
            TransformationOutputKind::TransferredMaterial,
        ).unwrap()],
        Vec::new(),
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::IdentityPreservingTransfer,
        TransformationAtpSpecification::PerExtent {
            consumed: RationalCoefficient::new(1, 10).unwrap(),
            produced: RationalCoefficient::new(0, 1).unwrap(),
        },
    ).unwrap()
}

fn generic_environment_to_acquired_definition(profile: &ProfileId) -> TransformationDefinition {
    let lactate = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1,
    ).unwrap();
    TransformationDefinition::new(
        TransformationDefinitionId::new("mvs.test.environment_to_acquired").unwrap(),
        1,
        profile.clone(),
        TransformationFunctionalCategory::AcquisitionAndRelease,
        "Test-only identity-preserving transfer from a patch into acquired material.",
        vec![TransformationInputPort::new(
            "environment-source",
            TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
            lactate.clone(),
            MaterialQuantityBasis::AmountOfSubstance,
            true,
            TransformationInputDisposition::Transferred,
        ).unwrap()],
        vec![TransformationOutputPort::new(
            "acquired-destination",
            TransformationAccountingLocation::OrganismAcquiredMaterial,
            lactate,
            MaterialQuantityBasis::AmountOfSubstance,
            true,
            TransformationOutputKind::TransferredMaterial,
        ).unwrap()],
        Vec::new(),
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::IdentityPreservingTransfer,
        TransformationAtpSpecification::Neutral,
    ).unwrap()
}

fn generic_environment_to_acquired_definition_with_atp(
    profile: &ProfileId,
    id: &str,
    atp: TransformationAtpSpecification,
) -> TransformationDefinition {
    let lactate = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1,
    ).unwrap();
    let product = MaterialDefinitionReference::new(
        MaterialDefinitionId::new("material:generic-atp-product").unwrap(), 1,
    ).unwrap();
    TransformationDefinition::new(
        TransformationDefinitionId::new(id).unwrap(),
        1,
        profile.clone(),
        TransformationFunctionalCategory::BreakdownAndConversion,
        "Test-only constituent-balanced conversion used to verify explicit ATP ownership.",
        vec![TransformationInputPort::new(
            "environment-source",
            TransformationAccountingLocation::EnvironmentalMaterial,
            lactate,
            MaterialQuantityBasis::AmountOfSubstance,
            true,
            TransformationInputDisposition::Consumed,
        ).unwrap()],
        vec![TransformationOutputPort::new(
            "acquired-destination",
            TransformationAccountingLocation::OrganismAcquiredMaterial,
            product,
            MaterialQuantityBasis::AmountOfSubstance,
            true,
            TransformationOutputKind::Product,
        ).unwrap()],
        Vec::new(),
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::ConstituentBalancedConversion,
        atp,
    ).unwrap()
}

fn material_catalog() -> MaterialCatalog {
    // These formulae are a synthetic conservation-test fixture for the
    // abstract glucose/lactate-equivalent ledger, not a production species
    // or acid/base speciation decision.
    let glucose = MaterialDefinition::new(
        MaterialDefinitionId::new(GLUCOSE).unwrap(), 1, "glucose-equivalent",
    ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
        ChemicalComposition::new("C6H12O6", Some(vec![
            ElementalStoichiometricAmount::new("C", 6.0).unwrap(),
            ElementalStoichiometricAmount::new("H", 12.0).unwrap(),
            ElementalStoichiometricAmount::new("O", 6.0).unwrap(),
        ])).unwrap(),
    ));
    let lactate = MaterialDefinition::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1, "lactate-equivalent",
    ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
        ChemicalComposition::new("C3H6O3", Some(vec![
            ElementalStoichiometricAmount::new("C", 3.0).unwrap(),
            ElementalStoichiometricAmount::new("H", 6.0).unwrap(),
            ElementalStoichiometricAmount::new("O", 3.0).unwrap(),
        ])).unwrap(),
    ));
    let proton_equivalent = MaterialDefinition::new(
        MaterialDefinitionId::new("material:proton-equivalent").unwrap(),
        1,
        "test proton-equivalent material",
    ).unwrap();
    let l_glutamate = MaterialDefinition::new(
        MaterialDefinitionId::new(L_GLUTAMATE).unwrap(), 1, "L-glutamate test material",
    ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
        ChemicalComposition::new("C5H9NO4", Some(vec![
            ElementalStoichiometricAmount::new("C", 5.0).unwrap(),
            ElementalStoichiometricAmount::new("H", 9.0).unwrap(),
            ElementalStoichiometricAmount::new("N", 1.0).unwrap(),
            ElementalStoichiometricAmount::new("O", 4.0).unwrap(),
        ])).unwrap(),
    ));
    let d_glutamate = MaterialDefinition::new(
        MaterialDefinitionId::new(D_GLUTAMATE).unwrap(), 1, "D-glutamate test material",
    ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
        ChemicalComposition::new("C5H9NO4", Some(vec![
            ElementalStoichiometricAmount::new("C", 5.0).unwrap(),
            ElementalStoichiometricAmount::new("H", 9.0).unwrap(),
            ElementalStoichiometricAmount::new("N", 1.0).unwrap(),
            ElementalStoichiometricAmount::new("O", 4.0).unwrap(),
        ])).unwrap(),
    ));
    let l_glutamine = MaterialDefinition::new(
        MaterialDefinitionId::new(L_GLUTAMINE).unwrap(), 1, "L-glutamine test material",
    ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
        ChemicalComposition::new("C5H10N2O3", Some(vec![
            ElementalStoichiometricAmount::new("C", 5.0).unwrap(),
            ElementalStoichiometricAmount::new("H", 10.0).unwrap(),
            ElementalStoichiometricAmount::new("N", 2.0).unwrap(),
            ElementalStoichiometricAmount::new("O", 3.0).unwrap(),
        ])).unwrap(),
    ));
    let l_aspartate = MaterialDefinition::new(
        MaterialDefinitionId::new(L_ASPARTATE).unwrap(), 1, "L-aspartate test material",
    ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
        ChemicalComposition::new("C4H7NO4", Some(vec![
            ElementalStoichiometricAmount::new("C", 4.0).unwrap(),
            ElementalStoichiometricAmount::new("H", 7.0).unwrap(),
            ElementalStoichiometricAmount::new("N", 1.0).unwrap(),
            ElementalStoichiometricAmount::new("O", 4.0).unwrap(),
        ])).unwrap(),
    ));
    let d_aspartate = MaterialDefinition::new(
        MaterialDefinitionId::new(D_ASPARTATE).unwrap(), 1, "D-aspartate test material",
    ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
        ChemicalComposition::new("C4H7NO4", Some(vec![
            ElementalStoichiometricAmount::new("C", 4.0).unwrap(),
            ElementalStoichiometricAmount::new("H", 7.0).unwrap(),
            ElementalStoichiometricAmount::new("N", 1.0).unwrap(),
            ElementalStoichiometricAmount::new("O", 4.0).unwrap(),
        ])).unwrap(),
    ));
    let generic_atp_product = MaterialDefinition::new(
        MaterialDefinitionId::new("material:generic-atp-product").unwrap(),
        1,
        "generic ATP test product",
    ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
        ChemicalComposition::new("C3H6O3", Some(vec![
            ElementalStoichiometricAmount::new("C", 3.0).unwrap(),
            ElementalStoichiometricAmount::new("H", 6.0).unwrap(),
            ElementalStoichiometricAmount::new("O", 3.0).unwrap(),
        ])).unwrap(),
    ));
    MaterialCatalog::new(
        CatalogVersionId::new("catalog:d1-integration:v1").unwrap(),
        vec![glucose, lactate, proton_equivalent, l_glutamate, d_glutamate, l_glutamine, l_aspartate, d_aspartate, generic_atp_product],
        Vec::new(),
    ).unwrap()
}

fn environment_configuration(
    profile: &ProfileId,
) -> EnvironmentConfiguration<Parameters> {
    let coordinate = PatchCoordinate::new(0, 0);
    let patch_id = PatchId::new(PATCH).unwrap();
    let glucose_id = MaterialDefinitionId::new(GLUCOSE).unwrap();
    let lactate_id = MaterialDefinitionId::new(LACTATE).unwrap();
    let l_glutamate_id = MaterialDefinitionId::new(L_GLUTAMATE).unwrap();
    let l_glutamine_id = MaterialDefinitionId::new(L_GLUTAMINE).unwrap();
    let source_quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap());
    let lactate_quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap());
    let l_glutamate_quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
    let l_glutamine_quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
    let phase_volumes = PatchPhaseVolumes::new(
        VolumeCubicMetre::new(2.0).unwrap(),
        VolumeCubicMetre::new(0.0).unwrap(),
        VolumeCubicMetre::new(0.0).unwrap(),
        VolumeCubicMetre::new(0.0).unwrap(),
        None,
    ).unwrap();
    let patch = Patch::new(
        patch_id.clone(),
        coordinate,
        vec![inventory(GLUCOSE, source_quantity), inventory(LACTATE, lactate_quantity), inventory(L_GLUTAMATE, l_glutamate_quantity), inventory(L_GLUTAMINE, l_glutamine_quantity)],
        EnvironmentalConditions::new(
            TemperatureKelvin::new(298.15).unwrap(),
            PhValue::new(7.0).unwrap(),
            Some(PressurePascal::new(101_325.0).unwrap()),
        ),
    ).unwrap()
        .with_phase_volumes(phase_volumes)
        .with_phase_material_inventories(vec![
            PhaseMaterialInventoryEntry::new(
                glucose_id.clone(), 1, PatchMaterialPhase::Aqueous, source_quantity,
            ).unwrap(),
            PhaseMaterialInventoryEntry::new(
                lactate_id.clone(), 1, PatchMaterialPhase::Aqueous, lactate_quantity,
            ).unwrap(),
            PhaseMaterialInventoryEntry::new(
                l_glutamate_id.clone(), 1, PatchMaterialPhase::Aqueous, l_glutamate_quantity,
            ).unwrap(),
            PhaseMaterialInventoryEntry::new(
                l_glutamine_id.clone(), 1, PatchMaterialPhase::Aqueous, l_glutamine_quantity,
            ).unwrap(),
        ]).unwrap();
    let second_patch = Patch::new(
        PatchId::new(PATCH_2).unwrap(),
        PatchCoordinate::new(1, 0),
        vec![inventory(GLUCOSE, source_quantity), inventory(LACTATE, lactate_quantity), inventory(L_GLUTAMATE, l_glutamate_quantity), inventory(L_GLUTAMINE, l_glutamine_quantity)],
        EnvironmentalConditions::new(
            TemperatureKelvin::new(298.15).unwrap(),
            PhValue::new(7.0).unwrap(),
            Some(PressurePascal::new(101_325.0).unwrap()),
        ),
    ).unwrap()
        .with_phase_volumes(phase_volumes)
        .with_phase_material_inventories(vec![
            PhaseMaterialInventoryEntry::new(
                glucose_id.clone(), 1, PatchMaterialPhase::Aqueous, source_quantity,
            ).unwrap(),
            PhaseMaterialInventoryEntry::new(
                lactate_id.clone(), 1, PatchMaterialPhase::Aqueous, lactate_quantity,
            ).unwrap(),
            PhaseMaterialInventoryEntry::new(
                l_glutamate_id.clone(), 1, PatchMaterialPhase::Aqueous, l_glutamate_quantity,
            ).unwrap(),
            PhaseMaterialInventoryEntry::new(
                l_glutamine_id.clone(), 1, PatchMaterialPhase::Aqueous, l_glutamine_quantity,
            ).unwrap(),
        ]).unwrap();
    let world = World::new(
        WorldId::new("world:d1-integration").unwrap(),
        WorldGeometry::new(
            LengthMetre::new(2.0).unwrap(),
            LengthMetre::new(1.0).unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
        ).unwrap(),
        BoundaryCondition::Closed,
        vec![patch, second_patch],
    ).unwrap();

    let parameter = ConfigurationParameter::new(
        ParameterId::new("parameter:d1-fixture-marker").unwrap(),
        ParameterStatus::Approved,
        Some(()),
        provenance(profile, "1", "nonempty run parameter set"),
        true,
    ).unwrap();
    let metadata = EnvironmentConfigurationMetadata::new(
        ConfigurationId::new("configuration:d1-integration").unwrap(),
        ConfigurationVersionId::new("configuration:d1-integration:v1").unwrap(),
        ModelVersionId::new("model:d1-integration:v1").unwrap(),
        CatalogVersionId::new("catalog:d1-integration:v1").unwrap(),
        SchemaVersion::new(crate::ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION),
        profile.clone(),
    ).unwrap().with_profile_version(1).unwrap();

    let patch_ids = [patch_id.clone(), PatchId::new(PATCH_2).unwrap()];
    let conditions = patch_ids.iter().flat_map(|id| [
        (PatchConditionField::Temperature, "K"),
        (PatchConditionField::Ph, "1"),
        (PatchConditionField::Pressure, "Pa"),
    ].into_iter().map(move |(field, unit)| {
        PatchConditionMetadata::new(
            id.clone(), field, ParameterStatus::Approved,
            provenance(profile, unit, "explicit patch condition"), true,
        ).unwrap()
    })).collect();

    let phase_metadata = patch_ids.iter().flat_map(|id| [
        (PatchPhaseVolumeField::Aqueous, ParameterStatus::Approved),
        (PatchPhaseVolumeField::MineralSolid, ParameterStatus::Approved),
        (PatchPhaseVolumeField::OrganicParticles, ParameterStatus::Approved),
        (PatchPhaseVolumeField::OtherOccupied, ParameterStatus::Approved),
        (PatchPhaseVolumeField::UnoccupiedNonLiquid, ParameterStatus::Unresolved),
    ].into_iter().map(move |(field, status)| {
        PatchPhaseVolumeMetadata::new(
            id.clone(), field, status,
            provenance(profile, "m^3", "explicit phase-volume status"), false,
        ).unwrap()
    })).collect();

    let glucose_metadata = PatchMaterialInventoryMetadata::new(
        PatchMaterialInventoryMetadataInput {
            patch_id: patch_id.clone(),
            material_id: glucose_id.clone(),
            material_version: 1,
            quantity_basis: MaterialQuantityBasis::AmountOfSubstance,
            source_class: MaterialSourceClass::EnvironmentalStock,
            state: MaterialInventoryState::Present,
            status: ParameterStatus::Approved,
            provenance: provenance(profile, "mol", "finite aqueous glucose source"),
            required: true,
        },
    ).unwrap();
    let lactate_metadata = PatchMaterialInventoryMetadata::new(
        PatchMaterialInventoryMetadataInput {
            patch_id: patch_id.clone(),
            material_id: lactate_id.clone(),
            material_version: 1,
            quantity_basis: MaterialQuantityBasis::AmountOfSubstance,
            source_class: MaterialSourceClass::EnvironmentalStock,
            state: MaterialInventoryState::Present,
            status: ParameterStatus::Approved,
            provenance: provenance(profile, "mol", "finite aqueous lactate-equivalent source"),
            required: true,
        },
    ).unwrap();
    let l_glutamine_metadata = PatchMaterialInventoryMetadata::new(
        PatchMaterialInventoryMetadataInput {
            patch_id: patch_id.clone(),
            material_id: l_glutamine_id.clone(),
            material_version: 1,
            quantity_basis: MaterialQuantityBasis::AmountOfSubstance,
            source_class: MaterialSourceClass::EnvironmentalStock,
            state: MaterialInventoryState::Present,
            status: ParameterStatus::Approved,
            provenance: provenance(profile, "mol", "finite aqueous L-glutamine test source"),
            required: true,
        },
    ).unwrap();
    let l_glutamate_metadata = PatchMaterialInventoryMetadata::new(
        PatchMaterialInventoryMetadataInput {
            patch_id: patch_id.clone(),
            material_id: l_glutamate_id.clone(),
            material_version: 1,
            quantity_basis: MaterialQuantityBasis::AmountOfSubstance,
            source_class: MaterialSourceClass::EnvironmentalStock,
            state: MaterialInventoryState::Present,
            status: ParameterStatus::Approved,
            provenance: provenance(profile, "mol", "finite aqueous L-glutamate test source"),
            required: true,
        },
    ).unwrap();
    let second_material_metadata = [
        (glucose_id, "finite aqueous glucose source"),
        (lactate_id, "finite aqueous lactate-equivalent source"),
        (l_glutamate_id, "finite aqueous L-glutamate test source"),
        (l_glutamine_id, "finite aqueous L-glutamine test source"),
    ].into_iter().map(|(material_id, rationale)| {
        PatchMaterialInventoryMetadata::new(PatchMaterialInventoryMetadataInput {
            patch_id: PatchId::new(PATCH_2).unwrap(),
            material_id,
            material_version: 1,
            quantity_basis: MaterialQuantityBasis::AmountOfSubstance,
            source_class: MaterialSourceClass::EnvironmentalStock,
            state: MaterialInventoryState::Present,
            status: ParameterStatus::Approved,
            provenance: provenance(profile, "mol", rationale),
            required: true,
        }).unwrap()
    }).collect::<Vec<_>>();

    let mut material_metadata = vec![glucose_metadata, lactate_metadata, l_glutamate_metadata, l_glutamine_metadata];
    material_metadata.extend(second_material_metadata);

    EnvironmentConfiguration::new(metadata, vec![parameter], world)
        .with_patch_condition_metadata(conditions)
        .with_patch_phase_volume_metadata(phase_metadata)
        .with_patch_material_inventory_metadata(material_metadata)
}

fn founder_organism(
    profile: &ProfileId,
    definition: &CapabilityRealizerDefinition,
) -> OrganismStateAggregate {
    let glucose = MaterialDefinitionId::new(GLUCOSE).unwrap();
    let genome_carrier = MaterialDefinitionId::new("material:opaque-genome-carrier").unwrap();
    let pools = InternalResourceType::ALL.into_iter().map(|kind| {
        let contents = match kind {
            InternalResourceType::UsableCarbohydrates => ResourcePoolContents::Present(vec![
                MaterialInventoryEntry::new(
                    glucose.clone(), 1,
                    MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
                ).unwrap(),
            ]),
            InternalResourceType::HeritableInformationMaterial => ResourcePoolContents::Present(vec![
                MaterialInventoryEntry::new(
                    genome_carrier.clone(), 1, MaterialQuantity::Count(1),
                ).unwrap(),
            ]),
            _ => ResourcePoolContents::ExplicitlyAbsent,
        };
        ResourcePoolState::new(kind, contents).unwrap()
    }).collect();
    let materials = OrganismMaterialState::new(
        OrganismResourceState::new(
            pools,
            AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
        ).unwrap(),
        AcquiredMaterialInventory::new(AcquiredMaterialContents::ExplicitlyAbsent).unwrap(),
    ).unwrap().with_product_inventory(
        // Test-only capacity evidence exercises the product headroom guard;
        // this value is not an M1 biological parameter or founder default.
        OrganismProductInventory::new(OrganismProductInventoryContents::ExplicitlyAbsent).unwrap()
            .with_capacity_limits(vec![ProductInventoryCapacity::new(
                MaterialDefinitionId::new("material:lactate-equivalent").unwrap(),
                1,
                evidence(profile, "mol", ParameterStatus::Approved, AmountOfSubstanceMol::new(1.0).unwrap()),
                profile,
            ).unwrap()]).unwrap(),
    ).unwrap();

    let host_id = StructureId::new(HOST).unwrap();
    let membrane = StructureState::new(
        host_id.clone(),
        StructureKind::CytoplasmicMembrane,
        1,
        StructureComposition::Present(vec![inventory(
            "material:d1-fixture-membrane", MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
        )]),
        StructuralIntegrity::Intact,
        StructuralFunction::Functional,
    ).unwrap();
    let structures = OrganismStructureState::new(
        OrganismStructureContents::Present(vec![membrane]),
        PeptidoglycanCarrierContents::ExplicitlyAbsent,
        &materials,
    ).unwrap();

    let genome_id = GenomeId::new("genome:d1-founder").unwrap();
    let genome_version = GenomeVersionId::new("genome:d1-founder:v1").unwrap();
    let information = OrganismInformationState::new(
        OrganismInformationContents::Present(HeritableInformationState::new(
            genome_id.clone(),
            genome_version.clone(),
            InformationIntegrity::Intact,
            vec![MaterialDefinitionReference::new(genome_carrier, 1).unwrap()],
        ).unwrap()),
        &materials,
    ).unwrap().with_profile_binding(GenomeProfileBinding::new(
        genome_id, genome_version, profile.clone(),
    )).unwrap();

    let instance = crate::capability::CapabilityInstanceState::new(
        definition,
        host_id.clone(),
        CapabilityExpressionState::new(
            ParameterStatus::Approved,
            Some(1.0),
            provenance(profile, "1", "expressed D1 capability"),
            profile,
        ).unwrap(),
    ).unwrap();
    let realizer = FunctionalRealizerState::new(
        definition.capability_id().clone(),
        definition.machinery_class(),
        host_id,
        FunctionalRealizerCondition::Functional,
        Vec::new(),
    );
    let machinery = OrganismMachineryState::new(
        FunctionalMachineryContents::Present(vec![realizer]),
        &structures,
    ).unwrap().with_capability_instances(vec![instance]).unwrap();

    let cytosol = OrganismCytosolState::new(
        profile.clone(),
        evidence(
            profile, "m^3", ParameterStatus::Approved,
            VolumeCubicMetre::new(1.0).unwrap(),
        ),
        CytosolicFreeSubstrateContents::Present(vec![
            CytosolicFreeSubstrateEntry::new(
                glucose,
                1,
                evidence(
                    profile, "mol", ParameterStatus::Derived,
                    AmountOfSubstanceMol::new(0.5).unwrap(),
                ),
                profile,
            ).unwrap(),
        ]),
    ).unwrap();

    OrganismStateAggregate::new(
        OrganismId::new(ORGANISM).unwrap(),
        OrganismSpatialState::new(
            WorldPosition::new(0.0, 0.0).unwrap(),
            OrganismHeading::H0,
            SpatialFootprint::new(vec![PatchCoordinate::new(0, 0)]).unwrap(),
        ),
        materials,
        structures,
        machinery,
        information,
        OrganismConditionState::new(OrganismConditionContents::Present(
            BiologicalConditionState::new(OrganismLifecycleState::Living, None).unwrap(),
        )),
    ).unwrap().with_cytosol_state(cytosol).unwrap()
}

fn founder_organism_with_mixed_r6(
    profile: &ProfileId,
    definition: &CapabilityRealizerDefinition,
) -> OrganismStateAggregate {
    founder_organism_with_mixed_r6_base(founder_organism(profile, definition))
}

fn founder_organism_with_mixed_r6_base(base: OrganismStateAggregate) -> OrganismStateAggregate {
    let mut pools = base.materials().resources().pools().to_vec();
    let ResourcePoolContents::Present(identified) = pools[InternalResourceType::UsableCarbohydrates.ordinal() as usize - 1].contents() else {
        panic!("base founder fixture has identified glucose in R6");
    };
    let mixed = MixedResolutionPool::new(
        identified.clone(),
        MassKg::new(1.0).unwrap(),
        CompositionEvidence::new(
            "evidence:d1-mixed-r6-fixture",
            "test fixture retains an explicitly quantified unidentified aggregate remainder",
        ).unwrap(),
    ).unwrap();
    pools[InternalResourceType::UsableCarbohydrates.ordinal() as usize - 1] =
        ResourcePoolState::new(
            InternalResourceType::UsableCarbohydrates,
            ResourcePoolContents::Mixed(mixed),
        ).unwrap();
    let resources = OrganismResourceState::new(
        pools,
        base.materials().resources().atp_reserve(),
    ).unwrap();
    let materials = base.materials().with_resources(resources).unwrap();
    OrganismStateAggregate::new(
        base.organism_id().clone(),
        base.spatial_state().clone(),
        materials,
        base.structures().clone(),
        base.machinery().clone(),
        base.information().clone(),
        base.condition().clone(),
    ).unwrap().with_cytosol_state(base.cytosol().unwrap().clone()).unwrap()
}

fn founder_organism_with_d5_precursors(
    profile: &ProfileId,
    d1_definition: &CapabilityRealizerDefinition,
    d4_glutamate_definition: &CapabilityRealizerDefinition,
    d5_glutamate_definition: &CapabilityRealizerDefinition,
    d5_aspartate_definition: &CapabilityRealizerDefinition,
    seed_d5_precursors: bool,
    atp_amount: f64,
) -> OrganismStateAggregate {
    let base = founder_organism_with_atp(profile, d1_definition, atp_amount);
    let acquired = AcquiredMaterialInventory::new(
        AcquiredMaterialContents::ExplicitlyAbsent,
    ).unwrap();
    let mut r2_identified = vec![inventory(
        "material:amino-acid-background",
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
    )];
    if seed_d5_precursors {
        r2_identified.push(inventory(
            L_GLUTAMATE,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        ));
        r2_identified.push(inventory(
            L_ASPARTATE,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        ));
    }
    let r2_mixed = MixedResolutionPool::new_with_quantity_remainder(
        r2_identified,
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
        CompositionEvidence::new(
            "evidence:d4-d5-mixed-r2-fixture",
            "R2 retains identified amino acids alongside an unresolved molar remainder",
        ).unwrap(),
    ).unwrap();
    let mut product_capacity_limits = base.materials().product_inventory()
        .capacity_limits().unwrap().to_vec();
    product_capacity_limits.push(ProductInventoryCapacity::new(
        MaterialDefinitionId::new(D_GLUTAMATE).unwrap(),
        1,
        evidence(profile, "mol", ParameterStatus::Approved, AmountOfSubstanceMol::new(1.0).unwrap()),
        profile,
    ).unwrap());
    product_capacity_limits.push(ProductInventoryCapacity::new(
        MaterialDefinitionId::new(D_ASPARTATE).unwrap(),
        1,
        evidence(profile, "mol", ParameterStatus::Approved, AmountOfSubstanceMol::new(1.0).unwrap()),
        profile,
    ).unwrap());
    let product_inventory = OrganismProductInventory::new(
        base.materials().product_inventory().contents().clone(),
    ).unwrap().with_capacity_limits(product_capacity_limits).unwrap();
    let resources = base.materials().resources().with_pool_contents(
        InternalResourceType::AminoAcidBuildingBlocks,
        ResourcePoolContents::Mixed(r2_mixed),
    ).unwrap();
    let materials = base.materials()
        .with_resources(resources).unwrap()
        .with_acquired_material(acquired).unwrap()
        .with_product_inventory(product_inventory).unwrap();

    let host_id = StructureId::new("structure:d5-cytosolic-processing").unwrap();
    let internal_assembly = StructureState::new(
        host_id.clone(),
        StructureKind::InternalAssembly,
        1,
        StructureComposition::Present(vec![inventory(
            "material:d5-test-enzyme-complex",
            MaterialQuantity::Mass(MassKg::new(0.01).unwrap()),
        )]),
        StructuralIntegrity::Intact,
        StructuralFunction::Functional,
    ).unwrap();
    let mut structures = match base.structures().structures() {
        OrganismStructureContents::Present(entries) => entries.clone(),
        OrganismStructureContents::Unresolved => panic!("test founder structures must be resolved"),
    };
    structures.push(internal_assembly);
    let structures = OrganismStructureState::new(
        OrganismStructureContents::Present(structures),
        base.structures().pg_carrier().clone(),
        &materials,
    ).unwrap();

    let mut realizers = match base.machinery().contents() {
        FunctionalMachineryContents::Present(entries) => entries.clone(),
        FunctionalMachineryContents::Unresolved => panic!("test founder machinery must be resolved"),
    };
    realizers.push(FunctionalRealizerState::new(
        d4_glutamate_definition.capability_id().clone(),
        d4_glutamate_definition.machinery_class(),
        StructureId::new(HOST).unwrap(),
        FunctionalRealizerCondition::Functional,
        Vec::new(),
    ));
    realizers.push(FunctionalRealizerState::new(
        d5_glutamate_definition.capability_id().clone(),
        d5_glutamate_definition.machinery_class(),
        host_id.clone(),
        FunctionalRealizerCondition::Functional,
        Vec::new(),
    ));
    realizers.push(FunctionalRealizerState::new(
        d5_aspartate_definition.capability_id().clone(),
        d5_aspartate_definition.machinery_class(),
        host_id.clone(),
        FunctionalRealizerCondition::Functional,
        Vec::new(),
    ));
    let mut instances = base.machinery().capability_instances().to_vec();
    instances.push(CapabilityInstanceState::new(
        d4_glutamate_definition,
        StructureId::new(HOST).unwrap(),
        CapabilityExpressionState::new(
            ParameterStatus::Approved, Some(1.0),
            provenance(profile, "1", "test-only expressed GlnPQ-like uptake realizer"),
            profile,
        ).unwrap(),
    ).unwrap());
    instances.push(CapabilityInstanceState::new(
        d5_glutamate_definition,
        host_id.clone(),
        CapabilityExpressionState::new(
            ParameterStatus::Approved, Some(1.0),
            provenance(profile, "1", "test-only expressed MurI realizer"),
            profile,
        ).unwrap(),
    ).unwrap());
    instances.push(CapabilityInstanceState::new(
        d5_aspartate_definition,
        host_id,
        CapabilityExpressionState::new(
            ParameterStatus::Approved, Some(1.0),
            provenance(profile, "1", "test-only expressed RacD realizer"),
            profile,
        ).unwrap(),
    ).unwrap());
    let machinery = OrganismMachineryState::new(
        FunctionalMachineryContents::Present(realizers),
        &structures,
    ).unwrap().with_capability_instances(instances).unwrap();

    OrganismStateAggregate::new(
        base.organism_id().clone(),
        base.spatial_state().clone(),
        materials,
        structures,
        machinery,
        base.information().clone(),
        base.condition().clone(),
    ).unwrap().with_cytosol_state(base.cytosol().unwrap().clone()).unwrap()
}

fn founder_organism_with_atp(
    profile: &ProfileId,
    definition: &CapabilityRealizerDefinition,
    atp_amount: f64,
) -> OrganismStateAggregate {
    let organism = founder_organism(profile, definition);
    let resources = organism.materials().resources().with_atp_reserve(
        AtpReserve::new(AmountOfSubstanceMol::new(atp_amount).unwrap()),
    ).unwrap();
    let materials = organism.materials().with_resources(resources).unwrap();
    organism.with_materials(materials).unwrap()
}

fn founder_organism_with_lactate_product(
    profile: &ProfileId,
    definition: &CapabilityRealizerDefinition,
) -> OrganismStateAggregate {
    let organism = founder_organism(profile, definition);
    let product_inventory = OrganismProductInventory::new(
        OrganismProductInventoryContents::Present(vec![inventory(
            LACTATE,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        )]),
    ).unwrap().with_capacity_limits(vec![ProductInventoryCapacity::new(
        MaterialDefinitionId::new(LACTATE).unwrap(),
        1,
        evidence(
            profile, "mol", ParameterStatus::Approved,
            AmountOfSubstanceMol::new(1.0).unwrap(),
        ),
        profile,
    ).unwrap()]).unwrap();
    let materials = organism.materials().with_product_inventory(product_inventory).unwrap();
    organism.with_materials(materials).unwrap()
}

const D3_CAPABILITY: &str = "capability:d3-proton-coupled-export";
const D3_DEFINITION: &str = "mvs.lactate.release_export";

fn d3_capability_definition(profile: &ProfileId) -> CapabilityRealizerDefinition {
    CapabilityRealizerDefinition::new(
        CapabilityId::new(D3_CAPABILITY).unwrap(),
        1,
        profile.clone(),
        FunctionalMachineryClass::Fm04LactateDisposition,
        evidence(
            profile, "material identity/version", ParameterStatus::Approved,
            vec![
                CapabilitySubstrateReference::new(MaterialDefinitionId::new(LACTATE).unwrap(), 1).unwrap(),
                CapabilitySubstrateReference::new(MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1).unwrap(),
            ],
        ),
        evidence(
            profile, "law reference", ParameterStatus::Approved,
            TransportResponseLawReference::new(
                "law:d3-test-proton-coupled-export", 1,
                "synthetic test-only D3 response law",
            ).unwrap(),
        ),
    ).unwrap()
}

fn d3_transformation_definition(profile: &ProfileId) -> TransformationDefinition {
    let lactate = MaterialDefinitionReference::new(MaterialDefinitionId::new(LACTATE).unwrap(), 1).unwrap();
    let proton = MaterialDefinitionReference::new(MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1).unwrap();
    TransformationDefinition::new(
        TransformationDefinitionId::new(D3_DEFINITION).unwrap(),
        1,
        profile.clone(),
        TransformationFunctionalCategory::AcquisitionAndRelease,
        "Export lactate and the profile-configured coupled proton to the local aqueous patch.",
        vec![
            TransformationInputPort::new(
                "lactate-in", TransformationAccountingLocation::OrganismProductInventory,
                lactate.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
                TransformationInputDisposition::Transferred,
            ).unwrap(),
            TransformationInputPort::new(
                "proton-in", TransformationAccountingLocation::OrganismCytosolicSolutes,
                proton.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
                TransformationInputDisposition::Transferred,
            ).unwrap().with_stoichiometric_coefficient(RationalCoefficient::new(1, 1).unwrap()).unwrap(),
        ],
        vec![
            TransformationOutputPort::new(
                "lactate-out", TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
                lactate, MaterialQuantityBasis::AmountOfSubstance, true,
                TransformationOutputKind::TransferredMaterial,
            ).unwrap(),
            TransformationOutputPort::new(
                "proton-out", TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
                proton, MaterialQuantityBasis::AmountOfSubstance, true,
                TransformationOutputKind::TransferredMaterial,
            ).unwrap(),
        ],
        vec![(CapabilityId::new(D3_CAPABILITY).unwrap(), 1)],
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::MultiMaterialIdentityPreservingTransfer,
        TransformationAtpSpecification::Neutral,
    ).unwrap()
}

fn d3_contract(profile: &ProfileId) -> D3ProtonCoupledExportContract {
    D3ProtonCoupledExportContract::new(
        profile.clone(),
        CapabilityId::new(D3_CAPABILITY).unwrap(),
        1,
        CapabilitySubstrateReference::new(MaterialDefinitionId::new(LACTATE).unwrap(), 1).unwrap(),
        CapabilitySubstrateReference::new(MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1).unwrap(),
        evidence(profile, "1", ParameterStatus::Approved, "test-aggregate-Fm04-realizer".to_owned()),
        evidence(profile, "mol/mol", ParameterStatus::Approved, D3ProtonLactateRatio::new(1, 1).unwrap()),
        evidence(profile, "direction", ParameterStatus::Approved, D3ProtonGradientDirection::OutwardFavourable),
        evidence(profile, "1", ParameterStatus::Approved, TransportResponseLawReference::new(
            "law:d3-test-proton-coupled-export", 1, "synthetic test-only D3 response law",
        ).unwrap()),
    ).unwrap()
}

fn founder_organism_with_d3(
    profile: &ProfileId,
    d1_definition: &CapabilityRealizerDefinition,
    d3_definition: &CapabilityRealizerDefinition,
    reserve_snapshot: &SnapshotId,
) -> OrganismStateAggregate {
    founder_organism_with_d3_base(
        founder_organism_with_lactate_product(profile, d1_definition),
        profile, d3_definition, reserve_snapshot,
    )
}

fn founder_organism_with_d3_base(
    base: OrganismStateAggregate,
    profile: &ProfileId,
    d3_definition: &CapabilityRealizerDefinition,
    reserve_snapshot: &SnapshotId,
) -> OrganismStateAggregate {
    let host = StructureId::new(HOST).unwrap();
    let d3_instance = CapabilityInstanceState::new(
        d3_definition,
        host.clone(),
        CapabilityExpressionState::new(
            ParameterStatus::Approved, Some(1.0),
            provenance(profile, "1", "test-only expressed D3 capability"),
            profile,
        ).unwrap(),
    ).unwrap();
    let (mut realizers, mut instances) = match base.machinery().contents() {
        FunctionalMachineryContents::Present(realizers) => (realizers.clone(), base.machinery().capability_instances().to_vec()),
        FunctionalMachineryContents::Unresolved => panic!("test founder machinery must be resolved"),
    };
    realizers.push(FunctionalRealizerState::new(
        d3_definition.capability_id().clone(),
        d3_definition.machinery_class(),
        host,
        crate::organism::FunctionalRealizerCondition::Functional,
        Vec::new(),
    ));
    instances.push(d3_instance);
    let machinery = OrganismMachineryState::new(
        FunctionalMachineryContents::Present(realizers),
        base.structures(),
    ).unwrap().with_capability_instances(instances).unwrap();

    let proton_inventory = OrganismCytosolicSoluteInventory::new(
        crate::organism::OrganismProductInventoryContents::Present(vec![inventory(
            "material:proton-equivalent",
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        )]),
    ).unwrap();
    let reserve_evidence = evidence(
        profile, "J", ParameterStatus::Approved, EnergyJoule::new(100.0).unwrap(),
    );
    let reserve = D3GradientEnergyReserve::from_evidence(
        base.organism_id().clone(),
        profile.clone(),
        CapabilitySubstrateReference::new(MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1).unwrap(),
        reserve_snapshot.clone(),
        &reserve_evidence,
    ).unwrap();
    let materials = base.materials().with_cytosolic_solutes(proton_inventory).unwrap()
        .with_d3_gradient_energy_reserve(reserve).unwrap();
    OrganismStateAggregate::new(
        base.organism_id().clone(),
        base.spatial_state().clone(),
        materials,
        base.structures().clone(),
        machinery,
        base.information().clone(),
        base.condition().clone(),
    ).unwrap().with_cytosol_state(base.cytosol().unwrap().clone()).unwrap()
}

fn request(id: &str, definition: &str, input: impl Into<String>, target: impl Into<String>) -> OperationRequest {
    OperationRequest::new(
        OperationRequestId::new(id).unwrap(),
        TransformationDefinitionId::new(definition).unwrap(),
        "v1",
        OperationRequestOrigin::External { context: "BCC74 public-entry-point regression".into() },
        vec![input.into()],
        vec![target.into()],
    ).unwrap()
}

fn execution(id: &str, request: &OperationRequest, basis: &SnapshotId) -> OperationExecution {
    OperationExecution::new(
        OperationExecutionId::new(id).unwrap(),
        request.id().clone(),
        None,
        basis.as_str(),
    ).unwrap()
}

fn transaction(
    id: &str,
    request: &OperationRequest,
    execution: &OperationExecution,
    basis: &SnapshotId,
    resulting: &SnapshotId,
    source: &str,
    target: &str,
) -> Transaction {
    Transaction::new(
        TransactionId::new(id).unwrap(),
        request,
        execution,
        vec![
            CommitScopeReference::new(CommitScopeDomain::Environment, source).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Organism, target).unwrap(),
        ],
        basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:source-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:R6-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::Energy, "change:ATP-unchanged").unwrap(),
        ],
        vec!["conservation:equal-glucose-source-debit-and-R6-credit".into()],
        resulting.as_str(),
        "evidence:BCC74-integrated-D1",
        "order:BCC74-integrated-D1",
    ).unwrap()
}

struct D1Fixture {
    state: TestState,
    proposal: D1AcquisitionProposal,
    source_coordinate: PatchCoordinate,
    request: OperationRequest,
    execution: OperationExecution,
    transaction: Transaction,
    resulting_revision: SnapshotId,
}

fn fixture() -> D1Fixture {
    fixture_with_product_stock(false)
}

fn fixture_with_product_stock(include_lactate_product: bool) -> D1Fixture {
    fixture_with_product_stock_and_atp(include_lactate_product, 0.0)
}

fn fixture_with_product_stock_and_atp(include_lactate_product: bool, atp_amount: f64) -> D1Fixture {
    fixture_with_product_stock_and_atp_and_d5(include_lactate_product, atp_amount, false, false, false, false)
}

fn fixture_with_d5_precursors() -> D1Fixture {
    fixture_with_product_stock_and_atp_and_d5(false, 0.0, true, true, false, false)
}

fn fixture_with_d4_d5_glutamate() -> D1Fixture {
    fixture_with_product_stock_and_atp_and_d5(false, 1.0, true, false, false, false)
}

fn fixture_with_mixed_r6() -> D1Fixture {
    fixture_with_product_stock_and_atp_and_d5(false, 0.0, false, false, true, false)
}

fn fixture_with_product_stock_and_atp_and_d5(
    include_lactate_product: bool,
    atp_amount: f64,
    include_d5_glutamate: bool,
    seed_d5_precursors: bool,
    mixed_r6: bool,
    include_d3: bool,
) -> D1Fixture {
    let profile = ProfileId::new(PROFILE).unwrap();
    let definition = d1_definition(&profile);
    let d3_definition = d3_capability_definition(&profile);
    let d5_definition = d5_glutamate_capability_definition(&profile);
    let profile_catalog = ProfileCatalog::new(
        CatalogVersionId::new("catalog:d1-integration:v1").unwrap(),
        vec![ProfileDefinition::new(profile.clone(), 1, vec![definition.clone(), d3_definition.clone(), d4_glutamate_capability_definition(&profile), d5_definition.clone(), d5_aspartate_capability_definition(&profile)]).unwrap()
            .with_transformations(vec![
                d1_transformation_definition(&profile),
                d3_transformation_definition(&profile),
                d4_glutamate_uptake_definition(&profile),
                d4_glutamine_uptake_definition(&profile),
                r6_product_conversion_definition(&profile),
                generic_environment_to_acquired_definition(&profile),
                generic_environment_to_acquired_identity_with_atp(&profile),
                d5_glutamate_transformation_definition(&profile),
                d5_aspartate_transformation_definition(&profile),
                generic_multi_port_acquisition_definition(&profile),
                generic_product_to_environment_phase_definition(&profile),
                generic_product_to_two_environment_phases_definition(&profile),
                generic_environment_to_acquired_definition_with_atp(
                    &profile,
                    "mvs.test.environment_to_acquired_atp",
                    TransformationAtpSpecification::PerExtent {
                        consumed: RationalCoefficient::new(0, 1).unwrap(),
                        produced: RationalCoefficient::new(1, 1).unwrap(),
                    },
                ),
                generic_environment_to_acquired_definition_with_atp(
                    &profile,
                    "mvs.test.environment_to_acquired_atp_debit",
                    TransformationAtpSpecification::PerExtent {
                        consumed: RationalCoefficient::new(1, 1).unwrap(),
                        produced: RationalCoefficient::new(0, 1).unwrap(),
                    },
                ),
            ]).unwrap()],
    ).unwrap();
    let environment = environment_configuration(&profile);
    let config = SimulationConfig::new(
        RunId::new("run:d1-public-entry").unwrap(),
        7,
        &environment,
    ).unwrap().with_profile_catalog(profile_catalog).unwrap()
        .with_material_catalog(material_catalog()).unwrap();
    let mut state = SimulationState::initialize(config);

    // Founder registration is itself published through the same versioned
    // state boundary; the D1 proposal is evaluated against the resulting root.
    let registered = SnapshotId::new("simulation:run:d1-public-entry:snapshot:1").unwrap();
    let mut candidate = state.runtime_state().clone();
    let founder = if mixed_r6 && include_d3 && include_d5_glutamate {
        let with_d5 = founder_organism_with_d5_precursors(
            &profile, &definition,
            &d4_glutamate_capability_definition(&profile),
            &d5_definition,
            &d5_aspartate_capability_definition(&profile),
            seed_d5_precursors,
            atp_amount,
        );
        let with_mixed_r6 = founder_organism_with_mixed_r6_base(with_d5);
        founder_organism_with_d3_base(
            with_mixed_r6, &profile, &d3_definition, &registered,
        )
    } else if mixed_r6 && include_d3 {
        founder_organism_with_d3_base(
            founder_organism_with_mixed_r6(&profile, &definition),
            &profile, &d3_definition, &registered,
        )
    } else if mixed_r6 {
        founder_organism_with_mixed_r6(&profile, &definition)
    } else if include_lactate_product {
        founder_organism_with_lactate_product(&profile, &definition)
    } else if include_d5_glutamate {
        founder_organism_with_d5_precursors(&profile, &definition, &d4_glutamate_capability_definition(&profile), &d5_definition, &d5_aspartate_capability_definition(&profile), seed_d5_precursors, atp_amount)
    } else {
        founder_organism_with_atp(&profile, &definition, atp_amount)
    };
    candidate.register_organism(founder).unwrap();
    let basis = state.state_revision().clone();
    let mut bootstrap_request = request(
        "request:d1-founder-registration",
        "mvs.founder.initial_registration",
        "founder:seed-envelope",
        ORGANISM,
    );
    let mut bootstrap_execution = execution(
        "execution:d1-founder-registration", &bootstrap_request, &basis,
    );
    let bootstrap_transaction = transaction(
        "transaction:d1-founder-registration",
        &bootstrap_request,
        &bootstrap_execution,
        &basis,
        &registered,
        "environment:founder-seed",
        ORGANISM,
    );
    state.commit_runtime_state(
        &basis,
        registered.clone(),
        candidate,
        &mut bootstrap_request,
        &mut bootstrap_execution,
        bootstrap_transaction,
    ).unwrap();

    let organism = &state.runtime_state().organisms()[0];
    let instance = organism.machinery().capability_instances().first().unwrap();
    let realizer = match organism.machinery().contents() {
        FunctionalMachineryContents::Present(realizers) => realizers.first().unwrap(),
        FunctionalMachineryContents::Unresolved => panic!("fixture machinery must be resolved"),
    };
    let snapshot = state.state_revision().clone();
    let source_coordinate = PatchCoordinate::new(0, 0);
    let patch = state.world().patch_at(source_coordinate).unwrap();
    let external_state = CompartmentFreeSubstrateState::new(
        SubstrateCompartment::ExternalAqueous,
        profile.clone(),
        Some(MaterialDefinitionId::new(GLUCOSE).unwrap()),
        Some(1),
        Some(AmountOfSubstanceMol::new(1.0).unwrap()),
        Some(VolumeCubicMetre::new(2.0).unwrap()),
        provenance(&profile, "mol", "independent external free-substrate observation"),
        provenance(&profile, "m^3", "patch aqueous phase volume"),
    ).unwrap();
    let external_source = PatchBoundExternalFreeSubstrate::new(
        patch, snapshot.clone(), external_state.clone(),
    ).unwrap();
    let cytosol = organism.cytosol().unwrap();
    let internal_source = SnapshotBoundInternalFreeSubstrate::new(
        organism.organism_id().clone(),
        cytosol,
        snapshot.clone(),
        &MaterialDefinitionId::new(GLUCOSE).unwrap(),
        1,
    ).unwrap();
    let gradient = crate::capability::FreeSubstrateGradientState::new(
        external_state,
        internal_source.state().clone(),
    ).unwrap();
    let activity = ChemicalActivityGradientState::new(
        profile.clone(),
        MaterialDefinitionId::new(GLUCOSE).unwrap(),
        1,
        evidence(&profile, "1", ParameterStatus::Approved, 0.9),
        evidence(&profile, "1", ParameterStatus::Approved, 0.3),
    ).unwrap();
    let membrane_area = evidence(
        &profile, "m^2", ParameterStatus::Approved,
        AreaSquareMetre::new(1.0e-12).unwrap(),
    );
    let context = D1EvaluationContext {
        state_revision: &snapshot,
        organism_id: organism.organism_id(),
        definition: &definition,
        instance,
        free_substrate: &gradient,
        external_source: Some(&external_source),
        internal_source: Some(&internal_source),
        chemical_activity: Some(&activity),
            chemical_activity_interval: None,
        membrane_area: Some(&membrane_area),
        realizer,
    };
    let evaluation = evaluate_d1(context);
    assert_eq!(evaluation.status(), D1EvaluationStatus::Eligible);
    let amount = evidence(
        &profile, "mol", ParameterStatus::Derived,
        AmountOfSubstanceMol::new(0.125).unwrap(),
    );
    let proposal = D1AcquisitionProposal::from_evaluation(&context, &evaluation, amount).unwrap();

    let operation_request = request(
        "request:d1-glucose-uptake",
        "mvs.glucose.selective_passive_uptake",
        "environment:patch:d1-source/material:glucose",
        "organism:d1-founder/R6",
    );
    let operation_execution = execution(
        "execution:d1-glucose-uptake", &operation_request, &snapshot,
    );
    let resulting_revision = SnapshotId::new("simulation:run:d1-public-entry:snapshot:2").unwrap();
    let operation_transaction = transaction(
        "transaction:d1-glucose-uptake",
        &operation_request,
        &operation_execution,
        &snapshot,
        &resulting_revision,
        PATCH,
        ORGANISM,
    );

    D1Fixture {
        state,
        proposal,
        source_coordinate,
        request: operation_request,
        execution: operation_execution,
        transaction: operation_transaction,
        resulting_revision,
    }
}

fn shared_d1_proposal(fixture: &D1Fixture) -> TransformationProposal {
    let definition = d1_transformation_definition(&ProfileId::new(PROFILE).unwrap());
    let amount = *fixture.proposal.amount().value().unwrap();
    let quantity = MaterialQuantity::Amount(amount);
    let transfer = TransformationMaterialTransfer::new(
        "environment-glucose",
        "r6-glucose",
        fixture.proposal.source_patch_id().as_str(),
        fixture.proposal.organism_id().as_str(),
        MaterialDefinitionReference::new(
            fixture.proposal.material_id().clone(),
            fixture.proposal.material_version(),
        ).unwrap(),
        quantity,
    ).unwrap();
    TransformationProposal::new(
        fixture.request.id().clone(),
        definition.id().clone(),
        definition.version(),
        fixture.proposal.snapshot_id().clone(),
        quantity,
        vec![transfer],
        Vec::new(),
        TransformationAtpEffect::neutral(),
    ).unwrap()
}

#[test]
fn shared_engine_requires_and_accepts_a_catalytic_capability_instance() {
    let fixture = fixture();
    let profile_id = ProfileId::new(PROFILE).unwrap();
    let mut definitions = crate::pg_pathway::glm_udp_glcnac_transformations(&profile_id);
    let definition = definitions.remove(0);
    let catalytic = crate::pg_pathway::m1_pg_catalytic_capabilities(&profile_id)
        .into_iter().next().unwrap();
    let capability_id = catalytic.capability_id().clone();
    let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
        .with_catalytic_capabilities(vec![catalytic.clone()]).unwrap()
        .with_required_capabilities(vec![
            CapabilityRequirement::new(capability_id.clone(), catalytic.definition_version()).unwrap(),
        ]).unwrap()
        .with_required_machinery_classes(vec![FunctionalMachineryClass::Fm06ConstituentProcessing]).unwrap()
        .with_transformations(vec![definition.clone()]).unwrap()
        .with_required_transformations(vec![
            TransformationRequirement::new(definition.id().clone(), definition.version()).unwrap(),
        ]).unwrap();

    let base = &fixture.state.runtime_state().organisms()[0];
    let structures = base.structures();
    let host = match base.machinery().contents() {
        FunctionalMachineryContents::Present(values) =>
            values.first().unwrap().host_structure().clone(),
        FunctionalMachineryContents::Unresolved => panic!("fixture machinery is resolved"),
    };
    let realizer = FunctionalRealizerState::new(
        capability_id.clone(),
        FunctionalMachineryClass::Fm06ConstituentProcessing,
        host.clone(),
        FunctionalRealizerCondition::Functional,
        Vec::new(),
    );
    let expression = CapabilityExpressionState::new(
        ParameterStatus::Approved,
        Some(1.0),
        provenance(&profile_id, "1", "test catalytic capability expression"),
        &profile_id,
    ).unwrap();
    let instance = CapabilityInstanceState::new_catalytic(
        &catalytic, host, expression,
    ).unwrap();
    let machinery_with_instance = OrganismMachineryState::new(
        FunctionalMachineryContents::Present(vec![realizer.clone()]),
        structures,
    ).unwrap().with_capability_instances(vec![instance]).unwrap();
    let organism_with_instance = OrganismStateAggregate::new(
        base.organism_id().clone(),
        base.spatial_state().clone(),
        base.materials().clone(),
        base.structures().clone(),
        machinery_with_instance,
        base.information().clone(),
        base.condition().clone(),
    ).unwrap();

    let machinery_without_instance = OrganismMachineryState::new(
        FunctionalMachineryContents::Present(vec![realizer]),
        structures,
    ).unwrap().with_capability_instances(Vec::new()).unwrap();
    let organism_without_instance = OrganismStateAggregate::new(
        base.organism_id().clone(),
        base.spatial_state().clone(),
        base.materials().clone(),
        base.structures().clone(),
        machinery_without_instance,
        base.information().clone(),
        base.condition().clone(),
    ).unwrap();

    let snapshot = fixture.proposal.snapshot_id().clone();
    let request = request(
        "request:m1-catalytic-runtime",
        definition.id().as_str(),
        "fructose-6-phosphate",
        "glucosamine-6-phosphate",
    );
    let extent = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0e-18).unwrap());
    let input_effects = definition.inputs().iter().map(|port|
        TransformationInputEffect::new(
            port.id(), "test:input-owner", port.material().clone(), extent,
        ).unwrap()
    ).collect();
    let output_effects = definition.outputs().iter().map(|port|
        TransformationOutputEffect::new(
            port.id(), "test:output-owner", port.material().clone(), extent,
        ).unwrap()
    ).collect();
    let proposal = TransformationProposal::new_with_port_effects(
        request.id().clone(),
        definition.id().clone(),
        definition.version(),
        snapshot.clone(),
        extent,
        input_effects,
        output_effects,
        Vec::new(),
        TransformationAtpEffect::neutral(),
    ).unwrap();

    let evaluate = |organism: &OrganismStateAggregate| {
        let context = TransformationEvaluationContext::new(&profile_id, &snapshot, None)
            .with_profile_definition(&profile)
            .with_profile_version(1)
            .with_organism(organism);
        TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(proposal.clone()),
        )
    };
    let accepted = evaluate(&organism_with_instance);
    assert_ne!(
        accepted.reason(),
        Some(TransformationEvaluationReason::RequiredCapabilityNotInstantiated),
        "the catalytic capability instance should satisfy the live machinery gate",
    );
    let missing = evaluate(&organism_without_instance);
    assert_eq!(
        missing.reason(),
        Some(TransformationEvaluationReason::RequiredCapabilityNotInstantiated),
    );
}

#[test]
fn shared_engine_accepts_only_a_profile_pinned_functional_capability_instance() {
    let fixture = fixture();
    let profile_id = ProfileId::new(PROFILE).unwrap();
    let capability = d1_definition(&profile_id);
    let definition = d1_transformation_definition(&profile_id);
    let profile = ProfileDefinition::new(profile_id.clone(), 1, vec![capability]).unwrap()
        .with_transformations(vec![definition.clone()]).unwrap();
    let organism = &fixture.state.runtime_state().organisms()[0];
    let snapshot = fixture.proposal.snapshot_id().clone();
    let catalog = material_catalog();
    let context = TransformationEvaluationContext::new(&profile_id, &snapshot, Some(&catalog))
        .with_profile_definition(&profile)
        .with_profile_version(1)
        .with_organism(organism);
    let evaluation = TransformationEngine::evaluate(
        &definition,
        &fixture.request,
        &context,
        TransformationRuleResult::proposed(shared_d1_proposal(&fixture)),
    );
    assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Valid);
    assert_eq!(evaluation.outcome(), TransformationEvaluationOutcome::Proposed);
}

#[test]
fn shared_engine_defers_required_capability_without_organism_state() {
    let fixture = fixture();
    let profile_id = ProfileId::new(PROFILE).unwrap();
    let definition = d1_transformation_definition(&profile_id);
    let profile = ProfileDefinition::new(profile_id.clone(), 1, vec![d1_definition(&profile_id)]).unwrap()
        .with_transformations(vec![definition.clone()]).unwrap();
    let snapshot = fixture.proposal.snapshot_id().clone();
    let catalog = material_catalog();
    let context = TransformationEvaluationContext::new(&profile_id, &snapshot, Some(&catalog))
        .with_profile_definition(&profile)
        .with_profile_version(1);
    let evaluation = TransformationEngine::evaluate(
        &definition,
        &fixture.request,
        &context,
        TransformationRuleResult::proposed(shared_d1_proposal(&fixture)),
    );
    assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Valid);
    assert_eq!(evaluation.outcome(), TransformationEvaluationOutcome::Deferred);
    assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::OrganismStateNotRetained));
}

#[test]
fn shared_engine_rejects_required_capability_missing_from_pinned_profile() {
    let fixture = fixture();
    let profile_id = ProfileId::new(PROFILE).unwrap();
    let definition = d1_transformation_definition(&profile_id);
    let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
        .with_transformations(vec![definition.clone()]).unwrap();
    let organism = &fixture.state.runtime_state().organisms()[0];
    let snapshot = fixture.proposal.snapshot_id().clone();
    let catalog = material_catalog();
    let context = TransformationEvaluationContext::new(&profile_id, &snapshot, Some(&catalog))
        .with_profile_definition(&profile)
        .with_profile_version(1)
        .with_organism(organism);
    let evaluation = TransformationEngine::evaluate(
        &definition,
        &fixture.request,
        &context,
        TransformationRuleResult::proposed(shared_d1_proposal(&fixture)),
    );
    assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
    assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::RequiredCapabilityDefinitionNotInProfile));
}

#[test]
fn shared_engine_rejects_a_profile_definition_from_a_different_pinned_version() {
    let fixture = fixture();
    let profile_id = ProfileId::new(PROFILE).unwrap();
    let definition = d1_transformation_definition(&profile_id);
    let profile = ProfileDefinition::new(profile_id.clone(), 2, vec![d1_definition(&profile_id)]).unwrap()
        .with_transformations(vec![definition.clone()]).unwrap();
    let organism = &fixture.state.runtime_state().organisms()[0];
    let snapshot = fixture.proposal.snapshot_id().clone();
    let catalog = material_catalog();
    let context = TransformationEvaluationContext::new(&profile_id, &snapshot, Some(&catalog))
        .with_profile_definition(&profile)
        .with_profile_version(1)
        .with_organism(organism);
    let evaluation = TransformationEngine::evaluate(
        &definition,
        &fixture.request,
        &context,
        TransformationRuleResult::proposed(shared_d1_proposal(&fixture)),
    );
    assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
    assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::ProfileMismatch));
}

#[test]
fn public_simulation_state_commits_balanced_r6_to_product_conversion_atomically() {
    let mut fixture = fixture();
    let profile = ProfileId::new(PROFILE).unwrap();
    let definition = r6_product_conversion_definition(&profile);
    let basis = fixture.state.state_revision().clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:2").unwrap();
    let mut request = request(
        "request:r6-product-conversion",
        R6_PRODUCT_CONVERSION,
        format!("{ORGANISM}/R6/{GLUCOSE}"),
        format!("{ORGANISM}/product-inventory/{LACTATE}"),
    );
    let mut execution = execution("execution:r6-product-conversion", &request, &basis);
    let transfer = TransformationMaterialTransfer::new_conversion(
        "r6-glucose",
        "lactate-product",
        ORGANISM,
        ORGANISM,
        MaterialDefinitionReference::new(MaterialDefinitionId::new(GLUCOSE).unwrap(), 1).unwrap(),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap()),
        MaterialDefinitionReference::new(MaterialDefinitionId::new(LACTATE).unwrap(), 1).unwrap(),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
    ).unwrap();
    let proposal = TransformationProposal::new(
        request.id().clone(),
        definition.id().clone(),
        definition.version(),
        basis.clone(),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap()),
        vec![transfer],
        vec![
            TransformationConstituentBalance::new(
                "C",
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.5).unwrap()),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.5).unwrap()),
            ).unwrap(),
            TransformationConstituentBalance::new(
                "H",
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
            ).unwrap(),
            TransformationConstituentBalance::new(
                "O",
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.5).unwrap()),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.5).unwrap()),
            ).unwrap(),
        ],
        TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.0).unwrap(),
            AmountOfSubstanceMol::new(0.5).unwrap(),
        ),
    ).unwrap();
    let transaction = Transaction::new(
        TransactionId::new("transaction:r6-product-conversion").unwrap(),
        &request,
        &execution,
        vec![CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap()],
        basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:R6-glucose-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:lactate-product-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::Constituent, "change:C-H-O-balance").unwrap(),
            StateChangeReference::new(StateChangeDomain::Energy, "change:ATP-production").unwrap(),
        ],
        vec![
            "conservation:carbon".into(),
            "conservation:hydrogen".into(),
            "conservation:oxygen".into(),
            "accounting:ATP-yield-per-extent".into(),
        ],
        resulting.as_str(),
        "evidence:test-r6-product-conversion",
        "order:test-r6-product-conversion",
    ).unwrap();

    // The specialized intracellular D2 adapter must not silently ignore
    // environmental phase-volume payloads it does not own.
    let unsupported_effect = TransformationPhaseVolumeEffect::supported(
        PATCH,
        TransformationPhaseVolumeCategory::Aqueous,
        TransformationPhaseVolumeDirection::Decrease,
        VolumeCubicMetre::new(0.001).unwrap(),
        "change:d2-unowned-environment-volume",
        "test:unsupported-d2-volume-basis",
        "test:d2-intracellular-route",
    ).unwrap();
    let unsupported_transaction = transaction.clone()
        .with_phase_volume_effects(std::slice::from_ref(&unsupported_effect));
    let mut rejected_state = fixture.state.clone();
    let mut rejected_request = request.clone();
    let mut rejected_execution = execution.clone();
    let result = rejected_state.commit_r6_product_conversion(
        &proposal,
        resulting.clone(),
        &mut rejected_request,
        &mut rejected_execution,
        unsupported_transaction,
    );
    assert_eq!(result, Err(crate::MaterialConversionCommitError::UnsupportedPhaseVolumeEffect));
    assert_eq!(rejected_state, fixture.state);
    assert_eq!(rejected_request, request);
    assert_eq!(rejected_execution, execution);

    let receipt = fixture.state.commit_r6_product_conversion(
        &proposal,
        resulting.clone(),
        &mut request,
        &mut execution,
        transaction,
    ).unwrap();

    assert_eq!(receipt.input_quantity_after(), AmountOfSubstanceMol::new(0.25).unwrap());
    assert_eq!(receipt.output_quantity_after(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()));
    assert_eq!(receipt.atp_reserve_after(), AmountOfSubstanceMol::new(0.5).unwrap());
    assert_eq!(fixture.state.state_revision(), &resulting);
    assert_eq!(request.latest_outcome(), Some(crate::request::OperationRequestOutcome::Committed));
    assert_eq!(fixture.state.transactions().transactions().len(), 2);

    let organism = &fixture.state.runtime_state().organisms()[0];
    let r6 = organism.materials().resources().pool(InternalResourceType::UsableCarbohydrates);
    let ResourcePoolContents::Present(glucose_entries) = r6.contents() else { panic!("R6 remains present") };
    assert_eq!(glucose_entries[0].quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap()));
    let crate::organism::OrganismProductInventoryContents::Present(products) =
        organism.materials().product_inventory().contents() else { panic!("product inventory is present") };
    assert_eq!(products[0].material_id(), &MaterialDefinitionId::new(LACTATE).unwrap());
    assert_eq!(products[0].quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()));
    assert_eq!(organism.materials().resources().atp_reserve().amount(), AmountOfSubstanceMol::new(0.5).unwrap());
    let crate::organism::CytosolicFreeSubstrateContents::Present(free) =
        organism.cytosol().unwrap().free_substrates() else { panic!("cytosolic evidence remains present") };
    assert_eq!(free[0].amount().value(), Some(&AmountOfSubstanceMol::new(0.25).unwrap()));
    assert_eq!(
        fixture.state.world().patch_at(PatchCoordinate::new(0, 0)).unwrap()
            .material_inventories().iter().find(|entry| entry.material_id() == &MaterialDefinitionId::new(GLUCOSE).unwrap())
            .unwrap().quantity(),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap()),
    );
}

#[test]
fn public_generic_transformation_dispatcher_evaluates_and_commits_multi_owner_effects() {
    let mut fixture = fixture();
    let profile = ProfileId::new(PROFILE).unwrap();
    let definition = generic_environment_to_acquired_definition(&profile);
    let basis = fixture.state.state_revision().clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:generic-1").unwrap();
    let mut request = request(
        "request:generic-environment-acquired",
        "mvs.test.environment_to_acquired",
        PATCH,
        format!("{ORGANISM}/acquired"),
    );
    let mut execution = execution("execution:generic-environment-acquired", &request, &basis);
    let transaction = transaction(
        "transaction:generic-environment-acquired",
        &request, &execution, &basis, &resulting, PATCH, ORGANISM,
    );
    let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
    let material = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1,
    ).unwrap();
    let proposal = TransformationProposal::new_with_port_effects(
        request.id().clone(), definition.id().clone(), definition.version(),
        basis.clone(), quantity,
        vec![TransformationInputEffect::new(
            "environment-source", PATCH, material.clone(), quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "acquired-destination", format!("{ORGANISM}/acquired"), material, quantity,
        ).unwrap()],
        Vec::new(), TransformationAtpEffect::neutral(),
    ).unwrap();

    fixture.state.commit_transformation(
        &proposal, resulting.clone(), None, None,
        &mut request, &mut execution, transaction,
    ).unwrap();

    assert_eq!(fixture.state.state_revision(), &resulting);
    assert_eq!(fixture.state.transactions().transactions().len(), 2);
    assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
    assert!(matches!(
        execution.events().last().map(|event| event.kind()),
        Some(crate::operation_execution::OperationExecutionEventKind::OutcomeRecorded {
            outcome: OperationRequestOutcome::Committed,
            transaction_id: Some(_),
        })
    ));
    let patch = &fixture.state.world().patches()[0];
    assert_eq!(patch.material_inventories().iter().find(|entry| entry.material_id().as_str() == LACTATE).unwrap().quantity(), MaterialQuantity::Amount(
        AmountOfSubstanceMol::new(1.0).unwrap(),
    ));
    assert_eq!(patch.phase_material_inventories().unwrap().iter().find(|entry| entry.material_id().as_str() == LACTATE).unwrap().quantity(), MaterialQuantity::Amount(
        AmountOfSubstanceMol::new(1.0).unwrap(),
    ));
    let organism = &fixture.state.runtime_state().organisms()[0];
    let AcquiredMaterialContents::Present(acquired) =
        organism.materials().acquired_material().contents() else {
        panic!("generic output credits the acquired-material owner");
    };
    assert_eq!(acquired.len(), 1);
    assert_eq!(acquired[0].material_id().as_str(), LACTATE);
    assert_eq!(acquired[0].quantity(), quantity);
}

#[test]
fn public_generic_transformation_dispatcher_rejects_insufficient_source_without_partial_commit() {
    let mut fixture = fixture();
    let profile = ProfileId::new(PROFILE).unwrap();
    let definition = generic_environment_to_acquired_definition(&profile);
    let basis = fixture.state.state_revision().clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:generic-fail").unwrap();
    let mut request = request(
        "request:generic-insufficient-source",
        "mvs.test.environment_to_acquired",
        PATCH,
        format!("{ORGANISM}/acquired"),
    );
    let mut execution = execution("execution:generic-insufficient-source", &request, &basis);
    let transaction = transaction(
        "transaction:generic-insufficient-source",
        &request, &execution, &basis, &resulting, PATCH, ORGANISM,
    );
    let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap());
    let material = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1,
    ).unwrap();
    let proposal = TransformationProposal::new_with_port_effects(
        request.id().clone(), definition.id().clone(), definition.version(),
        basis, quantity,
        vec![TransformationInputEffect::new(
            "environment-source", PATCH, material.clone(), quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "acquired-destination", format!("{ORGANISM}/acquired"), material, quantity,
        ).unwrap()],
        Vec::new(), TransformationAtpEffect::neutral(),
    ).unwrap();
    let before = fixture.state.clone();
    let request_before = request.clone();
    let execution_before = execution.clone();

    assert!(matches!(
        fixture.state.commit_transformation(
            &proposal, resulting, None, None,
            &mut request, &mut execution, transaction,
        ),
        Err(crate::TransformationExecutionCommitError::Staging(
            crate::runtime::TransformationCommitError::Candidate(
                crate::runtime::RuntimeStateError::Quantity(crate::quantity::QuantityError::Negative),
            ),
        )),
    ));
    assert_eq!(fixture.state, before);
    assert_eq!(request, request_before);
    assert_eq!(execution, execution_before);
}

#[test]
fn public_generic_transformation_dispatcher_commits_product_release_to_declared_environmental_phase() {
    let mut fixture = fixture_with_product_stock(true);
    let profile = ProfileId::new(PROFILE).unwrap();
    let definition = generic_product_to_environment_phase_definition(&profile);
    let basis = fixture.state.state_revision().clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:generic-product-release").unwrap();
    let mut request = request(
        "request:generic-product-release",
        "mvs.test.product_to_environment_phase",
        format!("{ORGANISM}/products"),
        PATCH,
    );
    let mut execution = execution("execution:generic-product-release", &request, &basis);
    let transaction = Transaction::new(
        TransactionId::new("transaction:generic-product-release").unwrap(),
        &request,
        &execution,
        vec![
            CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH).unwrap(),
        ],
        basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:product-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:environmental-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::PhaseVolume, "change:environment-aqueous-volume").unwrap(),
        ],
        vec!["conservation:product-to-explicit-environmental-phase".into()],
        resulting.as_str(),
        "evidence:generic-product-release",
        "order:generic-product-release",
    ).unwrap();
    let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
    let lactate = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1,
    ).unwrap();
    let proposal = TransformationProposal::new_with_port_effects(
        request.id().clone(),
        definition.id().clone(),
        definition.version(),
        basis,
        quantity,
        vec![TransformationInputEffect::new(
            "product-source", format!("{ORGANISM}/products"), lactate.clone(), quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "environmental-output", PATCH, lactate, quantity,
        ).unwrap()],
        Vec::new(),
        TransformationAtpEffect::neutral(),
    ).unwrap().with_phase_volume_effects(vec![
        TransformationPhaseVolumeEffect::supported(
            PATCH,
            TransformationPhaseVolumeCategory::Aqueous,
            TransformationPhaseVolumeDirection::Increase,
            VolumeCubicMetre::new(0.01).unwrap(),
            "change:environment-aqueous-volume",
            "test:explicit-aggregate-volume-basis",
            "test:synthetic-public-path-regression",
        ).unwrap(),
    ]);
    let transaction = transaction.with_phase_volume_effects(proposal.phase_volume_effects());
    let duplicate_transaction = transaction.clone();

    fixture.state.commit_transformation(
        &proposal, resulting.clone(), None, None,
        &mut request, &mut execution, transaction,
    ).unwrap();

    assert_eq!(fixture.state.state_revision(), &resulting);
    assert!(matches!(
        fixture.state.runtime_state().organisms()[0]
            .materials().product_inventory().contents(),
        OrganismProductInventoryContents::ExplicitlyAbsent,
    ));
    let patch = &fixture.state.world().patches()[0];
    let aqueous_volume = patch.phase_volumes().unwrap().aqueous().value();
    assert!((aqueous_volume - 2.01).abs() < 1.0e-12);
    assert_eq!(
        patch.material_inventories().iter()
            .find(|entry| entry.material_id().as_str() == LACTATE).unwrap().quantity(),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
    );
    let phase_entry = patch.phase_material_inventories().unwrap().iter()
        .find(|entry| entry.material_id().as_str() == LACTATE).unwrap();
    assert_eq!(phase_entry.phase(), PatchMaterialPhase::Aqueous);
    assert_eq!(phase_entry.quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()));
    assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
    let committed = fixture.state.transactions().transactions().last().unwrap();
    assert_eq!(committed.phase_volume_effects().len(), 1);
    assert_eq!(committed.phase_volume_effects()[0].patch_owner_ref(), PATCH);
    assert_eq!(committed.phase_volume_effects()[0].category(), TransformationPhaseVolumeCategory::Aqueous);
    assert!(matches!(
        committed.phase_volume_effects()[0].disposition(),
        crate::transaction::PhaseVolumeEffectRecordDisposition::Supported {
            state_change_reference, physical_basis, provenance, ..
        } if state_change_reference == "change:environment-aqueous-volume"
            && physical_basis == "test:explicit-aggregate-volume-basis"
            && provenance == "test:synthetic-public-path-regression"
    ));
    let duplicate_result = fixture.state.commit_transformation(
        &proposal, resulting.clone(), None, None,
        &mut request, &mut execution, duplicate_transaction,
    );
    assert!(duplicate_result.is_err());
    assert_eq!(fixture.state.state_revision(), &resulting);
    assert!((fixture.state.world().patches()[0].phase_volumes().unwrap().aqueous().value() - 2.01).abs() < 1.0e-12);
}


#[test]
fn public_generic_transformation_commits_material_and_volume_effects_across_two_patches_atomically() {
    let mut fixture = fixture_with_product_stock(true);
    let profile = ProfileId::new(PROFILE).unwrap();
    let definition = generic_product_to_two_environment_phases_definition(&profile);
    let basis = fixture.state.state_revision().clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:two-patch-release").unwrap();
    let mut request = request(
        "request:two-patch-release",
        "mvs.test.product_to_two_environment_phases",
        format!("{ORGANISM}/products"),
        PATCH,
    );
    let mut execution = execution("execution:two-patch-release", &request, &basis);
    let transaction = Transaction::new(
        TransactionId::new("transaction:two-patch-release").unwrap(),
        &request,
        &execution,
        vec![
            CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH_2).unwrap(),
        ],
        basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:product-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:product-debit-b").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:environment-credit-a").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:environment-credit-b").unwrap(),
            StateChangeReference::new(StateChangeDomain::PhaseVolume, "change:phase-volume-a").unwrap(),
            StateChangeReference::new(StateChangeDomain::PhaseVolume, "change:phase-volume-b").unwrap(),
            StateChangeReference::new(StateChangeDomain::Constituent, "change:constituent-conservation").unwrap(),
        ],
        vec!["conservation:two-patch-product-release".into()],
        resulting.as_str(),
        "evidence:two-patch-product-release",
        "order:two-patch-product-release",
    ).unwrap();
    let half = MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap());
    let lactate = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1,
    ).unwrap();
    let proposal = TransformationProposal::new_with_port_effects(
        request.id().clone(),
        definition.id().clone(),
        definition.version(),
        basis,
        half,
        vec![
            TransformationInputEffect::new(
                "product-source-a", format!("{ORGANISM}/products"), lactate.clone(), half,
            ).unwrap(),
            TransformationInputEffect::new(
                "product-source-b", format!("{ORGANISM}/products"), lactate.clone(), half,
            ).unwrap(),
        ],
        vec![
            TransformationOutputEffect::new(
                "environmental-output-a", PATCH, lactate.clone(), half,
            ).unwrap(),
            TransformationOutputEffect::new(
                "environmental-output-b", PATCH_2, lactate, half,
            ).unwrap(),
        ],
        vec![
            TransformationConstituentBalance::new(
                "C", MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
            ).unwrap(),
            TransformationConstituentBalance::new(
                "H", MaterialQuantity::Amount(AmountOfSubstanceMol::new(6.0).unwrap()),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(6.0).unwrap()),
            ).unwrap(),
            TransformationConstituentBalance::new(
                "O", MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
            ).unwrap(),
        ],
        TransformationAtpEffect::neutral(),
    ).unwrap().with_phase_volume_effects(vec![
        TransformationPhaseVolumeEffect::supported(
            PATCH,
            TransformationPhaseVolumeCategory::Aqueous,
            TransformationPhaseVolumeDirection::Increase,
            VolumeCubicMetre::new(0.01).unwrap(),
            "change:phase-volume-a",
            "test:explicit-volume-basis-a",
            "test:synthetic-two-patch-transfer",
        ).unwrap(),
        TransformationPhaseVolumeEffect::supported(
            PATCH_2,
            TransformationPhaseVolumeCategory::Aqueous,
            TransformationPhaseVolumeDirection::Increase,
            VolumeCubicMetre::new(0.01).unwrap(),
            "change:phase-volume-b",
            "test:explicit-volume-basis-b",
            "test:synthetic-two-patch-transfer",
        ).unwrap(),
    ]);
    let transaction = transaction.with_phase_volume_effects(proposal.phase_volume_effects());

    fixture.state.commit_transformation(
        &proposal, resulting.clone(), None, None,
        &mut request, &mut execution, transaction,
    ).unwrap();

    assert_eq!(fixture.state.state_revision(), &resulting);
    assert!(matches!(
        fixture.state.runtime_state().organisms()[0].materials().product_inventory().contents(),
        OrganismProductInventoryContents::ExplicitlyAbsent,
    ));
    for (id, expected_volume) in [(PATCH, 2.01), (PATCH_2, 2.01)] {
        let patch = fixture.state.world().patches().iter()
            .find(|patch| patch.id().as_str() == id).unwrap();
        assert!((patch.phase_volumes().unwrap().aqueous().value() - expected_volume).abs() < 1.0e-12);
        let expected_inventory = MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.5).unwrap());
        assert_eq!(
            patch.material_inventories().iter()
                .find(|entry| entry.material_id().as_str() == LACTATE).unwrap().quantity(),
            expected_inventory,
        );
        let phase_entry = patch.phase_material_inventories().unwrap().iter()
            .find(|entry| entry.material_id().as_str() == LACTATE).unwrap();
        assert_eq!(phase_entry.phase(), PatchMaterialPhase::Aqueous);
        assert_eq!(phase_entry.quantity(), expected_inventory);
    }
    assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
    let committed = fixture.state.transactions().transactions().last().unwrap();
    assert_eq!(committed.phase_volume_effects().len(), 2);
    assert_eq!(committed.phase_volume_effects()[0].patch_owner_ref(), PATCH);
    assert_eq!(committed.phase_volume_effects()[1].patch_owner_ref(), PATCH_2);
}

#[test]
fn public_two_patch_material_and_volume_transfer_rolls_back_every_owner_when_second_patch_overflows() {
    let mut fixture = fixture_with_product_stock(true);
    let profile = ProfileId::new(PROFILE).unwrap();
    let definition = generic_product_to_two_environment_phases_definition(&profile);
    let basis = fixture.state.state_revision().clone();
    let initial = fixture.state.clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:two-patch-release-overflow").unwrap();
    let mut request = request(
        "request:two-patch-release-overflow",
        "mvs.test.product_to_two_environment_phases",
        format!("{ORGANISM}/products"),
        PATCH,
    );
    let mut execution = execution("execution:two-patch-release-overflow", &request, &basis);
    let transaction = Transaction::new(
        TransactionId::new("transaction:two-patch-release-overflow").unwrap(),
        &request,
        &execution,
        vec![
            CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH_2).unwrap(),
        ],
        basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:product-debit-a").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:product-debit-b").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:environment-credit-a").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:environment-credit-b").unwrap(),
            StateChangeReference::new(StateChangeDomain::Constituent, "change:constituent-conservation").unwrap(),
            StateChangeReference::new(StateChangeDomain::PhaseVolume, "change:phase-volume-a").unwrap(),
            StateChangeReference::new(StateChangeDomain::PhaseVolume, "change:phase-volume-b").unwrap(),
        ],
        vec!["conservation:two-patch-product-release".into()],
        resulting.as_str(),
        "evidence:two-patch-product-release-overflow",
        "order:two-patch-product-release-overflow",
    ).unwrap();
    let half = MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap());
    let lactate = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1,
    ).unwrap();
    let proposal = TransformationProposal::new_with_port_effects(
        request.id().clone(),
        definition.id().clone(),
        definition.version(),
        basis,
        half,
        vec![
            TransformationInputEffect::new(
                "product-source-a", format!("{ORGANISM}/products"), lactate.clone(), half,
            ).unwrap(),
            TransformationInputEffect::new(
                "product-source-b", format!("{ORGANISM}/products"), lactate.clone(), half,
            ).unwrap(),
        ],
        vec![
            TransformationOutputEffect::new(
                "environmental-output-a", PATCH, lactate.clone(), half,
            ).unwrap(),
            TransformationOutputEffect::new(
                "environmental-output-b", PATCH_2, lactate, half,
            ).unwrap(),
        ],
        vec![
            TransformationConstituentBalance::new(
                "C", MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
            ).unwrap(),
            TransformationConstituentBalance::new(
                "H", MaterialQuantity::Amount(AmountOfSubstanceMol::new(6.0).unwrap()),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(6.0).unwrap()),
            ).unwrap(),
            TransformationConstituentBalance::new(
                "O", MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
            ).unwrap(),
        ],
        TransformationAtpEffect::neutral(),
    ).unwrap().with_phase_volume_effects(vec![
        TransformationPhaseVolumeEffect::supported(
            PATCH,
            TransformationPhaseVolumeCategory::Aqueous,
            TransformationPhaseVolumeDirection::Increase,
            VolumeCubicMetre::new(0.01).unwrap(),
            "change:phase-volume-a",
            "test:explicit-volume-basis-a",
            "test:synthetic-two-patch-transfer-overflow",
        ).unwrap(),
        TransformationPhaseVolumeEffect::supported(
            PATCH_2,
            TransformationPhaseVolumeCategory::Aqueous,
            TransformationPhaseVolumeDirection::Increase,
            VolumeCubicMetre::new(100.0).unwrap(),
            "change:phase-volume-b",
            "test:explicit-volume-basis-b",
            "test:synthetic-two-patch-transfer-overflow",
        ).unwrap(),
    ]);
    let transaction = transaction.with_phase_volume_effects(proposal.phase_volume_effects());

    let result = fixture.state.commit_transformation(
        &proposal, resulting, None, None,
        &mut request, &mut execution, transaction,
    );
    assert!(result.is_err());
    assert_eq!(fixture.state, initial);
    assert_eq!(request.latest_outcome(), None);
    assert_eq!(fixture.state.transactions().transactions().len(), initial.transactions().transactions().len());
    for id in [PATCH, PATCH_2] {
        let patch = fixture.state.world().patches().iter()
            .find(|patch| patch.id().as_str() == id).unwrap();
        assert_eq!(patch.phase_volumes().unwrap().aqueous().value(), 2.0);
        assert_eq!(
            patch.material_inventories().iter()
                .find(|entry| entry.material_id().as_str() == LACTATE).unwrap().quantity(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
        );
    }
    assert!(matches!(
        fixture.state.runtime_state().organisms()[0].materials().product_inventory().contents(),
        OrganismProductInventoryContents::Present(entries)
            if entries.iter().any(|entry| entry.material_id().as_str() == LACTATE
                && entry.quantity() == MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()))
    ));
}

#[test]
fn public_generic_transformation_dispatcher_rolls_back_product_release_when_phase_volume_exceeds_capacity() {
    let mut fixture = fixture_with_product_stock(true);
    let profile = ProfileId::new(PROFILE).unwrap();
    let definition = generic_product_to_environment_phase_definition(&profile);
    let basis = fixture.state.state_revision().clone();
    let initial_revision = basis.clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:phase-volume-overflow-release").unwrap();
    let mut request = request(
        "request:phase-volume-overflow-release",
        "mvs.test.product_to_environment_phase",
        format!("{ORGANISM}/products"),
        PATCH,
    );
    let mut execution = execution("execution:phase-volume-overflow-release", &request, &basis);
    let transaction = Transaction::new(
        TransactionId::new("transaction:phase-volume-overflow-release").unwrap(),
        &request,
        &execution,
        vec![
            CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH).unwrap(),
        ],
        basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:product-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:environmental-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::PhaseVolume, "change:environment-aqueous-volume").unwrap(),
        ],
        vec!["conservation:product-to-explicit-environmental-phase".into()],
        resulting.as_str(),
        "evidence:phase-volume-overflow-release",
        "order:phase-volume-overflow-release",
    ).unwrap();
    let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
    let lactate = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1,
    ).unwrap();
    let proposal = TransformationProposal::new_with_port_effects(
        request.id().clone(),
        definition.id().clone(),
        definition.version(),
        basis,
        quantity,
        vec![TransformationInputEffect::new(
            "product-source", format!("{ORGANISM}/products"), lactate.clone(), quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "environmental-output", PATCH, lactate, quantity,
        ).unwrap()],
        Vec::new(),
        TransformationAtpEffect::neutral(),
    ).unwrap().with_phase_volume_effects(vec![
        TransformationPhaseVolumeEffect::supported(
            PATCH,
            TransformationPhaseVolumeCategory::Aqueous,
            TransformationPhaseVolumeDirection::Increase,
            VolumeCubicMetre::new(100.0).unwrap(),
            "change:environment-aqueous-volume",
            "test:explicit-aggregate-volume-basis",
            "test:synthetic-public-path-regression",
        ).unwrap(),
    ]);
    let transaction = transaction.with_phase_volume_effects(proposal.phase_volume_effects());

    let result = fixture.state.commit_transformation(
        &proposal, resulting.clone(), None, None,
        &mut request, &mut execution, transaction,
    );
    assert!(result.is_err());
    assert_eq!(fixture.state.state_revision(), &initial_revision);
    assert_eq!(request.latest_outcome(), None);
    assert!(matches!(
        fixture.state.runtime_state().organisms()[0].materials().product_inventory().contents(),
        OrganismProductInventoryContents::Present(entries)
            if entries.iter().any(|entry| entry.material_id().as_str() == LACTATE
                && entry.quantity() == MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()))
    ));
    let patch = &fixture.state.world().patches()[0];
    assert_eq!(patch.phase_volumes().unwrap().aqueous().value(), 2.0);
    assert_eq!(
        patch.material_inventories().iter()
            .find(|entry| entry.material_id().as_str() == LACTATE).unwrap().quantity(),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
    );
}

#[test]
fn public_generic_transformation_dispatcher_rejects_phase_volume_without_exact_state_change_reference() {
    let mut fixture = fixture_with_product_stock(true);
    let profile = ProfileId::new(PROFILE).unwrap();
    let definition = generic_product_to_environment_phase_definition(&profile);
    let basis = fixture.state.state_revision().clone();
    let initial_revision = basis.clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:phase-volume-missing-reference").unwrap();
    let mut request = request(
        "request:phase-volume-missing-reference",
        "mvs.test.product_to_environment_phase",
        format!("{ORGANISM}/products"),
        PATCH,
    );
    let mut execution = execution("execution:phase-volume-missing-reference", &request, &basis);
    let transaction = Transaction::new(
        TransactionId::new("transaction:phase-volume-missing-reference").unwrap(),
        &request,
        &execution,
        vec![
            CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH).unwrap(),
        ],
        basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:product-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:environmental-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::PhaseVolume, "change:wrong-phase-volume-reference").unwrap(),
        ],
        vec!["conservation:product-to-explicit-environmental-phase".into()],
        resulting.as_str(),
        "evidence:phase-volume-missing-reference",
        "order:phase-volume-missing-reference",
    ).unwrap();
    let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
    let lactate = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1,
    ).unwrap();
    let proposal = TransformationProposal::new_with_port_effects(
        request.id().clone(),
        definition.id().clone(),
        definition.version(),
        basis,
        quantity,
        vec![TransformationInputEffect::new(
            "product-source", format!("{ORGANISM}/products"), lactate.clone(), quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "environmental-output", PATCH, lactate, quantity,
        ).unwrap()],
        Vec::new(),
        TransformationAtpEffect::neutral(),
    ).unwrap().with_phase_volume_effects(vec![
        TransformationPhaseVolumeEffect::supported(
            PATCH,
            TransformationPhaseVolumeCategory::Aqueous,
            TransformationPhaseVolumeDirection::Increase,
            VolumeCubicMetre::new(0.01).unwrap(),
            "change:environment-aqueous-volume",
            "test:explicit-aggregate-volume-basis",
            "test:synthetic-public-path-regression",
        ).unwrap(),
    ]);

    let result = fixture.state.commit_transformation(
        &proposal, resulting.clone(), None, None,
        &mut request, &mut execution, transaction,
    );
    assert!(result.is_err());
    assert_eq!(fixture.state.state_revision(), &initial_revision);
    assert_eq!(request.latest_outcome(), None);
    assert!(matches!(
        fixture.state.runtime_state().organisms()[0].materials().product_inventory().contents(),
        OrganismProductInventoryContents::Present(entries)
            if entries.iter().any(|entry| entry.material_id().as_str() == LACTATE
                && entry.quantity() == MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()))
    ));
    let patch = &fixture.state.world().patches()[0];
    assert_eq!(patch.phase_volumes().unwrap().aqueous().value(), 2.0);
    assert_eq!(
        patch.material_inventories().iter()
            .find(|entry| entry.material_id().as_str() == LACTATE).unwrap().quantity(),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
    );
}
#[test]
fn public_generic_transformation_dispatcher_commits_two_independent_inputs_and_outputs() {
    let mut fixture = fixture();
    let profile = ProfileId::new(PROFILE).unwrap();
    let definition = generic_multi_port_acquisition_definition(&profile);
    let basis = fixture.state.state_revision().clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:generic-multi-port").unwrap();
    let mut request = request(
        "request:generic-multi-port",
        "mvs.test.multi_port_acquisition",
        PATCH,
        format!("{ORGANISM}/acquired"),
    );
    let mut execution = execution("execution:generic-multi-port", &request, &basis);
    let transaction = Transaction::new(
        TransactionId::new("transaction:generic-multi-port").unwrap(),
        &request,
        &execution,
        vec![
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap(),
        ],
        basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:lactate-debit-a").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:lactate-debit-b").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:lactate-credit-a").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:lactate-credit-b").unwrap(),
            StateChangeReference::new(StateChangeDomain::Constituent, "change:multi-port-ledger").unwrap(),
        ],
        vec!["conservation:two-independent-lactate-ports".into()],
        resulting.as_str(),
        "evidence:generic-multi-port",
        "order:generic-multi-port",
    ).unwrap();
    let amount = AmountOfSubstanceMol::new(1.0).unwrap();
    let quantity = MaterialQuantity::Amount(amount);
    let lactate = MaterialDefinitionReference::new(MaterialDefinitionId::new(LACTATE).unwrap(), 1).unwrap();
    let proposal = TransformationProposal::new_with_port_effects(
        request.id().clone(), definition.id().clone(), definition.version(),
        basis, quantity,
        vec![
            TransformationInputEffect::new("lactate-source-a", PATCH, lactate.clone(), quantity).unwrap(),
            TransformationInputEffect::new("lactate-source-b", PATCH, lactate.clone(), quantity).unwrap(),
        ],
        vec![
            TransformationOutputEffect::new("lactate-acquired-a", format!("{ORGANISM}/acquired"), lactate.clone(), quantity).unwrap(),
            TransformationOutputEffect::new("lactate-acquired-b", format!("{ORGANISM}/acquired"), lactate, quantity).unwrap(),
        ],
        vec![
            TransformationConstituentBalance::new(
                "C", MaterialQuantity::Amount(AmountOfSubstanceMol::new(6.0).unwrap()),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(6.0).unwrap()),
            ).unwrap(),
            TransformationConstituentBalance::new(
                "H", MaterialQuantity::Amount(AmountOfSubstanceMol::new(12.0).unwrap()),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(12.0).unwrap()),
            ).unwrap(),
            TransformationConstituentBalance::new(
                "O", MaterialQuantity::Amount(AmountOfSubstanceMol::new(6.0).unwrap()),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(6.0).unwrap()),
            ).unwrap(),
        ],
        TransformationAtpEffect::neutral(),
    ).unwrap();

    fixture.state.commit_transformation(
        &proposal, resulting.clone(), None, None,
        &mut request, &mut execution, transaction,
    ).unwrap();

    assert_eq!(fixture.state.state_revision(), &resulting);
    let acquired = fixture.state.runtime_state().organisms()[0]
        .materials().acquired_material().contents();
    let AcquiredMaterialContents::Present(entries) = acquired else {
        panic!("both independent output ports are credited to acquired material");
    };
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].material_id().as_str(), LACTATE);
    assert_eq!(entries[0].quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()));
    let patch = &fixture.state.world().patches()[0];
    assert!(!patch.material_inventories().iter().any(|entry| entry.material_id().as_str() == LACTATE));
    assert!(!patch.phase_material_inventories().unwrap().iter().any(|entry| entry.material_id().as_str() == LACTATE));
    assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
}

#[test]
fn public_d5_mur_i_conversion_consumes_identified_l_glutamate_from_mixed_r2_atomically() {
    let mut fixture = fixture_with_d5_precursors();
    let basis = fixture.state.state_revision().clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:d5-murI").unwrap();
    let mut request = request(
        "request:d5-murI-glutamate",
        D5_GLUTAMATE_TRANSFORMATION,
        format!("{ORGANISM}/R2"),
        format!("{ORGANISM}/R2"),
    );
    let mut execution = execution("execution:d5-murI-glutamate", &request, &basis);
    let transaction = Transaction::new(
        TransactionId::new("transaction:d5-murI-glutamate").unwrap(),
        &request,
        &execution,
        vec![CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap()],
        basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:r2-l-glutamate-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:r2-d-glutamate-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::Constituent, "change:glutamate-enantiomerization-balance").unwrap(),
        ],
        vec!["conservation:l-glutamate-to-d-glutamate:C5H9NO4".to_owned()],
        resulting.as_str(),
        "evidence:d5-murI-glutamate",
        "order:d5-murI-glutamate",
    ).unwrap();
    let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
    let l_glutamate = MaterialDefinitionReference::new(MaterialDefinitionId::new(L_GLUTAMATE).unwrap(), 1).unwrap();
    let d_glutamate = MaterialDefinitionReference::new(MaterialDefinitionId::new(D_GLUTAMATE).unwrap(), 1).unwrap();
    let proposal = TransformationProposal::new_with_port_effects(
        request.id().clone(),
        TransformationDefinitionId::new(D5_GLUTAMATE_TRANSFORMATION).unwrap(),
        1,
        basis,
        quantity,
        vec![TransformationInputEffect::new(
            "l-glutamate-in", format!("{ORGANISM}/R2"), l_glutamate, quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "d-glutamate-out", format!("{ORGANISM}/R2"), d_glutamate, quantity,
        ).unwrap()],
        vec![
            TransformationConstituentBalance::new("C", MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("H", MaterialQuantity::Amount(AmountOfSubstanceMol::new(9.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(9.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("N", MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("O", MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap())).unwrap(),
        ],
        TransformationAtpEffect::neutral(),
    ).unwrap();

    fixture.state.commit_transformation(
        &proposal, resulting.clone(), None, Some(ORGANISM),
        &mut request, &mut execution, transaction,
    ).unwrap();

    assert_eq!(fixture.state.state_revision(), &resulting);
    assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
    assert_eq!(fixture.state.transactions().transactions().len(), 2);
    let organism = &fixture.state.runtime_state().organisms()[0];
    assert!(matches!(organism.materials().acquired_material().contents(), AcquiredMaterialContents::ExplicitlyAbsent));
    let ResourcePoolContents::Mixed(r2) = organism.materials().resources()
        .pool(InternalResourceType::AminoAcidBuildingBlocks).contents() else {
        panic!("D5 glutamate processing must preserve mixed R2");
    };
    assert!(r2.identified().iter().all(|entry| entry.material_id().as_str() != L_GLUTAMATE));
    assert_eq!(r2.identified().iter().find(|entry| entry.material_id().as_str() == D_GLUTAMATE).unwrap().quantity(), quantity);
    assert_eq!(r2.identified().iter().find(|entry| entry.material_id().as_str() == L_ASPARTATE).unwrap().quantity(), quantity);
    assert_eq!(r2.unresolved_remainder(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()));
}

#[test]
fn public_d5_rac_d_conversion_consumes_identified_l_aspartate_from_mixed_r2_atomically() {
    let mut fixture = fixture_with_d5_precursors();
    let basis = fixture.state.state_revision().clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:d5-racD").unwrap();
    let mut request = request(
        "request:d5-racD-aspartate",
        D5_ASPARTATE_TRANSFORMATION,
        format!("{ORGANISM}/R2"),
        format!("{ORGANISM}/R2"),
    );
    let mut execution = execution("execution:d5-racD-aspartate", &request, &basis);
    let transaction = Transaction::new(
        TransactionId::new("transaction:d5-racD-aspartate").unwrap(),
        &request,
        &execution,
        vec![CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap()],
        basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:r2-l-aspartate-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:r2-d-aspartate-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::Constituent, "change:aspartate-enantiomerization-balance").unwrap(),
        ],
        vec!["conservation:l-aspartate-to-d-aspartate:C4H7NO4".to_owned()],
        resulting.as_str(),
        "evidence:d5-racD-aspartate",
        "order:d5-racD-aspartate",
    ).unwrap();
    let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
    let l_aspartate = MaterialDefinitionReference::new(MaterialDefinitionId::new(L_ASPARTATE).unwrap(), 1).unwrap();
    let d_aspartate = MaterialDefinitionReference::new(MaterialDefinitionId::new(D_ASPARTATE).unwrap(), 1).unwrap();
    let proposal = TransformationProposal::new_with_port_effects(
        request.id().clone(),
        TransformationDefinitionId::new(D5_ASPARTATE_TRANSFORMATION).unwrap(),
        1,
        basis,
        quantity,
        vec![TransformationInputEffect::new(
            "l-aspartate-in", format!("{ORGANISM}/R2"), l_aspartate, quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "d-aspartate-out", format!("{ORGANISM}/R2"), d_aspartate, quantity,
        ).unwrap()],
        vec![
            TransformationConstituentBalance::new("C", MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("H", MaterialQuantity::Amount(AmountOfSubstanceMol::new(7.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(7.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("N", MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("O", MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap())).unwrap(),
        ],
        TransformationAtpEffect::neutral(),
    ).unwrap();

    fixture.state.commit_transformation(
        &proposal, resulting.clone(), None, Some(ORGANISM),
        &mut request, &mut execution, transaction,
    ).unwrap();

    assert_eq!(fixture.state.state_revision(), &resulting);
    assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
    assert_eq!(fixture.state.transactions().transactions().len(), 2);
    let organism = &fixture.state.runtime_state().organisms()[0];
    assert!(matches!(organism.materials().acquired_material().contents(), AcquiredMaterialContents::ExplicitlyAbsent));
    let ResourcePoolContents::Mixed(r2) = organism.materials().resources()
        .pool(InternalResourceType::AminoAcidBuildingBlocks).contents() else {
        panic!("D5 aspartate racemization must preserve mixed R2");
    };
    assert!(r2.identified().iter().all(|entry| entry.material_id().as_str() != L_ASPARTATE));
    assert_eq!(r2.identified().iter().find(|entry| entry.material_id().as_str() == L_GLUTAMATE).unwrap().quantity(), quantity);
    assert_eq!(r2.identified().iter().find(|entry| entry.material_id().as_str() == D_ASPARTATE).unwrap().quantity(), quantity);
    assert_eq!(r2.unresolved_remainder(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()));
}

#[test]
fn public_d4_glutamate_acquisition_flows_into_d5_mur_i_processing_in_one_run() {
    let mut fixture = fixture_with_d4_d5_glutamate();
    let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
    let l_glutamate = MaterialDefinitionReference::new(MaterialDefinitionId::new(L_GLUTAMATE).unwrap(), 1).unwrap();

    // D4: finite local aqueous source → mixed R2 amino-acid pool + ATP debit.
    let d4_basis = fixture.state.state_revision().clone();
    let d4_revision = SnapshotId::new("simulation:run:d1-public-entry:snapshot:d4-glutamate").unwrap();
    let mut d4_request = request(
        "request:d4-glnpq-glutamate",
        D4_GLUTAMATE_TRANSFORMATION,
        PATCH,
        format!("{ORGANISM}/R2"),
    );
    let mut d4_execution = execution("execution:d4-glnpq-glutamate", &d4_request, &d4_basis);
    let d4_transaction = Transaction::new(
        TransactionId::new("transaction:d4-glnpq-glutamate").unwrap(),
        &d4_request,
        &d4_execution,
        vec![
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap(),
        ],
        d4_basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:environment-l-glutamate-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:r2-l-glutamate-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::Energy, "change:glnpq-atp-debit").unwrap(),
        ],
        vec!["conservation:identity-preserving-l-glutamate-uptake".to_owned()],
        d4_revision.as_str(),
        "evidence:d4-glnpq-glutamate",
        "order:d4-glnpq-glutamate",
    ).unwrap();
    let d4_proposal = TransformationProposal::new_with_port_effects(
        d4_request.id().clone(),
        TransformationDefinitionId::new(D4_GLUTAMATE_TRANSFORMATION).unwrap(),
        1,
        d4_basis,
        quantity,
        vec![TransformationInputEffect::new(
            "environment-l-glutamate", PATCH, l_glutamate.clone(), quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "r2-l-glutamate", format!("{ORGANISM}/R2"), l_glutamate.clone(), quantity,
        ).unwrap()],
        Vec::new(),
        TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.1).unwrap(),
            AmountOfSubstanceMol::new(0.0).unwrap(),
        ),
    ).unwrap();
    let d4_source_patch = fixture.state.world()
        .patch_at(PatchCoordinate::new(0, 0)).unwrap();
    let d4_source_deficit = crate::target_demand::derive_environmental_source_deficit(
        MaterialDefinitionReference::new(
            MaterialDefinitionId::new(L_GLUTAMATE).unwrap(), 1,
        ).unwrap(),
        quantity,
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
    ).unwrap().unwrap();
    let d4_source_match = crate::d4_source::D4AqueousSourceMatch::derive(
        d4_source_patch, &d4_source_deficit,
    ).unwrap();
    assert_eq!(d4_source_match.matched_amount(), AmountOfSubstanceMol::new(1.0).unwrap());
    fixture.state.commit_d4_aqueous_acquisition(
        &d4_source_match,
        &d4_proposal,
        d4_revision.clone(),
        Some(&format!("{ORGANISM}/atp")),
        Some(ORGANISM),
        &mut d4_request,
        &mut d4_execution,
        d4_transaction,
    ).unwrap();
    assert_eq!(d4_request.latest_outcome(), Some(OperationRequestOutcome::Committed));
    assert_eq!(
        fixture.state.runtime_state().organisms()[0].materials().resources().atp_reserve().amount(),
        AmountOfSubstanceMol::new(0.9).unwrap(),
    );
    let d4_organism = &fixture.state.runtime_state().organisms()[0];
    let ResourcePoolContents::Mixed(r2_after_d4) = d4_organism.materials().resources()
        .pool(InternalResourceType::AminoAcidBuildingBlocks).contents() else {
        panic!("D4 must credit the existing mixed R2 pool without coarsening it");
    };
    let d4_glutamate = r2_after_d4.identified().iter()
        .find(|entry| entry.material_id().as_str() == L_GLUTAMATE).unwrap();
    assert_eq!(d4_glutamate.material_version(), 1);
    assert_eq!(d4_glutamate.quantity(), quantity);
    assert_eq!(r2_after_d4.unresolved_remainder(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()));
    assert_eq!(r2_after_d4.identified().len(), 2);
    let patch_after_d4 = fixture.state.world().patch_at(PatchCoordinate::new(0, 0)).unwrap();
    let remaining_l_glutamate = patch_after_d4.phase_material_inventories().unwrap().iter()
        .find(|entry| entry.material_id().as_str() == L_GLUTAMATE)
        .map(|entry| entry.quantity())
        .unwrap_or(MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()));
    assert_eq!(
        remaining_l_glutamate,
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
    );

    // D5: the identified L-form is consumed from mixed R2; D-glutamate returns to R2.
    let d5_basis = fixture.state.state_revision().clone();
    let d5_revision = SnapshotId::new("simulation:run:d1-public-entry:snapshot:d5-glutamate").unwrap();
    let mut d5_request = request(
        "request:d5-murI-after-d4",
        D5_GLUTAMATE_TRANSFORMATION,
        format!("{ORGANISM}/R2"),
        format!("{ORGANISM}/R2"),
    );
    let mut d5_execution = execution("execution:d5-murI-after-d4", &d5_request, &d5_basis);
    let d5_transaction = Transaction::new(
        TransactionId::new("transaction:d5-murI-after-d4").unwrap(),
        &d5_request,
        &d5_execution,
        vec![CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap()],
        d5_basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:r2-l-glutamate-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:r2-d-glutamate-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::Constituent, "change:glutamate-racemization-balance").unwrap(),
        ],
        vec!["conservation:l-glutamate-to-d-glutamate:C5H9NO4".to_owned()],
        d5_revision.as_str(),
        "evidence:d5-murI-after-d4",
        "order:d5-murI-after-d4",
    ).unwrap();
    let d_glutamate = MaterialDefinitionReference::new(MaterialDefinitionId::new(D_GLUTAMATE).unwrap(), 1).unwrap();
    let d5_proposal = TransformationProposal::new_with_port_effects(
        d5_request.id().clone(),
        TransformationDefinitionId::new(D5_GLUTAMATE_TRANSFORMATION).unwrap(),
        1,
        d5_basis,
        quantity,
        vec![TransformationInputEffect::new(
            "l-glutamate-in", format!("{ORGANISM}/R2"), l_glutamate, quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "d-glutamate-out", format!("{ORGANISM}/R2"), d_glutamate, quantity,
        ).unwrap()],
        vec![
            TransformationConstituentBalance::new("C", MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("H", MaterialQuantity::Amount(AmountOfSubstanceMol::new(9.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(9.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("N", MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("O", MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap())).unwrap(),
        ],
        TransformationAtpEffect::neutral(),
    ).unwrap();
    fixture.state.commit_transformation(
        &d5_proposal,
        d5_revision.clone(),
        None,
        Some(ORGANISM),
        &mut d5_request,
        &mut d5_execution,
        d5_transaction,
    ).unwrap();

    assert_eq!(fixture.state.state_revision(), &d5_revision);
    assert_eq!(d5_request.latest_outcome(), Some(OperationRequestOutcome::Committed));
    assert_eq!(fixture.state.transactions().transactions().len(), 3);
    let organism = &fixture.state.runtime_state().organisms()[0];
    let ResourcePoolContents::Mixed(r2_after_d5) = organism.materials().resources()
        .pool(InternalResourceType::AminoAcidBuildingBlocks).contents() else {
        panic!("D5 must preserve the mixed R2 pool");
    };
    assert!(r2_after_d5.identified().iter().all(|entry| entry.material_id().as_str() != L_GLUTAMATE));
    let d5_d_glutamate = r2_after_d5.identified().iter()
        .find(|entry| entry.material_id().as_str() == D_GLUTAMATE).unwrap();
    assert_eq!(d5_d_glutamate.material_version(), 1);
    assert_eq!(d5_d_glutamate.quantity(), quantity);
    assert_eq!(r2_after_d5.unresolved_remainder(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()));
    assert_eq!(r2_after_d5.identified().len(), 2);
    assert_eq!(organism.materials().resources().atp_reserve().amount(), AmountOfSubstanceMol::new(0.9).unwrap());
}

#[test]
fn public_d4_glnpq_glutamine_acquisition_debits_source_and_atp_atomically() {
    let mut fixture = fixture_with_d4_d5_glutamate();
    let basis = fixture.state.state_revision().clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:d4-glutamine").unwrap();
    let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
    let material = MaterialDefinitionReference::new(MaterialDefinitionId::new(L_GLUTAMINE).unwrap(), 1).unwrap();
    let mut request = request(
        "request:d4-glnpq-glutamine",
        D4_GLUTAMINE_TRANSFORMATION,
        PATCH,
        format!("{ORGANISM}/R2"),
    );
    let mut execution = execution("execution:d4-glnpq-glutamine", &request, &basis);
    let transaction = Transaction::new(
        TransactionId::new("transaction:d4-glnpq-glutamine").unwrap(),
        &request,
        &execution,
        vec![
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap(),
        ],
        basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:environment-l-glutamine-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:r2-l-glutamine-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::Energy, "change:glnpq-glutamine-atp-debit").unwrap(),
        ],
        vec!["conservation:identity-preserving-l-glutamine-uptake".to_owned()],
        resulting.as_str(),
        "evidence:d4-glnpq-glutamine",
        "order:d4-glnpq-glutamine",
    ).unwrap();
    let proposal = TransformationProposal::new_with_port_effects(
        request.id().clone(),
        TransformationDefinitionId::new(D4_GLUTAMINE_TRANSFORMATION).unwrap(),
        1,
        basis,
        quantity,
        vec![TransformationInputEffect::new(
            "environment-l-glutamine", PATCH, material.clone(), quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "r2-l-glutamine", format!("{ORGANISM}/R2"), material, quantity,
        ).unwrap()],
        Vec::new(),
        TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.1).unwrap(),
            AmountOfSubstanceMol::new(0.0).unwrap(),
        ),
    ).unwrap();

    let source_patch = fixture.state.world().patch_at(PatchCoordinate::new(0, 0)).unwrap();
    let source_deficit = crate::target_demand::derive_environmental_source_deficit(
        MaterialDefinitionReference::new(
            MaterialDefinitionId::new(L_GLUTAMINE).unwrap(), 1,
        ).unwrap(),
        quantity,
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
    ).unwrap().unwrap();
    let source_match = crate::d4_source::D4AqueousSourceMatch::derive(
        source_patch, &source_deficit,
    ).unwrap();
    assert_eq!(source_match.matched_amount(), AmountOfSubstanceMol::new(1.0).unwrap());
    assert_eq!(source_match.unmet_amount(), AmountOfSubstanceMol::new(0.0).unwrap());

    fixture.state.commit_d4_aqueous_acquisition(
        &source_match,
        &proposal,
        resulting.clone(),
        Some(&format!("{ORGANISM}/atp")),
        Some(ORGANISM),
        &mut request,
        &mut execution,
        transaction,
    ).unwrap();

    assert_eq!(fixture.state.state_revision(), &resulting);
    assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
    let organism = &fixture.state.runtime_state().organisms()[0];
    let ResourcePoolContents::Mixed(r2) = organism.materials().resources()
        .pool(InternalResourceType::AminoAcidBuildingBlocks).contents() else {
        panic!("D4 glutamine uptake must credit the mixed R2 pool");
    };
    assert_eq!(r2.identified().iter().find(|entry| entry.material_id().as_str() == L_GLUTAMINE).unwrap().quantity(), quantity);
    assert_eq!(r2.unresolved_remainder(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()));
    assert_eq!(organism.materials().resources().atp_reserve().amount(), AmountOfSubstanceMol::new(0.9).unwrap());
    let patch = fixture.state.world().patch_at(PatchCoordinate::new(0, 0)).unwrap();
    let remaining = patch.phase_material_inventories().unwrap().iter()
        .find(|entry| entry.material_id().as_str() == L_GLUTAMINE)
        .map(|entry| entry.quantity())
        .unwrap_or(MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()));
    assert_eq!(remaining, MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()));
}

#[test]
fn public_generic_identity_preserving_acquisition_debits_atp_in_the_same_commit() {
    let mut fixture = fixture_with_product_stock_and_atp(false, 1.0);
    let profile = ProfileId::new(PROFILE).unwrap();
    let definition = generic_environment_to_acquired_identity_with_atp(&profile);
    let basis = fixture.state.state_revision().clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:identity-atp").unwrap();
    let mut request = request(
        "request:identity-atp-acquisition",
        "mvs.test.environment_to_acquired_identity_atp",
        PATCH,
        format!("{ORGANISM}/acquired"),
    );
    let mut execution = execution("execution:identity-atp-acquisition", &request, &basis);
    let transaction = Transaction::new(
        TransactionId::new("transaction:identity-atp-acquisition").unwrap(),
        &request,
        &execution,
        vec![
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap(),
        ],
        basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:environment-source-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:acquired-material-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::Energy, "change:ATP-uptake-debit").unwrap(),
        ],
        vec!["conservation:identity-preserving-atp-coupled-acquisition".to_owned()],
        resulting.as_str(),
        "evidence:identity-atp-acquisition",
        "order:identity-atp-acquisition",
    ).unwrap();
    let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
    let material = MaterialDefinitionReference::new(MaterialDefinitionId::new(LACTATE).unwrap(), 1).unwrap();
    let proposal = TransformationProposal::new_with_port_effects(
        request.id().clone(), definition.id().clone(), definition.version(),
        basis, quantity,
        vec![TransformationInputEffect::new(
            "environment-source", PATCH, material.clone(), quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "acquired-destination", format!("{ORGANISM}/acquired"), material, quantity,
        ).unwrap()],
        Vec::new(),
        TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.1).unwrap(),
            AmountOfSubstanceMol::new(0.0).unwrap(),
        ),
    ).unwrap();

    fixture.state.commit_transformation(
        &proposal, resulting.clone(), Some(&format!("{ORGANISM}/atp")), None,
        &mut request, &mut execution, transaction,
    ).unwrap();

    assert_eq!(fixture.state.state_revision(), &resulting);
    assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
    assert_eq!(fixture.state.transactions().transactions().len(), 2);
    assert_eq!(
        fixture.state.runtime_state().organisms()[0].materials().resources().atp_reserve().amount(),
        AmountOfSubstanceMol::new(0.9).unwrap(),
    );
    let AcquiredMaterialContents::Present(acquired) = fixture.state.runtime_state().organisms()[0]
        .materials().acquired_material().contents() else {
        panic!("D4 uptake credits one authoritative acquired-material inventory");
    };
    assert_eq!(acquired.len(), 1);
    assert_eq!(acquired[0].material_id().as_str(), LACTATE);
    assert_eq!(acquired[0].quantity(), quantity);
    let patch = fixture.state.world().patch_at(PatchCoordinate::new(0, 0)).unwrap();
    assert_eq!(
        patch.phase_material_inventories().unwrap().iter()
            .find(|entry| entry.material_id().as_str() == LACTATE).unwrap().quantity(),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
    );
}

#[test]
fn public_generic_transformation_dispatcher_binds_and_commits_explicit_atp_owner() {
    let mut fixture = fixture();
    let profile = ProfileId::new(PROFILE).unwrap();
    let definition = generic_environment_to_acquired_definition_with_atp(
        &profile,
        "mvs.test.environment_to_acquired_atp",
        TransformationAtpSpecification::PerExtent {
            consumed: RationalCoefficient::new(0, 1).unwrap(),
            produced: RationalCoefficient::new(1, 1).unwrap(),
        },
    );
    let basis = fixture.state.state_revision().clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:generic-atp").unwrap();
    let mut request = request(
        "request:generic-atp-credit",
        "mvs.test.environment_to_acquired_atp",
        PATCH,
        format!("{ORGANISM}/acquired"),
    );
    let mut execution = execution("execution:generic-atp-credit", &request, &basis);
    let transaction = Transaction::new(
        TransactionId::new("transaction:generic-atp-credit").unwrap(),
        &request,
        &execution,
        vec![
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap(),
        ],
        basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:lactate-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:acquired-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::Constituent, "change:constituent-ledger").unwrap(),
            StateChangeReference::new(StateChangeDomain::Energy, "change:ATP-credit").unwrap(),
        ],
        vec!["conservation:lactate-transfer-and-explicit-ATP-yield".into()],
        resulting.as_str(),
        "evidence:generic-atp-credit",
        "order:generic-atp-credit",
    ).unwrap();
    let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
    let lactate = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1,
    ).unwrap();
    let proposal = TransformationProposal::new_with_port_effects(
        request.id().clone(), definition.id().clone(), definition.version(),
        basis, quantity,
        vec![TransformationInputEffect::new(
            "environment-source", PATCH, lactate.clone(), quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "acquired-destination", format!("{ORGANISM}/acquired"),
            MaterialDefinitionReference::new(MaterialDefinitionId::new("material:generic-atp-product").unwrap(), 1).unwrap(), quantity,
        ).unwrap()],
        vec![
            TransformationConstituentBalance::new("C", MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("H", MaterialQuantity::Amount(AmountOfSubstanceMol::new(6.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(6.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("O", MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap())).unwrap(),
        ],
        TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.0).unwrap(),
            AmountOfSubstanceMol::new(1.0).unwrap(),
        ),
    ).unwrap();

    fixture.state.commit_transformation(
        &proposal, resulting.clone(), Some(&format!("{ORGANISM}/atp")), None,
        &mut request, &mut execution, transaction,
    ).unwrap();

    assert_eq!(fixture.state.state_revision(), &resulting);
    assert_eq!(
        fixture.state.runtime_state().organisms()[0]
            .materials().resources().atp_reserve().amount(),
        AmountOfSubstanceMol::new(1.0).unwrap(),
    );
    assert_eq!(fixture.state.transactions().transactions().len(), 2);
    assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
}

#[test]
fn public_generic_transformation_dispatcher_rejects_atp_underflow_without_partial_commit() {
    let mut fixture = fixture();
    let profile = ProfileId::new(PROFILE).unwrap();
    let definition = generic_environment_to_acquired_definition_with_atp(
        &profile,
        "mvs.test.environment_to_acquired_atp_debit",
        TransformationAtpSpecification::PerExtent {
            consumed: RationalCoefficient::new(1, 1).unwrap(),
            produced: RationalCoefficient::new(0, 1).unwrap(),
        },
    );
    let basis = fixture.state.state_revision().clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:generic-atp-fail").unwrap();
    let mut request = request(
        "request:generic-atp-underflow",
        "mvs.test.environment_to_acquired_atp_debit",
        PATCH,
        format!("{ORGANISM}/acquired"),
    );
    let mut execution = execution("execution:generic-atp-underflow", &request, &basis);
    let transaction = Transaction::new(
        TransactionId::new("transaction:generic-atp-underflow").unwrap(),
        &request,
        &execution,
        vec![
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap(),
        ],
        basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:lactate-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:acquired-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::Constituent, "change:constituent-ledger").unwrap(),
            StateChangeReference::new(StateChangeDomain::Energy, "change:ATP-debit").unwrap(),
        ],
        vec!["conservation:failed-ATP-debit-is-atomic".into()],
        resulting.as_str(),
        "evidence:generic-atp-underflow",
        "order:generic-atp-underflow",
    ).unwrap();
    let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
    let lactate = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1,
    ).unwrap();
    let proposal = TransformationProposal::new_with_port_effects(
        request.id().clone(), definition.id().clone(), definition.version(),
        basis, quantity,
        vec![TransformationInputEffect::new(
            "environment-source", PATCH, lactate.clone(), quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "acquired-destination", format!("{ORGANISM}/acquired"),
            MaterialDefinitionReference::new(MaterialDefinitionId::new("material:generic-atp-product").unwrap(), 1).unwrap(), quantity,
        ).unwrap()],
        vec![
            TransformationConstituentBalance::new("C", MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("H", MaterialQuantity::Amount(AmountOfSubstanceMol::new(6.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(6.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("O", MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap())).unwrap(),
        ],
        TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(1.0).unwrap(),
            AmountOfSubstanceMol::new(0.0).unwrap(),
        ),
    ).unwrap();
    let before = fixture.state.clone();
    let request_before = request.clone();
    let execution_before = execution.clone();

    assert!(matches!(
        fixture.state.commit_transformation(
            &proposal, resulting, Some(&format!("{ORGANISM}/atp")), None,
            &mut request, &mut execution, transaction,
        ),
        Err(crate::TransformationExecutionCommitError::Staging(
            crate::runtime::TransformationCommitError::Candidate(
                crate::runtime::RuntimeStateError::InsufficientAtp,
            ),
        )),
    ));
    assert_eq!(fixture.state, before);
    assert_eq!(request, request_before);
    assert_eq!(execution, execution_before);
}

#[test]
fn specialized_d1_commit_rejects_unapproved_phase_volume_effect_without_mutation() {
    let mut fixture = fixture();
    let before = fixture.state.clone();
    let request_before = fixture.request.clone();
    let execution_before = fixture.execution.clone();
    let effect = TransformationPhaseVolumeEffect::supported(
        PATCH,
        TransformationPhaseVolumeCategory::Aqueous,
        TransformationPhaseVolumeDirection::Decrease,
        VolumeCubicMetre::new(0.001).unwrap(),
        "change:d1-unapproved-aqueous-volume",
        "test:unapproved-volume-basis",
        "test:d1-volume-contract-not-established",
    ).unwrap();
    let transaction = fixture.transaction.clone()
        .with_phase_volume_effects(std::slice::from_ref(&effect));

    let result = fixture.state.commit_d1_acquisition(
        &fixture.proposal,
        fixture.source_coordinate,
        fixture.resulting_revision.clone(),
        &mut fixture.request,
        &mut fixture.execution,
        transaction,
    );

    assert_eq!(result, Err(crate::D1AcquisitionCommitError::UnsupportedPhaseVolumeEffect));
    assert_eq!(fixture.state, before);
    assert_eq!(fixture.request, request_before);
    assert_eq!(fixture.execution, execution_before);
}

#[test]
fn public_simulation_state_commits_d3_export_against_run_pinned_profile_and_catalogs() {
    let profile = ProfileId::new(PROFILE).unwrap();
    let d1 = d1_definition(&profile);
    let d3 = d3_capability_definition(&profile);
    let d3_transform = d3_transformation_definition(&profile);
    let profile_catalog = ProfileCatalog::new(
        CatalogVersionId::new("catalog:d1-integration:v1").unwrap(),
        vec![ProfileDefinition::new(profile.clone(), 1, vec![d1.clone(), d3.clone()]).unwrap()
            .with_transformations(vec![
                d1_transformation_definition(&profile),
                d3_transform.clone(),
                r6_product_conversion_definition(&profile),
            ]).unwrap()],
    ).unwrap();
    let environment = environment_configuration(&profile);
    let config = SimulationConfig::new(
        RunId::new("run:d3-public-entry").unwrap(), 7, &environment,
    ).unwrap().with_profile_catalog(profile_catalog).unwrap()
        .with_material_catalog(material_catalog()).unwrap();
    let mut state = SimulationState::initialize(config);
    let basis = state.state_revision().clone();
    let registered = SnapshotId::new("simulation:run:d3-public-entry:snapshot:1").unwrap();
    let mut candidate = state.runtime_state().clone();
    candidate.register_organism(founder_organism_with_d3(
        &profile, &d1, &d3, &registered,
    )).unwrap();
    let mut bootstrap_request = request(
        "request:d3-founder-registration",
        "mvs.founder.initial_registration",
        "founder:seed-envelope",
        ORGANISM,
    );
    let mut bootstrap_execution = execution(
        "execution:d3-founder-registration", &bootstrap_request, &basis,
    );
    let bootstrap_transaction = transaction(
        "transaction:d3-founder-registration", &bootstrap_request,
        &bootstrap_execution, &basis, &registered, "environment:founder-seed", ORGANISM,
    );
    state.commit_runtime_state(
        &basis, registered.clone(), candidate,
        &mut bootstrap_request, &mut bootstrap_execution, bootstrap_transaction,
    ).unwrap();

    let contract = d3_contract(&profile);
    let gradient = D3ProtonElectrochemicalGradientState::new(
        profile.clone(),
        registered.clone(),
        CapabilitySubstrateReference::new(
            MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1,
        ).unwrap(),
        evidence(
            &profile, "J/mol", ParameterStatus::Approved, 20.0,
        ),
    ).unwrap();
    let amount = AmountOfSubstanceMol::new(1.0).unwrap();
    let quantity = MaterialQuantity::Amount(amount);
    let lactate = MaterialDefinitionReference::new(MaterialDefinitionId::new(LACTATE).unwrap(), 1).unwrap();
    let proton = MaterialDefinitionReference::new(MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1).unwrap();
    let proposal = TransformationProposal::new_with_port_effects(
        OperationRequestId::new("request:d3-export").unwrap(),
        d3_transform.id().clone(), d3_transform.version(), registered.clone(), quantity,
        vec![
            TransformationInputEffect::new(
                "lactate-in", format!("{ORGANISM}/products"), lactate.clone(), quantity,
            ).unwrap(),
            TransformationInputEffect::new(
                "proton-in", format!("{ORGANISM}/cytosol"), proton.clone(), quantity,
            ).unwrap(),
        ],
        vec![
            TransformationOutputEffect::new(
                "lactate-out", PATCH, lactate.clone(), quantity,
            ).unwrap(),
            TransformationOutputEffect::new(
                "proton-out", PATCH, proton.clone(), quantity,
            ).unwrap(),
        ],
        Vec::new(), TransformationAtpEffect::neutral(),
    ).unwrap();
    let mut operation_request = OperationRequest::new(
        OperationRequestId::new("request:d3-export").unwrap(),
        d3_transform.id().clone(), d3_transform.version_label(),
        OperationRequestOrigin::External { context: "BCC D3 public SimulationState integration".to_owned() },
        vec![format!("{ORGANISM}/products"), format!("{ORGANISM}/cytosol")],
        vec![PATCH.to_owned()],
    ).unwrap();
    let mut operation_execution = execution(
        "execution:d3-export", &operation_request, &registered,
    );
    let resulting = SnapshotId::new("simulation:run:d3-public-entry:snapshot:2").unwrap();
    let operation_transaction = Transaction::new(
        TransactionId::new("transaction:d3-export").unwrap(),
        &operation_request, &operation_execution,
        vec![
            CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH).unwrap(),
        ],
        registered.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:lactate-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:proton-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:lactate-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:proton-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::Energy, "change:gradient-energy-debit").unwrap(),
        ],
        vec![
            "conservation:d3-lactate".to_owned(),
            "conservation:d3-proton".to_owned(),
            "conservation:d3-gradient-work".to_owned(),
        ],
        resulting.as_str(), "evidence:d3-public-entry", "order:d3-public-entry",
    ).unwrap();

    let work = state.commit_d3_transformation(
        &proposal, resulting.clone(), &OrganismId::new(ORGANISM).unwrap(),
        &contract, &gradient, amount,
        &mut operation_request, &mut operation_execution, operation_transaction,
    ).unwrap();

    assert_eq!(work, EnergyJoule::new(20.0).unwrap());
    assert_eq!(state.state_revision(), &resulting);
    assert_eq!(state.transactions().transactions().len(), 2);
    assert_eq!(operation_request.latest_outcome(), Some(OperationRequestOutcome::Committed));
    let organism = &state.runtime_state().organisms()[0];
    assert!(matches!(organism.materials().product_inventory().contents(), OrganismProductInventoryContents::ExplicitlyAbsent));
    assert!(matches!(organism.materials().cytosolic_solutes().contents(), crate::organism::OrganismProductInventoryContents::ExplicitlyAbsent));
    assert_eq!(
        organism.materials().d3_gradient_energy_reserve().unwrap().amount(),
        EnergyJoule::new(80.0).unwrap(),
    );
    let patch = state.world().patch_at(PatchCoordinate::new(0, 0)).unwrap();
    assert_eq!(
        patch.material_inventories().iter().find(|entry| entry.material_id().as_str() == LACTATE).unwrap().quantity(),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
    );
    assert_eq!(
        patch.material_inventories().iter().find(|entry| entry.material_id().as_str() == "material:proton-equivalent").unwrap().quantity(),
        quantity,
    );
}

#[test]
fn public_simulation_state_d1_commit_publishes_equal_source_and_r6_deltas() {
    let mut fixture = fixture();
    let receipt = fixture.state.commit_d1_acquisition(
        &fixture.proposal,
        fixture.source_coordinate,
        fixture.resulting_revision.clone(),
        &mut fixture.request,
        &mut fixture.execution,
        fixture.transaction,
    ).unwrap();

    assert_eq!(receipt.quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.125).unwrap()));
    let source = fixture.state.world().patch_at(fixture.source_coordinate).unwrap();
    let source_total = source.material_inventories().iter()
        .find(|entry| entry.material_id().as_str() == GLUCOSE).unwrap();
    assert_eq!(source_total.quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.875).unwrap()));
    let aqueous = source.aqueous_material_inventory().unwrap().collect::<Vec<_>>();
    let aqueous_glucose = aqueous.iter()
        .find(|entry| entry.material_id().as_str() == GLUCOSE)
        .expect("D1's glucose remains in the aqueous phase");
    assert_eq!(aqueous_glucose.quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.875).unwrap()));

    let organism = &fixture.state.runtime_state().organisms()[0];
    let r6 = organism.materials().resources().pool(InternalResourceType::UsableCarbohydrates);
    let ResourcePoolContents::Present(entries) = r6.contents() else { panic!("R6 must be present") };
    assert_eq!(entries[0].quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.625).unwrap()));
    let cytosol = organism.cytosol().unwrap().free_substrate_state(
        &MaterialDefinitionId::new(GLUCOSE).unwrap(), 1,
    ).unwrap();
    assert_eq!(cytosol.amount().unwrap().value(), 0.625);
    assert_eq!(organism.materials().resources().atp_reserve().amount(), AmountOfSubstanceMol::new(0.0).unwrap());

    assert_eq!(fixture.state.state_revision(), &fixture.resulting_revision);
    assert_eq!(fixture.request.latest_outcome(), Some(crate::request::OperationRequestOutcome::Committed));
    assert_eq!(fixture.execution.events().len(), 1);
    assert_eq!(fixture.state.transactions().transactions().len(), 2);
    assert!(fixture.state.transactions().for_request(fixture.request.id()).is_some());
}

#[test]
fn public_d1_acquisition_updates_identified_material_inside_mixed_r6_and_preserves_unknown_remainder() {
    let mut fixture = fixture_with_mixed_r6();
    let receipt = fixture.state.commit_d1_acquisition(
        &fixture.proposal,
        fixture.source_coordinate,
        fixture.resulting_revision.clone(),
        &mut fixture.request,
        &mut fixture.execution,
        fixture.transaction,
    ).unwrap();
    assert_eq!(receipt.quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.125).unwrap()));

    let r6 = fixture.state.runtime_state().organisms()[0].materials().resources()
        .pool(InternalResourceType::UsableCarbohydrates);
    let ResourcePoolContents::Mixed(mixed) = r6.contents() else {
        panic!("D1 must preserve the mixed-resolution R6 owner");
    };
    assert_eq!(mixed.identified().len(), 1);
    assert_eq!(mixed.identified()[0].material_id().as_str(), GLUCOSE);
    assert_eq!(
        mixed.identified()[0].quantity(),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.625).unwrap()),
    );
    assert_eq!(mixed.unresolved_remainder(), MaterialQuantity::Mass(MassKg::new(1.0).unwrap()));
    assert_eq!(mixed.evidence().source_reference(), "evidence:d1-mixed-r6-fixture");
    assert_eq!(mixed.characterization(), crate::material::CompositionCharacterization::Partial);

    let source = fixture.state.world().patch_at(fixture.source_coordinate).unwrap();
    let glucose = source.material_inventories().iter()
        .find(|entry| entry.material_id().as_str() == GLUCOSE).unwrap();
    assert_eq!(glucose.quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.875).unwrap()));
    assert_eq!(fixture.state.state_revision(), &fixture.resulting_revision);
}

#[test]
fn public_simulation_state_rejects_stale_d1_proposal_without_any_partial_effects() {
    let mut fixture = fixture();
    let mut candidate = fixture.state.runtime_state().clone();
    candidate.stage_material_transfer_to_r6(
        fixture.source_coordinate,
        &OrganismId::new(ORGANISM).unwrap(),
        &MaterialDefinitionId::new(GLUCOSE).unwrap(),
        1,
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.01).unwrap()),
    ).unwrap();
    let basis = fixture.state.state_revision().clone();
    let advanced = SnapshotId::new("simulation:run:d1-public-entry:snapshot:stale-test").unwrap();
    let mut advance_request = request(
        "request:d1-test-snapshot-advance",
        "mvs.test.fixture_snapshot_advance",
        "environment:patch:d1-source/material:glucose",
        "organism:d1-founder/R6",
    );
    let mut advance_execution = execution(
        "execution:d1-test-snapshot-advance", &advance_request, &basis,
    );
    let advance_transaction = transaction(
        "transaction:d1-test-snapshot-advance",
        &advance_request,
        &advance_execution,
        &basis,
        &advanced,
        PATCH,
        ORGANISM,
    );
    fixture.state.commit_runtime_state(
        &basis,
        advanced.clone(),
        candidate,
        &mut advance_request,
        &mut advance_execution,
        advance_transaction,
    ).unwrap();

    let before_state = fixture.state.runtime_state().clone();
    let before_revision = fixture.state.state_revision().clone();
    let before_transactions = fixture.state.transactions().transactions().to_vec();
    let before_request = fixture.request.clone();
    let before_execution = fixture.execution.clone();
    let result = fixture.state.commit_d1_acquisition(
        &fixture.proposal,
        fixture.source_coordinate,
        fixture.resulting_revision,
        &mut fixture.request,
        &mut fixture.execution,
        fixture.transaction,
    );

    assert!(matches!(
        result,
        Err(crate::D1AcquisitionCommitError::Staging(
            crate::runtime::D1ProposalApplicationError::StaleSnapshot
        ))
    ));
    assert_eq!(fixture.state.runtime_state(), &before_state);
    assert_eq!(fixture.state.state_revision(), &before_revision);
    assert_eq!(fixture.state.transactions().transactions(), before_transactions);
    assert_eq!(fixture.request, before_request);
    assert_eq!(fixture.execution, before_execution);
}


#[test]
fn public_simulation_state_commit_failure_after_staging_is_atomic() {
    let mut fixture = fixture();
    let basis = fixture.state.state_revision().clone();
    let before_state = fixture.state.runtime_state().clone();
    let before_transactions = fixture.state.transactions().transactions().to_vec();
    let before_request = fixture.request.clone();
    let before_execution = fixture.execution.clone();

    // Candidate staging succeeds, but the commit coordinator must reject a
    // resulting revision equal to the current basis without publishing it.
    let result = fixture.state.commit_d1_acquisition(
        &fixture.proposal,
        fixture.source_coordinate,
        basis.clone(),
        &mut fixture.request,
        &mut fixture.execution,
        fixture.transaction,
    );

    assert!(matches!(
        result,
        Err(crate::D1AcquisitionCommitError::Commit(
            crate::transaction::AtomicCommitError::UnchangedStateRevision
        ))
    ));
    assert_eq!(fixture.state.runtime_state(), &before_state);
    assert_eq!(fixture.state.state_revision(), &basis);
    assert_eq!(fixture.state.transactions().transactions(), before_transactions);
    assert_eq!(fixture.request, before_request);
    assert_eq!(fixture.execution, before_execution);
}

#[test]
fn public_simulation_state_rejects_proposal_from_another_run_profile_before_staging() {
    let mut fixture = fixture();
    let other_profile = ProfileId::new("profile:d1-other-run").unwrap();
    let other_definition = d1_definition(&other_profile);
    let catalog = ProfileCatalog::new(
        CatalogVersionId::new("catalog:d1-integration:v1").unwrap(),
        vec![ProfileDefinition::new(
            other_profile.clone(), 1, vec![other_definition],
        ).unwrap().with_transformations(vec![
            d1_transformation_definition(&other_profile),
        ]).unwrap()],
    ).unwrap();
    let config = SimulationConfig::new(
        RunId::new("run:d1-public-entry").unwrap(),
        7,
        &environment_configuration(&other_profile),
    ).unwrap().with_profile_catalog(catalog).unwrap()
        .with_material_catalog(material_catalog()).unwrap();
    let mut other_state = SimulationState::initialize(config);
    let before = other_state.snapshot();
    let before_request = fixture.request.clone();
    let before_execution = fixture.execution.clone();

    let result = other_state.commit_d1_acquisition(
        &fixture.proposal,
        fixture.source_coordinate,
        fixture.resulting_revision,
        &mut fixture.request,
        &mut fixture.execution,
        fixture.transaction,
    );

    assert!(matches!(
        result,
        Err(crate::D1AcquisitionCommitError::RunProfileMismatch { .. })
    ));
    assert_eq!(other_state.snapshot(), before);
    assert_eq!(fixture.request, before_request);
    assert_eq!(fixture.execution, before_execution);
}

#[test]
fn public_simulation_state_rejects_capability_definition_evidence_not_in_pinned_profile() {
    let mut fixture = fixture();
    let profile = ProfileId::new(PROFILE).unwrap();
    let wrong_substrate = CapabilityRealizerDefinition::new(
        CapabilityId::new(CAPABILITY).unwrap(),
        1,
        profile.clone(),
        FunctionalMachineryClass::Fm02GlucoseAcquisition,
        EvidenceValue::new(
            ParameterStatus::Approved,
            Some(vec![CapabilitySubstrateReference::new(
                MaterialDefinitionId::new("material:other-substrate").unwrap(),
                1,
            ).unwrap()]),
            provenance(&profile, "material identity/version", "deliberately mismatched substrate"),
            &profile,
        ).unwrap(),
        EvidenceValue::new(
            ParameterStatus::Approved,
            Some(TransportResponseLawReference::new(
                "law:passive-facilitated-glucose", 1,
                "profile-configured passive glucose transport",
            ).unwrap()),
            provenance(&profile, "law reference", "matching response-law reference"),
            &profile,
        ).unwrap(),
    ).unwrap();
    let catalog = ProfileCatalog::new(
        CatalogVersionId::new("catalog:d1-integration:v1").unwrap(),
        vec![ProfileDefinition::new(profile.clone(), 1, vec![wrong_substrate]).unwrap()
            .with_transformations(vec![d1_transformation_definition(&profile)]).unwrap()],
    ).unwrap();
    let config = SimulationConfig::new(
        RunId::new("run:d1-public-entry").unwrap(),
        7,
        &environment_configuration(&profile),
    ).unwrap().with_profile_catalog(catalog).unwrap()
        .with_material_catalog(material_catalog()).unwrap();
    let mut mismatched_state = SimulationState::initialize(config);
    let before = mismatched_state.snapshot();
    let before_request = fixture.request.clone();
    let before_execution = fixture.execution.clone();

    let result = mismatched_state.commit_d1_acquisition(
        &fixture.proposal,
        fixture.source_coordinate,
        fixture.resulting_revision,
        &mut fixture.request,
        &mut fixture.execution,
        fixture.transaction,
    );

    assert_eq!(
        result,
        Err(crate::D1AcquisitionCommitError::CapabilityDefinitionEvidenceMismatch)
    );
    assert_eq!(mismatched_state.snapshot(), before);
    assert_eq!(fixture.request, before_request);
    assert_eq!(fixture.execution, before_execution);
}


#[test]
fn public_simulation_state_rejects_when_the_run_has_no_retained_profile_catalog() {
    let mut fixture = fixture();
    let profile = ProfileId::new(PROFILE).unwrap();
    let config = SimulationConfig::new(
        RunId::new("run:d1-public-entry").unwrap(),
        7,
        &environment_configuration(&profile),
    ).unwrap();
    let mut state_without_catalog = SimulationState::initialize(config);
    let before = state_without_catalog.snapshot();
    let before_request = fixture.request.clone();
    let before_execution = fixture.execution.clone();

    let result = state_without_catalog.commit_d1_acquisition(
        &fixture.proposal,
        fixture.source_coordinate,
        fixture.resulting_revision,
        &mut fixture.request,
        &mut fixture.execution,
        fixture.transaction,
    );

    assert_eq!(result, Err(crate::D1AcquisitionCommitError::ProfileCatalogNotRetained));
    assert_eq!(state_without_catalog.snapshot(), before);
    assert_eq!(fixture.request, before_request);
    assert_eq!(fixture.execution, before_execution);
}

#[test]
fn public_simulation_state_rejects_when_the_pinned_profile_lacks_the_d1_definition() {
    let mut fixture = fixture();
    let profile = ProfileId::new(PROFILE).unwrap();
    let catalog = ProfileCatalog::new(
        CatalogVersionId::new("catalog:d1-integration:v1").unwrap(),
        vec![ProfileDefinition::new(
            profile.clone(), 1, vec![d1_definition(&profile)],
        ).unwrap()],
    ).unwrap();
    let config = SimulationConfig::new(
        RunId::new("run:d1-public-entry").unwrap(),
        7,
        &environment_configuration(&profile),
    ).unwrap().with_profile_catalog(catalog).unwrap()
        .with_material_catalog(material_catalog()).unwrap();
    let mut state_without_definition = SimulationState::initialize(config);
    let before = state_without_definition.snapshot();
    let before_request = fixture.request.clone();
    let before_execution = fixture.execution.clone();

    let result = state_without_definition.commit_d1_acquisition(
        &fixture.proposal,
        fixture.source_coordinate,
        fixture.resulting_revision,
        &mut fixture.request,
        &mut fixture.execution,
        fixture.transaction,
    );

    assert!(matches!(
        result,
        Err(crate::D1AcquisitionCommitError::TransformationDefinitionNotInRunProfile { .. })
    ));
    assert_eq!(state_without_definition.snapshot(), before);
    assert_eq!(fixture.request, before_request);
    assert_eq!(fixture.execution, before_execution);
}


#[test]
fn public_simulation_state_rejects_when_the_run_has_no_retained_material_catalog() {
    let mut fixture = fixture();
    let profile = ProfileId::new(PROFILE).unwrap();
    let profile_catalog = ProfileCatalog::new(
        CatalogVersionId::new("catalog:d1-integration:v1").unwrap(),
        vec![ProfileDefinition::new(
            profile.clone(), 1, vec![d1_definition(&profile)],
        ).unwrap().with_transformations(vec![
            d1_transformation_definition(&profile),
        ]).unwrap()],
    ).unwrap();
    let config = SimulationConfig::new(
        RunId::new("run:d1-public-entry").unwrap(),
        7,
        &environment_configuration(&profile),
    ).unwrap().with_profile_catalog(profile_catalog).unwrap();
    let mut state_without_material_catalog = SimulationState::initialize(config);
    let before = state_without_material_catalog.snapshot();

    let result = state_without_material_catalog.commit_d1_acquisition(
        &fixture.proposal,
        fixture.source_coordinate,
        fixture.resulting_revision,
        &mut fixture.request,
        &mut fixture.execution,
        fixture.transaction,
    );

    assert_eq!(result, Err(crate::D1AcquisitionCommitError::MaterialCatalogNotRetained));
    assert_eq!(state_without_material_catalog.snapshot(), before);
}

#[test]
fn public_simulation_state_rejects_material_absent_from_the_run_pinned_catalog() {
    let mut fixture = fixture();
    let profile = ProfileId::new(PROFILE).unwrap();
    let profile_catalog = ProfileCatalog::new(
        CatalogVersionId::new("catalog:d1-integration:v1").unwrap(),
        vec![ProfileDefinition::new(
            profile.clone(), 1, vec![d1_definition(&profile)],
        ).unwrap().with_transformations(vec![
            d1_transformation_definition(&profile),
        ]).unwrap()],
    ).unwrap();
    let empty_material_catalog = MaterialCatalog::new(
        CatalogVersionId::new("catalog:d1-integration:v1").unwrap(),
        Vec::new(),
        Vec::new(),
    ).unwrap();
    let config = SimulationConfig::new(
        RunId::new("run:d1-public-entry").unwrap(),
        7,
        &environment_configuration(&profile),
    ).unwrap().with_profile_catalog(profile_catalog).unwrap()
        .with_material_catalog(empty_material_catalog).unwrap();
    let mut state_without_glucose_definition = SimulationState::initialize(config);
    let before = state_without_glucose_definition.snapshot();

    let result = state_without_glucose_definition.commit_d1_acquisition(
        &fixture.proposal,
        fixture.source_coordinate,
        fixture.resulting_revision,
        &mut fixture.request,
        &mut fixture.execution,
        fixture.transaction,
    );

    assert!(matches!(
        result,
        Err(crate::D1AcquisitionCommitError::MaterialDefinitionNotInRunCatalog { .. })
    ));
    assert_eq!(state_without_glucose_definition.snapshot(), before);
}


#[test]
fn staged_r6_product_conversion_updates_all_organism_material_and_energy_owners() {
    let fixture = fixture();
    let versioned = VersionedState::new(
        fixture.state.state_revision().clone(),
        fixture.state.runtime_state().clone(),
    );
    let glucose = MaterialDefinitionId::new(GLUCOSE).unwrap();
    let lactate = MaterialDefinitionId::new("material:lactate-equivalent").unwrap();
    let extent = AmountOfSubstanceMol::new(0.25).unwrap();
    let product = AmountOfSubstanceMol::new(0.5).unwrap();
    let (candidate, receipt) = versioned.stage_r6_to_product_inventory_conversion_candidate(
        fixture.state.state_revision(),
        &OrganismId::new(ORGANISM).unwrap(),
        &glucose,
        1,
        extent,
        &lactate,
        1,
        product,
        TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.0).unwrap(),
            AmountOfSubstanceMol::new(0.5).unwrap(),
        ),
    ).unwrap();
    assert_eq!(versioned.value(), fixture.state.runtime_state());

    assert_eq!(receipt.input_quantity_before(), MaterialQuantity::Amount(
        AmountOfSubstanceMol::new(0.5).unwrap(),
    ));
    assert_eq!(receipt.input_quantity_after(), AmountOfSubstanceMol::new(0.25).unwrap());
    assert_eq!(receipt.output_quantity_after(), MaterialQuantity::Amount(product));
    assert_eq!(receipt.atp_reserve_before(), AmountOfSubstanceMol::new(0.0).unwrap());
    assert_eq!(receipt.atp_reserve_after(), AmountOfSubstanceMol::new(0.5).unwrap());

    let organism = &candidate.organisms()[0];
    let r6 = organism.materials().resources().pool(InternalResourceType::UsableCarbohydrates);
    let ResourcePoolContents::Present(glucose_entries) = r6.contents() else { panic!("R6 remains present") };
    assert_eq!(glucose_entries[0].quantity(), MaterialQuantity::Amount(
        AmountOfSubstanceMol::new(0.25).unwrap(),
    ));
    let crate::organism::OrganismProductInventoryContents::Present(products) =
        organism.materials().product_inventory().contents() else { panic!("product inventory is present") };
    assert_eq!(products[0].material_id(), &lactate);
    assert_eq!(products[0].quantity(), MaterialQuantity::Amount(product));
    assert_eq!(organism.materials().resources().atp_reserve().amount(), AmountOfSubstanceMol::new(0.5).unwrap());
    let crate::organism::CytosolicFreeSubstrateContents::Present(free) =
        organism.cytosol().unwrap().free_substrates() else { panic!("cytosolic evidence remains present") };
    assert_eq!(free[0].amount().value(), Some(&AmountOfSubstanceMol::new(0.25).unwrap()));
}

#[test]
fn staged_r6_product_conversion_rejects_insufficient_atp_without_candidate_mutation() {
    let fixture = fixture();
    let versioned = VersionedState::new(
        fixture.state.state_revision().clone(),
        fixture.state.runtime_state().clone(),
    );
    let before = versioned.value().clone();
    let result = versioned.stage_r6_to_product_inventory_conversion_candidate(
        fixture.state.state_revision(),
        &OrganismId::new(ORGANISM).unwrap(),
        &MaterialDefinitionId::new(GLUCOSE).unwrap(),
        1,
        AmountOfSubstanceMol::new(0.25).unwrap(),
        &MaterialDefinitionId::new("material:lactate-equivalent").unwrap(),
        1,
        AmountOfSubstanceMol::new(0.5).unwrap(),
        TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.1).unwrap(),
            AmountOfSubstanceMol::new(0.5).unwrap(),
        ),
    );
    assert_eq!(result, Err(crate::runtime::RuntimeStateError::InsufficientAtp));
    assert_eq!(versioned.value(), &before);
}


#[test]
fn staged_r6_product_conversion_rejects_output_beyond_explicit_product_capacity() {
    let fixture = fixture();
    let versioned = VersionedState::new(
        fixture.state.state_revision().clone(),
        fixture.state.runtime_state().clone(),
    );
    let before = versioned.value().clone();
    let result = versioned.stage_r6_to_product_inventory_conversion_candidate(
        fixture.state.state_revision(),
        &OrganismId::new(ORGANISM).unwrap(),
        &MaterialDefinitionId::new(GLUCOSE).unwrap(),
        1,
        AmountOfSubstanceMol::new(0.25).unwrap(),
        &MaterialDefinitionId::new("material:lactate-equivalent").unwrap(),
        1,
        AmountOfSubstanceMol::new(1.25).unwrap(),
        TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.0).unwrap(),
            AmountOfSubstanceMol::new(0.5).unwrap(),
        ),
    );
    assert_eq!(result, Err(crate::runtime::RuntimeStateError::ProductInventoryCapacityExceeded));
    assert_eq!(versioned.value(), &before);
}

#[test]
fn staged_r6_product_conversion_rejects_a_stale_snapshot() {
    let fixture = fixture();
    let versioned = VersionedState::new(
        fixture.state.state_revision().clone(),
        fixture.state.runtime_state().clone(),
    );
    let before = versioned.value().clone();
    let result = versioned.stage_r6_to_product_inventory_conversion_candidate(
        &SnapshotId::new("simulation:stale-snapshot").unwrap(),
        &OrganismId::new(ORGANISM).unwrap(),
        &MaterialDefinitionId::new(GLUCOSE).unwrap(),
        1,
        AmountOfSubstanceMol::new(0.25).unwrap(),
        &MaterialDefinitionId::new("material:lactate-equivalent").unwrap(),
        1,
        AmountOfSubstanceMol::new(0.5).unwrap(),
        TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.0).unwrap(),
            AmountOfSubstanceMol::new(0.5).unwrap(),
        ),
    );
    assert_eq!(result, Err(crate::runtime::RuntimeStateError::StaleSnapshot));
    assert_eq!(versioned.value(), &before);
}


fn assert_latest_integrated_transaction(
    state: &TestState,
    expected_id: &str,
    resulting_revision: &SnapshotId,
    expected_owners: &[&str],
) {
    let record = state.transactions().transactions().last()
        .expect("each successful integrated operation records a transaction");
    assert_eq!(record.id().as_str(), expected_id);
    assert_eq!(record.resulting_state_reference(), resulting_revision.as_str());
    for owner in expected_owners {
        assert!(
            record.commit_scope().iter().any(|scope| scope.reference() == *owner),
            "transaction {expected_id} must include owner {owner}",
        );
    }
}

#[test]
fn integrated_d1_d5_pathway_preserves_unknown_mixed_remainders_and_atomic_history() {
    // One run, one founder, one environment: D1 commits identified glucose into mixed R6,
    // then D2 consumes that exact identified substrate and leaves the unknown remainder untouched.
    let mut fixture = fixture_with_product_stock_and_atp_and_d5(false, 0.0, true, false, true, true);
    fixture.state.commit_d1_acquisition(
        &fixture.proposal,
        fixture.source_coordinate,
        fixture.resulting_revision.clone(),
        &mut fixture.request,
        &mut fixture.execution,
        fixture.transaction,
    ).unwrap();
    assert_eq!(fixture.state.state_revision(), &fixture.resulting_revision);
    assert_eq!(fixture.request.latest_outcome(), Some(OperationRequestOutcome::Committed));
    assert!(matches!(
        fixture.execution.events().last().map(|event| event.kind()),
        Some(crate::operation_execution::OperationExecutionEventKind::OutcomeRecorded {
            outcome: OperationRequestOutcome::Committed,
            transaction_id: Some(_),
        })
    ));
    let d1_source = fixture.state.world().patch_at(fixture.source_coordinate).unwrap();
    let d1_source_glucose = d1_source.material_inventories().iter()
        .find(|entry| entry.material_id().as_str() == GLUCOSE).unwrap();
    assert_eq!(d1_source_glucose.material_version(), 1);
    assert_eq!(
        d1_source_glucose.quantity(),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.875).unwrap()),
    );
    let d1_organism = &fixture.state.runtime_state().organisms()[0];
    let ResourcePoolContents::Mixed(d1_r6) = d1_organism.materials().resources()
        .pool(InternalResourceType::UsableCarbohydrates).contents() else {
        panic!("D1 credits the identified glucose constituent without coarsening R6");
    };
    let d1_glucose = d1_r6.identified().iter()
        .find(|entry| entry.material_id().as_str() == GLUCOSE).unwrap();
    assert_eq!(d1_glucose.material_version(), 1);
    assert_eq!(d1_glucose.quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.625).unwrap()));
    assert_eq!(d1_r6.unresolved_remainder(), MaterialQuantity::Mass(MassKg::new(1.0).unwrap()));
    assert_eq!(d1_r6.evidence().source_reference(), "evidence:d1-mixed-r6-fixture");
    assert_latest_integrated_transaction(
        &fixture.state, "transaction:d1-glucose-uptake", &fixture.resulting_revision,
        &[PATCH, ORGANISM],
    );

    let profile = ProfileId::new(PROFILE).unwrap();
    let definition = r6_product_conversion_definition(&profile);
    let basis = fixture.state.state_revision().clone();
    let resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:3").unwrap();
    let mut d2_request = request(
        "request:integrated-d1-d2-fermentation",
        R6_PRODUCT_CONVERSION,
        format!("{ORGANISM}/R6/{GLUCOSE}"),
        format!("{ORGANISM}/product-inventory/{LACTATE}"),
    );
    let mut d2_execution = execution("execution:integrated-d1-d2-fermentation", &d2_request, &basis);
    let extent = AmountOfSubstanceMol::new(0.25).unwrap();
    let input_quantity = MaterialQuantity::Amount(extent);
    let output_quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap());
    let transfer = TransformationMaterialTransfer::new_conversion(
        "r6-glucose",
        "lactate-product",
        ORGANISM,
        ORGANISM,
        MaterialDefinitionReference::new(MaterialDefinitionId::new(GLUCOSE).unwrap(), 1).unwrap(),
        input_quantity,
        MaterialDefinitionReference::new(MaterialDefinitionId::new(LACTATE).unwrap(), 1).unwrap(),
        output_quantity,
    ).unwrap();
    let mol = |value| MaterialQuantity::Amount(AmountOfSubstanceMol::new(value).unwrap());
    let proposal = TransformationProposal::new(
        d2_request.id().clone(),
        definition.id().clone(),
        definition.version(),
        basis.clone(),
        input_quantity,
        vec![transfer],
        vec![
            TransformationConstituentBalance::new("C", mol(1.5), mol(1.5)).unwrap(),
            TransformationConstituentBalance::new("H", mol(3.0), mol(3.0)).unwrap(),
            TransformationConstituentBalance::new("O", mol(1.5), mol(1.5)).unwrap(),
        ],
        TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.0).unwrap(),
            AmountOfSubstanceMol::new(0.5).unwrap(),
        ),
    ).unwrap();
    let transaction = Transaction::new(
        TransactionId::new("transaction:integrated-d1-d2-fermentation").unwrap(),
        &d2_request,
        &d2_execution,
        vec![CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap()],
        basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:R6-glucose-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:lactate-product-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::Constituent, "change:C-H-O-balance").unwrap(),
            StateChangeReference::new(StateChangeDomain::Energy, "change:ATP-production").unwrap(),
        ],
        vec![
            "conservation:carbon".into(),
            "conservation:hydrogen".into(),
            "conservation:oxygen".into(),
            "accounting:ATP-yield-per-extent".into(),
        ],
        resulting.as_str(),
        "evidence:integrated-D1-D2-test",
        "order:integrated-D1-D2-test",
    ).unwrap();

    fixture.state.commit_r6_product_conversion(
        &proposal,
        resulting.clone(),
        &mut d2_request,
        &mut d2_execution,
        transaction,
    ).unwrap();

    let organism = &fixture.state.runtime_state().organisms()[0];
    let r6 = organism.materials().resources().pool(InternalResourceType::UsableCarbohydrates);
    let ResourcePoolContents::Mixed(mixed) = r6.contents() else {
        panic!("mixed R6 remains mixed after D1 and D2");
    };
    let remaining_glucose = mixed.identified().iter()
        .find(|entry| entry.material_id().as_str() == GLUCOSE)
        .expect("remaining identified glucose stays represented");
    assert_eq!(remaining_glucose.quantity(), mol(0.375));
    assert_eq!(mixed.unresolved_remainder(), MaterialQuantity::Mass(MassKg::new(1.0).unwrap()));
    assert_eq!(mixed.evidence().source_reference(), "evidence:d1-mixed-r6-fixture");
    assert_eq!(mixed.characterization(), crate::material::CompositionCharacterization::Partial);
    assert_eq!(
        organism.cytosol().unwrap().free_substrate_state(
            &MaterialDefinitionId::new(GLUCOSE).unwrap(), 1,
        ).unwrap().amount().unwrap().value(),
        0.375,
    );

    let products = organism.materials().product_inventory().contents();
    let crate::organism::OrganismProductInventoryContents::Present(products) = products else {
        panic!("product inventory remains explicitly present");
    };
    let lactate = products.iter()
        .find(|entry| entry.material_id().as_str() == LACTATE)
        .expect("D2 lactate product is credited");
    assert_eq!(lactate.material_version(), 1);
    assert_eq!(lactate.quantity(), mol(0.5));
    assert_latest_integrated_transaction(
        &fixture.state, "transaction:integrated-d1-d2-fermentation", &resulting,
        &[ORGANISM],
    );

    assert_eq!(
        organism.materials().resources().atp_reserve().amount(),
        AmountOfSubstanceMol::new(0.5).unwrap(),
    );
    assert_eq!(fixture.state.state_revision(), &resulting);
    assert_eq!(fixture.state.transactions().transactions().len(), 3);
    assert_eq!(
        d2_request.latest_outcome(),
        Some(crate::request::OperationRequestOutcome::Committed),
    );
    assert_eq!(fixture.state.state_revision(), &resulting);
    assert!(matches!(
        d2_execution.events().last().map(|event| event.kind()),
        Some(crate::operation_execution::OperationExecutionEventKind::OutcomeRecorded {
            outcome: OperationRequestOutcome::Committed,
            transaction_id: Some(_),
        })
    ));

    // D3 now exports the exact lactate produced by D2. The gradient
    // observation is refreshed against the D2 result snapshot, while the
    // unchanged finite energy reserve persists from founder registration.
    let d3_profile = ProfileId::new(PROFILE).unwrap();
    let d3_definition = d3_transformation_definition(&d3_profile);
    let d3_contract = d3_contract(&d3_profile);
    let d3_basis = fixture.state.state_revision().clone();
    let d3_resulting = SnapshotId::new("simulation:run:d1-public-entry:snapshot:4").unwrap();
    let d3_gradient = D3ProtonElectrochemicalGradientState::new(
        d3_profile.clone(),
        d3_basis.clone(),
        CapabilitySubstrateReference::new(
            MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1,
        ).unwrap(),
        evidence(
            &d3_profile, "J/mol", ParameterStatus::Approved, 20.0,
        ),
    ).unwrap();
    let d3_extent = AmountOfSubstanceMol::new(0.5).unwrap();
    let d3_quantity = MaterialQuantity::Amount(d3_extent);
    let d3_lactate = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(LACTATE).unwrap(), 1,
    ).unwrap();
    let d3_proton = MaterialDefinitionReference::new(
        MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1,
    ).unwrap();
    let d3_request_id = OperationRequestId::new("request:integrated-d1-d2-d3-export").unwrap();
    let d3_proposal = TransformationProposal::new_with_port_effects(
        d3_request_id.clone(),
        d3_definition.id().clone(),
        d3_definition.version(),
        d3_basis.clone(),
        d3_quantity,
        vec![
            TransformationInputEffect::new(
                "lactate-in", format!("{ORGANISM}/products"),
                d3_lactate.clone(), d3_quantity,
            ).unwrap(),
            TransformationInputEffect::new(
                "proton-in", format!("{ORGANISM}/cytosol"),
                d3_proton.clone(), d3_quantity,
            ).unwrap(),
        ],
        vec![
            TransformationOutputEffect::new(
                "lactate-out", PATCH, d3_lactate.clone(), d3_quantity,
            ).unwrap(),
            TransformationOutputEffect::new(
                "proton-out", PATCH, d3_proton.clone(), d3_quantity,
            ).unwrap(),
        ],
        Vec::new(), TransformationAtpEffect::neutral(),
    ).unwrap();
    let mut d3_operation_request = OperationRequest::new(
        d3_request_id,
        d3_definition.id().clone(),
        d3_definition.version_label(),
        OperationRequestOrigin::External {
            context: "connected D1-D2-D3 mixed-resolution pathway regression".to_owned(),
        },
        vec![format!("{ORGANISM}/products"), format!("{ORGANISM}/cytosol")],
        vec![PATCH.to_owned()],
    ).unwrap();
    let mut d3_execution = execution(
        "execution:integrated-d1-d2-d3-export",
        &d3_operation_request, &d3_basis,
    );
    let d3_transaction = Transaction::new(
        TransactionId::new("transaction:integrated-d1-d2-d3-export").unwrap(),
        &d3_operation_request,
        &d3_execution,
        vec![
            CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH).unwrap(),
        ],
        d3_basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:D3-lactate-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:D3-proton-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:D3-lactate-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:D3-proton-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::Energy, "change:D3-gradient-energy-debit").unwrap(),
        ],
        vec![
            "conservation:D3-lactate".to_owned(),
            "conservation:D3-proton".to_owned(),
            "conservation:D3-gradient-work".to_owned(),
        ],
        d3_resulting.as_str(),
        "evidence:integrated-D1-D2-D3-test",
        "order:integrated-D1-D2-D3-test",
    ).unwrap();

    let d3_work = fixture.state.commit_d3_transformation(
        &d3_proposal,
        d3_resulting.clone(),
        &OrganismId::new(ORGANISM).unwrap(),
        &d3_contract,
        &d3_gradient,
        d3_extent,
        &mut d3_operation_request,
        &mut d3_execution,
        d3_transaction,
    ).unwrap();
    assert_eq!(d3_work, EnergyJoule::new(10.0).unwrap());

    let final_organism = &fixture.state.runtime_state().organisms()[0];
    let final_r6 = final_organism.materials().resources()
        .pool(InternalResourceType::UsableCarbohydrates);
    let ResourcePoolContents::Mixed(final_mixed) = final_r6.contents() else {
        panic!("D3 export must preserve mixed R6");
    };
    assert_eq!(final_mixed.unresolved_remainder(), MaterialQuantity::Mass(MassKg::new(1.0).unwrap()));
    assert_eq!(final_mixed.evidence().source_reference(), "evidence:d1-mixed-r6-fixture");
    assert_eq!(final_mixed.characterization(), crate::material::CompositionCharacterization::Partial);
    assert_eq!(
        final_organism.cytosol().unwrap().free_substrate_state(
            &MaterialDefinitionId::new(GLUCOSE).unwrap(), 1,
        ).unwrap().amount().unwrap().value(),
        0.375,
    );
    assert!(matches!(
        final_organism.materials().product_inventory().contents(),
        crate::organism::OrganismProductInventoryContents::ExplicitlyAbsent,
    ));
    let crate::organism::OrganismProductInventoryContents::Present(final_solutes) =
        final_organism.materials().cytosolic_solutes().contents() else {
            panic!("D3 leaves the unexported cytosolic proton amount explicitly represented");
        };
    assert_eq!(final_solutes.len(), 1);
    assert_eq!(
        final_solutes[0].quantity(),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
    );
    assert_eq!(
        final_organism.materials().resources().atp_reserve().amount(),
        AmountOfSubstanceMol::new(0.5).unwrap(),
    );
    assert_eq!(
        final_organism.materials().d3_gradient_energy_reserve().unwrap().amount(),
        EnergyJoule::new(90.0).unwrap(),
    );
    let final_patch = fixture.state.world().patch_at(PatchCoordinate::new(0, 0)).unwrap();
    assert_eq!(
        final_patch.material_inventories().iter()
            .find(|entry| entry.material_id().as_str() == LACTATE).unwrap().quantity(),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.5).unwrap()),
    );
    assert_eq!(
        final_patch.material_inventories().iter()
            .find(|entry| entry.material_id().as_str() == "material:proton-equivalent").unwrap().quantity(),
        d3_quantity,
    );
    assert_eq!(fixture.state.state_revision(), &d3_resulting);
    assert_eq!(fixture.state.transactions().transactions().len(), 4);
    assert_latest_integrated_transaction(
        &fixture.state, "transaction:integrated-d1-d2-d3-export", &d3_resulting,
        &[ORGANISM, PATCH],
    );
    assert_eq!(
        d3_operation_request.latest_outcome(),
        Some(crate::request::OperationRequestOutcome::Committed),
    );
    assert_eq!(fixture.state.state_revision(), &d3_resulting);
    assert!(matches!(
        d3_execution.events().last().map(|event| event.kind()),
        Some(crate::operation_execution::OperationExecutionEventKind::OutcomeRecorded {
            outcome: OperationRequestOutcome::Committed,
            transaction_id: Some(_),
        })
    ));

    // D4/D5 continue in the same founder and environment after D1/D2/D3.
    let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
    let l_glutamate = MaterialDefinitionReference::new(MaterialDefinitionId::new(L_GLUTAMATE).unwrap(), 1).unwrap();

    // D4: finite local aqueous source → mixed R2 amino-acid pool + ATP debit.
    let d4_basis = fixture.state.state_revision().clone();
    let d4_revision = SnapshotId::new("simulation:run:d1-public-entry:snapshot:d4-glutamate").unwrap();
    let mut d4_request = request(
        "request:d4-glnpq-glutamate",
        D4_GLUTAMATE_TRANSFORMATION,
        PATCH,
        format!("{ORGANISM}/R2"),
    );
    let mut d4_execution = execution("execution:d4-glnpq-glutamate", &d4_request, &d4_basis);
    let d4_transaction = Transaction::new(
        TransactionId::new("transaction:d4-glnpq-glutamate").unwrap(),
        &d4_request,
        &d4_execution,
        vec![
            CommitScopeReference::new(CommitScopeDomain::Environment, PATCH).unwrap(),
            CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap(),
        ],
        d4_basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:environment-l-glutamate-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:r2-l-glutamate-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::Energy, "change:glnpq-atp-debit").unwrap(),
        ],
        vec!["conservation:identity-preserving-l-glutamate-uptake".to_owned()],
        d4_revision.as_str(),
        "evidence:d4-glnpq-glutamate",
        "order:d4-glnpq-glutamate",
    ).unwrap();
    let d4_proposal = TransformationProposal::new_with_port_effects(
        d4_request.id().clone(),
        TransformationDefinitionId::new(D4_GLUTAMATE_TRANSFORMATION).unwrap(),
        1,
        d4_basis,
        quantity,
        vec![TransformationInputEffect::new(
            "environment-l-glutamate", PATCH, l_glutamate.clone(), quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "r2-l-glutamate", format!("{ORGANISM}/R2"), l_glutamate.clone(), quantity,
        ).unwrap()],
        Vec::new(),
        TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.1).unwrap(),
            AmountOfSubstanceMol::new(0.0).unwrap(),
        ),
    ).unwrap();
    let d4_source_patch = fixture.state.world()
        .patch_at(PatchCoordinate::new(0, 0)).unwrap();
    let d4_source_deficit = crate::target_demand::derive_environmental_source_deficit(
        MaterialDefinitionReference::new(
            MaterialDefinitionId::new(L_GLUTAMATE).unwrap(), 1,
        ).unwrap(),
        quantity,
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
    ).unwrap().unwrap();
    let d4_source_match = crate::d4_source::D4AqueousSourceMatch::derive(
        d4_source_patch, &d4_source_deficit,
    ).unwrap();
    assert_eq!(d4_source_match.matched_amount(), AmountOfSubstanceMol::new(1.0).unwrap());
    fixture.state.commit_d4_aqueous_acquisition(
        &d4_source_match,
        &d4_proposal,
        d4_revision.clone(),
        Some(&format!("{ORGANISM}/atp")),
        Some(ORGANISM),
        &mut d4_request,
        &mut d4_execution,
        d4_transaction,
    ).unwrap();
    assert_eq!(d4_request.latest_outcome(), Some(OperationRequestOutcome::Committed));
    assert_eq!(fixture.state.state_revision(), &d4_revision);
    assert_eq!(fixture.state.transactions().transactions().len(), 5);
    assert_latest_integrated_transaction(
        &fixture.state, "transaction:d4-glnpq-glutamate", &d4_revision,
        &[PATCH, ORGANISM],
    );
    assert!(matches!(
        d4_execution.events().last().map(|event| event.kind()),
        Some(crate::operation_execution::OperationExecutionEventKind::OutcomeRecorded {
            outcome: OperationRequestOutcome::Committed,
            transaction_id: Some(_),
        })
    ));
    assert_eq!(
        fixture.state.runtime_state().organisms()[0].materials().resources().atp_reserve().amount(),
        AmountOfSubstanceMol::new(0.4).unwrap(),
    );
    let d4_organism = &fixture.state.runtime_state().organisms()[0];
    let ResourcePoolContents::Mixed(r2_after_d4) = d4_organism.materials().resources()
        .pool(InternalResourceType::AminoAcidBuildingBlocks).contents() else {
        panic!("D4 must credit the existing mixed R2 pool without coarsening it");
    };
    assert_eq!(r2_after_d4.identified().iter().find(|entry| entry.material_id().as_str() == L_GLUTAMATE).unwrap().quantity(), quantity);
    assert_eq!(r2_after_d4.unresolved_remainder(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()));
    assert_eq!(r2_after_d4.identified().len(), 2);
    let patch_after_d4 = fixture.state.world().patch_at(PatchCoordinate::new(0, 0)).unwrap();
    let remaining_l_glutamate = patch_after_d4.phase_material_inventories().unwrap().iter()
        .find(|entry| entry.material_id().as_str() == L_GLUTAMATE)
        .map(|entry| entry.quantity())
        .unwrap_or(MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()));
    assert_eq!(
        remaining_l_glutamate,
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
    );

    // D5: the identified L-form is consumed from mixed R2; D-glutamate returns to R2.
    let d5_basis = fixture.state.state_revision().clone();
    let d5_revision = SnapshotId::new("simulation:run:d1-public-entry:snapshot:d5-glutamate").unwrap();
    let mut d5_request = request(
        "request:d5-murI-after-d4",
        D5_GLUTAMATE_TRANSFORMATION,
        format!("{ORGANISM}/R2"),
        format!("{ORGANISM}/R2"),
    );
    let mut d5_execution = execution("execution:d5-murI-after-d4", &d5_request, &d5_basis);
    let d5_transaction = Transaction::new(
        TransactionId::new("transaction:d5-murI-after-d4").unwrap(),
        &d5_request,
        &d5_execution,
        vec![CommitScopeReference::new(CommitScopeDomain::Organism, ORGANISM).unwrap()],
        d5_basis.as_str(),
        vec![
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:r2-l-glutamate-debit").unwrap(),
            StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:r2-d-glutamate-credit").unwrap(),
            StateChangeReference::new(StateChangeDomain::Constituent, "change:glutamate-racemization-balance").unwrap(),
        ],
        vec!["conservation:l-glutamate-to-d-glutamate:C5H9NO4".to_owned()],
        d5_revision.as_str(),
        "evidence:d5-murI-after-d4",
        "order:d5-murI-after-d4",
    ).unwrap();
    let d_glutamate = MaterialDefinitionReference::new(MaterialDefinitionId::new(D_GLUTAMATE).unwrap(), 1).unwrap();
    let d5_proposal = TransformationProposal::new_with_port_effects(
        d5_request.id().clone(),
        TransformationDefinitionId::new(D5_GLUTAMATE_TRANSFORMATION).unwrap(),
        1,
        d5_basis,
        quantity,
        vec![TransformationInputEffect::new(
            "l-glutamate-in", format!("{ORGANISM}/R2"), l_glutamate, quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "d-glutamate-out", format!("{ORGANISM}/R2"), d_glutamate, quantity,
        ).unwrap()],
        vec![
            TransformationConstituentBalance::new("C", MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("H", MaterialQuantity::Amount(AmountOfSubstanceMol::new(9.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(9.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("N", MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap())).unwrap(),
            TransformationConstituentBalance::new("O", MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap()), MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap())).unwrap(),
        ],
        TransformationAtpEffect::neutral(),
    ).unwrap();
    fixture.state.commit_transformation(
        &d5_proposal,
        d5_revision.clone(),
        None,
        Some(ORGANISM),
        &mut d5_request,
        &mut d5_execution,
        d5_transaction,
    ).unwrap();

    assert_eq!(fixture.state.state_revision(), &d5_revision);
    assert_eq!(d5_request.latest_outcome(), Some(OperationRequestOutcome::Committed));
    assert_eq!(fixture.state.transactions().transactions().len(), 6);
    assert_latest_integrated_transaction(
        &fixture.state, "transaction:d5-murI-after-d4", &d5_revision,
        &[ORGANISM],
    );
    assert!(matches!(
        d5_execution.events().last().map(|event| event.kind()),
        Some(crate::operation_execution::OperationExecutionEventKind::OutcomeRecorded {
            outcome: OperationRequestOutcome::Committed,
            transaction_id: Some(_),
        })
    ));
    let organism = &fixture.state.runtime_state().organisms()[0];
    let ResourcePoolContents::Mixed(r2_after_d5) = organism.materials().resources()
        .pool(InternalResourceType::AminoAcidBuildingBlocks).contents() else {
        panic!("D5 must preserve the mixed R2 pool");
    };
    assert!(r2_after_d5.identified().iter().all(|entry| entry.material_id().as_str() != L_GLUTAMATE));
    assert_eq!(r2_after_d5.identified().iter().find(|entry| entry.material_id().as_str() == D_GLUTAMATE).unwrap().quantity(), quantity);
    assert_eq!(r2_after_d5.unresolved_remainder(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()));
    assert_eq!(r2_after_d5.identified().len(), 2);
    assert_eq!(organism.materials().resources().atp_reserve().amount(), AmountOfSubstanceMol::new(0.4).unwrap());
    let final_r6 = organism.materials().resources()
        .pool(InternalResourceType::UsableCarbohydrates);
    let ResourcePoolContents::Mixed(final_r6_mixed) = final_r6.contents() else {
        panic!("D4/D5 must not coarsen or replace mixed R6");
    };
    assert_eq!(final_r6_mixed.unresolved_remainder(), MaterialQuantity::Mass(MassKg::new(1.0).unwrap()));
    assert_eq!(final_r6_mixed.evidence().source_reference(), "evidence:d1-mixed-r6-fixture");
    assert_eq!(final_r6_mixed.characterization(), crate::material::CompositionCharacterization::Partial);
    assert_eq!(r2_after_d5.evidence().source_reference(), "evidence:d4-d5-mixed-r2-fixture");

    assert_eq!(fixture.state.transactions().transactions().len(), 6);
    assert_eq!(fixture.state.state_revision(), &d5_revision);
    assert_eq!(
        fixture.state.runtime_state().organisms()[0].materials().resources().atp_reserve().amount(),
        AmountOfSubstanceMol::new(0.4).unwrap(),
    );

}


/// Reusable D4 failure fixture: one founder carries the D1/D3/D4/D5
/// machinery and mixed R6/R2 state, while the same finite patch owns the
/// aqueous source. Every rejected attempt is checked against the complete
/// versioned state and its external request/execution records.
struct D4FailureAttempt {
    fixture: D1Fixture,
    source_match: crate::d4_source::D4AqueousSourceMatch,
    proposal: TransformationProposal,
    request: OperationRequest,
    execution: OperationExecution,
    transaction: Transaction,
    resulting_revision: SnapshotId,
}

fn d4_failure_attempt(
    case_id: &str,
    atp_amount: f64,
    demand_amount: f64,
    proposed_amount: f64,
    proposal_material_version: u32,
    destination_owner: &str,
    unchanged_revision: bool,
) -> D4FailureAttempt {
    let fixture = fixture_with_product_stock_and_atp_and_d5(
        false, atp_amount, true, false, true, true,
    );
    let basis = fixture.state.state_revision().clone();
    let demand = AmountOfSubstanceMol::new(demand_amount).unwrap();
    let proposed = AmountOfSubstanceMol::new(proposed_amount).unwrap();
    let quantity = MaterialQuantity::Amount(proposed);
    let material = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(L_GLUTAMATE).unwrap(),
        proposal_material_version,
    ).unwrap();
    let source_material = MaterialDefinitionReference::new(
        MaterialDefinitionId::new(L_GLUTAMATE).unwrap(), 1,
    ).unwrap();
    let source_deficit = crate::target_demand::derive_environmental_source_deficit(
        source_material,
        MaterialQuantity::Amount(demand),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
    ).unwrap().unwrap();
    let source_patch = fixture.state.world()
        .patch_at(PatchCoordinate::new(0, 0)).unwrap();
    let source_match = crate::d4_source::D4AqueousSourceMatch::derive(
        source_patch, &source_deficit,
    ).unwrap();

    let operation_request = request(
        &format!("request:d4-failure-{case_id}"),
        D4_GLUTAMATE_TRANSFORMATION,
        PATCH,
        destination_owner.to_owned(),
    );
    let operation_execution = execution(
        &format!("execution:d4-failure-{case_id}"),
        &operation_request,
        &basis,
    );
    let resulting_revision = if unchanged_revision {
        basis.clone()
    } else {
        SnapshotId::new(format!(
            "simulation:run:d1-public-entry:snapshot:d4-failure-{case_id}",
        )).unwrap()
    };
    let proposal = TransformationProposal::new_with_port_effects(
        operation_request.id().clone(),
        TransformationDefinitionId::new(D4_GLUTAMATE_TRANSFORMATION).unwrap(),
        1,
        basis.clone(),
        quantity,
        vec![TransformationInputEffect::new(
            "environment-l-glutamate", PATCH, material.clone(), quantity,
        ).unwrap()],
        vec![TransformationOutputEffect::new(
            "r2-l-glutamate", destination_owner, material, quantity,
        ).unwrap()],
        Vec::new(),
        TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.1).unwrap(),
            AmountOfSubstanceMol::new(0.0).unwrap(),
        ),
    ).unwrap();
    let operation_transaction = transaction(
        &format!("transaction:d4-failure-{case_id}"),
        &operation_request,
        &operation_execution,
        &basis,
        &resulting_revision,
        PATCH,
        ORGANISM,
    );

    D4FailureAttempt {
        fixture,
        source_match,
        proposal,
        request: operation_request,
        execution: operation_execution,
        transaction: operation_transaction,
        resulting_revision,
    }
}

fn assert_d4_rejection_is_atomic(
    mut attempt: D4FailureAttempt,
    expected_debug_fragment: &str,
) {
    let before_state = attempt.fixture.state.clone();
    let before_request = attempt.request.clone();
    let before_execution = attempt.execution.clone();
    let before_revision = attempt.fixture.state.state_revision().clone();
    let before_transaction_history =
        attempt.fixture.state.transactions().transactions().to_vec();

    let result = attempt.fixture.state.commit_d4_aqueous_acquisition(
        &attempt.source_match,
        &attempt.proposal,
        attempt.resulting_revision,
        Some(&format!("{ORGANISM}/atp")),
        Some(ORGANISM),
        &mut attempt.request,
        &mut attempt.execution,
        attempt.transaction,
    );

    let error = result.expect_err("the deliberately invalid D4 operation must be rejected");
    assert!(
        format!("{error:?}").contains(expected_debug_fragment),
        "expected {expected_debug_fragment}, received {error:?}",
    );
    assert_eq!(attempt.fixture.state, before_state);
    assert_eq!(attempt.fixture.state.state_revision(), &before_revision);
    assert_eq!(
        attempt.fixture.state.transactions().transactions(),
        before_transaction_history,
    );
    assert_eq!(attempt.request, before_request);
    assert_eq!(attempt.execution, before_execution);
}

#[test]
fn d4_insufficient_aqueous_source_rejects_without_mutating_combined_state() {
    // Demand exceeds the finite aqueous stock. The source authorization
    // ceiling must prevent any environmental debit or organism credit.
    let attempt = d4_failure_attempt(
        "insufficient-source", 1.0, 1.5, 1.5, 1,
        &format!("{ORGANISM}/R2"), false,
    );
    assert!(!attempt.source_match.is_fully_sourced());
    assert_d4_rejection_is_atomic(attempt, "AcquisitionExceedsMatchedSource");
}

#[test]
fn d4_stale_proposal_rejects_without_mutating_combined_state() {
    let mut attempt = d4_failure_attempt(
        "stale-proposal", 1.0, 1.0, 1.0, 1,
        &format!("{ORGANISM}/R2"), false,
    );
    let stale_basis = attempt.proposal.snapshot_id().clone();
    let advanced_revision = SnapshotId::new(
        "simulation:run:d1-public-entry:snapshot:d4-failure-stale-advance",
    ).unwrap();
    let mut candidate = attempt.fixture.state.runtime_state().clone();
    candidate.stage_material_transfer_to_r6(
        attempt.fixture.source_coordinate,
        &OrganismId::new(ORGANISM).unwrap(),
        &MaterialDefinitionId::new(GLUCOSE).unwrap(),
        1,
        MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.01).unwrap()),
    ).unwrap();
    let mut advance_request = request(
        "request:d4-failure-stale-advance",
        "mvs.test.fixture_snapshot_advance",
        PATCH,
        ORGANISM,
    );
    let mut advance_execution = execution(
        "execution:d4-failure-stale-advance",
        &advance_request,
        &stale_basis,
    );
    let advance_transaction = transaction(
        "transaction:d4-failure-stale-advance",
        &advance_request,
        &advance_execution,
        &stale_basis,
        &advanced_revision,
        PATCH,
        ORGANISM,
    );
    attempt.fixture.state.commit_runtime_state(
        &stale_basis,
        advanced_revision,
        candidate,
        &mut advance_request,
        &mut advance_execution,
        advance_transaction,
    ).unwrap();

    assert_d4_rejection_is_atomic(attempt, "StaleSnapshot");
}

#[test]
fn d4_wrong_material_catalog_version_rejects_without_mutating_combined_state() {
    let attempt = d4_failure_attempt(
        "wrong-material-version", 1.0, 1.0, 1.0, 2,
        &format!("{ORGANISM}/R2"), false,
    );
    assert_d4_rejection_is_atomic(attempt, "D4ProposalMismatch");
}

#[test]
fn d4_wrong_destination_rejects_without_mutating_combined_state() {
    let attempt = d4_failure_attempt(
        "wrong-destination", 1.0, 1.0, 1.0, 1,
        &format!("{ORGANISM}/R6"), false,
    );
    assert_d4_rejection_is_atomic(attempt, "D4ProposalMismatch");
}

#[test]
fn d4_atp_underflow_rejects_without_mutating_combined_state() {
    let attempt = d4_failure_attempt(
        "atp-underflow", 0.0, 1.0, 1.0, 1,
        &format!("{ORGANISM}/R2"), false,
    );
    assert_d4_rejection_is_atomic(attempt, "InsufficientAtp");
}

#[test]
fn d4_late_commit_failure_rejects_without_mutating_combined_state() {
    // Candidate staging is valid, but publishing the unchanged revision must
    // fail at the final atomic commit boundary.
    let attempt = d4_failure_attempt(
        "late-commit-failure", 1.0, 1.0, 1.0, 1,
        &format!("{ORGANISM}/R2"), true,
    );
    assert_d4_rejection_is_atomic(attempt, "UnchangedStateRevision");
}
