//! Strict assembly boundary for the first M1 founder seed.
//!
//! The initializer reuses the authoritative organism/material/structure
//! aggregates. It does not invent genome, PG-carrier, machinery, ATP, acquired
//! stock, or provenance values. Those must be supplied as explicit typed T0
//! inputs and resolved against the exact run-pinned catalogs.

use crate::{
    configuration::{ConfigurationError, ConfigurationParameter, MaterialQuantityParameterRange, RunParameterSet},
    capability::CapabilityInstanceState,
    body_geometry::OrganismBodyGeometry,
    environment::OrganismSpatialState,
    founder::{
        FounderSeedEnvelope, FounderSeedProvenance,
    },
    founder_profile::{validate_founder_profile, FounderProfileError},
    identity::{
        CatalogVersionId, MaterialDefinitionId, OrganismId, ParameterId, ProfileId, RunId,
    },
    material::{MaterialCatalog, MaterialInventoryEntry},
    m1_founder_baseline::{
        build_m1_founder_structures_with_t0_inputs, m1_founder_body_geometry,
        M1FounderBaselineBuildError, M1FounderStructureT0Inputs,
    },
    organism::{
        FunctionalMachineryContents, FunctionalMachineryError,
        FunctionalRealizerState, GenomeProfileBinding, HeritableInformationState,
        InformationIntegrity, InformationStateError, OrganismConditionContents, OrganismConditionState, OrganismInformationContents,
        OrganismInformationState, OrganismMachineryState, OrganismMaterialState,
        OrganismStateAggregate, OrganismStateAggregateError, OrganismStructureContents,
        PeptidoglycanCarrierContents, StructureComposition,
    },
    profile::ProfileCatalog,
    quantity::AmountOfSubstanceMol,
};

/// All biological values that are not derivable from the accepted geometric
/// baseline. Every field is required: the caller cannot silently inherit an
/// empty, zero, or fabricated value from the initializer.
pub struct M1FounderT0Inputs {
    pub run_id: RunId,
    pub profile_id: ProfileId,
    pub profile_version: u32,
    pub organism_id: OrganismId,
    pub spatial_state: OrganismSpatialState,
    pub materials: OrganismMaterialState,
    pub structural_inputs: M1FounderStructureT0Inputs,
    /// Evidence-backed ranges that must cover every actual structural material
    /// entry and the one finite PG carrier pool at initialization.
    pub structural_parameter_ranges: Vec<MaterialQuantityParameterRange>,
    /// Evidence-bearing parameter that must match the single ATP reserve in `materials`.
    pub atp_reserve_parameter: ConfigurationParameter<AmountOfSubstanceMol>,
    pub genome: HeritableInformationState,
    pub machinery_realizers: Vec<FunctionalRealizerState>,
    pub capability_instances: Vec<CapabilityInstanceState>,
    pub condition: OrganismConditionState,
    pub provenance: FounderSeedProvenance,
}

/// Successful local construction means the complete typed seed can be
/// validated against its exact profile and material catalogs. World occupancy,
/// profile-required bootstrap feasibility and source-science evidence are
/// still checked by the existing run-level founder assessment.
pub struct M1FounderInitialization {
    seed: FounderSeedEnvelope,
    geometry: OrganismBodyGeometry,
    structural_parameter_ranges: Vec<MaterialQuantityParameterRange>,
    atp_reserve_parameter: ConfigurationParameter<AmountOfSubstanceMol>,
}

impl M1FounderInitialization {
    pub fn seed(&self) -> &FounderSeedEnvelope { &self.seed }
    pub fn geometry(&self) -> &OrganismBodyGeometry { &self.geometry }
    pub fn structural_parameter_ranges(&self) -> &[MaterialQuantityParameterRange] {
        &self.structural_parameter_ranges
    }
    pub fn atp_reserve_parameter(&self) -> &ConfigurationParameter<AmountOfSubstanceMol> { &self.atp_reserve_parameter }
    pub fn into_seed(self) -> FounderSeedEnvelope { self.seed }
    pub fn into_seed_with_parameter_ranges(
        self,
    ) -> (FounderSeedEnvelope, Vec<MaterialQuantityParameterRange>) {
        (self.seed, self.structural_parameter_ranges)
    }
    pub fn into_seed_with_all_parameters(
        self,
    ) -> (
        FounderSeedEnvelope,
        Vec<MaterialQuantityParameterRange>,
        ConfigurationParameter<AmountOfSubstanceMol>,
    ) {
        (self.seed, self.structural_parameter_ranges, self.atp_reserve_parameter)
    }
}

#[derive(Debug)]
pub enum M1FounderInitializationError {
    ZeroProfileVersion,
    AtpReserveNotPositive,
    AcquiredMaterialStockNotPositive,
    GenomeNotIntact,
    FounderNotLiving,
    ProfileCatalogVersionMismatch,
    MaterialCatalogVersionMismatch,
    ProfileNotFound,
    MissingM1StructureDeclaration,
    MissingM1MachineryClassDeclaration,
    MissingM1MachineryCapabilityDefinition,
    StructuralCompositionUnresolved,
    ParameterRange(ConfigurationError),
    MissingStructuralParameterRange(MaterialDefinitionId),
    DuplicateStructuralMaterialRange(MaterialDefinitionId),
    UnexpectedStructuralParameterRange(ParameterId),
    OptionalStructuralParameterRange(ParameterId),
    OptionalAtpReserveParameter,
    AtpReserveParameterValueMismatch,
    Baseline(M1FounderBaselineBuildError),
    Machinery(FunctionalMachineryError),
    Information(InformationStateError),
    Aggregate(OrganismStateAggregateError),
    Provenance(crate::founder::FounderProvenanceError),
    Profile(FounderProfileError),
}

impl std::fmt::Display for M1FounderInitializationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroProfileVersion => f.write_str("M1 founder requires a non-zero exact profile version"),
            Self::AtpReserveNotPositive => f.write_str("M1 founder requires a positive authoritative ATP reserve"),
            Self::AcquiredMaterialStockNotPositive => f.write_str("M1 founder requires positive finite acquired-material stock"),
            Self::GenomeNotIntact => f.write_str("M1 founder heritable information must be intact"),
            Self::FounderNotLiving => f.write_str("M1 founder must enter the world in the living state"),
            Self::ProfileCatalogVersionMismatch => f.write_str("M1 founder profile catalog does not match the pinned catalog version"),
            Self::MaterialCatalogVersionMismatch => f.write_str("M1 founder material catalog does not match the pinned catalog version"),
            Self::ProfileNotFound => f.write_str("M1 founder profile/version is absent from the pinned profile catalog"),
            Self::MissingM1StructureDeclaration => f.write_str("selected profile does not declare all required M1 founder structures and architectures"),
            Self::MissingM1MachineryClassDeclaration => f.write_str("selected profile does not declare every required M1 machinery class"),
            Self::MissingM1MachineryCapabilityDefinition => f.write_str("selected profile lacks an execution-ready required capability definition for one or more M1 machinery classes"),
            Self::StructuralCompositionUnresolved => f.write_str("M1 founder cannot initialize while a required structure composition or PG regional material partition is unresolved"),
            Self::ParameterRange(error) => write!(f, "M1 founder structural parameter ranges are invalid: {error}"),
            Self::MissingStructuralParameterRange(id) => write!(f, "M1 founder structural material {id} has no evidence-backed parameter range"),
            Self::DuplicateStructuralMaterialRange(id) => write!(f, "M1 founder structural material {id} has more than one parameter range"),
            Self::UnexpectedStructuralParameterRange(id) => write!(f, "M1 founder structural parameter range {id} does not bind an actual structural or carrier inventory"),
            Self::OptionalStructuralParameterRange(id) => write!(f, "M1 founder required structural material range {id} is incorrectly marked optional"),
            Self::OptionalAtpReserveParameter => f.write_str("M1 founder ATP reserve parameter must be required"),
            Self::AtpReserveParameterValueMismatch => f.write_str("M1 founder ATP reserve parameter does not match the authoritative organism ATP reserve"),
            Self::Baseline(error) => write!(f, "M1 founder structural baseline failed: {error}"),
            Self::Machinery(error) => write!(f, "M1 founder machinery construction failed: {error}"),
            Self::Information(error) => write!(f, "M1 founder information construction failed: {error}"),
            Self::Aggregate(error) => write!(f, "M1 founder organism aggregate construction failed: {error}"),
            Self::Provenance(error) => write!(f, "M1 founder material provenance failed: {error}"),
            Self::Profile(error) => write!(f, "M1 founder profile validation failed: {error}"),
        }
    }
}
impl std::error::Error for M1FounderInitializationError {}

/// Assemble and validate one founder against the exact profile and material
/// catalog versions pinned by the caller's run configuration.
pub fn initialize_m1_founder_t0(
    inputs: M1FounderT0Inputs,
    expected_profile_catalog_version: &CatalogVersionId,
    expected_material_catalog_version: &CatalogVersionId,
    profile_catalog: &ProfileCatalog,
    material_catalog: &MaterialCatalog,
) -> Result<M1FounderInitialization, M1FounderInitializationError> {
    if inputs.profile_version == 0 {
        return Err(M1FounderInitializationError::ZeroProfileVersion);
    }
    if inputs.materials.resources().atp_reserve().amount().value() <= 0.0 {
        return Err(M1FounderInitializationError::AtpReserveNotPositive);
    }
    if !inputs.materials.acquired_material().has_positive_stock() {
        return Err(M1FounderInitializationError::AcquiredMaterialStockNotPositive);
    }
    if inputs.genome.integrity() != InformationIntegrity::Intact {
        return Err(M1FounderInitializationError::GenomeNotIntact);
    }
    if !matches!(
        inputs.condition.contents(),
        OrganismConditionContents::Present(condition)
            if condition.lifecycle() == crate::organism::OrganismLifecycleState::Living
    ) {
        return Err(M1FounderInitializationError::FounderNotLiving);
    }
    if profile_catalog.catalog_version() != expected_profile_catalog_version {
        return Err(M1FounderInitializationError::ProfileCatalogVersionMismatch);
    }
    if material_catalog.version_id() != expected_material_catalog_version {
        return Err(M1FounderInitializationError::MaterialCatalogVersionMismatch);
    }
    let profile = profile_catalog.resolve_profile(&inputs.profile_id, inputs.profile_version)
        .ok_or(M1FounderInitializationError::ProfileNotFound)?;

    validate_m1_founder_atp_parameter(
        &inputs.profile_id,
        inputs.materials.resources().atp_reserve().amount(),
        &inputs.atp_reserve_parameter,
    )?;

    for (kind, architecture) in [
        (
            crate::organism::StructureKind::CytoplasmicMembrane,
            crate::organism::StructureArchitecture::CytoplasmicMembraneBilayer,
        ),
        (
            crate::organism::StructureKind::PeptidoglycanSacculus,
            crate::organism::StructureArchitecture::PeptidoglycanSacculusShell,
        ),
        (
            crate::organism::StructureKind::InternalAssembly,
            crate::organism::StructureArchitecture::MreBLikeCorticalFilamentNetwork,
        ),
    ] {
        if !profile.structure_declarations().iter().any(|declaration|
            declaration.structure_kind() == kind && declaration.architecture() == architecture
        ) {
            return Err(M1FounderInitializationError::MissingM1StructureDeclaration);
        }
    }
    if crate::founder::M1BaselineRequirements::required_machinery_classes().iter()
        .any(|required| !profile.required_machinery_classes().contains(required))
    {
        return Err(M1FounderInitializationError::MissingM1MachineryClassDeclaration);
    }
    if crate::founder::M1BaselineRequirements::required_machinery_classes().iter().any(|required_class| {
        !profile.required_capabilities().iter().any(|requirement| {
            profile.resolve_capability(
                requirement.capability_id(), requirement.definition_version(),
            ).map(|definition| definition.machinery_class())
                .or_else(|| profile.resolve_catalytic_capability(
                    requirement.capability_id(), requirement.definition_version(),
                ).map(|definition| definition.machinery_class()))
                .is_some_and(|machinery_class| machinery_class == *required_class)
        })
    }) {
        return Err(M1FounderInitializationError::MissingM1MachineryCapabilityDefinition);
    }

    let structures = build_m1_founder_structures_with_t0_inputs(
        &inputs.materials, inputs.structural_inputs,
    ).map_err(M1FounderInitializationError::Baseline)?;
    if !structures.is_locally_resolved() {
        return Err(M1FounderInitializationError::StructuralCompositionUnresolved);
    }
    validate_m1_founder_structural_parameter_ranges(
        &inputs.profile_id,
        &inputs.structural_parameter_ranges,
        &structures,
    )?;

    let machinery = OrganismMachineryState::new(
        FunctionalMachineryContents::Present(inputs.machinery_realizers),
        &structures,
    ).and_then(|machinery| machinery.with_capability_instances(inputs.capability_instances))
      .map_err(M1FounderInitializationError::Machinery)?;

    let genome_id = inputs.genome.genome_id().clone();
    let genome_version = inputs.genome.genome_version().clone();
    let information = OrganismInformationState::new(
        OrganismInformationContents::Present(inputs.genome),
        &inputs.materials,
    ).and_then(|information| information.with_profile_binding(GenomeProfileBinding::new(
        genome_id,
        genome_version,
        inputs.profile_id.clone(),
    )))
    .map_err(M1FounderInitializationError::Information)?;

    let organism = OrganismStateAggregate::new(
        inputs.organism_id,
        inputs.spatial_state,
        inputs.materials,
        structures,
        machinery,
        information,
        inputs.condition,
    ).map_err(M1FounderInitializationError::Aggregate)?;

    let geometry = m1_founder_body_geometry(inputs.profile_id.clone(), inputs.profile_version)
        .map_err(M1FounderInitializationError::Baseline)?;
    let organism = organism.with_body_geometry(geometry.clone(), inputs.profile_version)
        .map_err(M1FounderInitializationError::Aggregate)?;

    let seed = FounderSeedEnvelope::new(
        inputs.run_id,
        inputs.profile_id,
        organism,
        inputs.provenance,
    ).map_err(M1FounderInitializationError::Provenance)?;
    seed.provenance().validate_catalog(material_catalog)
        .map_err(M1FounderInitializationError::Provenance)?;
    validate_founder_profile(
        &seed,
        profile_catalog,
        expected_profile_catalog_version,
        inputs.profile_version,
    ).map_err(M1FounderInitializationError::Profile)?;

    Ok(M1FounderInitialization {
        seed,
        geometry,
        structural_parameter_ranges: inputs.structural_parameter_ranges,
        atp_reserve_parameter: inputs.atp_reserve_parameter,
    })
}

/// Validate that the evidence-bearing ATP parameter matches the organism's single authoritative ATP reserve.
fn validate_m1_founder_atp_parameter(
    profile_id: &ProfileId,
    actual_reserve: AmountOfSubstanceMol,
    parameter: &ConfigurationParameter<AmountOfSubstanceMol>,
) -> Result<(), M1FounderInitializationError> {
    parameter.validate_for_run().map_err(M1FounderInitializationError::ParameterRange)?;
    if parameter.provenance().profile_scope() != profile_id {
        return Err(M1FounderInitializationError::ParameterRange(ConfigurationError::ProfileScopeMismatch));
    }
    if !parameter.is_required() {
        return Err(M1FounderInitializationError::OptionalAtpReserveParameter);
    }
    if parameter.value().is_none_or(|value| value.value() != actual_reserve.value()) {
        return Err(M1FounderInitializationError::AtpReserveParameterValueMismatch);
    }
    Ok(())
}
/// Require one exact profile-scoped range for every structural material and
/// the finite PG carrier pool. This validates the actual inventory quantities;
/// it does not turn the ranges into a distribution or a viability criterion.
fn validate_m1_founder_structural_parameter_ranges(
    profile_id: &ProfileId,
    ranges: &[MaterialQuantityParameterRange],
    structures: &crate::organism::OrganismStructureState,
) -> Result<(), M1FounderInitializationError> {
    let parameter_set = ranges.to_vec();
    parameter_set.validate_for_run().map_err(M1FounderInitializationError::ParameterRange)?;
    let range_profile = parameter_set.profile_id().map_err(M1FounderInitializationError::ParameterRange)?;
    if range_profile != profile_id {
        return Err(M1FounderInitializationError::ParameterRange(
            ConfigurationError::ProfileScopeMismatch,
        ));
    }

    let mut entries = Vec::new();
    let OrganismStructureContents::Present(records) = structures.structures() else {
        return Err(M1FounderInitializationError::StructuralCompositionUnresolved);
    };
    for structure in records {
        let StructureComposition::Present(materials) = structure.composition() else {
            return Err(M1FounderInitializationError::StructuralCompositionUnresolved);
        };
        entries.extend(materials.iter().cloned());
    }
    let PeptidoglycanCarrierContents::Present(carrier) = structures.pg_carrier() else {
        return Err(M1FounderInitializationError::StructuralCompositionUnresolved);
    };
    entries.push(
        MaterialInventoryEntry::new(
            carrier.material_id().clone(),
            carrier.material_version(),
            carrier.total().map_err(|error|
                M1FounderInitializationError::Baseline(
                    M1FounderBaselineBuildError::Quantity(error),
                )
            )?,
        ).map_err(|error|
            M1FounderInitializationError::Baseline(
                M1FounderBaselineBuildError::MaterialInventory(error),
            )
        )?,
    );

    for entry in &entries {
        let matching: Vec<_> = ranges.iter().filter(|range|
            range.material_id() == entry.material_id()
                && range.material_version() == entry.material_version()
        ).collect();
        if matching.is_empty() {
            return Err(M1FounderInitializationError::MissingStructuralParameterRange(
                entry.material_id().clone(),
            ));
        }
        if matching.len() > 1 {
            return Err(M1FounderInitializationError::DuplicateStructuralMaterialRange(
                entry.material_id().clone(),
            ));
        }
        let range = matching[0];
        if !range.is_required() {
            return Err(M1FounderInitializationError::OptionalStructuralParameterRange(
                range.id().clone(),
            ));
        }
        range.validate_inventory_entry(entry)
            .map_err(M1FounderInitializationError::ParameterRange)?;
    }

    for range in ranges {
        if !entries.iter().any(|entry|
            range.material_id() == entry.material_id()
                && range.material_version() == entry.material_version()
        ) {
            return Err(M1FounderInitializationError::UnexpectedStructuralParameterRange(
                range.id().clone(),
            ));
        }
    }
    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        configuration::{ParameterEvidence, ParameterProvenance},
        identity::{CatalogVersionId, MaterialDefinitionId, ParameterId},
        material::MaterialInventoryEntry,
        m1_founder_baseline::{
            build_m1_founder_structures_with_t0_inputs,
            m1_provisional_founder_structural_parameter_ranges,
            build_m1_provisional_founder_structure_t0_inputs,
        },
        organism::{
            AcquiredMaterialContents, AcquiredMaterialInventory, AtpReserve,
            InternalResourceType, OrganismResourceState, ResourcePoolContents,
            ResourcePoolState,
        },
        quantity::{AmountOfSubstanceMol, MaterialQuantity, MaterialQuantityInterval},
    };

    fn empty_material_state() -> OrganismMaterialState {
        let pools = InternalResourceType::ALL.into_iter()
            .map(|kind| ResourcePoolState::new(kind, ResourcePoolContents::ExplicitlyAbsent).unwrap())
            .collect();
        let resources = OrganismResourceState::new(
            pools,
            AtpReserve::new(crate::quantity::AmountOfSubstanceMol::new(0.0).unwrap()),
        ).unwrap();
        OrganismMaterialState::new(
            resources,
            AcquiredMaterialInventory::new(AcquiredMaterialContents::ExplicitlyAbsent).unwrap(),
        ).unwrap()
    }

    fn mreb_range(profile_id: &ProfileId) -> MaterialQuantityParameterRange {
        MaterialQuantityParameterRange::new(
            ParameterId::new("parameter:test-mreb-scaffold").unwrap(),
            MaterialDefinitionId::new("material:ecoli-k12-mreb-protein").unwrap(),
            1,
            MaterialQuantityInterval::new(
                MaterialQuantity::Count(1),
                MaterialQuantity::Count(1),
            ).unwrap(),
            ParameterProvenance::new(
                "count",
                "test:initializer-range-fixture",
                "Synthetic fixture only; not an M1 biological quantity.",
                profile_id.clone(),
            ).unwrap(),
            ParameterEvidence::ModelDerived {
                derivation: "one synthetic test material entry".into(),
                assumptions: "no biological parameter is inferred".into(),
            },
            true,
        ).unwrap()
    }

    fn structural_fixture(profile_id: &ProfileId) -> (
        crate::organism::OrganismStructureState,
        Vec<MaterialQuantityParameterRange>,
    ) {
        let catalog = crate::m1_catalog::build_m1_reference_material_catalog(
            CatalogVersionId::new("catalog:m1-structural-range-test").unwrap(),
        ).unwrap();
        let mreb = MaterialInventoryEntry::new(
            MaterialDefinitionId::new("material:ecoli-k12-mreb-protein").unwrap(),
            1,
            MaterialQuantity::Count(1),
        ).unwrap();
        let inputs = build_m1_provisional_founder_structure_t0_inputs(
            &catalog,
            1,
            1,
            1,
            StructureComposition::Present(vec![mreb]),
        ).unwrap();
        let structures = build_m1_founder_structures_with_t0_inputs(
            &empty_material_state(),
            inputs,
        ).unwrap();
        let mut ranges = m1_provisional_founder_structural_parameter_ranges(
            profile_id.clone(),
            1,
            1,
            1,
            1,
        ).unwrap();
        ranges.push(mreb_range(profile_id));
        (structures, ranges)
    }

    #[test]
    fn provisional_atp_parameter_is_bound_to_the_authoritative_reserve() {
        let profile_id = ProfileId::new("profile:m1-atp-range-test").unwrap();
        let (reserve, parameter) = crate::m1_founder_baseline::m1_provisional_founder_atp_reserve(profile_id.clone()).unwrap();
        assert_eq!(reserve.amount().value(), 2.10e-18);
        assert!(validate_m1_founder_atp_parameter(&profile_id, reserve.amount(), &parameter).is_ok());
    }

    #[test]
    fn atp_parameter_rejects_wrong_profile_scope() {
        let profile_id = ProfileId::new("profile:m1-atp-range-test").unwrap();
        let other_profile = ProfileId::new("profile:other").unwrap();
        let (_, parameter) = crate::m1_founder_baseline::m1_provisional_founder_atp_reserve(other_profile).unwrap();
        assert!(matches!(validate_m1_founder_atp_parameter(&profile_id, AmountOfSubstanceMol::new(2.10e-18).unwrap(), &parameter), Err(M1FounderInitializationError::ParameterRange(ConfigurationError::ProfileScopeMismatch))));
    }

    #[test]
    fn atp_parameter_rejects_a_value_different_from_the_actual_reserve() {
        let profile_id = ProfileId::new("profile:m1-atp-range-test").unwrap();
        let (_, parameter) = crate::m1_founder_baseline::m1_provisional_founder_atp_reserve(profile_id.clone()).unwrap();
        assert!(matches!(validate_m1_founder_atp_parameter(&profile_id, AmountOfSubstanceMol::new(1.0e-18).unwrap(), &parameter), Err(M1FounderInitializationError::AtpReserveParameterValueMismatch)));
    }
    #[test]
    fn initializer_range_gate_validates_every_actual_structural_and_carrier_entry() {
        let profile_id = ProfileId::new("profile:m1-range-test").unwrap();
        let (structures, ranges) = structural_fixture(&profile_id);
        assert!(validate_m1_founder_structural_parameter_ranges(
            &profile_id,
            &ranges,
            &structures,
        ).is_ok());
    }

    #[test]
    fn initializer_range_gate_rejects_an_omitted_structural_material_range() {
        let profile_id = ProfileId::new("profile:m1-range-test").unwrap();
        let (structures, mut ranges) = structural_fixture(&profile_id);
        ranges.retain(|range| range.material_id().as_str() != "material:ecoli-k12-mreb-protein");
        assert!(matches!(
            validate_m1_founder_structural_parameter_ranges(
                &profile_id,
                &ranges,
                &structures,
            ),
            Err(M1FounderInitializationError::MissingStructuralParameterRange(id))
                if id.as_str() == "material:ecoli-k12-mreb-protein"
        ));
    }

    #[test]
    fn initializer_range_gate_rejects_a_different_profile_scope() {
        let profile_id = ProfileId::new("profile:m1-range-test").unwrap();
        let other_profile = ProfileId::new("profile:other").unwrap();
        let (structures, mut ranges) = structural_fixture(&profile_id);
        ranges[0] = MaterialQuantityParameterRange::new(
            ranges[0].id().clone(),
            ranges[0].material_id().clone(),
            ranges[0].material_version(),
            ranges[0].interval(),
            ParameterProvenance::new(
                ranges[0].provenance().unit_symbol(),
                ranges[0].provenance().source(),
                ranges[0].provenance().rationale(),
                other_profile,
            ).unwrap(),
            ranges[0].evidence().clone(),
            true,
        ).unwrap();
        assert!(matches!(
            validate_m1_founder_structural_parameter_ranges(
                &profile_id,
                &ranges,
                &structures,
            ),
            Err(M1FounderInitializationError::ParameterRange(
                ConfigurationError::ProfileScopeMismatch
            ))
        ));
    }
}
