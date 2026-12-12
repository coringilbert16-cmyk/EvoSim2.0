//! Complete, profile-scoped configuration metadata for the approved M1 reference world.
//!
//! All persistent identities and catalog versions are caller supplied. This
//! module never manufactures a production material catalog or selects a
//! material definition/version.

use std::fmt;

use crate::{
    configuration::{
        ConfigurationError, ConfigurationParameter, EnvironmentConfiguration,
        EnvironmentConfigurationMetadata, MaterialInventoryState,
        ParameterProvenance, ParameterStatus, PatchConditionField,
        PatchConditionMetadata, PatchMaterialInventoryMetadata,
        PatchMaterialInventoryMetadataInput, PatchPhaseVolumeField,
        PatchPhaseVolumeMetadata,
    },
    environment::WorldOrigin,
    identity::{
        ConfigurationId, ConfigurationVersionId, MaterialDefinitionId,
        ModelVersionId, ParameterId, ProfileId, SchemaVersion, WorldId,
    },
    material::MaterialCatalog,
    m1_world::{
        build_m1_reference_world_with_material_fields, m1_reference_aspartate_material_field,
        m1_reference_glucose_material_field, M1AqueousMaterialField,
        M1AqueousMaterialPatchState, M1ReferenceWorldError,
    },
    quantity::MaterialQuantityBasis,
};

/// Errors while building a fully versioned M1 environment configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum M1EnvironmentConfigurationError {
    World(M1ReferenceWorldError),
    Configuration(ConfigurationError),
}

impl fmt::Display for M1EnvironmentConfigurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for M1EnvironmentConfigurationError {}

/// Build the immutable M1 environment configuration from caller-pinned IDs
/// and a caller-supplied material catalog. The production reference wrapper
/// materializes both the approved finite L-aspartate field and the provisional
/// finite 10 nM glucose field. No uptake or replenishment is implied.
#[allow(clippy::too_many_arguments)]
pub fn build_m1_reference_environment_configuration(
    world_id: WorldId,
    origin: WorldOrigin,
    configuration_id: ConfigurationId,
    configuration_version_id: ConfigurationVersionId,
    model_version_id: ModelVersionId,
    profile_id: ProfileId,
    aspartate_material_id: MaterialDefinitionId,
    aspartate_material_version: u32,
    glucose_material_id: MaterialDefinitionId,
    glucose_material_version: u32,
    catalog: &MaterialCatalog,
) -> Result<EnvironmentConfiguration<Vec<ConfigurationParameter<()>>>, M1EnvironmentConfigurationError> {
    let aspartate = m1_reference_aspartate_material_field(
        aspartate_material_id,
        aspartate_material_version,
        origin,
        catalog,
    ).map_err(M1EnvironmentConfigurationError::World)?;
    let glucose = m1_reference_glucose_material_field(
        glucose_material_id,
        glucose_material_version,
        origin,
        catalog,
    ).map_err(M1EnvironmentConfigurationError::World)?;
    build_m1_reference_environment_configuration_with_material_fields(
        world_id,
        origin,
        configuration_id,
        configuration_version_id,
        model_version_id,
        profile_id,
        &[aspartate, glucose],
        catalog,
    )
}

/// Build a fully versioned M1 environment configuration from explicit
/// aqueous material fields. Each field declares exact identity/version,
/// per-patch present/absent/unresolved state, quantity basis and provenance.
/// No material inventory or concentration is inferred by this builder.
#[allow(clippy::too_many_arguments)]
pub fn build_m1_reference_environment_configuration_with_material_fields(
    world_id: WorldId,
    origin: WorldOrigin,
    configuration_id: ConfigurationId,
    configuration_version_id: ConfigurationVersionId,
    model_version_id: ModelVersionId,
    profile_id: ProfileId,
    fields: &[M1AqueousMaterialField],
    catalog: &MaterialCatalog,
) -> Result<EnvironmentConfiguration<Vec<ConfigurationParameter<()>>>, M1EnvironmentConfigurationError> {
    let world = build_m1_reference_world_with_material_fields(
        world_id,
        origin,
        fields,
        catalog,
    ).map_err(M1EnvironmentConfigurationError::World)?;

    let provenance = |unit: &str, source: &str, rationale: &str| {
        ParameterProvenance::new(unit, source, rationale, profile_id.clone())
            .map_err(M1EnvironmentConfigurationError::Configuration)
    };

    let mut condition_metadata = Vec::with_capacity(world.patches().len() * 3);
    let mut phase_metadata = Vec::with_capacity(world.patches().len() * 5);
    let mut inventory_metadata = Vec::with_capacity(world.patches().len() * fields.len());

    for patch in world.patches() {
        for (field, unit, source, rationale) in [
            (PatchConditionField::Temperature, "K", "approved:initial-MVS-overlay", "User-approved initial-MVS temperature of 20 °C, applied uniformly to the M1 reference world."),
            (PatchConditionField::Ph, "1", "approved:initial-MVS-overlay", "User-approved initial-MVS pH of 7.2, applied uniformly to the M1 reference world."),
            (PatchConditionField::Pressure, "Pa", "approved:initial-MVS-overlay", "User-approved initial-MVS pressure of 101.325 kPa, applied uniformly to the M1 reference world."),
        ] {
            condition_metadata.push(PatchConditionMetadata::new(
                patch.id().clone(), field, ParameterStatus::Approved,
                provenance(unit, source, rationale)?,
                true,
            ).map_err(M1EnvironmentConfigurationError::Configuration)?);
        }

        for (field, rationale) in [
            (PatchPhaseVolumeField::Aqueous, "BCC193 geometry/T0 convention: the full 1.0 nL patch capacity is aqueous."),
            (PatchPhaseVolumeField::MineralSolid, "BCC193 T0 convention: explicitly zero mineral-solid volume."),
            (PatchPhaseVolumeField::OrganicParticles, "BCC193 T0 convention: explicitly zero organic-particle volume."),
            (PatchPhaseVolumeField::OtherOccupied, "BCC193 T0 convention: explicitly zero other occupied volume."),
            (PatchPhaseVolumeField::UnoccupiedNonLiquid, "BCC193 T0 convention: explicitly zero unoccupied non-liquid volume."),
        ] {
            phase_metadata.push(PatchPhaseVolumeMetadata::new(
                patch.id().clone(), field, ParameterStatus::Derived,
                provenance("m^3", "derived:BCC193-M1-patch-geometry", rationale)?,
                true,
            ).map_err(M1EnvironmentConfigurationError::Configuration)?);
        }

        for material_field in fields {
            let assignment = material_field.assignment_at(patch.coordinate()).ok_or_else(|| {
                M1EnvironmentConfigurationError::World(
                    M1ReferenceWorldError::InvalidMaterialField(
                        material_field.material_id().as_str().to_owned(),
                    ),
                )
            })?;
            let (state, status) = match assignment.state() {
                M1AqueousMaterialPatchState::Present(_) => (
                    MaterialInventoryState::Present,
                    material_field.status(),
                ),
                M1AqueousMaterialPatchState::ExplicitlyAbsent => (
                    MaterialInventoryState::ExplicitlyAbsent,
                    material_field.status(),
                ),
                M1AqueousMaterialPatchState::Unresolved => (
                    MaterialInventoryState::Unresolved,
                    ParameterStatus::Unresolved,
                ),
            };
            let unit = match material_field.quantity_basis() {
                MaterialQuantityBasis::AmountOfSubstance => "mol",
                MaterialQuantityBasis::Mass => "kg",
                MaterialQuantityBasis::Count => "count",
            };
            inventory_metadata.push(PatchMaterialInventoryMetadata::new(
                PatchMaterialInventoryMetadataInput {
                    patch_id: patch.id().clone(),
                    material_id: material_field.material_id().clone(),
                    material_version: material_field.material_version(),
                    quantity_basis: material_field.quantity_basis(),
                    source_class: material_field.source_class(),
                    state,
                    status,
                    provenance: provenance(
                        unit,
                        material_field.source_reference(),
                        material_field.rationale(),
                    )?,
                    required: material_field.is_required(),
                },
            ).map_err(M1EnvironmentConfigurationError::Configuration)?);
        }
    }

    let parameters = vec![ConfigurationParameter::new(
        ParameterId::new("parameter:m1-reference-profile-marker")
            .expect("static M1 parameter ID is non-empty"),
        ParameterStatus::Approved,
        Some(()),
        provenance(
            "1",
            "approved:M1-reference-profile",
            "Explicit marker identifying the M1 reference environment profile; substantive initial conditions and patch allocations are retained in the world and per-patch metadata.",
        )?,
        true,
    ).map_err(M1EnvironmentConfigurationError::Configuration)?];

    let metadata = EnvironmentConfigurationMetadata::new(
        configuration_id,
        configuration_version_id,
        model_version_id,
        catalog.version_id().clone(),
        SchemaVersion::new(crate::ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION),
        profile_id,
    ).map_err(M1EnvironmentConfigurationError::Configuration)?;

    let configuration = EnvironmentConfiguration::new(metadata, parameters, world)
        .with_patch_condition_metadata(condition_metadata)
        .with_patch_phase_volume_metadata(phase_metadata)
        .with_patch_material_inventory_metadata(inventory_metadata);

    configuration.validate_for_run()
        .map_err(M1EnvironmentConfigurationError::Configuration)?;
    configuration.validate_against_catalog(catalog)
        .map_err(M1EnvironmentConfigurationError::Configuration)?;

    Ok(configuration)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        configuration::MaterialSourceClass,
        environment::PatchCoordinate,
        identity::{CatalogVersionId, RunId},
        material::{ChemicalComposition, MaterialComposition, MaterialDefinition},
        m1_world::M1AqueousMaterialPatchAssignment,
        quantity::{AmountOfSubstanceMol, MaterialQuantity},
    };

    fn fixture_catalog() -> (MaterialCatalog, MaterialDefinitionId, MaterialDefinitionId) {
        let aspartate_id = MaterialDefinitionId::new("fixture:m1-aspartate").unwrap();
        let aspartate = MaterialDefinition::new(aspartate_id.clone(), 3, "L-aspartate")
            .unwrap()
            .with_composition(MaterialComposition::ChemicallyDefined(
                ChemicalComposition::new("CHEBI:29991", None).unwrap(),
            ));
        let glucose_id = MaterialDefinitionId::new("fixture:m1-glucose").unwrap();
        let glucose = MaterialDefinition::new(glucose_id.clone(), 4, "D-glucose")
            .unwrap()
            .with_composition(MaterialComposition::ChemicallyDefined(
                ChemicalComposition::new("CHEBI:4167", None).unwrap(),
            ));
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("fixture:m1-catalog-v7").unwrap(),
            vec![aspartate, glucose],
            vec![],
        ).unwrap();
        (catalog, aspartate_id, glucose_id)
    }

    #[test]
    fn builds_complete_721_patch_configuration_and_run_pins() {
        let (catalog, aspartate_id, glucose_id) = fixture_catalog();
        let configuration = build_m1_reference_environment_configuration(
            WorldId::new("world:m1-config-test").unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
            ConfigurationId::new("environment:m1-reference").unwrap(),
            ConfigurationVersionId::new("environment:m1-reference:v1").unwrap(),
            ModelVersionId::new("model:m1-reference:v1").unwrap(),
            ProfileId::new("profile:m1-reference").unwrap(),
            aspartate_id,
            3,
            glucose_id,
            4,
            &catalog,
        ).unwrap();

        assert_eq!(configuration.initial_world().patches().len(), 721);
        assert_eq!(configuration.patch_condition_metadata().len(), 721 * 3);
        assert_eq!(configuration.patch_phase_volume_metadata().len(), 721 * 5);
        assert_eq!(configuration.patch_material_inventory_metadata().len(), 721 * 2);
        assert!(configuration.initial_world().patches().iter()
            .all(|patch| patch.material_inventories().len() == 2));
        assert_eq!(configuration.catalog_version_id(), catalog.version_id());
        configuration.validate_for_run().unwrap();
        configuration.validate_against_catalog(&catalog).unwrap();

        let run = crate::configuration::RunConfiguration::new(
            RunId::new("run:m1-config-test").unwrap(),
            17,
            &configuration,
        ).unwrap();
        assert_eq!(run.catalog_version_id(), catalog.version_id());
        assert_eq!(run.configuration_version_id(), configuration.version_id());
    }

    #[test]
    fn rejects_catalog_version_mismatch_without_fallback() {
        let (catalog, aspartate_id, glucose_id) = fixture_catalog();
        let configuration = build_m1_reference_environment_configuration(
            WorldId::new("world:m1-config-test").unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
            ConfigurationId::new("environment:m1-reference").unwrap(),
            ConfigurationVersionId::new("environment:m1-reference:v1").unwrap(),
            ModelVersionId::new("model:m1-reference:v1").unwrap(),
            ProfileId::new("profile:m1-reference").unwrap(),
            aspartate_id,
            3,
            glucose_id,
            4,
            &catalog,
        ).unwrap();
        let other_catalog = MaterialCatalog::new(
            CatalogVersionId::new("fixture:m1-catalog-v8").unwrap(),
            catalog.definitions().to_vec(),
            vec![],
        ).unwrap();
        assert!(configuration.validate_against_catalog(&other_catalog).is_err());
    }
    #[test]
    fn builds_m1_configuration_from_canonical_reference_catalog() {
        let catalog = crate::m1_catalog::build_m1_reference_material_catalog(
            CatalogVersionId::new("test:m1-reference-catalog-v1").unwrap(),
        ).unwrap();
        let material_id = MaterialDefinitionId::new("material:chebi-29991-l-aspartate").unwrap();
        let glucose_id = MaterialDefinitionId::new("material:glucose").unwrap();

        let configuration = build_m1_reference_environment_configuration(
            WorldId::new("world:m1-production-catalog-test").unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
            ConfigurationId::new("environment:m1-reference-catalog-test").unwrap(),
            ConfigurationVersionId::new("environment:m1-reference-catalog-test:v1").unwrap(),
            ModelVersionId::new("model:m1-reference:v1").unwrap(),
            ProfileId::new("profile:m1-reference").unwrap(),
            material_id,
            1,
            glucose_id.clone(),
            1,
            &catalog,
        ).unwrap();

        assert_eq!(configuration.initial_world().patches().len(), 721);
        assert_eq!(configuration.catalog_version_id(), catalog.version_id());
        assert_eq!(configuration.patch_material_inventory_metadata().len(), 721 * 2);
        let glucose_total = configuration.initial_world().patches().iter().map(|patch| {
            let entry = patch.material_inventories().iter()
                .find(|entry| entry.material_id() == &glucose_id)
                .expect("every M1 patch has the finite glucose source entry");
            let MaterialQuantity::Amount(amount) = entry.quantity() else {
                panic!("environmental glucose must use molar amount");
            };
            assert_eq!(entry.material_version(), 1);
            assert!((amount.value() - 1.0e-17).abs() < 1.0e-30);
            amount.value()
        }).sum::<f64>();
        assert!((glucose_total - 7.21e-15).abs() < 1.0e-27);
        configuration.validate_for_run().unwrap();
        configuration.validate_against_catalog(&catalog).unwrap();
        let run = crate::configuration::RunConfiguration::new(
            RunId::new("run:m1-production-catalog-test").unwrap(),
            1,
            &configuration,
        ).unwrap();
        assert_eq!(run.catalog_version_id(), catalog.version_id());
    }

    #[test]
    fn supports_multiple_aqueous_material_fields_and_explicit_absence() {
        let catalog = crate::m1_catalog::build_m1_reference_material_catalog(
            CatalogVersionId::new("test:m1-multifield-catalog-v1").unwrap(),
        ).unwrap();
        let origin = WorldOrigin::new(0.0, 0.0).unwrap();
        let aspartate_id = MaterialDefinitionId::new("material:chebi-29991-l-aspartate").unwrap();
        let aspartate = m1_reference_aspartate_material_field(
            aspartate_id,
            1,
            origin,
            &catalog,
        ).unwrap();

        // Synthetic ATP fixture: present in one patch, explicitly absent in
        // every other patch. This tests field plumbing, not a production stock.
        let atp_id = MaterialDefinitionId::new("material:chebi-30616-atp").unwrap();
        let atp_assignments = crate::m1_initial_field::m1_reference_aspartate_initial_field()
            .into_iter()
            .map(|entry| {
                if entry.coordinate() == PatchCoordinate::new(0, 0) {
                    M1AqueousMaterialPatchAssignment::present(
                        entry.coordinate(),
                        MaterialQuantity::Amount(
                            AmountOfSubstanceMol::new(1.0e-18).unwrap(),
                        ),
                    )
                } else {
                    M1AqueousMaterialPatchAssignment::explicitly_absent(entry.coordinate())
                }
            })
            .collect();
        let atp = M1AqueousMaterialField::new(
            atp_id.clone(),
            1,
            MaterialQuantityBasis::AmountOfSubstance,
            MaterialSourceClass::EnvironmentalStock,
            "test:synthetic-atp-field",
            "Synthetic test-only ATP inventory used to verify multiple material fields and explicit absence.",
            ParameterStatus::Derived,
            false,
            atp_assignments,
        ).unwrap();

        assert_eq!(atp.source_class(), MaterialSourceClass::EnvironmentalStock);

        let configuration = build_m1_reference_environment_configuration_with_material_fields(
            WorldId::new("world:m1-multifield-test").unwrap(),
            origin,
            ConfigurationId::new("environment:m1-multifield-test").unwrap(),
            ConfigurationVersionId::new("environment:m1-multifield-test:v1").unwrap(),
            ModelVersionId::new("model:m1-reference:v1").unwrap(),
            ProfileId::new("profile:m1-reference").unwrap(),
            &[aspartate, atp],
            &catalog,
        ).unwrap();

        assert_eq!(configuration.patch_material_inventory_metadata().len(), 721 * 2);
        let atp_present = configuration.patch_material_inventory_metadata().iter()
            .filter(|entry| entry.material_id() == &atp_id && entry.state() == MaterialInventoryState::Present)
            .count();
        let atp_absent = configuration.patch_material_inventory_metadata().iter()
            .filter(|entry| entry.material_id() == &atp_id && entry.state() == MaterialInventoryState::ExplicitlyAbsent)
            .count();
        assert_eq!(atp_present, 1);
        assert_eq!(atp_absent, 720);

        let world = configuration.initial_world();
        let populated_patch = world.patches().iter()
            .find(|patch| patch.coordinate() == PatchCoordinate::new(0, 0))
            .unwrap();
        let absent_patch = world.patches().iter()
            .find(|patch| patch.coordinate() == PatchCoordinate::new(1, 0))
            .unwrap();
        assert_eq!(populated_patch.material_inventories().len(), 2);
        assert_eq!(absent_patch.material_inventories().len(), 1);
        configuration.validate_for_run().unwrap();
        configuration.validate_against_catalog(&catalog).unwrap();
    }

    #[test]
    fn unresolved_source_is_not_zero_or_absence_and_required_unresolved_blocks_run() {
        let catalog = crate::m1_catalog::build_m1_reference_material_catalog(
            CatalogVersionId::new("test:m1-unresolved-catalog-v1").unwrap(),
        ).unwrap();
        let origin = WorldOrigin::new(0.0, 0.0).unwrap();
        let aspartate_id = MaterialDefinitionId::new("material:chebi-29991-l-aspartate").unwrap();
        let aspartate = m1_reference_aspartate_material_field(
            aspartate_id,
            1,
            origin,
            &catalog,
        ).unwrap();
        let atp_id = MaterialDefinitionId::new("material:chebi-30616-atp").unwrap();
        let unresolved_assignments: Vec<_> = crate::m1_initial_field::m1_reference_aspartate_initial_field()
            .into_iter()
            .map(|entry| M1AqueousMaterialPatchAssignment::unresolved(entry.coordinate()))
            .collect();
        let optional_unresolved = M1AqueousMaterialField::new(
            atp_id.clone(),
            1,
            MaterialQuantityBasis::AmountOfSubstance,
            MaterialSourceClass::Unresolved,
            "unresolved:production-atp-source",
            "ATP source quantity is not established in this test fixture.",
            ParameterStatus::Derived,
            false,
            unresolved_assignments.clone(),
        ).unwrap();

        assert_eq!(optional_unresolved.source_class(), MaterialSourceClass::Unresolved);

        let configuration = build_m1_reference_environment_configuration_with_material_fields(
            WorldId::new("world:m1-unresolved-optional-test").unwrap(),
            origin,
            ConfigurationId::new("environment:m1-unresolved-optional-test").unwrap(),
            ConfigurationVersionId::new("environment:m1-unresolved-optional-test:v1").unwrap(),
            ModelVersionId::new("model:m1-reference:v1").unwrap(),
            ProfileId::new("profile:m1-reference").unwrap(),
            &[aspartate.clone(), optional_unresolved],
            &catalog,
        ).unwrap();

        let unresolved_metadata = configuration.patch_material_inventory_metadata().iter()
            .filter(|entry| entry.material_id() == &atp_id && entry.state() == MaterialInventoryState::Unresolved)
            .count();
        assert_eq!(unresolved_metadata, 721);
        assert!(configuration.initial_world().patches().iter()
            .all(|patch| patch.material_inventories().len() == 1));

        let required_unresolved = M1AqueousMaterialField::new(
            atp_id,
            1,
            MaterialQuantityBasis::AmountOfSubstance,
            MaterialSourceClass::Unresolved,
            "unresolved:required-production-atp-source",
            "Required ATP source quantity remains unresolved and must block run configuration.",
            ParameterStatus::Derived,
            true,
            unresolved_assignments,
        ).unwrap();
        assert!(build_m1_reference_environment_configuration_with_material_fields(
            WorldId::new("world:m1-unresolved-required-test").unwrap(),
            origin,
            ConfigurationId::new("environment:m1-unresolved-required-test").unwrap(),
            ConfigurationVersionId::new("environment:m1-unresolved-required-test:v1").unwrap(),
            ModelVersionId::new("model:m1-reference:v1").unwrap(),
            ProfileId::new("profile:m1-reference").unwrap(),
            &[aspartate, required_unresolved],
            &catalog,
        ).is_err());
    }

}
