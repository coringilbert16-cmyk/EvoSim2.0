//! Versioned profile definitions and exact-resolution profile catalog.
//!
//! A profile groups the capability definitions available to a configured
//! organism model. The catalog resolves exact profile and capability versions;
//! it never selects a latest version or supplies missing biological defaults.

use std::collections::{HashMap, HashSet};

use crate::{
    aggregate_effect::AggregatePartitionDefinition,
    aggregate_chemistry::AggregateChemicalEffectDefinition,
    capability::{CapabilityRealizerDefinition, CatalyticCapabilityDefinition},
    organism::MaterialDefinitionReference,
    quantity::MaterialQuantity,
    material::{MechanicalFailureMode, FailureStrengthEvidenceClass},
    quantity::{BendingSectionModulusCubicMetre, StressPascal},
    identity::{CatalogVersionId, CapabilityId, ProfileId, TransformationDefinitionId},
    organism::{FunctionalMachineryClass, StructureArchitecture, StructureKind},
    transformation::TransformationDefinition,
    target_demand::{ProfileTargetDemandDeclaration, TargetDemandParameterKind, TargetDemandSlot, TargetDemandValue},
    m1_catalog::mreb_reference::MrebProfileBinding,
};

/// One immutable, versioned organism profile and its configured capabilities.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileDefinition {
    id: ProfileId,
    version: u32,
    capabilities: Vec<CapabilityRealizerDefinition>,
    catalytic_capabilities: Vec<CatalyticCapabilityDefinition>,
    required_capabilities: Vec<CapabilityRequirement>,
    required_machinery_classes: Vec<FunctionalMachineryClass>,
    transformations: Vec<TransformationDefinition>,
    required_transformations: Vec<TransformationRequirement>,
    required_transformation_dependencies: Vec<TransformationDependency>,
    aggregate_partition_definitions: Vec<AggregatePartitionDefinition>,
    aggregate_chemical_effect_definitions: Vec<AggregateChemicalEffectDefinition>,
    target_demand: Option<ProfileTargetDemandDeclaration>,
    required_target_demand_slots: Vec<TargetDemandSlot>,
    target_demand_route_bindings: Vec<TargetDemandRouteBinding>,
    target_demand_seed_stock_bindings: Vec<TargetDemandSeedStockBinding>,
    structure_declarations: Vec<ProfileStructureDeclaration>,
    mechanical_failure_strength_declarations: Vec<ProfileMechanicalFailureStrengthDeclaration>,
    bending_section_geometries: Vec<ProfileBendingSectionGeometry>,
    bending_load_shares: Vec<ProfileBendingLoadShare>,
    mechanical_damage_yields: Vec<ProfileMechanicalDamageYield>,
    mreb_profile_binding: Option<MrebProfileBinding>,
}

/// One profile-pinned coarse physical architecture for a structure kind.
/// The declaration selects topology/placement family, not unapproved dimensions
/// or material quantities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProfileStructureDeclaration {
    structure_kind: StructureKind,
    architecture: StructureArchitecture,
}

impl ProfileStructureDeclaration {
    pub fn new(
        structure_kind: StructureKind,
        architecture: StructureArchitecture,
    ) -> Result<Self, ProfileCatalogError> {
        if !architecture.compatible_with(structure_kind) {
            return Err(ProfileCatalogError::StructureArchitectureKindMismatch {
                structure_kind,
                architecture,
            });
        }
        Ok(Self { structure_kind, architecture })
    }

    pub const fn structure_kind(&self) -> StructureKind { self.structure_kind }
    pub const fn architecture(&self) -> StructureArchitecture { self.architecture }
}

/// Selects an exact catalogued failure mode for one constituent of a
/// profile-owned load-bearing structure. The material catalog supplies the
/// evidence-backed strength; the profile pins which property is active.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProfileMechanicalFailureStrengthDeclaration {
    structure_kind: StructureKind,
    material: MaterialDefinitionReference,
    failure_mode: MechanicalFailureMode,
}

impl ProfileMechanicalFailureStrengthDeclaration {
    pub fn new(
        structure_kind: StructureKind,
        material: MaterialDefinitionReference,
        failure_mode: MechanicalFailureMode,
    ) -> Result<Self, ProfileCatalogError> {
        if !matches!(structure_kind, StructureKind::PeptidoglycanSacculus | StructureKind::InternalAssembly) {
            return Err(ProfileCatalogError::MechanicalStrengthForUnsupportedStructure(structure_kind));
        }
        Ok(Self { structure_kind, material, failure_mode })
    }
    pub const fn structure_kind(&self) -> StructureKind { self.structure_kind }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub const fn failure_mode(&self) -> MechanicalFailureMode { self.failure_mode }
}

/// Evidence-backed section modulus for one structure/material load path
/// in one profile-defined bending region. It is a geometric property (m^3),
/// not a failure strength or an assumed universal cell constant.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileBendingSectionGeometry {
    structure_kind: StructureKind,
    material: MaterialDefinitionReference,
    region_id: String,
    section_modulus: BendingSectionModulusCubicMetre,
    evidence_class: FailureStrengthEvidenceClass,
    sources: Vec<String>,
    physical_context: String,
    derivation_method: String,
    assumptions: Vec<String>,
    uncertainty: Option<(BendingSectionModulusCubicMetre, BendingSectionModulusCubicMetre)>,
}

impl ProfileBendingSectionGeometry {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        structure_kind: StructureKind,
        material: MaterialDefinitionReference,
        region_id: impl Into<String>,
        section_modulus: BendingSectionModulusCubicMetre,
        evidence_class: FailureStrengthEvidenceClass,
        sources: Vec<String>,
        physical_context: impl Into<String>,
        derivation_method: impl Into<String>,
        assumptions: Vec<String>,
        uncertainty: Option<(BendingSectionModulusCubicMetre, BendingSectionModulusCubicMetre)>,
    ) -> Result<Self, ProfileCatalogError> {
        if !matches!(structure_kind, StructureKind::PeptidoglycanSacculus | StructureKind::InternalAssembly) {
            return Err(ProfileCatalogError::MechanicalStrengthForUnsupportedStructure(structure_kind));
        }
        let region_id = region_id.into();
        let physical_context = physical_context.into();
        let derivation_method = derivation_method.into();
        if region_id.trim().is_empty() || sources.is_empty() || sources.iter().any(|s| s.trim().is_empty())
            || physical_context.trim().is_empty() || derivation_method.trim().is_empty()
            || assumptions.is_empty() || assumptions.iter().any(|a| a.trim().is_empty())
        {
            return Err(ProfileCatalogError::InvalidBendingSectionGeometryEvidence);
        }
        if let Some((minimum, maximum)) = uncertainty {
            if minimum.value() > section_modulus.value() || section_modulus.value() > maximum.value()
                || minimum.value() > maximum.value() {
                return Err(ProfileCatalogError::InvalidBendingSectionGeometryUncertainty);
            }
        }
        Ok(Self { structure_kind, material, region_id, section_modulus, evidence_class, sources, physical_context, derivation_method, assumptions, uncertainty })
    }
    pub const fn structure_kind(&self) -> StructureKind { self.structure_kind }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub fn region_id(&self) -> &str { &self.region_id }
    pub const fn section_modulus(&self) -> BendingSectionModulusCubicMetre { self.section_modulus }
    pub const fn evidence_class(&self) -> FailureStrengthEvidenceClass { self.evidence_class }
    pub fn sources(&self) -> &[String] { &self.sources }
    pub fn physical_context(&self) -> &str { &self.physical_context }
    pub fn derivation_method(&self) -> &str { &self.derivation_method }
    pub fn assumptions(&self) -> &[String] { &self.assumptions }
    pub const fn uncertainty(&self) -> Option<(BendingSectionModulusCubicMetre, BendingSectionModulusCubicMetre)> { self.uncertainty }
}

/// Evidence-backed share of the external bending moment carried by one
/// structural system in one named body region. Shares for all declared
/// contributors in a region must sum to one.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileBendingLoadShare {
    structure_kind: StructureKind,
    region_id: String,
    share: f64,
    evidence_class: FailureStrengthEvidenceClass,
    sources: Vec<String>,
    physical_context: String,
    derivation_method: String,
    assumptions: Vec<String>,
}

impl ProfileBendingLoadShare {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        structure_kind: StructureKind,
        region_id: impl Into<String>,
        share: f64,
        evidence_class: FailureStrengthEvidenceClass,
        sources: Vec<String>,
        physical_context: impl Into<String>,
        derivation_method: impl Into<String>,
        assumptions: Vec<String>,
    ) -> Result<Self, ProfileCatalogError> {
        if !matches!(structure_kind, StructureKind::PeptidoglycanSacculus | StructureKind::InternalAssembly) {
            return Err(ProfileCatalogError::MechanicalStrengthForUnsupportedStructure(structure_kind));
        }
        let region_id = region_id.into();
        let physical_context = physical_context.into();
        let derivation_method = derivation_method.into();
        if !share.is_finite() || !(0.0..=1.0).contains(&share) {
            return Err(ProfileCatalogError::InvalidBendingLoadShare);
        }
        if region_id.trim().is_empty() || sources.is_empty() || sources.iter().any(|v| v.trim().is_empty())
            || physical_context.trim().is_empty() || derivation_method.trim().is_empty()
            || assumptions.is_empty() || assumptions.iter().any(|v| v.trim().is_empty()) {
            return Err(ProfileCatalogError::InvalidBendingLoadShareEvidence);
        }
        Ok(Self { structure_kind, region_id, share, evidence_class, sources, physical_context, derivation_method, assumptions })
    }
    pub const fn structure_kind(&self) -> StructureKind { self.structure_kind }
    pub fn region_id(&self) -> &str { &self.region_id }
    pub const fn share(&self) -> f64 { self.share }
    pub const fn evidence_class(&self) -> FailureStrengthEvidenceClass { self.evidence_class }
    pub fn sources(&self) -> &[String] { &self.sources }
    pub fn physical_context(&self) -> &str { &self.physical_context }
    pub fn derivation_method(&self) -> &str { &self.derivation_method }
    pub fn assumptions(&self) -> &[String] { &self.assumptions }
}

/// Evidence-backed conversion calibration from excess local stress to
/// localized material deficit. The reference pair defines a proportional
/// yield (material quantity per Pa) without confusing stress with mass/moles.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileMechanicalDamageYield {
    structure_kind: StructureKind,
    material: MaterialDefinitionReference,
    region_id: String,
    reference_excess_stress: StressPascal,
    reference_deficit: MaterialQuantity,
    evidence_class: FailureStrengthEvidenceClass,
    sources: Vec<String>,
    physical_context: String,
    derivation_method: String,
    assumptions: Vec<String>,
}

impl ProfileMechanicalDamageYield {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        structure_kind: StructureKind,
        material: MaterialDefinitionReference,
        region_id: impl Into<String>,
        reference_excess_stress: StressPascal,
        reference_deficit: MaterialQuantity,
        evidence_class: FailureStrengthEvidenceClass,
        sources: Vec<String>,
        physical_context: impl Into<String>,
        derivation_method: impl Into<String>,
        assumptions: Vec<String>,
    ) -> Result<Self, ProfileCatalogError> {
        if !matches!(structure_kind, StructureKind::PeptidoglycanSacculus | StructureKind::InternalAssembly) {
            return Err(ProfileCatalogError::MechanicalStrengthForUnsupportedStructure(structure_kind));
        }
        let region_id = region_id.into();
        let physical_context = physical_context.into();
        let derivation_method = derivation_method.into();
        if reference_excess_stress.value() <= 0.0 || reference_deficit.is_zero() {
            return Err(ProfileCatalogError::InvalidMechanicalDamageYield);
        }
        if region_id.trim().is_empty() || sources.is_empty() || sources.iter().any(|v| v.trim().is_empty())
            || physical_context.trim().is_empty() || derivation_method.trim().is_empty()
            || assumptions.is_empty() || assumptions.iter().any(|v| v.trim().is_empty()) {
            return Err(ProfileCatalogError::InvalidMechanicalDamageYieldEvidence);
        }
        Ok(Self { structure_kind, material, region_id, reference_excess_stress, reference_deficit, evidence_class, sources, physical_context, derivation_method, assumptions })
    }
    pub const fn structure_kind(&self) -> StructureKind { self.structure_kind }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub fn region_id(&self) -> &str { &self.region_id }
    pub const fn reference_excess_stress(&self) -> StressPascal { self.reference_excess_stress }
    pub const fn reference_deficit(&self) -> MaterialQuantity { self.reference_deficit }
    pub const fn evidence_class(&self) -> FailureStrengthEvidenceClass { self.evidence_class }
    pub fn sources(&self) -> &[String] { &self.sources }
    pub fn physical_context(&self) -> &str { &self.physical_context }
    pub fn derivation_method(&self) -> &str { &self.derivation_method }
    pub fn assumptions(&self) -> &[String] { &self.assumptions }
}

/// Binds one required constituent-material target slot to an exact required
/// transformation output. This establishes identity-level route coverage only;
/// it does not prove quantity, kinetic, energetic or biological sufficiency.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TargetDemandRouteBinding {
    target_slot: TargetDemandSlot,
    producer_id: TransformationDefinitionId,
    producer_version: u32,
    output_port_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetDemandRouteBindingError {
    ZeroProducerVersion,
    EmptyOutputPortId,
    NonConstituentTargetSlot,
    TargetSlotNotRequired,
    TargetDeclarationMissing,
    TargetConstituentMissingOrUnresolved,
    TargetConstituentRequiredAmountMissingOrUnresolved,
    QuantityBasisMismatch,
    ProducerNotRequired,
    ProducerDefinitionNotFound,
    OutputPortNotFound,
    OutputPortNotRequired,
    MaterialMismatch,
    DuplicateTargetSlot,
    ProducerOutputAlreadyAssigned,
}

impl TargetDemandRouteBinding {
    pub fn new(
        target_slot: TargetDemandSlot,
        producer_id: TransformationDefinitionId,
        producer_version: u32,
        output_port_id: impl Into<String>,
    ) -> Result<Self, TargetDemandRouteBindingError> {
        let output_port_id = output_port_id.into();
        if producer_version == 0 { return Err(TargetDemandRouteBindingError::ZeroProducerVersion); }
        if output_port_id.trim().is_empty() { return Err(TargetDemandRouteBindingError::EmptyOutputPortId); }
        if target_slot.kind() != TargetDemandParameterKind::ConstituentMaterial {
            return Err(TargetDemandRouteBindingError::NonConstituentTargetSlot);
        }
        Ok(Self { target_slot, producer_id, producer_version, output_port_id })
    }

    pub fn target_slot(&self) -> &TargetDemandSlot { &self.target_slot }
    pub fn producer_id(&self) -> &TransformationDefinitionId { &self.producer_id }
    pub const fn producer_version(&self) -> u32 { self.producer_version }
    pub fn output_port_id(&self) -> &str { &self.output_port_id }
}

/// Allocates a profile-required constituent target to a finite, pre-existing
/// abiotic T0 stock entry. The amount is an explicit reservation against the
/// founder's acquired-material inventory; it does not create or duplicate stock.
#[derive(Debug, Clone, PartialEq)]
pub struct TargetDemandSeedStockBinding {
    target_slot: TargetDemandSlot,
    material: MaterialDefinitionReference,
    allocated_quantity: MaterialQuantity,
    evidence_reference: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetDemandSeedStockBindingError {
    NonConstituentTargetSlot,
    ZeroAllocation,
    EmptyEvidenceReference,
    TargetSlotNotRequired,
    TargetDeclarationMissing,
    TargetConstituentMissingOrUnresolved,
    TargetConstituentRequiredAmountMissingOrUnresolved,
    AllocationBelowRequiredQuantityOrBasisMismatch,
    MaterialMismatch,
    DuplicateTargetSlot,
    ConflictingSupplyRoutes,
}

impl TargetDemandSeedStockBinding {
    pub fn new(
        target_slot: TargetDemandSlot,
        material: MaterialDefinitionReference,
        allocated_quantity: MaterialQuantity,
        evidence_reference: impl Into<String>,
    ) -> Result<Self, TargetDemandSeedStockBindingError> {
        if target_slot.kind() != TargetDemandParameterKind::ConstituentMaterial {
            return Err(TargetDemandSeedStockBindingError::NonConstituentTargetSlot);
        }
        let positive = match allocated_quantity {
            MaterialQuantity::Amount(value) => value.value() > 0.0,
            MaterialQuantity::Mass(value) => value.value() > 0.0,
            MaterialQuantity::Count(value) => value > 0,
        };
        if !positive { return Err(TargetDemandSeedStockBindingError::ZeroAllocation); }
        let evidence_reference = evidence_reference.into();
        if evidence_reference.trim().is_empty() {
            return Err(TargetDemandSeedStockBindingError::EmptyEvidenceReference);
        }
        Ok(Self { target_slot, material, allocated_quantity, evidence_reference })
    }
    pub fn target_slot(&self) -> &TargetDemandSlot { &self.target_slot }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub const fn allocated_quantity(&self) -> MaterialQuantity { self.allocated_quantity }
    pub fn evidence_reference(&self) -> &str { &self.evidence_reference }
}

/// Exact capability definition required for a founder to satisfy profile readiness.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CapabilityRequirement {
    capability_id: CapabilityId,
    definition_version: u32,
}

impl CapabilityRequirement {
    pub fn new(capability_id: CapabilityId, definition_version: u32) -> Result<Self, ProfileCatalogError> {
        if definition_version == 0 { return Err(ProfileCatalogError::ZeroCapabilityVersion); }
        Ok(Self { capability_id, definition_version })
    }
    pub fn capability_id(&self) -> &CapabilityId { &self.capability_id }
    pub const fn definition_version(&self) -> u32 { self.definition_version }
}

/// Exact transformation definition/version required by this profile.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TransformationRequirement {
    definition_id: TransformationDefinitionId,
    definition_version: u32,
}
impl TransformationRequirement {
    pub fn new(definition_id: TransformationDefinitionId, definition_version: u32) -> Result<Self, ProfileCatalogError> {
        if definition_version == 0 { return Err(ProfileCatalogError::ZeroTransformationVersion); }
        Ok(Self { definition_id, definition_version })
    }
    pub fn definition_id(&self) -> &TransformationDefinitionId { &self.definition_id }
    pub const fn definition_version(&self) -> u32 { self.definition_version }
}

/// Explicit material handoff between exact required transformation definitions.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TransformationDependency {
    producer_id: TransformationDefinitionId,
    producer_version: u32,
    output_port_id: String,
    consumer_id: TransformationDefinitionId,
    consumer_version: u32,
    input_port_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformationDependencyError {
    ZeroProducerVersion,
    ZeroConsumerVersion,
    EmptyOutputPortId,
    EmptyInputPortId,
    ProducerNotRequired,
    ConsumerNotRequired,
    ProducerDefinitionNotFound,
    ConsumerDefinitionNotFound,
    OutputPortNotFound,
    InputPortNotFound,
    PortNotRequired,
    MaterialMismatch,
    QuantityBasisMismatch,
    AccountingLocationMismatch,
    ProducerOutputAlreadyAssigned,
    ConsumerInputAlreadyAssigned,
}

impl TransformationDependency {
    pub fn new(producer_id: TransformationDefinitionId, producer_version: u32, output_port_id: impl Into<String>, consumer_id: TransformationDefinitionId, consumer_version: u32, input_port_id: impl Into<String>) -> Result<Self, TransformationDependencyError> {
        let output_port_id = output_port_id.into();
        let input_port_id = input_port_id.into();
        if producer_version == 0 { return Err(TransformationDependencyError::ZeroProducerVersion); }
        if consumer_version == 0 { return Err(TransformationDependencyError::ZeroConsumerVersion); }
        if output_port_id.trim().is_empty() { return Err(TransformationDependencyError::EmptyOutputPortId); }
        if input_port_id.trim().is_empty() { return Err(TransformationDependencyError::EmptyInputPortId); }
        Ok(Self { producer_id, producer_version, output_port_id, consumer_id, consumer_version, input_port_id })
    }
    pub fn producer_id(&self) -> &TransformationDefinitionId { &self.producer_id }
    pub const fn producer_version(&self) -> u32 { self.producer_version }
    pub fn output_port_id(&self) -> &str { &self.output_port_id }
    pub fn consumer_id(&self) -> &TransformationDefinitionId { &self.consumer_id }
    pub const fn consumer_version(&self) -> u32 { self.consumer_version }
    pub fn input_port_id(&self) -> &str { &self.input_port_id }
}

impl ProfileDefinition {
    pub fn new(
        id: ProfileId,
        version: u32,
        capabilities: Vec<CapabilityRealizerDefinition>,
    ) -> Result<Self, ProfileCatalogError> {
        if version == 0 {
            return Err(ProfileCatalogError::ZeroProfileVersion);
        }
        let mut seen = HashSet::with_capacity(capabilities.len());
        for capability in &capabilities {
            if capability.profile_id() != &id {
                return Err(ProfileCatalogError::CapabilityProfileMismatch {
                    capability_id: capability.capability_id().clone(),
                });
            }
            let key = (capability.capability_id().clone(), capability.definition_version());
            if !seen.insert(key.clone()) {
                return Err(ProfileCatalogError::DuplicateCapabilityDefinition {
                    capability_id: key.0,
                    capability_version: key.1,
                });
            }
        }
        Ok(Self { id, version, capabilities, catalytic_capabilities: Vec::new(), required_capabilities: Vec::new(), required_machinery_classes: Vec::new(), transformations: Vec::new(), required_transformations: Vec::new(), required_transformation_dependencies: Vec::new(), aggregate_partition_definitions: Vec::new(), aggregate_chemical_effect_definitions: Vec::new(), target_demand: None, required_target_demand_slots: Vec::new(), target_demand_route_bindings: Vec::new(), target_demand_seed_stock_bindings: Vec::new(), structure_declarations: Vec::new(), mechanical_failure_strength_declarations: Vec::new(), bending_section_geometries: Vec::new(), bending_load_shares: Vec::new(), mechanical_damage_yields: Vec::new(), mreb_profile_binding: None })
    }

    /// Attach profile-scoped catalytic machinery definitions. These are
    /// distinct from transport capability definitions and identify exact
    /// versioned chemical transformations.
    pub fn with_catalytic_capabilities(
        mut self,
        definitions: Vec<CatalyticCapabilityDefinition>,
    ) -> Result<Self, ProfileCatalogError> {
        let mut seen: HashSet<(CapabilityId, u32)> = self.capabilities.iter()
            .map(|definition| (definition.capability_id().clone(), definition.definition_version()))
            .chain(self.catalytic_capabilities.iter()
                .map(|definition| (definition.capability_id().clone(), definition.definition_version())))
            .collect();
        for definition in &definitions {
            if definition.profile_id() != &self.id {
                return Err(ProfileCatalogError::CapabilityProfileMismatch {
                    capability_id: definition.capability_id().clone(),
                });
            }
            let key = (definition.capability_id().clone(), definition.definition_version());
            if !seen.insert(key.clone()) {
                return Err(ProfileCatalogError::DuplicateCapabilityDefinition {
                    capability_id: key.0,
                    capability_version: key.1,
                });
            }
        }
        for requirement in &self.required_capabilities {
            let available = self.capabilities.iter().any(|definition|
                definition.capability_id() == requirement.capability_id()
                    && definition.definition_version() == requirement.definition_version()
            ) || self.catalytic_capabilities.iter().any(|definition|
                definition.capability_id() == requirement.capability_id()
                    && definition.definition_version() == requirement.definition_version()
            ) || definitions.iter().any(|definition|
                definition.capability_id() == requirement.capability_id()
                    && definition.definition_version() == requirement.definition_version()
            );
            if !available {
                return Err(ProfileCatalogError::RequiredCapabilityDefinitionNotFound {
                    capability_id: requirement.capability_id().clone(),
                    capability_version: requirement.definition_version(),
                });
            }
        }
        self.catalytic_capabilities.extend(definitions);
        Ok(self)
    }

    pub fn catalytic_capabilities(&self) -> &[CatalyticCapabilityDefinition] {
        &self.catalytic_capabilities
    }

    pub fn resolve_catalytic_capability(
        &self,
        capability_id: &CapabilityId,
        definition_version: u32,
    ) -> Option<&CatalyticCapabilityDefinition> {
        self.catalytic_capabilities.iter().find(|definition|
            definition.capability_id() == capability_id
                && definition.definition_version() == definition_version
        )
    }

    fn resolve_capability_machinery_class(
        &self,
        capability_id: &CapabilityId,
        definition_version: u32,
    ) -> Option<FunctionalMachineryClass> {
        self.resolve_capability(capability_id, definition_version)
            .map(CapabilityRealizerDefinition::machinery_class)
            .or_else(|| self.resolve_catalytic_capability(capability_id, definition_version)
                .map(CatalyticCapabilityDefinition::machinery_class))
    }

    /// Attach the biological MreB reference to this exact immutable profile.
    /// The binding must already name this profile ID and version; no fallback is allowed.
    pub fn with_mreb_profile_binding(
        mut self,
        binding: MrebProfileBinding,
    ) -> Result<Self, ProfileCatalogError> {
        binding.resolve_exact(&self.id, self.version)
            .map_err(|_| ProfileCatalogError::MrebProfileBindingMismatch)?;
        self.mreb_profile_binding = Some(binding);
        Ok(self)
    }

    pub fn mreb_profile_binding(&self) -> Option<&MrebProfileBinding> {
        self.mreb_profile_binding.as_ref()
    }

    /// Declare the exact spatial architecture of each profile-owned structure kind.
    /// A profile version cannot contain multiple competing architectures for one kind.
    pub fn with_structure_declarations(
        mut self,
        declarations: Vec<ProfileStructureDeclaration>,
    ) -> Result<Self, ProfileCatalogError> {
        let mut seen = HashSet::with_capacity(declarations.len());
        for declaration in &declarations {
            if !seen.insert(declaration.structure_kind()) {
                return Err(ProfileCatalogError::DuplicateStructureDeclaration(
                    declaration.structure_kind(),
                ));
            }
            if !declaration.architecture().compatible_with(declaration.structure_kind()) {
                return Err(ProfileCatalogError::StructureArchitectureKindMismatch {
                    structure_kind: declaration.structure_kind(),
                    architecture: declaration.architecture(),
                });
            }
        }
        self.structure_declarations = declarations;
        Ok(self)
    }

    pub fn structure_declarations(&self) -> &[ProfileStructureDeclaration] {
        &self.structure_declarations
    }

    /// Pin the failure-strength properties used by this exact profile version.
    /// Each structure/material/mode tuple may be declared only once.
    pub fn with_mechanical_failure_strength_declarations(
        mut self,
        declarations: Vec<ProfileMechanicalFailureStrengthDeclaration>,
    ) -> Result<Self, ProfileCatalogError> {
        let mut seen = HashSet::with_capacity(declarations.len());
        for declaration in &declarations {
            let key = (declaration.structure_kind(), declaration.material().clone(), declaration.failure_mode());
            if !seen.insert(key.clone()) {
                return Err(ProfileCatalogError::DuplicateMechanicalFailureStrengthDeclaration {
                    structure_kind: key.0,
                    material: key.1,
                    failure_mode: key.2,
                });
            }
        }
        self.mechanical_failure_strength_declarations = declarations;
        Ok(self)
    }

    pub fn mechanical_failure_strength_declarations(&self) -> &[ProfileMechanicalFailureStrengthDeclaration] {
        &self.mechanical_failure_strength_declarations
    }

    /// Pin section-modulus geometry per structural material and affected region.
    pub fn with_bending_section_geometries(
        mut self,
        geometries: Vec<ProfileBendingSectionGeometry>,
    ) -> Result<Self, ProfileCatalogError> {
        let mut seen = HashSet::with_capacity(geometries.len());
        for geometry in &geometries {
            let key = (geometry.structure_kind(), geometry.material().clone(), geometry.region_id().to_owned());
            if !seen.insert(key.clone()) {
                return Err(ProfileCatalogError::DuplicateBendingSectionGeometry {
                    structure_kind: key.0, material: key.1, region_id: key.2,
                });
            }
        }
        self.bending_section_geometries = geometries;
        Ok(self)
    }
    pub fn bending_section_geometries(&self) -> &[ProfileBendingSectionGeometry] {
        &self.bending_section_geometries
    }

    /// Declare evidence-backed structure-specific shares of transverse bending load.
    pub fn with_bending_load_shares(
        mut self,
        shares: Vec<ProfileBendingLoadShare>,
    ) -> Result<Self, ProfileCatalogError> {
        let mut seen = HashSet::with_capacity(shares.len());
        for share in &shares {
            let key = (share.structure_kind(), share.region_id().to_owned());
            if !seen.insert(key.clone()) {
                return Err(ProfileCatalogError::DuplicateBendingLoadShare {
                    structure_kind: key.0, region_id: key.1,
                });
            }
        }
        let mut regions: HashMap<String, f64> = HashMap::new();
        for share in &shares {
            *regions.entry(share.region_id().to_owned()).or_insert(0.0) += share.share();
        }
        if regions.values().any(|total| (*total - 1.0).abs() > 1.0e-9) {
            return Err(ProfileCatalogError::BendingLoadSharesDoNotSumToOne);
        }
        self.bending_load_shares = shares;
        Ok(self)
    }
    pub fn bending_load_shares(&self) -> &[ProfileBendingLoadShare] { &self.bending_load_shares }

    /// Pin proportional excess-stress-to-material-deficit calibration per structure/material/region.
    pub fn with_mechanical_damage_yields(
        mut self,
        yields: Vec<ProfileMechanicalDamageYield>,
    ) -> Result<Self, ProfileCatalogError> {
        let mut seen = HashSet::with_capacity(yields.len());
        for yield_property in &yields {
            let key = (yield_property.structure_kind(), yield_property.material().clone(), yield_property.region_id().to_owned());
            if !seen.insert(key.clone()) {
                return Err(ProfileCatalogError::DuplicateMechanicalDamageYield {
                    structure_kind: key.0, material: key.1, region_id: key.2,
                });
            }
        }
        self.mechanical_damage_yields = yields;
        Ok(self)
    }
    pub fn mechanical_damage_yields(&self) -> &[ProfileMechanicalDamageYield] { &self.mechanical_damage_yields }

    /// Declare the exact capability definitions required for founder readiness.
    pub fn with_required_capabilities(mut self, required: Vec<CapabilityRequirement>) -> Result<Self, ProfileCatalogError> {
        let mut seen = HashSet::with_capacity(required.len());
        for requirement in &required {
            if !seen.insert(requirement.clone()) {
                return Err(ProfileCatalogError::DuplicateRequiredCapability {
                    capability_id: requirement.capability_id().clone(),
                    capability_version: requirement.definition_version(),
                });
            }
            if self.resolve_capability(requirement.capability_id(), requirement.definition_version()).is_none()
                && self.resolve_catalytic_capability(requirement.capability_id(), requirement.definition_version()).is_none() {
                return Err(ProfileCatalogError::RequiredCapabilityDefinitionNotFound {
                    capability_id: requirement.capability_id().clone(),
                    capability_version: requirement.definition_version(),
                });
            }
        }
        self.required_capabilities = required;
        Ok(self)
    }

    /// Attach immutable profile-owned aggregate partition operations. These
    /// are separate from chemistry transformation definitions: a partition
    /// redistributes an aggregate's ownership without identifying constituents
    /// or asserting a chemical conversion.
    pub fn with_aggregate_partition_definitions(
        mut self,
        definitions: Vec<AggregatePartitionDefinition>,
    ) -> Result<Self, ProfileCatalogError> {
        let mut seen = HashSet::new();
        for definition in &definitions {
            if definition.profile_id() != &self.id {
                return Err(ProfileCatalogError::AggregatePartitionProfileMismatch {
                    definition_id: definition.definition_id().clone(),
                });
            }
            let key = (definition.definition_id().clone(), definition.definition_version().to_owned());
            if !seen.insert(key.clone()) {
                return Err(ProfileCatalogError::DuplicateAggregatePartitionDefinition {
                    definition_id: key.0,
                    definition_version: key.1,
                });
            }
        }
        self.aggregate_partition_definitions = definitions;
        Ok(self)
    }

    pub fn resolve_aggregate_partition(
        &self,
        definition_id: &TransformationDefinitionId,
        definition_version: &str,
    ) -> Option<&AggregatePartitionDefinition> {
        self.aggregate_partition_definitions.iter().find(|definition|
            definition.definition_id() == definition_id
                && definition.definition_version() == definition_version
        )
    }

    pub fn aggregate_partition_definitions(&self) -> &[AggregatePartitionDefinition] {
        &self.aggregate_partition_definitions
    }

    /// Attach immutable, profile-scoped aggregate chemical operation
    /// definitions. These are resolved by exact ID/version; no fallback to a
    /// latest definition is permitted.
    pub fn with_aggregate_chemical_effect_definitions(
        mut self,
        definitions: Vec<AggregateChemicalEffectDefinition>,
    ) -> Result<Self, ProfileCatalogError> {
        let mut seen = HashSet::new();
        for definition in &definitions {
            if definition.profile_id() != &self.id {
                return Err(ProfileCatalogError::AggregateChemicalEffectProfileMismatch {
                    definition_id: definition.definition_id().clone(),
                });
            }
            let key = (definition.definition_id().clone(), definition.definition_version());
            if !seen.insert(key.clone()) {
                return Err(ProfileCatalogError::DuplicateAggregateChemicalEffectDefinition {
                    definition_id: key.0,
                    definition_version: key.1,
                });
            }
        }
        self.aggregate_chemical_effect_definitions = definitions;
        Ok(self)
    }

    pub fn resolve_aggregate_chemical_effect(
        &self,
        definition_id: &TransformationDefinitionId,
        definition_version: u32,
    ) -> Option<&AggregateChemicalEffectDefinition> {
        self.aggregate_chemical_effect_definitions.iter().find(|definition|
            definition.definition_id() == definition_id
                && definition.definition_version() == definition_version
        )
    }

    pub fn aggregate_chemical_effect_definitions(&self) -> &[AggregateChemicalEffectDefinition] {
        &self.aggregate_chemical_effect_definitions
    }

    /// Declare required coarse machinery classes independently of typed capability IDs.
    pub fn with_required_machinery_classes(mut self, required: Vec<FunctionalMachineryClass>) -> Result<Self, ProfileCatalogError> {
        let mut seen = HashSet::with_capacity(required.len());
        for class in &required {
            if !seen.insert(*class) {
                return Err(ProfileCatalogError::DuplicateRequiredMachineryClass(*class));
            }
        }
        self.required_machinery_classes = required;
        Ok(self)
    }


    /// Attach immutable, profile-scoped fundamental transformation definitions.
    /// Exact versions are resolved from the run-pinned ProfileCatalog.
    pub fn with_transformations(mut self, transformations: Vec<TransformationDefinition>) -> Result<Self, ProfileCatalogError> {
        let mut seen = HashSet::with_capacity(transformations.len());
        for definition in &transformations {
            if definition.profile_id() != &self.id {
                return Err(ProfileCatalogError::TransformationProfileMismatch {
                    definition_id: definition.id().clone(),
                });
            }
            let key = (definition.id().clone(), definition.version());
            if !seen.insert(key.clone()) {
                return Err(ProfileCatalogError::DuplicateTransformationDefinition {
                    definition_id: key.0,
                    definition_version: key.1,
                });
            }
        }
        for capability in &self.catalytic_capabilities {
            if let Some(reactions) = capability.catalyzed_transformations().value() {
                for reaction in reactions {
                    let transformation = transformations.iter().find(|definition|
                        definition.id() == reaction.transformation_id()
                            && definition.version() == reaction.transformation_version()
                    ).ok_or_else(|| ProfileCatalogError::CatalyticTransformationDefinitionNotFound {
                        capability_id: capability.capability_id().clone(),
                        capability_version: capability.definition_version(),
                        transformation_id: reaction.transformation_id().clone(),
                        transformation_version: reaction.transformation_version(),
                    })?;
                    if !transformation.required_capabilities().iter().any(|(id, version)|
                        id == capability.capability_id()
                            && *version == capability.definition_version()
                    ) {
                        return Err(ProfileCatalogError::CatalyticCapabilityNotRequiredByTransformation {
                            capability_id: capability.capability_id().clone(),
                            capability_version: capability.definition_version(),
                            transformation_id: reaction.transformation_id().clone(),
                            transformation_version: reaction.transformation_version(),
                        });
                    }
                }
            }
        }
        for requirement in &self.required_transformations {
            if !transformations.iter().any(|definition| definition.id() == requirement.definition_id() && definition.version() == requirement.definition_version()) {
                return Err(ProfileCatalogError::RequiredTransformationDefinitionNotFound {
                    definition_id: requirement.definition_id().clone(),
                    definition_version: requirement.definition_version(),
                });
            }
        }
        Self::validate_transformation_dependencies(
            &transformations,
            &self.required_transformations,
            &self.required_transformation_dependencies,
        ).map_err(ProfileCatalogError::InvalidRequiredTransformationDependency)?;
        Self::validate_target_demand_route_bindings(&transformations, &self.required_transformations, &self.required_target_demand_slots, self.target_demand.as_ref(), &self.target_demand_route_bindings).map_err(ProfileCatalogError::InvalidTargetDemandRouteBinding)?;
        Self::validate_target_demand_seed_stock_bindings(&self.required_target_demand_slots, self.target_demand.as_ref(), &self.target_demand_route_bindings, &self.target_demand_seed_stock_bindings).map_err(ProfileCatalogError::InvalidTargetDemandSeedStockBinding)?;
        self.transformations = transformations;
        Ok(self)
    }

    pub fn transformations(&self) -> &[TransformationDefinition] { &self.transformations }

    /// Declare exact required transformations independently of optional profile definitions.
    pub fn with_required_transformations(mut self, required: Vec<TransformationRequirement>) -> Result<Self, ProfileCatalogError> {
        let mut seen = HashSet::with_capacity(required.len());
        for requirement in &required {
            if !seen.insert(requirement.clone()) {
                return Err(ProfileCatalogError::DuplicateRequiredTransformation {
                    definition_id: requirement.definition_id().clone(),
                    definition_version: requirement.definition_version(),
                });
            }
            if !self.transformations.iter().any(|definition| definition.id() == requirement.definition_id() && definition.version() == requirement.definition_version()) {
                return Err(ProfileCatalogError::RequiredTransformationDefinitionNotFound {
                    definition_id: requirement.definition_id().clone(),
                    definition_version: requirement.definition_version(),
                });
            }
        }
        Self::validate_transformation_dependencies(
            &self.transformations,
            &required,
            &self.required_transformation_dependencies,
        ).map_err(ProfileCatalogError::InvalidRequiredTransformationDependency)?;
        Self::validate_target_demand_route_bindings(&self.transformations, &required, &self.required_target_demand_slots, self.target_demand.as_ref(), &self.target_demand_route_bindings).map_err(ProfileCatalogError::InvalidTargetDemandRouteBinding)?;
        Self::validate_target_demand_seed_stock_bindings(&self.required_target_demand_slots, self.target_demand.as_ref(), &self.target_demand_route_bindings, &self.target_demand_seed_stock_bindings).map_err(ProfileCatalogError::InvalidTargetDemandSeedStockBinding)?;
        self.required_transformations = required;
        Ok(self)
    }

    pub fn required_transformations(&self) -> &[TransformationRequirement] { &self.required_transformations }
    fn validate_transformation_dependency(transformations: &[TransformationDefinition], required: &[TransformationRequirement], dependency: &TransformationDependency) -> Result<(), TransformationDependencyError> {
        let has_required = |id: &TransformationDefinitionId, version: u32| required.iter().any(|r| r.definition_id() == id && r.definition_version() == version);
        if !has_required(dependency.producer_id(), dependency.producer_version()) { return Err(TransformationDependencyError::ProducerNotRequired); }
        if !has_required(dependency.consumer_id(), dependency.consumer_version()) { return Err(TransformationDependencyError::ConsumerNotRequired); }
        let producer = transformations.iter().find(|d| d.id() == dependency.producer_id() && d.version() == dependency.producer_version()).ok_or(TransformationDependencyError::ProducerDefinitionNotFound)?;
        let consumer = transformations.iter().find(|d| d.id() == dependency.consumer_id() && d.version() == dependency.consumer_version()).ok_or(TransformationDependencyError::ConsumerDefinitionNotFound)?;
        let output = producer.outputs().iter().find(|p| p.id() == dependency.output_port_id()).ok_or(TransformationDependencyError::OutputPortNotFound)?;
        let input = consumer.inputs().iter().find(|p| p.id() == dependency.input_port_id()).ok_or(TransformationDependencyError::InputPortNotFound)?;
        if !output.required() || !input.required() { return Err(TransformationDependencyError::PortNotRequired); }
        if output.material() != input.material() { return Err(TransformationDependencyError::MaterialMismatch); }
        if output.quantity_basis() != input.quantity_basis() { return Err(TransformationDependencyError::QuantityBasisMismatch); }
        if output.location() != input.location() { return Err(TransformationDependencyError::AccountingLocationMismatch); }
        Ok(())
    }

    fn validate_transformation_dependencies(
        transformations: &[TransformationDefinition],
        required: &[TransformationRequirement],
        dependencies: &[TransformationDependency],
    ) -> Result<(), TransformationDependencyError> {
        let mut producer_outputs = HashSet::with_capacity(dependencies.len());
        let mut consumer_inputs = HashSet::with_capacity(dependencies.len());
        for dependency in dependencies {
            let output_key = (
                dependency.producer_id().clone(),
                dependency.producer_version(),
                dependency.output_port_id().to_owned(),
            );
            if !producer_outputs.insert(output_key) {
                return Err(TransformationDependencyError::ProducerOutputAlreadyAssigned);
            }
            let input_key = (
                dependency.consumer_id().clone(),
                dependency.consumer_version(),
                dependency.input_port_id().to_owned(),
            );
            if !consumer_inputs.insert(input_key) {
                return Err(TransformationDependencyError::ConsumerInputAlreadyAssigned);
            }
            Self::validate_transformation_dependency(transformations, required, dependency)?;
        }
        Ok(())
    }

    pub fn with_required_transformation_dependencies(mut self, dependencies: Vec<TransformationDependency>) -> Result<Self, ProfileCatalogError> {
        let mut seen = HashSet::with_capacity(dependencies.len());
        for dependency in &dependencies {
            if !seen.insert(dependency.clone()) { return Err(ProfileCatalogError::DuplicateRequiredTransformationDependency(dependency.clone())); }
        }
        Self::validate_transformation_dependencies(
            &self.transformations,
            &self.required_transformations,
            &dependencies,
        ).map_err(ProfileCatalogError::InvalidRequiredTransformationDependency)?;
        self.required_transformation_dependencies = dependencies;
        Ok(self)
    }

    pub fn required_transformation_dependencies(&self) -> &[TransformationDependency] { &self.required_transformation_dependencies }



    /// Attach one symbolic target-demand declaration to this exact profile version.
    /// A new profile version is required to change the declaration after publication.
    pub fn with_target_demand_declaration(
        mut self,
        declaration: ProfileTargetDemandDeclaration,
    ) -> Result<Self, ProfileCatalogError> {
        if declaration.profile_id() != &self.id || declaration.profile_version() != self.version {
            return Err(ProfileCatalogError::TargetDemandProfileMismatch);
        }
        if self.target_demand.is_some() {
            return Err(ProfileCatalogError::DuplicateTargetDemandDeclaration);
        }
        Self::validate_target_demand_route_bindings(&self.transformations, &self.required_transformations, &self.required_target_demand_slots, Some(&declaration), &self.target_demand_route_bindings).map_err(ProfileCatalogError::InvalidTargetDemandRouteBinding)?;
        Self::validate_target_demand_seed_stock_bindings(&self.required_target_demand_slots, Some(&declaration), &self.target_demand_route_bindings, &self.target_demand_seed_stock_bindings).map_err(ProfileCatalogError::InvalidTargetDemandSeedStockBinding)?;
        self.target_demand = Some(declaration);
        Ok(self)
    }

    pub fn target_demand_declaration(&self) -> Option<&ProfileTargetDemandDeclaration> {
        self.target_demand.as_ref()
    }

    /// Declare the exact target-demand slots required by this profile version.
    /// This requirement manifest is independent of the values present in the declaration.
    pub fn with_required_target_demand_slots(
        mut self,
        required: Vec<TargetDemandSlot>,
    ) -> Result<Self, ProfileCatalogError> {
        let mut seen = HashSet::with_capacity(required.len());
        for slot in &required {
            if !seen.insert(slot.clone()) {
                return Err(ProfileCatalogError::DuplicateRequiredTargetDemandSlot(slot.clone()));
            }
        }
        Self::validate_target_demand_route_bindings(&self.transformations, &self.required_transformations, &required, self.target_demand.as_ref(), &self.target_demand_route_bindings).map_err(ProfileCatalogError::InvalidTargetDemandRouteBinding)?;
        Self::validate_target_demand_seed_stock_bindings(&required, self.target_demand.as_ref(), &self.target_demand_route_bindings, &self.target_demand_seed_stock_bindings).map_err(ProfileCatalogError::InvalidTargetDemandSeedStockBinding)?;
        self.required_target_demand_slots = required;
        Ok(self)
    }

    pub fn required_target_demand_slots(&self) -> &[TargetDemandSlot] {
        &self.required_target_demand_slots
    }

    /// Attach exact target-constituent → required-transformation-output links.
    /// Existing links are revalidated whenever their target or producer contracts change.
    pub fn with_target_demand_route_bindings(
        mut self,
        bindings: Vec<TargetDemandRouteBinding>,
    ) -> Result<Self, ProfileCatalogError> {
        Self::validate_target_demand_route_bindings(
            &self.transformations, &self.required_transformations,
            &self.required_target_demand_slots, self.target_demand.as_ref(), &bindings,
        ).map_err(ProfileCatalogError::InvalidTargetDemandRouteBinding)?;
        Self::validate_target_demand_seed_stock_bindings(&self.required_target_demand_slots, self.target_demand.as_ref(), &bindings, &self.target_demand_seed_stock_bindings).map_err(ProfileCatalogError::InvalidTargetDemandSeedStockBinding)?;
        self.target_demand_route_bindings = bindings;
        Ok(self)
    }

    pub fn target_demand_route_bindings(&self) -> &[TargetDemandRouteBinding] {
        &self.target_demand_route_bindings
    }

    /// Attach explicit, quantity-bounded allocations from the existing abiotic
    /// T0 stock inventory to required constituent targets.
    pub fn with_target_demand_seed_stock_bindings(
        mut self,
        bindings: Vec<TargetDemandSeedStockBinding>,
    ) -> Result<Self, ProfileCatalogError> {
        Self::validate_target_demand_seed_stock_bindings(
            &self.required_target_demand_slots, self.target_demand.as_ref(),
            &self.target_demand_route_bindings, &bindings,
        ).map_err(ProfileCatalogError::InvalidTargetDemandSeedStockBinding)?;
        self.target_demand_seed_stock_bindings = bindings;
        Ok(self)
    }

    pub fn target_demand_seed_stock_bindings(&self) -> &[TargetDemandSeedStockBinding] {
        &self.target_demand_seed_stock_bindings
    }

    fn validate_target_demand_seed_stock_bindings(
        required_slots: &[TargetDemandSlot],
        declaration: Option<&ProfileTargetDemandDeclaration>,
        route_bindings: &[TargetDemandRouteBinding],
        bindings: &[TargetDemandSeedStockBinding],
    ) -> Result<(), TargetDemandSeedStockBindingError> {
        let mut slots = HashSet::new();
        for binding in bindings {
            if !required_slots.contains(binding.target_slot()) {
                return Err(TargetDemandSeedStockBindingError::TargetSlotNotRequired);
            }
            if !slots.insert(binding.target_slot().clone()) {
                return Err(TargetDemandSeedStockBindingError::DuplicateTargetSlot);
            }
            if route_bindings.iter().any(|route| route.target_slot() == binding.target_slot()) {
                return Err(TargetDemandSeedStockBindingError::ConflictingSupplyRoutes);
            }
            let declaration = declaration.ok_or(TargetDemandSeedStockBindingError::TargetDeclarationMissing)?;
            let parameter = declaration.parameters().iter().find(|parameter|
                parameter.domain() == binding.target_slot().domain()
                    && parameter.kind() == TargetDemandParameterKind::ConstituentMaterial
                    && parameter.subject() == binding.target_slot().subject()
            ).ok_or(TargetDemandSeedStockBindingError::TargetConstituentMissingOrUnresolved)?;
            match parameter.value() {
                Some(TargetDemandValue::MaterialReference(reference)) if parameter.is_execution_ready() && reference == binding.material() => {}
                Some(TargetDemandValue::MaterialReference(_)) => return Err(TargetDemandSeedStockBindingError::MaterialMismatch),
                _ => return Err(TargetDemandSeedStockBindingError::TargetConstituentMissingOrUnresolved),
            }
            let required_amount_slot_present = required_slots.iter().any(|slot|
                slot.domain() == binding.target_slot().domain()
                    && slot.kind() == TargetDemandParameterKind::ConstituentRequiredAmount
                    && slot.subject() == binding.target_slot().subject()
            );
            let required_amount = declaration.parameters().iter().find(|parameter|
                parameter.domain() == binding.target_slot().domain()
                    && parameter.kind() == TargetDemandParameterKind::ConstituentRequiredAmount
                    && parameter.subject() == binding.target_slot().subject()
            ).and_then(|parameter| match parameter.value() {
                Some(TargetDemandValue::MaterialQuantity(quantity)) if parameter.is_execution_ready() => Some(*quantity),
                _ => None,
            });
            if !required_amount_slot_present || !required_amount.is_some_and(|required|
                binding.allocated_quantity().checked_sub(required).is_ok()
            ) {
                return Err(if required_amount_slot_present && required_amount.is_some() {
                    TargetDemandSeedStockBindingError::AllocationBelowRequiredQuantityOrBasisMismatch
                } else {
                    TargetDemandSeedStockBindingError::TargetConstituentRequiredAmountMissingOrUnresolved
                });
            }
        }
        Ok(())
    }

    fn validate_target_demand_route_bindings(
        transformations: &[TransformationDefinition],
        required: &[TransformationRequirement],
        required_slots: &[TargetDemandSlot],
        declaration: Option<&ProfileTargetDemandDeclaration>,
        bindings: &[TargetDemandRouteBinding],
    ) -> Result<(), TargetDemandRouteBindingError> {
        let mut target_slots = HashSet::with_capacity(bindings.len());
        let mut producer_outputs = HashSet::with_capacity(bindings.len());
        for binding in bindings {
            if !required_slots.contains(binding.target_slot()) {
                return Err(TargetDemandRouteBindingError::TargetSlotNotRequired);
            }
            if !target_slots.insert(binding.target_slot().clone()) {
                return Err(TargetDemandRouteBindingError::DuplicateTargetSlot);
            }
            let declaration = declaration.ok_or(TargetDemandRouteBindingError::TargetDeclarationMissing)?;
            let parameter = declaration.parameters().iter().find(|parameter|
                parameter.domain() == binding.target_slot().domain()
                    && parameter.kind() == TargetDemandParameterKind::ConstituentMaterial
                    && parameter.subject() == binding.target_slot().subject()
            ).ok_or(TargetDemandRouteBindingError::TargetConstituentMissingOrUnresolved)?;
            let target_material = match parameter.value() {
                Some(TargetDemandValue::MaterialReference(reference)) if parameter.is_execution_ready() => reference,
                _ => return Err(TargetDemandRouteBindingError::TargetConstituentMissingOrUnresolved),
            };
            if !required.iter().any(|item|
                item.definition_id() == binding.producer_id()
                    && item.definition_version() == binding.producer_version()
            ) {
                return Err(TargetDemandRouteBindingError::ProducerNotRequired);
            }
            let producer = transformations.iter().find(|item|
                item.id() == binding.producer_id() && item.version() == binding.producer_version()
            ).ok_or(TargetDemandRouteBindingError::ProducerDefinitionNotFound)?;
            let output = producer.outputs().iter().find(|port|
                port.id() == binding.output_port_id()
            ).ok_or(TargetDemandRouteBindingError::OutputPortNotFound)?;
            if !output.required() { return Err(TargetDemandRouteBindingError::OutputPortNotRequired); }
            if output.material() != target_material { return Err(TargetDemandRouteBindingError::MaterialMismatch); }
            let required_amount_slot_present = required_slots.iter().any(|slot|
                slot.domain() == binding.target_slot().domain()
                    && slot.kind() == TargetDemandParameterKind::ConstituentRequiredAmount
                    && slot.subject() == binding.target_slot().subject()
            );
            let required_amount = declaration.parameters().iter().find(|parameter|
                parameter.domain() == binding.target_slot().domain()
                    && parameter.kind() == TargetDemandParameterKind::ConstituentRequiredAmount
                    && parameter.subject() == binding.target_slot().subject()
            ).and_then(|parameter| match parameter.value() {
                Some(TargetDemandValue::MaterialQuantity(quantity)) if parameter.is_execution_ready() => Some(*quantity),
                _ => None,
            }).ok_or(TargetDemandRouteBindingError::TargetConstituentRequiredAmountMissingOrUnresolved)?;
            if !required_amount_slot_present {
                return Err(TargetDemandRouteBindingError::TargetConstituentRequiredAmountMissingOrUnresolved);
            }
            if output.quantity_basis() != required_amount.basis() {
                return Err(TargetDemandRouteBindingError::QuantityBasisMismatch);
            }
            let endpoint = (binding.producer_id().clone(), binding.producer_version(), binding.output_port_id().to_owned());
            if !producer_outputs.insert(endpoint) {
                return Err(TargetDemandRouteBindingError::ProducerOutputAlreadyAssigned);
            }
        }
        Ok(())
    }

    /// Resolve only the exact canonical transformation definition version.
    pub fn resolve_transformation(
        &self,
        definition_id: &crate::identity::TransformationDefinitionId,
        version_label: &str,
    ) -> Option<&TransformationDefinition> {
        self.transformations.iter().find(|definition| {
            definition.id() == definition_id && definition.version_label() == version_label
        })
    }

    pub fn id(&self) -> &ProfileId { &self.id }
    pub const fn version(&self) -> u32 { self.version }
    pub fn capabilities(&self) -> &[CapabilityRealizerDefinition] { &self.capabilities }
    pub fn required_capabilities(&self) -> &[CapabilityRequirement] { &self.required_capabilities }
    pub fn required_machinery_classes(&self) -> &[FunctionalMachineryClass] { &self.required_machinery_classes }

    /// Resolve only the requested capability definition version.
    pub fn resolve_capability(
        &self,
        capability_id: &CapabilityId,
        definition_version: u32,
    ) -> Option<&CapabilityRealizerDefinition> {
        self.capabilities.iter().find(|definition| {
            definition.capability_id() == capability_id
                && definition.definition_version() == definition_version
        })
    }
}

/// Immutable catalog of versioned organism profiles.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileCatalog {
    catalog_version: CatalogVersionId,
    profiles: Vec<ProfileDefinition>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileCatalogError {
    ZeroProfileVersion,
    MrebProfileBindingMismatch,
    StructureArchitectureKindMismatch { structure_kind: StructureKind, architecture: StructureArchitecture },
    DuplicateStructureDeclaration(StructureKind),
    MechanicalStrengthForUnsupportedStructure(StructureKind),
    DuplicateMechanicalFailureStrengthDeclaration { structure_kind: StructureKind, material: MaterialDefinitionReference, failure_mode: MechanicalFailureMode },
    InvalidBendingSectionGeometryEvidence,
    InvalidBendingLoadShare,
    InvalidBendingLoadShareEvidence,
    DuplicateBendingLoadShare { structure_kind: StructureKind, region_id: String },
    BendingLoadSharesDoNotSumToOne,
    InvalidMechanicalDamageYield,
    InvalidMechanicalDamageYieldEvidence,
    DuplicateMechanicalDamageYield { structure_kind: StructureKind, material: MaterialDefinitionReference, region_id: String },
    InvalidBendingSectionGeometryUncertainty,
    DuplicateBendingSectionGeometry { structure_kind: StructureKind, material: MaterialDefinitionReference, region_id: String },
    ZeroCapabilityVersion,
    DuplicateRequiredCapability { capability_id: CapabilityId, capability_version: u32 },
    RequiredCapabilityDefinitionNotFound { capability_id: CapabilityId, capability_version: u32 },
    RequiredCapabilityMachineryClassNotDeclared { capability_id: CapabilityId, capability_version: u32, machinery_class: FunctionalMachineryClass },
    RequiredTransformationCapabilityDefinitionNotFound { transformation_id: TransformationDefinitionId, transformation_version: u32, capability_id: CapabilityId, capability_version: u32 },
    RequiredTransformationCapabilityNotRequired { transformation_id: TransformationDefinitionId, transformation_version: u32, capability_id: CapabilityId, capability_version: u32 },
    CatalyticTransformationDefinitionNotFound { capability_id: CapabilityId, capability_version: u32, transformation_id: TransformationDefinitionId, transformation_version: u32 },
    CatalyticCapabilityNotRequiredByTransformation { capability_id: CapabilityId, capability_version: u32, transformation_id: TransformationDefinitionId, transformation_version: u32 },
    DuplicateRequiredMachineryClass(FunctionalMachineryClass),
    DuplicateProfileVersion { profile_id: ProfileId, profile_version: u32 },
    CapabilityProfileMismatch { capability_id: CapabilityId },
    DuplicateCapabilityDefinition { capability_id: CapabilityId, capability_version: u32 },
    TransformationProfileMismatch { definition_id: crate::identity::TransformationDefinitionId },
    DuplicateTransformationDefinition { definition_id: crate::identity::TransformationDefinitionId, definition_version: u32 },
    AggregatePartitionProfileMismatch { definition_id: TransformationDefinitionId },
    AggregateChemicalEffectProfileMismatch { definition_id: TransformationDefinitionId },
    DuplicateAggregateChemicalEffectDefinition { definition_id: TransformationDefinitionId, definition_version: u32 },
    DuplicateAggregatePartitionDefinition { definition_id: TransformationDefinitionId, definition_version: String },
    ZeroTransformationVersion,
    DuplicateRequiredTransformation { definition_id: TransformationDefinitionId, definition_version: u32 },
    RequiredTransformationDefinitionNotFound { definition_id: TransformationDefinitionId, definition_version: u32 },
    DuplicateRequiredTransformationDependency(TransformationDependency),
    InvalidRequiredTransformationDependency(TransformationDependencyError),
    TargetDemandProfileMismatch,
    DuplicateTargetDemandDeclaration,
    DuplicateRequiredTargetDemandSlot(TargetDemandSlot),
    InvalidTargetDemandRouteBinding(TargetDemandRouteBindingError),
    InvalidTargetDemandSeedStockBinding(TargetDemandSeedStockBindingError),
}

impl std::fmt::Display for ProfileCatalogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroProfileVersion => f.write_str("profile version must be greater than zero"),
            Self::MrebProfileBindingMismatch => f.write_str("MreB reference binding must match the exact profile ID and version"),
            Self::StructureArchitectureKindMismatch { structure_kind, architecture } => write!(f, "profile architecture {architecture:?} is incompatible with structure kind {structure_kind:?}"),
            Self::DuplicateStructureDeclaration(kind) => write!(f, "profile declares more than one physical architecture for structure kind {kind:?}"),
            Self::MechanicalStrengthForUnsupportedStructure(kind) => write!(f, "mechanical failure strength cannot be assigned to non-load-bearing structure kind {kind:?}"),
            Self::DuplicateMechanicalFailureStrengthDeclaration { structure_kind, material, failure_mode } => write!(f, "profile repeats {failure_mode:?} failure strength selection for {structure_kind:?} material {} version {}", material.material_id(), material.material_version()),
            Self::InvalidBendingSectionGeometryEvidence => f.write_str("bending section geometry requires a region, source, physical context, derivation method and assumptions"),
            Self::InvalidBendingLoadShare => f.write_str("bending load share must be finite and within [0, 1]"),
            Self::InvalidBendingLoadShareEvidence => f.write_str("bending load share requires a region, source, physical context, derivation method and assumptions"),
            Self::DuplicateBendingLoadShare { structure_kind, region_id } => write!(f, "duplicate bending load share for {structure_kind:?} in region {region_id}"),
            Self::BendingLoadSharesDoNotSumToOne => f.write_str("bending load shares for each region must sum to one"),
            Self::InvalidMechanicalDamageYield => f.write_str("damage yield requires positive reference excess stress and material deficit"),
            Self::InvalidMechanicalDamageYieldEvidence => f.write_str("damage yield requires a region, source, physical context, derivation method and assumptions"),
            Self::DuplicateMechanicalDamageYield { structure_kind, material, region_id } => write!(f, "duplicate mechanical damage yield for {structure_kind:?}, material {} version {}, region {region_id}", material.material_id(), material.material_version()),
            Self::InvalidBendingSectionGeometryUncertainty => f.write_str("bending section geometry uncertainty must contain the operational estimate"),
            Self::DuplicateBendingSectionGeometry { structure_kind, material, region_id } => write!(f, "duplicate bending section geometry for {structure_kind:?}, material {} version {}, region {region_id}", material.material_id(), material.material_version()),
            Self::ZeroCapabilityVersion => f.write_str("required capability version must be greater than zero"),
            Self::DuplicateRequiredCapability { capability_id, capability_version } => write!(f, "required capability {capability_id} version {capability_version} is duplicated"),
            Self::RequiredCapabilityDefinitionNotFound { capability_id, capability_version } => write!(f, "required capability {capability_id} version {capability_version} is absent from profile definitions"),
            Self::RequiredCapabilityMachineryClassNotDeclared { capability_id, capability_version, machinery_class } => write!(f, "required capability {capability_id} version {capability_version} is realized by {machinery_class:?}, but that machinery class is not declared as required by the profile"),
            Self::RequiredTransformationCapabilityDefinitionNotFound { transformation_id, transformation_version, capability_id, capability_version } => write!(f, "required transformation {transformation_id} version {transformation_version} refers to missing capability definition {capability_id} version {capability_version}"),
            Self::RequiredTransformationCapabilityNotRequired { transformation_id, transformation_version, capability_id, capability_version } => write!(f, "required transformation {transformation_id} version {transformation_version} depends on capability {capability_id} version {capability_version}, which is not declared required by the profile"),
            Self::CatalyticTransformationDefinitionNotFound { capability_id, capability_version, transformation_id, transformation_version } => write!(f, "catalytic capability {capability_id} version {capability_version} references missing transformation {transformation_id} version {transformation_version}"),
            Self::CatalyticCapabilityNotRequiredByTransformation { capability_id, capability_version, transformation_id, transformation_version } => write!(f, "transformation {transformation_id} version {transformation_version} does not require catalytic capability {capability_id} version {capability_version}"),
            Self::DuplicateRequiredMachineryClass(class) => write!(f, "required machinery class {class:?} is duplicated"),
            Self::DuplicateProfileVersion { profile_id, profile_version } => write!(
                f, "profile catalog contains duplicate profile {profile_id} version {profile_version}"
            ),
            Self::CapabilityProfileMismatch { capability_id } => write!(
                f, "capability {capability_id} is scoped to a different profile"
            ),
            Self::DuplicateCapabilityDefinition { capability_id, capability_version } => write!(
                f, "profile contains duplicate capability {capability_id} version {capability_version}"
            ),
            Self::TransformationProfileMismatch { definition_id } => write!(
                f, "transformation {definition_id} is scoped to a different profile"
            ),
            Self::DuplicateTransformationDefinition { definition_id, definition_version } => write!(
                f, "profile contains duplicate transformation {definition_id} version {definition_version}"
            ),
            Self::ZeroTransformationVersion => f.write_str("required transformation version must be greater than zero"),
            Self::DuplicateRequiredTransformation { definition_id, definition_version } => write!(f, "required transformation {definition_id} version {definition_version} is duplicated"),
            Self::RequiredTransformationDefinitionNotFound { definition_id, definition_version } => write!(f, "required transformation {definition_id} version {definition_version} is absent from profile definitions"),
            Self::DuplicateRequiredTransformationDependency(dependency) => write!(f, "required transformation dependency {}:{}:{} -> {}:{}:{} is duplicated", dependency.producer_id(), dependency.producer_version(), dependency.output_port_id(), dependency.consumer_id(), dependency.consumer_version(), dependency.input_port_id()),
            Self::InvalidRequiredTransformationDependency(error) => write!(f, "required transformation dependency is invalid: {error:?}"),
            Self::TargetDemandProfileMismatch => f.write_str("target-demand declaration must match the exact profile ID and version"),
            Self::DuplicateTargetDemandDeclaration => f.write_str("profile version may contain only one target-demand declaration"),
            Self::DuplicateRequiredTargetDemandSlot(slot) => write!(f, "required target-demand slot is duplicated: {:?}/{:?}/{:?}", slot.domain(), slot.kind(), slot.subject()),
            Self::InvalidTargetDemandRouteBinding(error) => write!(f, "target-demand route binding is invalid: {error:?}"),
            Self::InvalidTargetDemandSeedStockBinding(error) => write!(f, "target-demand seed-stock binding is invalid: {error:?}"),
            Self::AggregatePartitionProfileMismatch { definition_id } => write!(f, "aggregate partition definition {definition_id} is scoped to a different profile"),
            Self::AggregateChemicalEffectProfileMismatch { definition_id } => write!(f, "aggregate chemical effect definition {definition_id} is scoped to a different profile"),
            Self::DuplicateAggregateChemicalEffectDefinition { definition_id, definition_version } => write!(f, "profile contains duplicate aggregate chemical effect {definition_id} version {definition_version}"),
            Self::DuplicateAggregatePartitionDefinition { definition_id, definition_version } => write!(f, "profile contains duplicate aggregate partition definition {definition_id} version {definition_version}"),
        }
    }
}

impl std::error::Error for ProfileCatalogError {}

impl ProfileCatalog {
    pub fn new(
        catalog_version: CatalogVersionId,
        profiles: Vec<ProfileDefinition>,
    ) -> Result<Self, ProfileCatalogError> {
        let mut seen = HashSet::with_capacity(profiles.len());
        for profile in &profiles {
            let key = (profile.id().clone(), profile.version());
            if !seen.insert(key.clone()) {
                return Err(ProfileCatalogError::DuplicateProfileVersion {
                    profile_id: key.0,
                    profile_version: key.1,
                });
            }
            for capability in profile.catalytic_capabilities() {
                if let Some(reactions) = capability.catalyzed_transformations().value() {
                    for reaction in reactions {
                        let transformation = profile.transformations().iter().find(|definition|
                            definition.id() == reaction.transformation_id()
                                && definition.version() == reaction.transformation_version()
                        ).ok_or_else(|| ProfileCatalogError::CatalyticTransformationDefinitionNotFound {
                            capability_id: capability.capability_id().clone(),
                            capability_version: capability.definition_version(),
                            transformation_id: reaction.transformation_id().clone(),
                            transformation_version: reaction.transformation_version(),
                        })?;
                        if !transformation.required_capabilities().iter().any(|(id, version)|
                            id == capability.capability_id()
                                && *version == capability.definition_version()
                        ) {
                            return Err(ProfileCatalogError::CatalyticCapabilityNotRequiredByTransformation {
                                capability_id: capability.capability_id().clone(),
                                capability_version: capability.definition_version(),
                                transformation_id: reaction.transformation_id().clone(),
                                transformation_version: reaction.transformation_version(),
                            });
                        }
                    }
                }
            }
            // Every required transformation must resolve each exact capability
            // it declares, and that capability must itself be required for founder
            // readiness. Catalog validation is order-independent and version-exact.
            for transformation_requirement in profile.required_transformations() {
                let definition = profile.transformations().iter().find(|definition|
                    definition.id() == transformation_requirement.definition_id()
                        && definition.version() == transformation_requirement.definition_version()
                ).expect("required transformation definitions are validated by the profile builder");
                for (capability_id, capability_version) in definition.required_capabilities() {
                    if profile.resolve_capability(capability_id, *capability_version).is_none()
                        && profile.resolve_catalytic_capability(capability_id, *capability_version).is_none() {
                        return Err(ProfileCatalogError::RequiredTransformationCapabilityDefinitionNotFound {
                            transformation_id: definition.id().clone(),
                            transformation_version: definition.version(),
                            capability_id: capability_id.clone(),
                            capability_version: *capability_version,
                        });
                    }
                    if !profile.required_capabilities().iter().any(|requirement|
                        requirement.capability_id() == capability_id
                            && requirement.definition_version() == *capability_version
                    ) {
                        return Err(ProfileCatalogError::RequiredTransformationCapabilityNotRequired {
                            transformation_id: definition.id().clone(),
                            transformation_version: definition.version(),
                            capability_id: capability_id.clone(),
                            capability_version: *capability_version,
                        });
                    }
                }
            }
            // Dependency-presence check only: this does not prove that machinery
            // is instantiated, activated, supplied or renewable.
            for requirement in profile.required_capabilities() {
                let machinery_class = profile.resolve_capability_machinery_class(
                    requirement.capability_id(), requirement.definition_version(),
                ).expect("required capability definitions are validated by the profile builder");
                if !profile.required_machinery_classes().contains(&machinery_class) {
                    return Err(ProfileCatalogError::RequiredCapabilityMachineryClassNotDeclared {
                        capability_id: requirement.capability_id().clone(),
                        capability_version: requirement.definition_version(),
                        machinery_class,
                    });
                }
            }
        }
        Ok(Self { catalog_version, profiles })
    }

    pub fn catalog_version(&self) -> &CatalogVersionId { &self.catalog_version }
    pub fn profiles(&self) -> &[ProfileDefinition] { &self.profiles }

    /// Resolve an exact profile version. There is deliberately no latest-version fallback.
    pub fn resolve_profile(
        &self,
        profile_id: &ProfileId,
        profile_version: u32,
    ) -> Option<&ProfileDefinition> {
        self.profiles.iter().find(|profile| {
            profile.id() == profile_id && profile.version() == profile_version
        })
    }

    /// Resolve an aggregate chemical operation only through the exact
    /// run-selected profile and exact definition version.
    pub fn resolve_aggregate_chemical_effect(
        &self,
        profile_id: &ProfileId,
        profile_version: u32,
        definition_id: &TransformationDefinitionId,
        definition_version: u32,
    ) -> Option<&AggregateChemicalEffectDefinition> {
        self.resolve_profile(profile_id, profile_version)?
            .resolve_aggregate_chemical_effect(definition_id, definition_version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aggregate_chemistry::AggregateChemicalOperationKind;

    fn profile_test_capability(profile_id: &ProfileId, capability_id: &str, machinery_class: FunctionalMachineryClass) -> CapabilityRealizerDefinition {
        use crate::capability::EvidenceValue;
        use crate::configuration::{ParameterProvenance, ParameterStatus};
        let provenance = |unit: &str| ParameterProvenance::new(
            unit, "test evidence", "test-only unresolved evidence", profile_id.clone(),
        ).unwrap();
        let accepted = EvidenceValue::new(
            ParameterStatus::Unresolved, None, provenance("material identity"), profile_id,
        ).unwrap();
        let law = EvidenceValue::new(
            ParameterStatus::Unresolved, None, provenance("law reference"), profile_id,
        ).unwrap();
        CapabilityRealizerDefinition::new(
            CapabilityId::new(capability_id).unwrap(), 1, profile_id.clone(),
            machinery_class, accepted, law,
        ).unwrap()
    }

    #[test]
    fn catalytic_capability_is_a_first_class_profile_machinery_realizer() {
        use crate::capability::{CatalyticCapabilityDefinition, EvidenceValue};
        use crate::configuration::{ParameterProvenance, ParameterStatus};

        let profile_id = ProfileId::new("profile:m1-catalytic-machinery").unwrap();
        let capability_id = CapabilityId::new("capability:m1.glms-catalysis").unwrap();
        let provenance = ParameterProvenance::new(
            "transformation identity",
            "test evidence",
            "unresolved catalytic reference for profile closure test",
            profile_id.clone(),
        ).unwrap();
        let evidence = EvidenceValue::new(
            ParameterStatus::Unresolved,
            None,
            provenance,
            &profile_id,
        ).unwrap();
        let catalytic = CatalyticCapabilityDefinition::new(
            capability_id.clone(),
            1,
            profile_id.clone(),
            FunctionalMachineryClass::Fm06ConstituentProcessing,
            evidence,
        ).unwrap();
        let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new())
            .unwrap()
            .with_catalytic_capabilities(vec![catalytic]).unwrap()
            .with_required_capabilities(vec![
                CapabilityRequirement::new(capability_id.clone(), 1).unwrap(),
            ]).unwrap()
            .with_required_machinery_classes(vec![
                FunctionalMachineryClass::Fm06ConstituentProcessing,
            ]).unwrap();

        let catalog = ProfileCatalog::new(
            CatalogVersionId::new("catalog:m1-catalytic-machinery").unwrap(),
            vec![profile],
        ).unwrap();
        let resolved = catalog.resolve_profile(&profile_id, 1).unwrap();
        assert!(resolved.resolve_catalytic_capability(&capability_id, 1).is_some());
        assert!(resolved.resolve_capability(&capability_id, 1).is_none());
    }

    #[test]
    fn catalytic_capability_and_transformation_must_bind_both_directions() {
        use crate::capability::{
            CatalyticCapabilityDefinition, CatalyticTransformationReference, EvidenceValue,
        };
        use crate::configuration::{ParameterProvenance, ParameterStatus};

        let profile_id = ProfileId::new("profile:m1-catalytic-binding").unwrap();
        let capability_id = CapabilityId::new("capability:m1.test-catalyst").unwrap();
        let transformation_id = TransformationDefinitionId::new("transformation:m1-test-reaction").unwrap();
        let reference = CatalyticTransformationReference::new(transformation_id.clone(), 1).unwrap();
        let provenance = ParameterProvenance::new(
            "transformation identity", "test evidence", "exact test reaction binding",
            profile_id.clone(),
        ).unwrap();
        let evidence = EvidenceValue::new(
            ParameterStatus::Derived, Some(vec![reference]), provenance, &profile_id,
        ).unwrap();
        let catalytic = CatalyticCapabilityDefinition::new(
            capability_id.clone(), 1, profile_id.clone(),
            FunctionalMachineryClass::Fm06ConstituentProcessing, evidence,
        ).unwrap();
        let transformation = profile_test_transformation_requiring(
            &profile_id, "transformation:m1-test-reaction", capability_id.clone(), 1,
        );
        let requirement = CapabilityRequirement::new(capability_id.clone(), 1).unwrap();
        let machinery = vec![FunctionalMachineryClass::Fm06ConstituentProcessing];
        let required_transformation = TransformationRequirement::new(transformation_id, 1).unwrap();

        let complete = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
            .with_catalytic_capabilities(vec![catalytic.clone()]).unwrap()
            .with_transformations(vec![transformation.clone()]).unwrap()
            .with_required_capabilities(vec![requirement.clone()]).unwrap()
            .with_required_machinery_classes(machinery.clone()).unwrap()
            .with_required_transformations(vec![required_transformation.clone()]).unwrap();
        assert!(ProfileCatalog::new(
            CatalogVersionId::new("catalog:m1-catalytic-binding").unwrap(), vec![complete],
        ).is_ok());

        let disconnected = ProfileDefinition::new(profile_id, 1, Vec::new()).unwrap()
            .with_catalytic_capabilities(vec![catalytic]).unwrap()
            .with_transformations(vec![profile_test_transformation(
                &ProfileId::new("profile:m1-catalytic-binding").unwrap(),
                "transformation:m1-test-reaction", 1,
            )]);
        assert!(matches!(
            disconnected,
            Err(ProfileCatalogError::CatalyticCapabilityNotRequiredByTransformation { .. })
        ));
    }

    #[test]
    fn required_capability_must_declare_its_realizer_machinery_class() {
        let profile_id = ProfileId::new("profile:m1-machinery-closure").unwrap();
        let capability_id = CapabilityId::new("capability:d1-glucose-acquisition").unwrap();
        let capability = profile_test_capability(
            &profile_id, "capability:d1-glucose-acquisition",
            FunctionalMachineryClass::Fm02GlucoseAcquisition,
        );
        let requirement = CapabilityRequirement::new(capability_id.clone(), 1).unwrap();
        let incomplete = ProfileDefinition::new(profile_id.clone(), 1, vec![capability.clone()])
            .unwrap()
            .with_required_capabilities(vec![requirement.clone()]).unwrap();
        assert!(matches!(
            ProfileCatalog::new(CatalogVersionId::new("catalog:m1-incomplete-machinery").unwrap(), vec![incomplete]),
            Err(ProfileCatalogError::RequiredCapabilityMachineryClassNotDeclared {
                capability_id: found, capability_version: 1,
                machinery_class: FunctionalMachineryClass::Fm02GlucoseAcquisition,
            }) if found == capability_id
        ));

        let complete = ProfileDefinition::new(profile_id, 1, vec![capability])
            .unwrap()
            .with_required_capabilities(vec![requirement]).unwrap()
            .with_required_machinery_classes(vec![FunctionalMachineryClass::Fm02GlucoseAcquisition]).unwrap();
        assert!(ProfileCatalog::new(
            CatalogVersionId::new("catalog:m1-machinery-closed").unwrap(), vec![complete],
        ).is_ok());
    }

    #[test]
    fn aggregate_chemical_operations_are_profile_scoped_and_exact_versioned() {
        let profile_id = ProfileId::new("profile:aggregate-chemistry").unwrap();
        let definition_id = TransformationDefinitionId::new("transformation:aggregate-relabel").unwrap();
        let definition = AggregateChemicalEffectDefinition::new(
            definition_id.clone(), 3, profile_id.clone(),
            AggregateChemicalOperationKind::ChemicalConversion,
        ).unwrap();
        let profile = ProfileDefinition::new(profile_id.clone(), 2, Vec::new()).unwrap()
            .with_aggregate_chemical_effect_definitions(vec![definition]).unwrap();
        let catalog = ProfileCatalog::new(
            CatalogVersionId::new("catalog:aggregate-chemistry:v1").unwrap(),
            vec![profile],
        ).unwrap();

        assert_eq!(
            catalog.resolve_aggregate_chemical_effect(&profile_id, 2, &definition_id, 3)
                .unwrap().definition_version(),
            3,
        );
        assert!(catalog.resolve_aggregate_chemical_effect(&profile_id, 1, &definition_id, 3).is_none());
        assert!(catalog.resolve_aggregate_chemical_effect(&profile_id, 2, &definition_id, 2).is_none());
        assert!(catalog.resolve_aggregate_chemical_effect(&profile_id, 2, &definition_id, 4).is_none());

        let other_profile = ProfileId::new("profile:other").unwrap();
        let mismatched = AggregateChemicalEffectDefinition::new(
            definition_id.clone(), 3, other_profile,
            AggregateChemicalOperationKind::ChemicalConversion,
        ).unwrap();
        assert!(matches!(
            ProfileDefinition::new(profile_id.clone(), 3, Vec::new()).unwrap()
                .with_aggregate_chemical_effect_definitions(vec![mismatched]),
            Err(ProfileCatalogError::AggregateChemicalEffectProfileMismatch { .. }),
        ));

        let duplicate = AggregateChemicalEffectDefinition::new(
            definition_id, 3, profile_id.clone(),
            AggregateChemicalOperationKind::ChemicalConversion,
        ).unwrap();
        assert!(matches!(
            ProfileDefinition::new(profile_id, 4, Vec::new()).unwrap()
                .with_aggregate_chemical_effect_definitions(vec![duplicate.clone(), duplicate]),
            Err(ProfileCatalogError::DuplicateAggregateChemicalEffectDefinition { .. }),
        ));
    }

    #[test]
    fn catalog_resolves_exact_profile_version_and_never_falls_forward() {
        let profile_id = ProfileId::new("profile:generalized-heterotroph").unwrap();
        let catalog = ProfileCatalog::new(
            CatalogVersionId::new("catalog:profiles:v1").unwrap(),
            vec![
                ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap(),
                ProfileDefinition::new(profile_id.clone(), 2, Vec::new()).unwrap(),
            ],
        ).unwrap();

        assert_eq!(catalog.resolve_profile(&profile_id, 1).unwrap().version(), 1);
        assert_eq!(catalog.resolve_profile(&profile_id, 2).unwrap().version(), 2);
        assert!(catalog.resolve_profile(&profile_id, 3).is_none());
    }

    fn profile_test_transformation(profile_id: &ProfileId, id: &str, version: u32) -> TransformationDefinition {
        use crate::{
            identity::{MaterialDefinitionId, TransformationDefinitionId},
            organism::MaterialDefinitionReference,
            quantity::MaterialQuantityBasis,
            transformation::{
                TransformationAccountingLocation, TransformationAccountingRule,
                TransformationAtpSpecification, TransformationFunctionalCategory,
                TransformationInputDisposition, TransformationInputPort,
                TransformationKineticSpecification, TransformationOutputKind,
                TransformationOutputPort,
            },
        };
        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:profile-requirement-fixture").unwrap(), 1,
        ).unwrap();
        TransformationDefinition::new(
            TransformationDefinitionId::new(id).unwrap(), version, profile_id.clone(),
            TransformationFunctionalCategory::BreakdownAndConversion, "profile requirement fixture",
            vec![TransformationInputPort::new(
                "input", TransformationAccountingLocation::OrganismAcquiredMaterial,
                material.clone(), MaterialQuantityBasis::Mass, true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "output", TransformationAccountingLocation::OrganismAcquiredMaterial,
                material, MaterialQuantityBasis::Mass, true, TransformationOutputKind::Product,
            ).unwrap()],
            Vec::new(), TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap()
    }

    fn profile_test_transformation_requiring(
        profile_id: &ProfileId, id: &str, capability_id: CapabilityId, capability_version: u32,
    ) -> TransformationDefinition {
        use crate::{
            identity::{MaterialDefinitionId, TransformationDefinitionId},
            organism::MaterialDefinitionReference,
            quantity::MaterialQuantityBasis,
            transformation::{
                TransformationAccountingLocation, TransformationAccountingRule,
                TransformationAtpSpecification, TransformationFunctionalCategory,
                TransformationInputDisposition, TransformationInputPort,
                TransformationKineticSpecification, TransformationOutputKind,
                TransformationOutputPort,
            },
        };
        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:profile-required-capability-fixture").unwrap(), 1,
        ).unwrap();
        TransformationDefinition::new(
            TransformationDefinitionId::new(id).unwrap(), 1, profile_id.clone(),
            TransformationFunctionalCategory::BreakdownAndConversion, "required capability fixture",
            vec![TransformationInputPort::new(
                "input", TransformationAccountingLocation::OrganismAcquiredMaterial,
                material.clone(), MaterialQuantityBasis::Mass, true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "output", TransformationAccountingLocation::OrganismAcquiredMaterial,
                material, MaterialQuantityBasis::Mass, true, TransformationOutputKind::Product,
            ).unwrap()],
            vec![(capability_id, capability_version)],
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap()
    }

    #[test]
    fn required_transformations_must_resolve_and_require_their_capabilities() {
        let profile_id = ProfileId::new("profile:transformation-capability-closure").unwrap();
        let capability_id = CapabilityId::new("capability:d5-processing").unwrap();
        let transformation = profile_test_transformation_requiring(
            &profile_id, "transformation:d5-needs-processing", capability_id.clone(), 1,
        );
        let transformation_requirement = TransformationRequirement::new(
            transformation.id().clone(), 1,
        ).unwrap();

        let missing_definition = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
            .with_transformations(vec![transformation.clone()]).unwrap()
            .with_required_transformations(vec![transformation_requirement.clone()]).unwrap();
        assert!(matches!(
            ProfileCatalog::new(
                CatalogVersionId::new("catalog:missing-transformation-capability").unwrap(),
                vec![missing_definition],
            ),
            Err(ProfileCatalogError::RequiredTransformationCapabilityDefinitionNotFound {
                capability_id: found, capability_version: 1, ..
            }) if found == capability_id
        ));

        let realizer = profile_test_capability(
            &profile_id, "capability:d5-processing", FunctionalMachineryClass::Fm06ConstituentProcessing,
        );
        let optional_capability = ProfileDefinition::new(profile_id.clone(), 1, vec![realizer.clone()]).unwrap()
            .with_transformations(vec![transformation.clone()]).unwrap()
            .with_required_transformations(vec![transformation_requirement.clone()]).unwrap();
        assert!(matches!(
            ProfileCatalog::new(
                CatalogVersionId::new("catalog:optional-transformation-capability").unwrap(),
                vec![optional_capability],
            ),
            Err(ProfileCatalogError::RequiredTransformationCapabilityNotRequired {
                capability_id: found, capability_version: 1, ..
            }) if found == capability_id
        ));

        let closed = ProfileDefinition::new(profile_id, 1, vec![realizer]).unwrap()
            .with_transformations(vec![transformation]).unwrap()
            .with_required_transformations(vec![transformation_requirement]).unwrap()
            .with_required_capabilities(vec![
                CapabilityRequirement::new(capability_id, 1).unwrap(),
            ]).unwrap()
            .with_required_machinery_classes(vec![
                FunctionalMachineryClass::Fm06ConstituentProcessing,
            ]).unwrap();
        assert!(ProfileCatalog::new(
            CatalogVersionId::new("catalog:closed-transformation-capability").unwrap(),
            vec![closed],
        ).is_ok());
    }

    #[test]
    fn profile_requires_exact_transformation_versions_and_rejects_manifest_drift() {
        let profile_id = ProfileId::new("profile:required-transformations").unwrap();
        let definition = profile_test_transformation(&profile_id, "transformation:d5-fixture", 2);
        let requirement = TransformationRequirement::new(definition.id().clone(), 2).unwrap();
        let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
            .with_transformations(vec![definition]).unwrap()
            .with_required_transformations(vec![requirement.clone()]).unwrap();
        assert_eq!(profile.required_transformations(), std::slice::from_ref(&requirement));
        assert_eq!(
            TransformationRequirement::new(requirement.definition_id().clone(), 0).unwrap_err(),
            ProfileCatalogError::ZeroTransformationVersion,
        );
        assert!(matches!(
            ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
                .with_transformations(vec![profile_test_transformation(&profile_id, "transformation:d5-fixture", 2)]).unwrap()
                .with_required_transformations(vec![requirement.clone(), requirement.clone()]),
            Err(ProfileCatalogError::DuplicateRequiredTransformation { .. }),
        ));
        assert!(matches!(
            ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
                .with_transformations(vec![profile_test_transformation(&profile_id, "transformation:d5-fixture", 2)]).unwrap()
                .with_required_transformations(vec![TransformationRequirement::new(requirement.definition_id().clone(), 1).unwrap()]),
            Err(ProfileCatalogError::RequiredTransformationDefinitionNotFound { .. }),
        ));
        assert!(matches!(
            profile.with_transformations(Vec::new()),
            Err(ProfileCatalogError::RequiredTransformationDefinitionNotFound { .. }),
        ));
    }

    #[test]
    fn profile_requires_explicit_material_handoffs_between_required_transformations() {
        let profile_id = ProfileId::new("profile:required-handoffs").unwrap();
        let producer = profile_test_transformation(&profile_id, "transformation:d4-fixture", 1);
        let consumer = profile_test_transformation(&profile_id, "transformation:d5-fixture", 1);
        let dependency = TransformationDependency::new(
            producer.id().clone(), 1, "output", consumer.id().clone(), 1, "input",
        ).unwrap();
        let requirements = vec![
            TransformationRequirement::new(producer.id().clone(), 1).unwrap(),
            TransformationRequirement::new(consumer.id().clone(), 1).unwrap(),
        ];
        let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
            .with_transformations(vec![producer.clone(), consumer.clone()]).unwrap()
            .with_required_transformations(requirements.clone()).unwrap()
            .with_required_transformation_dependencies(vec![dependency.clone()]).unwrap();
        assert_eq!(profile.required_transformation_dependencies(), std::slice::from_ref(&dependency));

        let missing_port = TransformationDependency::new(
            producer.id().clone(), 1, "missing-output", consumer.id().clone(), 1, "input",
        ).unwrap();
        assert!(matches!(
            ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
                .with_transformations(vec![producer.clone(), consumer.clone()]).unwrap()
                .with_required_transformations(requirements.clone()).unwrap()
                .with_required_transformation_dependencies(vec![missing_port]),
            Err(ProfileCatalogError::InvalidRequiredTransformationDependency(
                TransformationDependencyError::OutputPortNotFound
            )),
        ));

        assert!(matches!(
            ProfileDefinition::new(profile_id, 1, Vec::new()).unwrap()
                .with_transformations(vec![producer.clone(), consumer]).unwrap()
                .with_required_transformations(vec![requirements[1].clone()]).unwrap()
                .with_required_transformation_dependencies(vec![dependency]),
            Err(ProfileCatalogError::InvalidRequiredTransformationDependency(
                TransformationDependencyError::ProducerNotRequired
            )),
        ));
    }

    #[test]
    fn profile_rejects_handoff_output_fanout_without_explicit_split_contract() {
        let profile_id = ProfileId::new("profile:handoff-output-fanout").unwrap();
        let producer = profile_test_transformation(&profile_id, "transformation:producer", 1);
        let first_consumer = profile_test_transformation(&profile_id, "transformation:first-consumer", 1);
        let second_consumer = profile_test_transformation(&profile_id, "transformation:second-consumer", 1);
        let requirements = vec![
            TransformationRequirement::new(producer.id().clone(), 1).unwrap(),
            TransformationRequirement::new(first_consumer.id().clone(), 1).unwrap(),
            TransformationRequirement::new(second_consumer.id().clone(), 1).unwrap(),
        ];
        let dependencies = vec![
            TransformationDependency::new(producer.id().clone(), 1, "output", first_consumer.id().clone(), 1, "input").unwrap(),
            TransformationDependency::new(producer.id().clone(), 1, "output", second_consumer.id().clone(), 1, "input").unwrap(),
        ];
        assert!(matches!(
            ProfileDefinition::new(profile_id, 1, Vec::new()).unwrap()
                .with_transformations(vec![producer, first_consumer, second_consumer]).unwrap()
                .with_required_transformations(requirements).unwrap()
                .with_required_transformation_dependencies(dependencies),
            Err(ProfileCatalogError::InvalidRequiredTransformationDependency(
                TransformationDependencyError::ProducerOutputAlreadyAssigned
            )),
        ));
    }

    #[test]
    fn profile_rejects_handoff_input_fanin_without_explicit_merge_contract() {
        let profile_id = ProfileId::new("profile:handoff-input-fanin").unwrap();
        let first_producer = profile_test_transformation(&profile_id, "transformation:first-producer", 1);
        let second_producer = profile_test_transformation(&profile_id, "transformation:second-producer", 1);
        let consumer = profile_test_transformation(&profile_id, "transformation:consumer", 1);
        let requirements = vec![
            TransformationRequirement::new(first_producer.id().clone(), 1).unwrap(),
            TransformationRequirement::new(second_producer.id().clone(), 1).unwrap(),
            TransformationRequirement::new(consumer.id().clone(), 1).unwrap(),
        ];
        let dependencies = vec![
            TransformationDependency::new(first_producer.id().clone(), 1, "output", consumer.id().clone(), 1, "input").unwrap(),
            TransformationDependency::new(second_producer.id().clone(), 1, "output", consumer.id().clone(), 1, "input").unwrap(),
        ];
        assert!(matches!(
            ProfileDefinition::new(profile_id, 1, Vec::new()).unwrap()
                .with_transformations(vec![first_producer, second_producer, consumer]).unwrap()
                .with_required_transformations(requirements).unwrap()
                .with_required_transformation_dependencies(dependencies),
            Err(ProfileCatalogError::InvalidRequiredTransformationDependency(
                TransformationDependencyError::ConsumerInputAlreadyAssigned
            )),
        ));
    }

    #[test]
    fn catalog_rejects_duplicate_profile_versions() {
        let profile_id = ProfileId::new("profile:test").unwrap();
        let first = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap();
        let duplicate = ProfileDefinition::new(profile_id, 1, Vec::new()).unwrap();
        assert!(matches!(
            ProfileCatalog::new(
                CatalogVersionId::new("catalog:test").unwrap(),
                vec![first, duplicate],
            ),
            Err(ProfileCatalogError::DuplicateProfileVersion { .. })
        ));
    }

    #[test]
    fn profile_records_required_machinery_classes_separately_from_capability_ids() {
        let profile = ProfileDefinition::new(
            ProfileId::new("profile:m1").unwrap(),
            1,
            Vec::new(),
        ).unwrap().with_required_machinery_classes(vec![
            FunctionalMachineryClass::Fm01BoundaryPassiveExchange,
            FunctionalMachineryClass::Fm02GlucoseAcquisition,
        ]).unwrap();

        assert_eq!(profile.required_machinery_classes(), &[
            FunctionalMachineryClass::Fm01BoundaryPassiveExchange,
            FunctionalMachineryClass::Fm02GlucoseAcquisition,
        ]);
        assert!(matches!(
            ProfileDefinition::new(
                ProfileId::new("profile:duplicate").unwrap(),
                1,
                Vec::new(),
            ).unwrap().with_required_machinery_classes(vec![
                FunctionalMachineryClass::Fm02GlucoseAcquisition,
                FunctionalMachineryClass::Fm02GlucoseAcquisition,
            ]),
            Err(ProfileCatalogError::DuplicateRequiredMachineryClass(
                FunctionalMachineryClass::Fm02GlucoseAcquisition
            ))
        ));
    }

    #[test]
    fn profile_owns_an_independent_unique_target_demand_requirement_manifest() {
        use crate::target_demand::{TargetDemandDomain, TargetDemandParameterKind, TargetDemandSlot};
        let slot = TargetDemandSlot::new(
            TargetDemandDomain::Membrane,
            TargetDemandParameterKind::LipidClass,
            Some("phospholipid-class-A".to_owned()),
        ).unwrap();
        let profile = ProfileDefinition::new(ProfileId::new("profile:m1").unwrap(), 1, Vec::new())
            .unwrap()
            .with_required_target_demand_slots(vec![slot.clone()])
            .unwrap();
        assert_eq!(profile.required_target_demand_slots(), std::slice::from_ref(&slot));
        assert!(matches!(
            ProfileDefinition::new(ProfileId::new("profile:duplicate-target-slot").unwrap(), 1, Vec::new())
                .unwrap()
                .with_required_target_demand_slots(vec![slot.clone(), slot]),
            Err(ProfileCatalogError::DuplicateRequiredTargetDemandSlot(_))
        ));
    }

    #[test]
    fn profile_rejects_zero_version() {
        assert_eq!(
            ProfileDefinition::new(
                ProfileId::new("profile:test").unwrap(),
                0,
                Vec::new(),
            ).unwrap_err(),
            ProfileCatalogError::ZeroProfileVersion,
        );
    }

    #[test]
    fn profile_accepts_only_matching_versioned_target_demand_declaration() {
        use crate::{
            configuration::{ParameterProvenance, ParameterStatus},
            identity::ParameterId,
            target_demand::{
                ProfileTargetDemandDeclaration, TargetDemandDomain,
                TargetDemandParameter, TargetDemandParameterKind,
            },
        };

        let profile_id = ProfileId::new("profile:m1").unwrap();
        let parameter = TargetDemandParameter::new(
            ParameterId::new("demand:r3:amount:fm-02").unwrap(),
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::TargetAmount,
            Some("FM-02".to_owned()),
            ParameterStatus::Unresolved,
            None,
            ParameterProvenance::new(
                "mol",
                "unresolved target evidence",
                "awaiting selected profile-specific target evidence",
                profile_id.clone(),
            ).unwrap(),
            &profile_id,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(
            profile_id.clone(), 1, vec![parameter],
        ).unwrap();
        let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new())
            .unwrap()
            .with_target_demand_declaration(declaration.clone())
            .unwrap();
        assert_eq!(profile.target_demand_declaration(), Some(&declaration));

        let wrong_version = ProfileDefinition::new(profile_id, 2, Vec::new()).unwrap();
        assert_eq!(
            wrong_version.with_target_demand_declaration(declaration).unwrap_err(),
            ProfileCatalogError::TargetDemandProfileMismatch,
        );
    }


    #[test]
    fn target_constituent_must_be_covered_by_exact_required_transformation_output() {
        use crate::{
            configuration::{ParameterProvenance, ParameterStatus},
            identity::{MaterialDefinitionId, ParameterId},
            organism::MaterialDefinitionReference,
            target_demand::{
                ProfileTargetDemandDeclaration, TargetDemandDomain, TargetDemandParameter,
                TargetDemandParameterKind, TargetDemandSlot, TargetDemandValue,
            },
        };
        let profile_id = ProfileId::new("profile:target-route-binding").unwrap();
        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:profile-requirement-fixture").unwrap(), 1,
        ).unwrap();
        let producer = profile_test_transformation(&profile_id, "transformation:target-producer", 3);
        let slot = TargetDemandSlot::new(
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::ConstituentMaterial,
            Some("FM-02|L-alanine".to_owned()),
        ).unwrap();
        let parameter = TargetDemandParameter::new(
            ParameterId::new("demand:r3:constituent:fm02-alanine").unwrap(),
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::ConstituentMaterial,
            Some("FM-02|L-alanine".to_owned()),
            ParameterStatus::Approved,
            Some(TargetDemandValue::MaterialReference(material)),
            ParameterProvenance::new(
                "1", "approved material identity", "profile-specific target material",
                profile_id.clone(),
            ).unwrap(),
            &profile_id,
        ).unwrap();
        let amount_slot = TargetDemandSlot::new(
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::ConstituentRequiredAmount,
            Some("FM-02|L-alanine".to_owned()),
        ).unwrap();
        let amount_parameter = TargetDemandParameter::new(
            ParameterId::new("demand:r3:constituent:fm02-alanine:amount").unwrap(),
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::ConstituentRequiredAmount,
            Some("FM-02|L-alanine".to_owned()),
            ParameterStatus::Approved,
            Some(TargetDemandValue::MaterialQuantity(
                crate::quantity::MaterialQuantity::Mass(crate::quantity::MassKg::new(0.25).unwrap()),
            )),
            ParameterProvenance::new(
                "kg", "approved target quantity", "constituent-specific required amount",
                profile_id.clone(),
            ).unwrap(),
            &profile_id,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(
            profile_id.clone(), 1, vec![parameter, amount_parameter.clone()],
        ).unwrap();
        let requirement = TransformationRequirement::new(producer.id().clone(), 3).unwrap();
        let binding = TargetDemandRouteBinding::new(
            slot.clone(), producer.id().clone(), 3, "output",
        ).unwrap();
        let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
            .with_transformations(vec![producer.clone()]).unwrap()
            .with_required_transformations(vec![requirement.clone()]).unwrap()
            .with_target_demand_declaration(declaration.clone()).unwrap()
            .with_required_target_demand_slots(vec![slot.clone(), amount_slot.clone()]).unwrap()
            .with_target_demand_route_bindings(vec![binding.clone()]).unwrap();
        assert_eq!(profile.target_demand_route_bindings(), std::slice::from_ref(&binding));

        // A target demand in mol cannot be routed through a mass-basis output port.
        let wrong_basis_parameter = TargetDemandParameter::new(
            ParameterId::new("demand:r3:constituent:fm02-alanine:wrong-basis").unwrap(),
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::ConstituentRequiredAmount,
            Some("FM-02|L-alanine".to_owned()),
            ParameterStatus::Approved,
            Some(TargetDemandValue::MaterialQuantity(
                crate::quantity::MaterialQuantity::Amount(
                    crate::quantity::AmountOfSubstanceMol::new(0.25).unwrap(),
                ),
            )),
            ParameterProvenance::new(
                "mol", "approved target quantity", "incompatible synthetic fixture basis",
                profile_id.clone(),
            ).unwrap(),
            &profile_id,
        ).unwrap();
        let wrong_basis_declaration = ProfileTargetDemandDeclaration::new(
            profile_id.clone(), 1, vec![
                declaration.parameters()[0].clone(), wrong_basis_parameter,
            ],
        ).unwrap();
        let wrong_basis_profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
            .with_transformations(vec![producer.clone()]).unwrap()
            .with_required_transformations(vec![requirement]).unwrap()
            .with_target_demand_declaration(wrong_basis_declaration).unwrap()
            .with_required_target_demand_slots(vec![slot.clone(), amount_slot]).unwrap();
        assert!(matches!(
            wrong_basis_profile.with_target_demand_route_bindings(vec![binding.clone()]),
            Err(ProfileCatalogError::InvalidTargetDemandRouteBinding(
                TargetDemandRouteBindingError::QuantityBasisMismatch
            )),
        ));

        let missing_manifest = ProfileDefinition::new(
            ProfileId::new("profile:target-route-missing-manifest").unwrap(), 1, Vec::new(),
        ).unwrap();
        assert!(matches!(
            missing_manifest.with_target_demand_route_bindings(vec![binding]),
            Err(ProfileCatalogError::InvalidTargetDemandRouteBinding(
                TargetDemandRouteBindingError::TargetSlotNotRequired
            )),
        ));
    }

}


#[cfg(test)]
mod structure_architecture_tests {
    use super::*;

    #[test]
    fn profile_pins_one_compatible_architecture_per_structure_kind() {
        let profile_id = ProfileId::new("profile:m1-mreb-architecture").unwrap();
        let membrane = ProfileStructureDeclaration::new(
            StructureKind::CytoplasmicMembrane,
            StructureArchitecture::CytoplasmicMembraneBilayer,
        ).unwrap();
        let wall = ProfileStructureDeclaration::new(
            StructureKind::PeptidoglycanSacculus,
            StructureArchitecture::PeptidoglycanSacculusShell,
        ).unwrap();
        let scaffold = ProfileStructureDeclaration::new(
            StructureKind::InternalAssembly,
            StructureArchitecture::MreBLikeCorticalFilamentNetwork,
        ).unwrap();

        let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
            .with_structure_declarations(vec![membrane, wall, scaffold]).unwrap();
        let catalog = ProfileCatalog::new(
            CatalogVersionId::new("catalog:m1-mreb-architecture").unwrap(),
            vec![profile],
        ).unwrap();
        let resolved = catalog.resolve_profile(&profile_id, 1).unwrap();
        assert_eq!(resolved.structure_declarations().len(), 3);
        assert_eq!(
            resolved.structure_declarations()[2].architecture(),
            StructureArchitecture::MreBLikeCorticalFilamentNetwork,
        );
        assert!(catalog.resolve_profile(&profile_id, 2).is_none());
    }

    #[test]
    fn profile_rejects_duplicate_or_incompatible_structure_architecture() {
        assert_eq!(
            ProfileStructureDeclaration::new(
                StructureKind::PeptidoglycanSacculus,
                StructureArchitecture::MreBLikeCorticalFilamentNetwork,
            ).unwrap_err(),
            ProfileCatalogError::StructureArchitectureKindMismatch {
                structure_kind: StructureKind::PeptidoglycanSacculus,
                architecture: StructureArchitecture::MreBLikeCorticalFilamentNetwork,
            },
        );

        let profile_id = ProfileId::new("profile:m1-duplicate-structure").unwrap();
        let declaration = ProfileStructureDeclaration::new(
            StructureKind::InternalAssembly,
            StructureArchitecture::MreBLikeCorticalFilamentNetwork,
        ).unwrap();
        assert_eq!(
            ProfileDefinition::new(profile_id, 1, Vec::new()).unwrap()
                .with_structure_declarations(vec![declaration, declaration]).unwrap_err(),
            ProfileCatalogError::DuplicateStructureDeclaration(StructureKind::InternalAssembly),
        );
    }
}


#[cfg(test)]
mod bending_section_geometry_tests {
    use super::*;
    use crate::{identity::MaterialDefinitionId, material::FailureStrengthEvidenceClass, quantity::BendingSectionModulusCubicMetre};

    fn geometry(region: &str) -> ProfileBendingSectionGeometry {
        ProfileBendingSectionGeometry::new(
            StructureKind::PeptidoglycanSacculus,
            MaterialDefinitionReference::new(MaterialDefinitionId::new("material:pg").unwrap(), 1).unwrap(),
            region,
            BendingSectionModulusCubicMetre::new(2.0e-21).unwrap(),
            FailureStrengthEvidenceClass::Inferred,
            vec!["doi:10.example/analogue".to_owned()],
            "hydrated sacculus in a rod-shaped bacterial analogue",
            "derive section modulus from measured shell dimensions and capsule geometry",
            vec!["analogue dimensions transferred with stated uncertainty".to_owned()],
            Some((
                BendingSectionModulusCubicMetre::new(1.0e-21).unwrap(),
                BendingSectionModulusCubicMetre::new(3.0e-21).unwrap(),
            )),
        ).unwrap()
    }

    #[test]
    fn profile_retains_evidence_backed_bending_geometry_per_region() {
        let profile_id = ProfileId::new("profile:m1-bending-geometry").unwrap();
        let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
            .with_bending_section_geometries(vec![geometry("wall-midpoint")]).unwrap();
        let catalog = ProfileCatalog::new(
            CatalogVersionId::new("catalog:m1-bending-geometry").unwrap(), vec![profile],
        ).unwrap();
        let resolved = catalog.resolve_profile(&profile_id, 1).unwrap();
        let selected = &resolved.bending_section_geometries()[0];
        assert_eq!(selected.region_id(), "wall-midpoint");
        assert_eq!(selected.section_modulus().value(), 2.0e-21);
        assert_eq!(selected.evidence_class(), FailureStrengthEvidenceClass::Inferred);
        assert_eq!(selected.uncertainty().unwrap().0.value(), 1.0e-21);
    }

    #[test]
    fn profile_rejects_duplicate_region_geometry_and_unbounded_evidence_gaps() {
        let profile_id = ProfileId::new("profile:m1-bending-geometry-duplicate").unwrap();
        assert!(matches!(
            ProfileDefinition::new(profile_id, 1, Vec::new()).unwrap()
                .with_bending_section_geometries(vec![geometry("wall-midpoint"), geometry("wall-midpoint")]),
            Err(ProfileCatalogError::DuplicateBendingSectionGeometry { .. })
        ));
        assert_eq!(
            ProfileBendingSectionGeometry::new(
                StructureKind::InternalAssembly,
                MaterialDefinitionReference::new(MaterialDefinitionId::new("material:mreb").unwrap(), 1).unwrap(),
                "scaffold-midpoint",
                BendingSectionModulusCubicMetre::new(2.0e-21).unwrap(),
                FailureStrengthEvidenceClass::Estimated,
                vec!["source:test".to_owned()],
                "test context", "test derivation", vec!["test assumption".to_owned()],
                Some((BendingSectionModulusCubicMetre::new(3.0e-21).unwrap(), BendingSectionModulusCubicMetre::new(4.0e-21).unwrap())),
            ).unwrap_err(),
            ProfileCatalogError::InvalidBendingSectionGeometryUncertainty,
        );
    }
}


#[cfg(test)]
mod bending_load_share_tests {
    use super::*;
    use crate::material::FailureStrengthEvidenceClass;

    fn share(kind: StructureKind, region: &str, value: f64) -> ProfileBendingLoadShare {
        ProfileBendingLoadShare::new(
            kind, region, value, FailureStrengthEvidenceClass::Inferred,
            vec!["doi:10.example/load-transfer".to_owned()],
            "bacterial cell wall and cortical scaffold under transverse bending",
            "estimate load partition from relative structural stiffness and coupling",
            vec!["coupling is represented by a regional effective load-share estimate".to_owned()],
        ).unwrap()
    }

    #[test]
    fn profile_requires_evidence_backed_load_shares_to_sum_to_one_per_region() {
        let profile_id = ProfileId::new("profile:m1-load-share").unwrap();
        let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
            .with_bending_load_shares(vec![
                share(StructureKind::PeptidoglycanSacculus, "midpoint", 0.65),
                share(StructureKind::InternalAssembly, "midpoint", 0.35),
            ]).unwrap();
        let catalog = ProfileCatalog::new(CatalogVersionId::new("catalog:m1-load-share").unwrap(), vec![profile]).unwrap();
        let resolved = catalog.resolve_profile(&profile_id, 1).unwrap();
        assert_eq!(resolved.bending_load_shares().len(), 2);
        assert_eq!(resolved.bending_load_shares()[0].evidence_class(), FailureStrengthEvidenceClass::Inferred);
    }

    #[test]
    fn profile_rejects_incomplete_duplicate_or_invalid_load_shares() {
        let profile_id = ProfileId::new("profile:m1-load-share-invalid").unwrap();
        assert_eq!(
            ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
                .with_bending_load_shares(vec![
                    share(StructureKind::PeptidoglycanSacculus, "midpoint", 0.6),
                    share(StructureKind::InternalAssembly, "midpoint", 0.3),
                ]).unwrap_err(),
            ProfileCatalogError::BendingLoadSharesDoNotSumToOne,
        );
        assert!(matches!(
            ProfileDefinition::new(profile_id, 1, Vec::new()).unwrap()
                .with_bending_load_shares(vec![
                    share(StructureKind::PeptidoglycanSacculus, "midpoint", 0.5),
                    share(StructureKind::PeptidoglycanSacculus, "midpoint", 0.5),
                ]),
            Err(ProfileCatalogError::DuplicateBendingLoadShare { .. })
        ));
        assert_eq!(
            ProfileBendingLoadShare::new(
                StructureKind::InternalAssembly, "midpoint", f64::NAN,
                FailureStrengthEvidenceClass::Estimated, vec!["source:test".to_owned()],
                "test", "test", vec!["test".to_owned()],
            ).unwrap_err(),
            ProfileCatalogError::InvalidBendingLoadShare,
        );
    }
}


#[cfg(test)]
mod mechanical_damage_yield_tests {
    use super::*;
    use crate::{identity::MaterialDefinitionId, material::FailureStrengthEvidenceClass, quantity::{AmountOfSubstanceMol, StressPascal}};

    fn yield_property() -> ProfileMechanicalDamageYield {
        ProfileMechanicalDamageYield::new(
            StructureKind::PeptidoglycanSacculus,
            MaterialDefinitionReference::new(MaterialDefinitionId::new("material:pg-yield").unwrap(), 1).unwrap(),
            "pg-midpoint", StressPascal::new(1.0e6).unwrap(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0e-18).unwrap()),
            FailureStrengthEvidenceClass::Estimated,
            vec!["doi:10.example/damage-analogue".to_owned()],
            "hydrated sacculus under controlled bending",
            "calibrated proportional material deficit per excess stress",
            vec!["analogue response transferred with uncertainty".to_owned()],
        ).unwrap()
    }

    #[test]
    fn profile_retains_proportional_damage_yield_evidence() {
        let id = ProfileId::new("profile:m1-damage-yield").unwrap();
        let profile = ProfileDefinition::new(id.clone(), 1, Vec::new()).unwrap()
            .with_mechanical_damage_yields(vec![yield_property()]).unwrap();
        let catalog = ProfileCatalog::new(CatalogVersionId::new("catalog:m1-damage-yield").unwrap(), vec![profile]).unwrap();
        let selected = &catalog.resolve_profile(&id, 1).unwrap().mechanical_damage_yields()[0];
        assert_eq!(selected.reference_excess_stress().value(), 1.0e6);
        assert_eq!(selected.evidence_class(), FailureStrengthEvidenceClass::Estimated);
        assert_eq!(selected.reference_deficit().basis(), crate::quantity::MaterialQuantityBasis::AmountOfSubstance);
    }

    #[test]
    fn profile_rejects_duplicate_damage_yield_and_zero_reference() {
        let id = ProfileId::new("profile:m1-damage-yield-duplicate").unwrap();
        assert!(matches!(
            ProfileDefinition::new(id, 1, Vec::new()).unwrap()
                .with_mechanical_damage_yields(vec![yield_property(), yield_property()]),
            Err(ProfileCatalogError::DuplicateMechanicalDamageYield { .. })
        ));
        assert_eq!(
            ProfileMechanicalDamageYield::new(
                StructureKind::PeptidoglycanSacculus,
                MaterialDefinitionReference::new(MaterialDefinitionId::new("material:pg-yield").unwrap(), 1).unwrap(),
                "pg-midpoint", StressPascal::new(0.0).unwrap(),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
                FailureStrengthEvidenceClass::Direct, vec!["source:test".to_owned()],
                "test", "test", vec!["test".to_owned()],
            ).unwrap_err(),
            ProfileCatalogError::InvalidMechanicalDamageYield,
        );
    }
}


#[cfg(test)]
mod mreb_profile_binding_tests {
    use super::*;
    use crate::m1_catalog::mreb_reference::{
        EcoliK12MrebProfileReference, MrebProfileBinding,
    };

    #[test]
    fn profile_accepts_only_mreb_binding_for_its_exact_identity_and_version() {
        let id = ProfileId::new("profile:m1-mreb-binding").unwrap();
        let other_id = ProfileId::new("profile:other-mreb-binding").unwrap();
        let reference = EcoliK12MrebProfileReference::slow_growth_founder_reference();

        let exact = MrebProfileBinding::new(id.clone(), 4, reference.clone()).unwrap();
        let profile = ProfileDefinition::new(id.clone(), 4, Vec::new()).unwrap()
            .with_mreb_profile_binding(exact).unwrap();
        assert!(profile.mreb_profile_binding().is_some());

        let wrong_id = MrebProfileBinding::new(other_id, 4, reference.clone()).unwrap();
        assert_eq!(
            ProfileDefinition::new(id.clone(), 4, Vec::new()).unwrap()
                .with_mreb_profile_binding(wrong_id).unwrap_err(),
            ProfileCatalogError::MrebProfileBindingMismatch,
        );

        let wrong_version = MrebProfileBinding::new(id.clone(), 3, reference).unwrap();
        assert_eq!(
            ProfileDefinition::new(id, 4, Vec::new()).unwrap()
                .with_mreb_profile_binding(wrong_version).unwrap_err(),
            ProfileCatalogError::MrebProfileBindingMismatch,
        );
    }
}
