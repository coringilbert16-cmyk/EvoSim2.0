//! Production construction of the first M1 finite reference environment.
//!
//! The approved synthetic L-aspartate field is materialized as exact-version,
//! finite patch inventories. Construction applies the approved initial-MVS
//! temperature, pH and pressure uniformly, and enforcing the approved closed
//! finite-world boundary. World identity and catalog-resolved chemical
//! identity/version remain explicit; no catalog or material-version default
//! is selected here.
//!
//! This creates environmental source stock only. It does not initialize a
//! founder, authorize uptake, infer kinetics, or execute D6 chemistry.

use std::fmt;

use crate::{
    d4_source::D4AqueousSourceError,
    environment::{
        BoundaryCondition, EnvironmentalConditions, Patch,
        PatchMaterialPhase, PatchPhaseVolumes, PhaseMaterialInventoryEntry,
        World, WorldGeometry, WorldOrigin,
    },
    identity::{MaterialDefinitionId, PatchId, WorldId},
    m1_initial_field::{
        m1_reference_aspartate_initial_field, M1_REFERENCE_WORLD_PATCH_COUNT,
    },
    material::{
        MaterialCatalog, MaterialComposition, MaterialDefinitionError,
        MaterialInventoryEntry,
    },
    quantity::{MaterialQuantity, PhValue, PressurePascal, TemperatureKelvin, VolumeCubicMetre},
};

/// Exact ChEBI identity required for the L-aspartate field material.
pub const M1_ASPARTATE_CHEMICAL_IDENTITY: &str = "CHEBI:29991";

/// Approved initial-MVS conditions applied to every patch in the M1 world.
/// Canonical values: 293.15 K, pH 7.2, and 101325 Pa.
pub fn m1_initial_environmental_conditions() -> EnvironmentalConditions {
    EnvironmentalConditions::new(
        TemperatureKelvin::from_celsius(20.0).expect("20 °C is a valid temperature"),
        PhValue::new(7.2).expect("pH 7.2 is finite"),
        Some(PressurePascal::new(101_325.0).expect("101.325 kPa is a valid pressure")),
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum M1ReferenceWorldError {
    ZeroMaterialVersion,
    UnknownMaterialDefinition {
        material_id: String,
        material_version: u32,
    },
    MaterialChemicalIdentityMismatch {
        material_id: String,
        material_version: u32,
        actual_identity: Option<String>,
    },
    InvalidPatchIdentity(String),
    InvalidInventory(String),
    InvalidInventoryConversion(D4AqueousSourceError),
    InvalidPhaseAllocation(String),
    InvalidPhaseVolumes(String),
    InvalidWorld(String),
}

impl fmt::Display for M1ReferenceWorldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for M1ReferenceWorldError {}

/// Build the approved 721-patch, one-layer M1 reference world.
///
/// Applies the approved initial-MVS conditions (20 °C, pH 7.2, 101.325 kPa)
/// uniformly to every patch. The approved `Closed` boundary is enforced by
/// this constructor. The exact material ID and version must resolve in the
/// supplied immutable catalog and
/// its chemically defined identity must contain the exact CHEBI:29991 accession.
/// Additional formula/charge descriptors are retained and accepted; no
/// latest-version fallback occurs.
///
/// Each patch receives:
/// - one finite L-aspartate molar inventory derived from its approved nM field;
/// - an exact-version aqueous phase allocation matching that inventory;
/// - a resolved T0 phase-volume ledger with the full 1.0 nL patch capacity
///   aqueous and zero mineral, organic-particle, other-occupied, and
///   unoccupied-non-liquid volume.
pub fn build_m1_reference_world(
    world_id: WorldId,
    origin: WorldOrigin,
    aspartate_material_id: MaterialDefinitionId,
    aspartate_material_version: u32,
    material_catalog: &MaterialCatalog,
) -> Result<World, M1ReferenceWorldError> {
    if aspartate_material_version == 0 {
        return Err(M1ReferenceWorldError::ZeroMaterialVersion);
    }

    let definition = material_catalog
        .resolve_definition(&aspartate_material_id, aspartate_material_version)
        .ok_or_else(|| M1ReferenceWorldError::UnknownMaterialDefinition {
            material_id: aspartate_material_id.as_str().to_owned(),
            material_version: aspartate_material_version,
        })?;

    let chemical_identity = match definition.composition() {
        Some(MaterialComposition::ChemicallyDefined(composition)) => {
            Some(composition.identity().to_owned())
        }
        Some(MaterialComposition::Heterogeneous(_)) => Some("heterogeneous composition".into()),
        None => None,
    };
    if !chemical_identity.as_deref().is_some_and(|identity| {
        identity
            .split(|character: char| {
                !character.is_ascii_alphanumeric() && character != ':' && character != '-'
            })
            .any(|token| token.eq_ignore_ascii_case(M1_ASPARTATE_CHEMICAL_IDENTITY))
    }) {
        return Err(M1ReferenceWorldError::MaterialChemicalIdentityMismatch {
            material_id: aspartate_material_id.as_str().to_owned(),
            material_version: aspartate_material_version,
            actual_identity: chemical_identity,
        });
    }

    let geometry = WorldGeometry::m1_reference(origin)
        .map_err(|error| M1ReferenceWorldError::InvalidWorld(error.to_string()))?;
    let patch_volume = geometry.patch_volume();
    let zero_volume = VolumeCubicMetre::new(0.0)
        .map_err(|error| M1ReferenceWorldError::InvalidPhaseVolumes(error.to_string()))?;
    let phase_volumes = PatchPhaseVolumes::new(
        patch_volume,
        zero_volume,
        zero_volume,
        zero_volume,
        Some(zero_volume),
    )
    .map_err(|error| M1ReferenceWorldError::InvalidPhaseVolumes(error.to_string()))?;

    let assignments = m1_reference_aspartate_initial_field();
    if assignments.len() != M1_REFERENCE_WORLD_PATCH_COUNT {
        return Err(M1ReferenceWorldError::InvalidWorld(format!(
            "approved field contains {} assignments; expected {}",
            assignments.len(),
            M1_REFERENCE_WORLD_PATCH_COUNT,
        )));
    }

    let mut patches = Vec::with_capacity(assignments.len());
    for assignment in assignments {
        let coordinate = assignment.coordinate();
        let amount = assignment
            .molar_inventory(patch_volume)
            .map_err(|error: D4AqueousSourceError| {
                M1ReferenceWorldError::InvalidInventoryConversion(error)
            })?;
        let quantity = MaterialQuantity::Amount(amount);

        let aggregate_inventory = MaterialInventoryEntry::new(
            aspartate_material_id.clone(),
            aspartate_material_version,
            quantity,
        )
        .map_err(|error: MaterialDefinitionError| {
            M1ReferenceWorldError::InvalidInventory(error.to_string())
        })?;

        let phase_inventory = PhaseMaterialInventoryEntry::new(
            aspartate_material_id.clone(),
            aspartate_material_version,
            PatchMaterialPhase::Aqueous,
            quantity,
        )
        .map_err(|error| M1ReferenceWorldError::InvalidPhaseAllocation(error.to_string()))?;

        let patch_id = PatchId::new(format!(
            "patch:m1-reference:q{}:r{}",
            coordinate.q(),
            coordinate.r(),
        ))
        .map_err(|error| M1ReferenceWorldError::InvalidPatchIdentity(error.to_string()))?;

        let patch = Patch::new(
            patch_id,
            coordinate,
            vec![aggregate_inventory],
            m1_initial_environmental_conditions(),
        )
        .map_err(|error| M1ReferenceWorldError::InvalidWorld(error.to_string()))?
        .with_phase_volumes(phase_volumes)
        .with_phase_material_inventories(vec![phase_inventory])
        .map_err(|error| M1ReferenceWorldError::InvalidPhaseAllocation(error.to_string()))?;

        patches.push(patch);
    }

    World::new(world_id, geometry, BoundaryCondition::Closed, patches)
        .map_err(|error| M1ReferenceWorldError::InvalidWorld(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        environment::PatchMaterialPhase,
        identity::CatalogVersionId,
        material::{ChemicalComposition, MaterialDefinition},
        quantity::AmountOfSubstanceMol,
    };

    fn catalog_with_aspartate(identity: &str) -> (MaterialCatalog, MaterialDefinitionId) {
        let id = MaterialDefinitionId::new("material:chebi-29991-l-aspartate").unwrap();
        let definition = MaterialDefinition::new(id.clone(), 1, "L-aspartate")
            .unwrap()
            .with_composition(MaterialComposition::ChemicallyDefined(
                ChemicalComposition::new(identity, None).unwrap(),
            ));
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:m1-world-test").unwrap(),
            vec![definition],
            vec![],
        )
        .unwrap();
        (catalog, id)
    }

    fn build(catalog: &MaterialCatalog, id: MaterialDefinitionId, version: u32) -> Result<World, M1ReferenceWorldError> {
        build_m1_reference_world(
            WorldId::new("world:m1-reference-test").unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
            id,
            version,
            catalog,
        )
    }

    #[test]
    fn applies_approved_closed_finite_world_boundary() {
        let (catalog, id) = catalog_with_aspartate(M1_ASPARTATE_CHEMICAL_IDENTITY);
        let world = build(&catalog, id, 1).unwrap();
        assert_eq!(world.boundary(), &BoundaryCondition::Closed);
    }

    #[test]
    fn applies_approved_initial_mvs_conditions_to_every_patch() {
        let (catalog, id) = catalog_with_aspartate(M1_ASPARTATE_CHEMICAL_IDENTITY);
        let world = build(&catalog, id, 1).unwrap();
        for patch in world.patches() {
            let conditions = patch.conditions();
            assert!((conditions.temperature().as_celsius() - 20.0).abs() < 1.0e-12);
            assert!((conditions.ph().value() - 7.2).abs() < 1.0e-12);
            assert_eq!(conditions.pressure().unwrap().value(), 101_325.0);
        }
    }

    #[test]
    fn materializes_all_721_patches_with_geometry_and_t0_phase_volume() {
        let (catalog, id) = catalog_with_aspartate(M1_ASPARTATE_CHEMICAL_IDENTITY);
        let world = build(&catalog, id, 1).unwrap();

        assert_eq!(world.patches().len(), M1_REFERENCE_WORLD_PATCH_COUNT);
        assert!((world.geometry().patch_area().value() - 1.0e-8).abs() < 1.0e-22);
        assert!((world.geometry().patch_volume().value() - 1.0e-12).abs() < 1.0e-26);

        for patch in world.patches() {
            let phases = patch.phase_volumes().unwrap();
            assert!((phases.aqueous().value() - 1.0e-12).abs() < 1.0e-26);
            assert_eq!(phases.mineral_solid().value(), 0.0);
            assert_eq!(phases.organic_particles().value(), 0.0);
            assert_eq!(phases.other_occupied().value(), 0.0);
            assert_eq!(phases.unoccupied_non_liquid().unwrap().value(), 0.0);

            let allocations = patch.phase_material_inventories().unwrap();
            assert_eq!(allocations.len(), 1);
            assert_eq!(allocations[0].phase(), PatchMaterialPhase::Aqueous);
            assert_eq!(allocations[0].material_version(), 1);
            let MaterialQuantity::Amount(phase_amount) = allocations[0].quantity() else {
                panic!("aqueous aspartate allocation must use molar amount");
            };
            let MaterialQuantity::Amount(aggregate_amount) = patch.material_inventories()[0].quantity() else {
                panic!("aggregate aspartate inventory must use molar amount");
            };
            assert_eq!(phase_amount.value(), aggregate_amount.value());
        }
    }

    #[test]
    fn materialized_world_preserves_approved_finite_aspartate_field() {
        let (catalog, id) = catalog_with_aspartate(M1_ASPARTATE_CHEMICAL_IDENTITY);
        let world = build(&catalog, id, 1).unwrap();
        let mut background_count = 0usize;
        let mut hotspot_count = 0usize;
        let mut total_moles = 0.0_f64;

        for patch in world.patches() {
            let inventory = &patch.material_inventories()[0];
            assert_eq!(inventory.material_version(), 1);
            let MaterialQuantity::Amount(amount) = inventory.quantity() else {
                panic!("M1 aspartate stock must use molar amount");
            };
            total_moles += amount.value();
            if (amount.value() - 2.0e-18).abs() < 1.0e-30 {
                background_count += 1;
            } else if (amount.value() - 1.5e-17).abs() < 1.0e-29 {
                hotspot_count += 1;
            } else {
                panic!("unexpected patch stock: {}", amount.value());
            }
        }

        assert_eq!(background_count, 663);
        assert_eq!(hotspot_count, 58);
        assert!((total_moles - 2.196e-15).abs() < 1.0e-27);
    }

    #[test]
    fn material_version_must_resolve_exactly_without_latest_fallback() {
        let (catalog, id) = catalog_with_aspartate(M1_ASPARTATE_CHEMICAL_IDENTITY);
        assert!(matches!(
            build(&catalog, id, 2),
            Err(M1ReferenceWorldError::UnknownMaterialDefinition {
                material_version: 2,
                ..
            })
        ));
    }

    #[test]
    fn catalog_definition_must_prove_the_exact_l_aspartate_chemical_identity() {
        let (catalog, id) = catalog_with_aspartate("CHEBI:29990");
        assert!(matches!(
            build(&catalog, id, 1),
            Err(M1ReferenceWorldError::MaterialChemicalIdentityMismatch { .. })
        ));
    }

    #[test]
    fn material_version_zero_is_rejected_before_catalog_resolution() {
        let (catalog, id) = catalog_with_aspartate(M1_ASPARTATE_CHEMICAL_IDENTITY);
        assert_eq!(
            build(&catalog, id, 0).unwrap_err(),
            M1ReferenceWorldError::ZeroMaterialVersion
        );
    }

    #[test]
    fn total_inventory_is_an_absolute_finite_amount_not_a_concentration() {
        let (catalog, id) = catalog_with_aspartate(M1_ASPARTATE_CHEMICAL_IDENTITY);
        let world = build(&catalog, id, 1).unwrap();
        let total = world.patches().iter().map(|patch| {
            let MaterialQuantity::Amount(amount) = patch.material_inventories()[0].quantity() else {
                unreachable!()
            };
            AmountOfSubstanceMol::new(amount.value()).unwrap()
        }).map(|amount| amount.value()).sum::<f64>();
        assert!((total - 2.196e-15).abs() < 1.0e-27);
    }
}
