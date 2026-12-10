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
    m1_world::{build_m1_reference_world, M1ReferenceWorldError},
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
/// and a caller-supplied material catalog.
///
/// The function constructs the finite world, attaches required provenance
/// metadata for all 721 patches (3 condition fields, 5 phase-volume fields,
/// and the present L-aspartate inventory), validates the configuration for a
/// run, and validates every material reference against the exact catalog pin.
/// It does not create a catalog entry or choose a material version.
#[allow(clippy::too_many_arguments)]
pub fn build_m1_reference_environment_configuration(
    world_id: WorldId,
    origin: WorldOrigin,
    configuration_id: ConfigurationId,
    configuration_version_id: ConfigurationVersionId,
    model_version_id: ModelVersionId,
    profile_id: ProfileId,
    material_id: MaterialDefinitionId,
    material_version: u32,
    catalog: &MaterialCatalog,
) -> Result<EnvironmentConfiguration<Vec<ConfigurationParameter<()>>>, M1EnvironmentConfigurationError> {
    let world = build_m1_reference_world(
        world_id, origin, material_id.clone(), material_version, catalog,
    ).map_err(M1EnvironmentConfigurationError::World)?;

    let provenance = |unit: &str, source: &str, rationale: &str| {
        ParameterProvenance::new(unit, source, rationale, profile_id.clone())
            .map_err(M1EnvironmentConfigurationError::Configuration)
    };

    let mut condition_metadata = Vec::with_capacity(world.patches().len() * 3);
    let mut phase_metadata = Vec::with_capacity(world.patches().len() * 5);
    let mut inventory_metadata = Vec::with_capacity(world.patches().len());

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

        inventory_metadata.push(PatchMaterialInventoryMetadata::new(
            PatchMaterialInventoryMetadataInput {
                patch_id: patch.id().clone(),
                material_id: material_id.clone(),
                material_version,
                quantity_basis: MaterialQuantityBasis::AmountOfSubstance,
                state: MaterialInventoryState::Present,
                status: ParameterStatus::Derived,
                provenance: provenance(
                    "mol",
                    "derived:BCC192-field-and-BCC193-patch-volume",
                    "Finite molar inventory derived from the approved synthetic nM field multiplied by the exact 1.0 nL geometric patch volume; hotspot concentrations remain scenario assumptions.",
                )?,
                required: true,
            },
        ).map_err(M1EnvironmentConfigurationError::Configuration)?);
    }

    let parameters = vec![ConfigurationParameter::new(
        ParameterId::new("parameter:m1-reference-profile-marker")
            .map_err(|_| M1EnvironmentConfigurationError::Configuration(ConfigurationError::EmptySource))?,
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
