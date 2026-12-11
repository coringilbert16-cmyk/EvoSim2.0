//! Founder-to-profile-catalog compatibility validation.
//!
//! This is a pre-publication validation gate. It checks the selected founder
//! profile against the exact pinned profile version and verifies every typed
//! capability instance resolves to the exact definition version in that
//! profile. It does not publish or mutate founder/runtime state.

use crate::{
    founder::FounderSeedEnvelope,
    identity::CatalogVersionId,
    profile::ProfileCatalog,
    material::MaterialCatalog,
    body_geometry::{GeometryStatus, OrganismBodyGeometry},
    profile::ProfileDefinition,
    organism::{StructureKind, StructureArchitecture, StructureState, OrganismStructureContents},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FounderProfileError {
    ProfileCatalogNotRetained,
    ProfileVersionNotPinned,
    CatalogVersionMismatch,
    ProfileVersionNotFound,
    EnvelopeProfileMismatch,
    MissingGenomeProfileBinding,
    GenomeProfileMismatch,
    CapabilityInstanceProfileMismatch,
    CapabilityDefinitionNotFound,
    RequiredCapabilityMissing,
    RequiredCapabilityNotExpressed,
    RequiredCapabilityDefinitionNotExecutionReady,
    RequiredCapabilitySubstrateMaterialNotFound,
    RequiredCapabilityRealizerNotFunctional,
    RequiredMachineryClassMissing,
    RequiredMachineryClassNotFunctional,
    RequiredStructureMissing,
    RequiredStructureArchitectureMismatch,
    M1BodyGeometryMissing,
    M1BodyGeometryNotApproved,
    M1BodyGeometryProfileMismatch,
    M1StructureCompositionUnresolved,
    M1SurfaceRegionCoverageMismatch,
    M1RegionalPgAllocationMissing,
    MechanicalStrengthStructureNotDeclared,
    MechanicalFailureStrengthPropertyNotFound,
    BendingGeometryStructureNotDeclared,
    BendingGeometryRegionNotFound,
    BendingGeometryStrengthSelectionMissing,
    BendingGeometryProfileMismatch,
    BendingLoadShareStructureNotDeclared,
    BendingLoadShareRegionNotFound,
    BendingLoadShareGeometryMissing,
    MechanicalDamageYieldStructureNotDeclared,
    MechanicalDamageYieldRegionNotFound,
    MechanicalDamageYieldStrengthSelectionMissing,
}

impl std::fmt::Display for FounderProfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ProfileCatalogNotRetained => f.write_str("run does not retain a profile catalog"),
            Self::ProfileVersionNotPinned => f.write_str("run configuration has no explicit profile version pin"),
            Self::CatalogVersionMismatch => f.write_str("profile catalog version does not match the run's pinned catalog version"),
            Self::ProfileVersionNotFound => f.write_str("selected profile ID/version is absent from the pinned profile catalog"),
            Self::EnvelopeProfileMismatch => f.write_str("founder seed envelope profile does not match the resolved catalog profile"),
            Self::MissingGenomeProfileBinding => f.write_str("founder has no explicit genome/profile binding"),
            Self::GenomeProfileMismatch => f.write_str("founder genome/profile binding does not match the resolved catalog profile"),
            Self::CapabilityInstanceProfileMismatch => f.write_str("founder capability instance is scoped to a different profile"),
            Self::CapabilityDefinitionNotFound => f.write_str("founder capability instance definition/version is absent from the resolved profile"),
            Self::RequiredCapabilityMissing => f.write_str("founder is missing a capability definition required by the resolved profile"),
            Self::RequiredCapabilityNotExpressed => f.write_str("a required capability has no execution-ready, positive expression state at T0"),
            Self::RequiredCapabilityDefinitionNotExecutionReady => f.write_str("a required capability lacks approved/derived accepted-substrate evidence or a versioned response-law reference"),
            Self::RequiredCapabilitySubstrateMaterialNotFound => f.write_str("a required capability accepted-substrate material identity/version is absent from the run-pinned material catalog"),
            Self::RequiredCapabilityRealizerNotFunctional => f.write_str("a required capability realizer is absent, impaired, or hosted by a nonfunctional structure at T0"),
            Self::RequiredMachineryClassMissing => f.write_str("founder is missing a machinery class required by the resolved profile"),
            Self::RequiredMachineryClassNotFunctional => f.write_str("a required machinery class has no functional realizer hosted by an intact, functional structure at T0"),
            Self::RequiredStructureMissing => f.write_str("founder is missing a structure declared by the exact profile version"),
            Self::RequiredStructureArchitectureMismatch => f.write_str("founder structure architecture does not match the exact profile declaration"),
            Self::M1BodyGeometryMissing => f.write_str("M1 founder requires profile-pinned physical body geometry"),
            Self::M1BodyGeometryNotApproved => f.write_str("M1 founder body geometry must be explicitly approved for the selected profile"),
            Self::M1BodyGeometryProfileMismatch => f.write_str("M1 founder body geometry does not match the exact profile ID/version"),
            Self::M1StructureCompositionUnresolved => f.write_str("M1 membrane, PG sacculus and cortical scaffold require explicit positive constituent composition"),
            Self::M1SurfaceRegionCoverageMismatch => f.write_str("M1 membrane and PG region states must exactly cover the approved body surface regions"),
            Self::M1RegionalPgAllocationMissing => f.write_str("M1 PG sacculus requires conservative region-owned allocations of its incorporated material"),
            Self::MechanicalStrengthStructureNotDeclared => f.write_str("profile selects a mechanical failure strength for a structure without a matching architecture declaration"),
            Self::MechanicalFailureStrengthPropertyNotFound => f.write_str("profile-selected mechanical failure strength is absent from the exact run-pinned material catalog"),
            Self::BendingGeometryStructureNotDeclared => f.write_str("profile bending geometry references a structure without a profile architecture declaration"),
            Self::BendingGeometryRegionNotFound => f.write_str("profile bending geometry references a region absent from the founder body geometry"),
            Self::BendingGeometryStrengthSelectionMissing => f.write_str("profile bending geometry has no matching selected failure-strength material"),
            Self::BendingGeometryProfileMismatch => f.write_str("founder body geometry does not match the exact selected profile version"),
            Self::BendingLoadShareStructureNotDeclared => f.write_str("bending load share references a structure without a profile architecture declaration"),
            Self::BendingLoadShareRegionNotFound => f.write_str("bending load share references a region absent from founder body geometry"),
            Self::BendingLoadShareGeometryMissing => f.write_str("bending load share has no matching profile-pinned section geometry"),
            Self::MechanicalDamageYieldStructureNotDeclared => f.write_str("mechanical damage yield references a structure without a profile architecture declaration"),
            Self::MechanicalDamageYieldRegionNotFound => f.write_str("mechanical damage yield references a region absent from exact founder body geometry"),
            Self::MechanicalDamageYieldStrengthSelectionMissing => f.write_str("mechanical damage yield has no matching profile-selected failure-strength material"),
        }
    }
}

impl std::error::Error for FounderProfileError {}

/// Enforce the production structural minimum when a profile selects the
/// MreB-like M1 architecture. This is deliberately a readiness gate, not a
/// constructor that invents constituent identities, quantities or geometry.
fn validate_m1_structural_bundle(
    profile: &ProfileDefinition,
    structures: &[StructureState],
    body: Option<&OrganismBodyGeometry>,
    profile_version: u32,
) -> Result<(), FounderProfileError> {
    let m1_scaffold_selected = profile.structure_declarations().iter().any(|declaration|
        declaration.structure_kind() == StructureKind::InternalAssembly
            && declaration.architecture() == StructureArchitecture::MreBLikeCorticalFilamentNetwork
    );
    if !m1_scaffold_selected {
        return Ok(());
    }

    for (kind, architecture) in [
        (StructureKind::CytoplasmicMembrane, StructureArchitecture::CytoplasmicMembraneBilayer),
        (StructureKind::PeptidoglycanSacculus, StructureArchitecture::PeptidoglycanSacculusShell),
        (StructureKind::InternalAssembly, StructureArchitecture::MreBLikeCorticalFilamentNetwork),
    ] {
        let declaration_count = profile.structure_declarations().iter()
            .filter(|declaration| declaration.structure_kind() == kind
                && declaration.architecture() == architecture).count();
        if declaration_count != 1 {
            return Err(FounderProfileError::RequiredStructureMissing);
        }
        let matching: Vec<_> = structures.iter().filter(|structure| structure.kind() == kind).collect();
        if matching.len() != 1 || matching[0].architecture() != Some(architecture) {
            return Err(FounderProfileError::RequiredStructureMissing);
        }
        if !matching[0].has_positive_composition() {
            return Err(FounderProfileError::M1StructureCompositionUnresolved);
        }
    }

    let body = body.ok_or(FounderProfileError::M1BodyGeometryMissing)?;
    if body.status() != GeometryStatus::Approved {
        return Err(FounderProfileError::M1BodyGeometryNotApproved);
    }
    if body.profile_id() != profile.id() || body.profile_version() != profile_version {
        return Err(FounderProfileError::M1BodyGeometryProfileMismatch);
    }
    if body.surface_regions().is_empty() {
        return Err(FounderProfileError::M1SurfaceRegionCoverageMismatch);
    }

    let membrane = structures.iter().find(|structure| structure.kind() == StructureKind::CytoplasmicMembrane)
        .ok_or(FounderProfileError::RequiredStructureMissing)?;
    let pg = structures.iter().find(|structure| structure.kind() == StructureKind::PeptidoglycanSacculus)
        .ok_or(FounderProfileError::RequiredStructureMissing)?;
    let geometry_regions: Vec<_> = body.surface_regions().iter().map(|region| region.id()).collect();
    for structure in [membrane, pg] {
        let Some(regions) = structure.surface_regions() else {
            return Err(FounderProfileError::M1SurfaceRegionCoverageMismatch);
        };
        let mut structure_regions: Vec<_> = regions.iter().map(|region| region.region_id()).collect();
        structure_regions.sort_unstable();
        let mut expected_regions = geometry_regions.clone();
        expected_regions.sort_unstable();
        if structure_regions != expected_regions {
            return Err(FounderProfileError::M1SurfaceRegionCoverageMismatch);
        }
    }
    if pg.regional_material_allocations().is_none_or(|allocations| allocations.is_empty()) {
        return Err(FounderProfileError::M1RegionalPgAllocationMissing);
    }
    Ok(())
}

/// Validate every required capability substrate against the exact material
/// catalog supplied by the active run. This is deliberately separate from
/// profile-only validation because a profile catalog does not own materials.
pub fn validate_required_capability_material_references(
    envelope: &FounderSeedEnvelope,
    catalog: &ProfileCatalog,
    profile_version: u32,
    material_catalog: &crate::material::MaterialCatalog,
) -> Result<(), FounderProfileError> {
    let profile = catalog
        .resolve_profile(envelope.profile_id(), profile_version)
        .ok_or(FounderProfileError::ProfileVersionNotFound)?;
    for required in profile.required_capabilities() {
        let definition = profile.resolve_capability(
            required.capability_id(), required.definition_version(),
        ).ok_or(FounderProfileError::CapabilityDefinitionNotFound)?;
        let substrates = definition.accepted_substrates().value()
            .ok_or(FounderProfileError::RequiredCapabilityDefinitionNotExecutionReady)?;
        for substrate in substrates {
            if material_catalog.resolve_definition(
                substrate.material_id(), substrate.material_version(),
            ).is_none() {
                return Err(FounderProfileError::RequiredCapabilitySubstrateMaterialNotFound);
            }
        }
    }
    Ok(())
}

/// Validate every profile-selected structural failure-strength property
/// against the exact run-pinned material catalog. This is separate from
/// architecture validation because the profile catalog does not own materials.
pub fn validate_profile_mechanical_failure_strengths(
    envelope: &FounderSeedEnvelope,
    catalog: &ProfileCatalog,
    profile_version: u32,
    material_catalog: &MaterialCatalog,
) -> Result<(), FounderProfileError> {
    let profile = catalog
        .resolve_profile(envelope.profile_id(), profile_version)
        .ok_or(FounderProfileError::ProfileVersionNotFound)?;
    let structures = match envelope.organism().structures().structures() {
        crate::organism::OrganismStructureContents::Present(structures) => structures,
        crate::organism::OrganismStructureContents::Unresolved => {
            return Err(FounderProfileError::RequiredStructureMissing);
        }
    };
    for declaration in profile.mechanical_failure_strength_declarations() {
        if !profile.structure_declarations().iter().any(|structure|
            structure.structure_kind() == declaration.structure_kind()
        ) {
            return Err(FounderProfileError::MechanicalStrengthStructureNotDeclared);
        }
        if !structures.iter().any(|structure| structure.kind() == declaration.structure_kind()) {
            return Err(FounderProfileError::RequiredStructureMissing);
        }
        let property = material_catalog.resolve_failure_strength(
            declaration.material().material_id(),
            declaration.material().material_version(),
            declaration.failure_mode(),
        );
        if property.is_none() {
            return Err(FounderProfileError::MechanicalFailureStrengthPropertyNotFound);
        }
    }
    Ok(())
}

/// Validate profile-pinned bending section geometry against the founder's
/// exact body geometry, declared structures and selected material strengths.
pub fn validate_profile_bending_section_geometry(
    envelope: &FounderSeedEnvelope,
    catalog: &ProfileCatalog,
    profile_version: u32,
    material_catalog: &MaterialCatalog,
) -> Result<(), FounderProfileError> {
    let profile = catalog.resolve_profile(envelope.profile_id(), profile_version)
        .ok_or(FounderProfileError::ProfileVersionNotFound)?;
    let body = envelope.organism().body_geometry()
        .ok_or(FounderProfileError::BendingGeometryProfileMismatch)?;
    if body.profile_id() != envelope.profile_id() || body.profile_version() != profile_version {
        return Err(FounderProfileError::BendingGeometryProfileMismatch);
    }
    for geometry in profile.bending_section_geometries() {
        if !profile.structure_declarations().iter().any(|d| d.structure_kind() == geometry.structure_kind()) {
            return Err(FounderProfileError::BendingGeometryStructureNotDeclared);
        }
        if !body.surface_regions().iter().any(|r| r.id() == geometry.region_id()) {
            return Err(FounderProfileError::BendingGeometryRegionNotFound);
        }
        if !profile.mechanical_failure_strength_declarations().iter().any(|d|
            d.structure_kind() == geometry.structure_kind()
                && d.material() == geometry.material()
        ) {
            return Err(FounderProfileError::BendingGeometryStrengthSelectionMissing);
        }
        if material_catalog.resolve_definition(geometry.material().material_id(), geometry.material().material_version()).is_none()
            || !material_catalog.failure_strength_properties().iter().any(|p|
                p.material_id() == geometry.material().material_id()
                    && p.material_version() == geometry.material().material_version()
            )
        {
            return Err(FounderProfileError::MechanicalFailureStrengthPropertyNotFound);
        }
    }
    Ok(())
}

/// Validate the complete profile-pinned bending load-sharing declaration
/// against exact founder geometry and structure-specific section properties.
pub fn validate_profile_bending_load_shares(
    envelope: &FounderSeedEnvelope,
    catalog: &ProfileCatalog,
    profile_version: u32,
) -> Result<(), FounderProfileError> {
    let profile = catalog.resolve_profile(envelope.profile_id(), profile_version)
        .ok_or(FounderProfileError::ProfileVersionNotFound)?;
    let body = envelope.organism().body_geometry()
        .ok_or(FounderProfileError::BendingGeometryProfileMismatch)?;
    if body.profile_id() != envelope.profile_id() || body.profile_version() != profile_version {
        return Err(FounderProfileError::BendingGeometryProfileMismatch);
    }
    for share in profile.bending_load_shares() {
        if !profile.structure_declarations().iter().any(|d| d.structure_kind() == share.structure_kind()) {
            return Err(FounderProfileError::BendingLoadShareStructureNotDeclared);
        }
        if !body.surface_regions().iter().any(|r| r.id() == share.region_id()) {
            return Err(FounderProfileError::BendingLoadShareRegionNotFound);
        }
        if !profile.bending_section_geometries().iter().any(|g|
            g.structure_kind() == share.structure_kind() && g.region_id() == share.region_id()
        ) {
            return Err(FounderProfileError::BendingLoadShareGeometryMissing);
        }
    }
    Ok(())
}

/// Validate damage-yield calibration against the exact profile, body region,
/// selected failure-strength material and run-pinned material catalog.
pub fn validate_profile_mechanical_damage_yields(
    envelope: &FounderSeedEnvelope,
    catalog: &ProfileCatalog,
    profile_version: u32,
    material_catalog: &MaterialCatalog,
) -> Result<(), FounderProfileError> {
    let profile = catalog.resolve_profile(envelope.profile_id(), profile_version)
        .ok_or(FounderProfileError::ProfileVersionNotFound)?;
    let body = envelope.organism().body_geometry()
        .ok_or(FounderProfileError::BendingGeometryProfileMismatch)?;
    if body.profile_id() != envelope.profile_id() || body.profile_version() != profile_version {
        return Err(FounderProfileError::BendingGeometryProfileMismatch);
    }
    for yield_property in profile.mechanical_damage_yields() {
        if !profile.structure_declarations().iter().any(|d| d.structure_kind() == yield_property.structure_kind()) {
            return Err(FounderProfileError::MechanicalDamageYieldStructureNotDeclared);
        }
        if !body.surface_regions().iter().any(|r| r.id() == yield_property.region_id()) {
            return Err(FounderProfileError::MechanicalDamageYieldRegionNotFound);
        }
        if !profile.mechanical_failure_strength_declarations().iter().any(|d|
            d.structure_kind() == yield_property.structure_kind() && d.material() == yield_property.material()
        ) {
            return Err(FounderProfileError::MechanicalDamageYieldStrengthSelectionMissing);
        }
        if material_catalog.resolve_definition(yield_property.material().material_id(), yield_property.material().material_version()).is_none() {
            return Err(FounderProfileError::MechanicalFailureStrengthPropertyNotFound);
        }
    }
    Ok(())
}

/// Validate a founder seed envelope against an exact profile version in the
/// run's pinned profile catalog. No fallback to another version is permitted.
pub fn validate_founder_profile(
    envelope: &FounderSeedEnvelope,
    catalog: &ProfileCatalog,
    expected_catalog_version: &CatalogVersionId,
    profile_version: u32,
) -> Result<(), FounderProfileError> {
    if catalog.catalog_version() != expected_catalog_version {
        return Err(FounderProfileError::CatalogVersionMismatch);
    }
    let profile = catalog
        .resolve_profile(envelope.profile_id(), profile_version)
        .ok_or(FounderProfileError::ProfileVersionNotFound)?;

    if envelope.profile_id() != profile.id() {
        return Err(FounderProfileError::EnvelopeProfileMismatch);
    }

    let genome_binding = envelope
        .organism()
        .information()
        .profile_binding()
        .ok_or(FounderProfileError::MissingGenomeProfileBinding)?;
    if genome_binding.profile_id() != profile.id() {
        return Err(FounderProfileError::GenomeProfileMismatch);
    }

    let instances = envelope.organism().machinery().capability_instances();
    for instance in instances {
        if instance.profile_id() != profile.id() {
            return Err(FounderProfileError::CapabilityInstanceProfileMismatch);
        }
        if profile
            .resolve_capability(instance.capability_id(), instance.definition_version())
            .is_none()
        {
            return Err(FounderProfileError::CapabilityDefinitionNotFound);
        }
    }

    let structures = match envelope.organism().structures().structures() {
        crate::organism::OrganismStructureContents::Present(structures) => structures,
        crate::organism::OrganismStructureContents::Unresolved => {
            return Err(FounderProfileError::RequiredMachineryClassNotFunctional);
        }
    };
    for declaration in profile.structure_declarations() {
        let matching: Vec<_> = structures.iter()
            .filter(|structure| structure.kind() == declaration.structure_kind())
            .collect();
        if matching.len() != 1 {
            return Err(FounderProfileError::RequiredStructureMissing);
        }
        if matching[0].architecture() != Some(declaration.architecture()) {
            return Err(FounderProfileError::RequiredStructureArchitectureMismatch);
        }
    }
    validate_m1_structural_bundle(
        profile, structures, envelope.organism().body_geometry(), profile_version,
    )?;

    let realizers = match envelope.organism().machinery().contents() {
        crate::organism::FunctionalMachineryContents::Present(realizers) => realizers,
        crate::organism::FunctionalMachineryContents::Unresolved => {
            return Err(FounderProfileError::RequiredMachineryClassMissing);
        }
    };

    let realizer_is_functional = |realizer: &crate::organism::FunctionalRealizerState| {
        realizer.condition() == crate::organism::FunctionalRealizerCondition::Functional
            && structures.iter().any(|structure| {
                structure.id() == realizer.host_structure()
                    && structure.integrity() == crate::organism::StructuralIntegrity::Intact
                    && structure.function() == crate::organism::StructuralFunction::Functional
                    && match structure.composition() {
                        crate::organism::StructureComposition::Present(_) => structure.has_positive_composition(),
                        crate::organism::StructureComposition::Unresolved => false,
                    }
            })
    };

    for required_class in profile.required_machinery_classes() {
        if !realizers.iter().any(|realizer|
            realizer.class() == *required_class && realizer_is_functional(realizer)
        ) {
            let class_exists = realizers.iter().any(|realizer| realizer.class() == *required_class);
            return Err(if class_exists {
                FounderProfileError::RequiredMachineryClassNotFunctional
            } else {
                FounderProfileError::RequiredMachineryClassMissing
            });
        }
    }

    for required in profile.required_capabilities() {
        let instance = instances.iter().find(|instance| {
            instance.capability_id() == required.capability_id()
                && instance.definition_version() == required.definition_version()
                && instance.profile_id() == profile.id()
        }).ok_or(FounderProfileError::RequiredCapabilityMissing)?;
        let definition = profile.resolve_capability(
            required.capability_id(), required.definition_version(),
        ).ok_or(FounderProfileError::CapabilityDefinitionNotFound)?;
        if !definition.accepted_substrates().is_execution_ready()
            || definition.accepted_substrates().value().is_none_or(|substrates| substrates.is_empty())
            || !definition.response_law().is_execution_ready()
        {
            return Err(FounderProfileError::RequiredCapabilityDefinitionNotExecutionReady);
        }
        if !instance.expression().is_execution_ready()
            || !instance.expression().relative_abundance().is_some_and(|abundance| abundance > 0.0)
        {
            return Err(FounderProfileError::RequiredCapabilityNotExpressed);
        }
        let realizer = realizers.iter().find(|realizer|
            realizer.capability_id() == required.capability_id()
                && realizer.class() == instance.machinery_class()
                && realizer.host_structure() == instance.host_structure()
        ).ok_or(FounderProfileError::RequiredCapabilityRealizerNotFunctional)?;
        if !realizer_is_functional(realizer) {
            return Err(FounderProfileError::RequiredCapabilityRealizerNotFunctional);
        }
    }

    Ok(())
}


#[cfg(test)]
mod m1_structural_bundle_tests {
    use super::*;
    use crate::{
        body_geometry::{BodyShape, SurfaceCoordinateRegion},
        identity::{MaterialDefinitionId, ProfileId, StructureId},
        material::MaterialInventoryEntry,
        organism::{
            StructureComposition, StructureSurfaceRegionState, StructureRegionMaterialAllocation,
            StructuralIntegrity, StructuralFunction,
        },
        profile::ProfileStructureDeclaration,
        quantity::{MassKg, MaterialQuantity},
    };

    fn entry(id: &str) -> MaterialInventoryEntry {
        MaterialInventoryEntry::new(
            MaterialDefinitionId::new(id).unwrap(), 1,
            MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
        ).unwrap()
    }

    fn fixture() -> (ProfileDefinition, Vec<StructureState>, OrganismBodyGeometry) {
        let profile_id = ProfileId::new("profile:m1-structural-gate-test").unwrap();
        let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
            .with_structure_declarations(vec![
                ProfileStructureDeclaration::new(StructureKind::CytoplasmicMembrane,
                    StructureArchitecture::CytoplasmicMembraneBilayer).unwrap(),
                ProfileStructureDeclaration::new(StructureKind::PeptidoglycanSacculus,
                    StructureArchitecture::PeptidoglycanSacculusShell).unwrap(),
                ProfileStructureDeclaration::new(StructureKind::InternalAssembly,
                    StructureArchitecture::MreBLikeCorticalFilamentNetwork).unwrap(),
            ]).unwrap();
        let region = "surface:whole";
        let membrane = StructureState::new(
            StructureId::new("structure:membrane").unwrap(), StructureKind::CytoplasmicMembrane,
            1, StructureComposition::Present(vec![entry("fixture:membrane")]),
            StructuralIntegrity::Intact, StructuralFunction::Functional,
        ).unwrap().with_architecture(StructureArchitecture::CytoplasmicMembraneBilayer).unwrap()
            .with_surface_regions(vec![StructureSurfaceRegionState::new(
                region, StructuralIntegrity::Intact, StructuralFunction::Functional,
            ).unwrap()]).unwrap();
        let pg_entry = entry("fixture:pg");
        let pg = StructureState::new(
            StructureId::new("structure:pg").unwrap(), StructureKind::PeptidoglycanSacculus,
            1, StructureComposition::Present(vec![pg_entry.clone()]),
            StructuralIntegrity::Intact, StructuralFunction::Functional,
        ).unwrap().with_architecture(StructureArchitecture::PeptidoglycanSacculusShell).unwrap()
            .with_surface_regions(vec![StructureSurfaceRegionState::new(
                region, StructuralIntegrity::Intact, StructuralFunction::Functional,
            ).unwrap()]).unwrap()
            .with_regional_material_allocations(vec![StructureRegionMaterialAllocation::new(
                region, vec![pg_entry],
            ).unwrap()]).unwrap();
        let scaffold = StructureState::new(
            StructureId::new("structure:scaffold").unwrap(), StructureKind::InternalAssembly,
            1, StructureComposition::Present(vec![entry("fixture:mreb-like-constituent")]),
            StructuralIntegrity::Intact, StructuralFunction::Functional,
        ).unwrap().with_architecture(StructureArchitecture::MreBLikeCorticalFilamentNetwork).unwrap();
        let geometry = OrganismBodyGeometry::new(
            profile_id, 1, GeometryStatus::Approved,
            BodyShape::Capsule { total_length_metres: 2.0e-6, diameter_metres: 0.8e-6 },
            vec![SurfaceCoordinateRegion::new(region, 0.0, 1.0, 0.0, 1.0).unwrap()],
        ).unwrap();
        (profile, vec![membrane, pg, scaffold], geometry)
    }

    #[test]
    fn m1_structural_gate_accepts_explicit_profile_pinned_structure_bundle() {
        let (profile, structures, geometry) = fixture();
        assert_eq!(validate_m1_structural_bundle(&profile, &structures, Some(&geometry), 1), Ok(()));
    }

    #[test]
    fn m1_structural_gate_rejects_missing_body_geometry_and_unallocated_pg() {
        let (profile, structures, geometry) = fixture();
        assert_eq!(
            validate_m1_structural_bundle(&profile, &structures, None, 1),
            Err(FounderProfileError::M1BodyGeometryMissing),
        );
        let mut unallocated = structures.clone();
        let pg = StructureState::new(
            StructureId::new("structure:pg").unwrap(), StructureKind::PeptidoglycanSacculus,
            1, StructureComposition::Present(vec![entry("fixture:pg")]),
            StructuralIntegrity::Intact, StructuralFunction::Functional,
        ).unwrap().with_architecture(StructureArchitecture::PeptidoglycanSacculusShell).unwrap()
            .with_surface_regions(vec![StructureSurfaceRegionState::new(
                "surface:whole", StructuralIntegrity::Intact, StructuralFunction::Functional,
            ).unwrap()]).unwrap();
        unallocated[1] = pg;
        assert_eq!(
            validate_m1_structural_bundle(&profile, &unallocated, Some(&geometry), 1),
            Err(FounderProfileError::M1RegionalPgAllocationMissing),
        );
    }

    #[test]
    fn m1_structural_gate_rejects_unapproved_or_mismatched_geometry() {
        let (profile, structures, geometry) = fixture();
        let candidate = OrganismBodyGeometry::new(
            profile.id().clone(), 1, GeometryStatus::Candidate, geometry.shape(),
            geometry.surface_regions().to_vec(),
        ).unwrap();
        assert_eq!(
            validate_m1_structural_bundle(&profile, &structures, Some(&candidate), 1),
            Err(FounderProfileError::M1BodyGeometryNotApproved),
        );
        assert_eq!(
            validate_m1_structural_bundle(&profile, &structures, Some(&geometry), 2),
            Err(FounderProfileError::M1BodyGeometryProfileMismatch),
        );
    }
}

