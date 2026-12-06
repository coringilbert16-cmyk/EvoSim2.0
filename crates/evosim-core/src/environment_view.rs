//! Read-only projection of authoritative world state for presentation adapters.
//!
//! This module deliberately contains no renderer, chemistry, unit conversion,
//! availability inference, or state mutation. Values remain in their canonical
//! SI units and material quantities retain their explicit basis.

use crate::{
    environment::{PatchMaterialPhase, PatchPhaseVolumes, World},
    identity::SnapshotId,
    material::MaterialCatalog,
    quantity::MaterialQuantity,
};

pub const ENVIRONMENT_VIEW_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewEvidence {
    Known,
    ExplicitlyAbsent,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewValue {
    pub value: Option<f64>,
    pub unit: &'static str,
    pub evidence: ViewEvidence,
}

impl ViewValue {
    fn known(value: f64, unit: &'static str) -> Self {
        Self { value: Some(value), unit, evidence: ViewEvidence::Known }
    }

    fn absent(unit: &'static str) -> Self {
        Self { value: None, unit, evidence: ViewEvidence::ExplicitlyAbsent }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ViewQuantity {
    AmountMol(f64),
    MassKg(f64),
    Count(u64),
}

impl ViewQuantity {
    pub fn from_quantity(quantity: MaterialQuantity) -> Self {
        match quantity {
            MaterialQuantity::Amount(value) => Self::AmountMol(value.value()),
            MaterialQuantity::Mass(value) => Self::MassKg(value.value()),
            MaterialQuantity::Count(value) => Self::Count(value),
        }
    }

    pub const fn value(self) -> f64 {
        match self {
            Self::AmountMol(value) | Self::MassKg(value) => value,
            Self::Count(value) => value as f64,
        }
    }

    pub const fn unit(self) -> &'static str {
        match self {
            Self::AmountMol(_) => "mol",
            Self::MassKg(_) => "kg",
            Self::Count(_) => "count",
        }
    }

    pub const fn basis(self) -> &'static str {
        match self {
            Self::AmountMol(_) => "amount-of-substance",
            Self::MassKg(_) => "mass",
            Self::Count(_) => "count",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewPhase {
    Aqueous,
    MineralSolid,
    OrganicParticles,
    OtherOccupied,
}

impl From<PatchMaterialPhase> for ViewPhase {
    fn from(value: PatchMaterialPhase) -> Self {
        match value {
            PatchMaterialPhase::Aqueous => Self::Aqueous,
            PatchMaterialPhase::MineralSolid => Self::MineralSolid,
            PatchMaterialPhase::OrganicParticles => Self::OrganicParticles,
            PatchMaterialPhase::OtherOccupied => Self::OtherOccupied,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewPhaseAllocation {
    pub phase: ViewPhase,
    pub quantity: ViewQuantity,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViewMaterialInventory {
    pub material_id: String,
    pub material_version: u32,
    /// Present only when this exact ID/version resolves in the supplied catalog.
    pub display_name: Option<String>,
    pub quantity: ViewQuantity,
    /// None means the authoritative patch has no phase-partition ledger.
    /// Some(empty) is retained as an explicit empty ledger.
    pub phase_allocations: Option<Vec<ViewPhaseAllocation>>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewPhaseVolumes {
    pub aqueous_cubic_metres: f64,
    pub mineral_solid_cubic_metres: f64,
    pub organic_particles_cubic_metres: f64,
    pub other_occupied_cubic_metres: f64,
    /// None means this space category was not separately represented.
    pub unoccupied_non_liquid_cubic_metres: Option<f64>,
}

impl From<&PatchPhaseVolumes> for ViewPhaseVolumes {
    fn from(value: &PatchPhaseVolumes) -> Self {
        Self {
            aqueous_cubic_metres: value.aqueous().value(),
            mineral_solid_cubic_metres: value.mineral_solid().value(),
            organic_particles_cubic_metres: value.organic_particles().value(),
            other_occupied_cubic_metres: value.other_occupied().value(),
            unoccupied_non_liquid_cubic_metres: value.unoccupied_non_liquid().map(|volume| volume.value()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewConditions {
    pub temperature_kelvin: ViewValue,
    pub ph: ViewValue,
    pub pressure_pascal: ViewValue,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViewPatch {
    pub patch_id: String,
    pub q: i32,
    pub r: i32,
    pub conditions: ViewConditions,
    pub phase_volumes: Option<ViewPhaseVolumes>,
    pub materials: Vec<ViewMaterialInventory>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnvironmentViewSnapshot {
    pub schema_version: u32,
    pub world_id: String,
    pub revision: String,
    pub center_distance_metres: f64,
    pub effective_depth_metres: f64,
    pub patch_area_square_metres: f64,
    pub patch_volume_cubic_metres: f64,
    pub patches: Vec<ViewPatch>,
}

impl EnvironmentViewSnapshot {
    /// Project one immutable world/revision pair. The optional material catalog
    /// is used only for exact ID/version display-name resolution.
    pub fn from_world(
        world: &World,
        revision: &SnapshotId,
        catalog: Option<&MaterialCatalog>,
    ) -> Self {
        let geometry = world.geometry();
        let patches = world.patches().iter().map(|patch| {
            let conditions = patch.conditions();
            let materials = patch.material_inventories().iter().map(|entry| {
                let display_name = catalog
                    .and_then(|catalog| catalog.resolve_definition(entry.material_id(), entry.material_version()))
                    .map(|definition| definition.display_name().to_owned());
                let phase_allocations = patch.phase_material_inventories().map(|allocations| {
                    allocations.iter()
                        .filter(|allocation| allocation.material_id() == entry.material_id()
                            && allocation.material_version() == entry.material_version())
                        .map(|allocation| ViewPhaseAllocation {
                            phase: allocation.phase().into(),
                            quantity: ViewQuantity::from_quantity(allocation.quantity()),
                        })
                        .collect()
                });
                ViewMaterialInventory {
                    material_id: entry.material_id().as_str().to_owned(),
                    material_version: entry.material_version(),
                    display_name,
                    quantity: ViewQuantity::from_quantity(entry.quantity()),
                    phase_allocations,
                }
            }).collect();
            ViewPatch {
                patch_id: patch.id().as_str().to_owned(),
                q: patch.coordinate().q(),
                r: patch.coordinate().r(),
                conditions: ViewConditions {
                    temperature_kelvin: ViewValue::known(conditions.temperature().value(), "K"),
                    ph: ViewValue::known(conditions.ph().value(), "1"),
                    pressure_pascal: conditions.pressure()
                        .map(|value| ViewValue::known(value.value(), "Pa"))
                        .unwrap_or_else(|| ViewValue::absent("Pa")),
                },
                phase_volumes: patch.phase_volumes().map(ViewPhaseVolumes::from),
                materials,
            }
        }).collect();

        Self {
            schema_version: ENVIRONMENT_VIEW_SCHEMA_VERSION,
            world_id: world.id().as_str().to_owned(),
            revision: revision.as_str().to_owned(),
            center_distance_metres: geometry.center_distance().value(),
            effective_depth_metres: geometry.effective_depth().value(),
            patch_area_square_metres: geometry.patch_area().value(),
            patch_volume_cubic_metres: geometry.patch_volume().value(),
            patches,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        environment::{BoundaryCondition, EnvironmentalConditions, Patch, PatchCoordinate, PatchMaterialPhase, WorldGeometry, WorldOrigin},
        identity::{MaterialDefinitionId, PatchId, WorldId},
        material::{MaterialCatalog, MaterialDefinition, MaterialInventoryEntry},
        quantity::{AmountOfSubstanceMol, LengthMetre, MaterialQuantity, PhValue, PressurePascal, TemperatureKelvin},
    };

    #[test]
    fn projection_preserves_geometry_revision_inventory_basis_and_optional_evidence() {
        let material_id = MaterialDefinitionId::new("material:glucose").unwrap();
        let material = MaterialInventoryEntry::new(
            material_id.clone(), 2,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap()),
        ).unwrap();
        let patch = Patch::new(
            PatchId::new("patch:center").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![material],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(298.15).unwrap(),
                PhValue::new(7.0).unwrap(),
                None,
            ),
        ).unwrap();
        let world = World::new(
            WorldId::new("world:test").unwrap(),
            WorldGeometry::new(
                LengthMetre::new(0.01).unwrap(),
                LengthMetre::new(0.002).unwrap(),
                WorldOrigin::new(0.0, 0.0).unwrap(),
            ).unwrap(),
            BoundaryCondition::Closed,
            vec![patch],
        ).unwrap();
        let catalog = MaterialCatalog::new(
            crate::identity::CatalogVersionId::new("catalog:test").unwrap(),
            vec![MaterialDefinition::new(material_id, 2, "Glucose").unwrap()],
            Vec::new(),
        ).unwrap();
        let revision = SnapshotId::new("snapshot:test:42").unwrap();
        let view = EnvironmentViewSnapshot::from_world(&world, &revision, Some(&catalog));

        assert_eq!(view.world_id, "world:test");
        assert_eq!(view.revision, "snapshot:test:42");
        assert_eq!(view.patches.len(), 1);
        assert_eq!(view.patches[0].materials[0].display_name.as_deref(), Some("Glucose"));
        assert_eq!(view.patches[0].materials[0].quantity, ViewQuantity::AmountMol(0.25));
        assert!(view.patches[0].materials[0].phase_allocations.is_none());
        assert_eq!(view.patches[0].conditions.pressure_pascal.evidence, ViewEvidence::ExplicitlyAbsent);
        assert_eq!(view.patches[0].conditions.temperature_kelvin.unit, "K");
        assert!(view.patch_volume_cubic_metres > 0.0);
    }

    #[test]
    fn phase_partition_is_projected_without_inference() {
        let material_id = MaterialDefinitionId::new("material:water").unwrap();
        let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
        let patch = Patch::new(
            PatchId::new("patch:one").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![MaterialInventoryEntry::new(material_id.clone(), 1, quantity).unwrap()],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(300.0).unwrap(), PhValue::new(7.0).unwrap(),
                Some(PressurePascal::new(101_325.0).unwrap()),
            ),
        ).unwrap().with_phase_material_inventories(vec![
            crate::environment::PhaseMaterialInventoryEntry::new(
                material_id, 1, PatchMaterialPhase::Aqueous, quantity,
            ).unwrap(),
        ]).unwrap();
        let world = World::new(
            WorldId::new("world:phase").unwrap(),
            WorldGeometry::new(LengthMetre::new(1.0).unwrap(), LengthMetre::new(1.0).unwrap(), WorldOrigin::new(0.0, 0.0).unwrap()).unwrap(),
            BoundaryCondition::Closed, vec![patch],
        ).unwrap();
        let revision = SnapshotId::new("snapshot:phase:0").unwrap();
        let view = EnvironmentViewSnapshot::from_world(&world, &revision, None);
        let allocations = view.patches[0].materials[0].phase_allocations.as_ref().unwrap();
        assert_eq!(allocations.len(), 1);
        assert_eq!(allocations[0].phase, ViewPhase::Aqueous);
        assert_eq!(allocations[0].quantity, ViewQuantity::AmountMol(1.0));
        assert_eq!(view.patches[0].materials[0].display_name, None);
    }
}
