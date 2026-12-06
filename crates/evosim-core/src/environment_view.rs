//! Read-only, versioned environment projection for external research interfaces.
//!
//! This is a presentation boundary, not a second world model. Every value is
//! copied from the authoritative simulation snapshot. Optional ledgers remain
//! optional, material quantities retain their declared basis, and material
//! references retain exact ID/version pins. No serialization format or
//! biological/environmental process is implied by this projection.

use crate::{
    environment::{BoundaryCondition, PatchMaterialPhase, PatchPhaseVolumes},
    quantity::MaterialQuantity,
    SimulationSnapshot,
};

/// Schema version for the stable, read-only environment projection.
pub const ENVIRONMENT_VIEW_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq)]
pub struct EnvironmentSnapshotView {
    pub schema_version: u32,
    pub run_id: String,
    pub state_revision: String,
    pub tick: u64,
    pub world_id: String,
    pub geometry: WorldGeometryView,
    pub boundary: BoundaryConditionView,
    pub patches: Vec<EnvironmentPatchView>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldGeometryView {
    pub center_distance_m: f64,
    pub effective_depth_m: f64,
    pub origin_x_m: f64,
    pub origin_y_m: f64,
    pub side_length_m: f64,
    pub flat_to_flat_diameter_m: f64,
    pub point_to_point_diameter_m: f64,
    pub patch_area_m2: f64,
    pub patch_volume_m3: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoundaryConditionView {
    Closed,
    Open,
    Reservoir { definition_id: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatchCoordinateView {
    pub q: i32,
    pub r: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnvironmentalConditionsView {
    pub temperature_k: f64,
    pub ph: f64,
    pub pressure_pa: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnvironmentPatchView {
    pub patch_id: String,
    pub coordinate: PatchCoordinateView,
    pub conditions: EnvironmentalConditionsView,
    pub materials: Vec<MaterialInventoryView>,
    pub phase_volumes: Option<PhaseVolumesView>,
    pub phase_materials: Option<Vec<PhaseMaterialInventoryView>>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MaterialQuantityView {
    AmountMol(f64),
    MassKg(f64),
    Count(u64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaterialInventoryView {
    pub material_id: String,
    pub material_version: u32,
    pub quantity: MaterialQuantityView,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatchMaterialPhaseView {
    Aqueous,
    MineralSolid,
    OrganicParticles,
    OtherOccupied,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PhaseMaterialInventoryView {
    pub material_id: String,
    pub material_version: u32,
    pub phase: PatchMaterialPhaseView,
    pub quantity: MaterialQuantityView,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhaseVolumesView {
    pub aqueous_m3: f64,
    pub mineral_solid_m3: f64,
    pub organic_particles_m3: f64,
    pub other_occupied_m3: f64,
    pub unoccupied_non_liquid_m3: Option<f64>,
}

impl From<MaterialQuantity> for MaterialQuantityView {
    fn from(quantity: MaterialQuantity) -> Self {
        match quantity {
            MaterialQuantity::Amount(value) => Self::AmountMol(value.value()),
            MaterialQuantity::Mass(value) => Self::MassKg(value.value()),
            MaterialQuantity::Count(value) => Self::Count(value),
        }
    }
}

impl From<PatchMaterialPhase> for PatchMaterialPhaseView {
    fn from(phase: PatchMaterialPhase) -> Self {
        match phase {
            PatchMaterialPhase::Aqueous => Self::Aqueous,
            PatchMaterialPhase::MineralSolid => Self::MineralSolid,
            PatchMaterialPhase::OrganicParticles => Self::OrganicParticles,
            PatchMaterialPhase::OtherOccupied => Self::OtherOccupied,
        }
    }
}

impl From<&PatchPhaseVolumes> for PhaseVolumesView {
    fn from(volumes: &PatchPhaseVolumes) -> Self {
        Self {
            aqueous_m3: volumes.aqueous().value(),
            mineral_solid_m3: volumes.mineral_solid().value(),
            organic_particles_m3: volumes.organic_particles().value(),
            other_occupied_m3: volumes.other_occupied().value(),
            unoccupied_non_liquid_m3: volumes.unoccupied_non_liquid().map(|value| value.value()),
        }
    }
}

impl<P> SimulationSnapshot<P> {
    /// Project the authoritative world into a stable, read-only view contract.
    ///
    /// This method does not serialize, resolve material labels, infer absent
    /// values, or expose a fabricated preview world.
    pub fn environment_view(&self) -> EnvironmentSnapshotView {
        let world = self.world();
        let geometry = world.geometry();
        let origin = geometry.origin();
        EnvironmentSnapshotView {
            schema_version: ENVIRONMENT_VIEW_SCHEMA_VERSION,
            run_id: self.run_configuration().run_id().to_string(),
            state_revision: self.state_revision().to_string(),
            tick: self.tick(),
            world_id: world.id().to_string(),
            geometry: WorldGeometryView {
                center_distance_m: geometry.center_distance().value(),
                effective_depth_m: geometry.effective_depth().value(),
                origin_x_m: origin.x(),
                origin_y_m: origin.y(),
                side_length_m: geometry.side_length().value(),
                flat_to_flat_diameter_m: geometry.flat_to_flat_diameter().value(),
                point_to_point_diameter_m: geometry.point_to_point_diameter().value(),
                patch_area_m2: geometry.patch_area().value(),
                patch_volume_m3: geometry.patch_volume().value(),
            },
            boundary: match world.boundary() {
                BoundaryCondition::Closed => BoundaryConditionView::Closed,
                BoundaryCondition::Open => BoundaryConditionView::Open,
                BoundaryCondition::Reservoir { definition_id } => {
                    BoundaryConditionView::Reservoir {
                        definition_id: definition_id.to_string(),
                    }
                }
            },
            patches: world.patches().iter().map(|patch| {
                EnvironmentPatchView {
                    patch_id: patch.id().to_string(),
                    coordinate: PatchCoordinateView {
                        q: patch.coordinate().q(),
                        r: patch.coordinate().r(),
                    },
                    conditions: EnvironmentalConditionsView {
                        temperature_k: patch.conditions().temperature().value(),
                        ph: patch.conditions().ph().value(),
                        pressure_pa: patch.conditions().pressure().map(|value| value.value()),
                    },
                    materials: patch.material_inventories().iter().map(|entry| {
                        MaterialInventoryView {
                            material_id: entry.material_id().to_string(),
                            material_version: entry.material_version(),
                            quantity: entry.quantity().into(),
                        }
                    }).collect(),
                    phase_volumes: patch.phase_volumes().map(PhaseVolumesView::from),
                    phase_materials: patch.phase_material_inventories().map(|entries| {
                        entries.iter().map(|entry| PhaseMaterialInventoryView {
                            material_id: entry.material_id().to_string(),
                            material_version: entry.material_version(),
                            phase: entry.phase().into(),
                            quantity: entry.quantity().into(),
                        }).collect()
                    }),
                }
            }).collect(),
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantity::{AmountOfSubstanceMol, MassKg};

    #[test]
    fn material_quantity_projection_preserves_basis_and_exact_value() {
        assert_eq!(
            MaterialQuantityView::from(MaterialQuantity::Amount(
                AmountOfSubstanceMol::new(2.5).unwrap(),
            )),
            MaterialQuantityView::AmountMol(2.5),
        );
        assert_eq!(
            MaterialQuantityView::from(MaterialQuantity::Mass(
                MassKg::new(0.75).unwrap(),
            )),
            MaterialQuantityView::MassKg(0.75),
        );
        assert_eq!(
            MaterialQuantityView::from(MaterialQuantity::Count(12)),
            MaterialQuantityView::Count(12),
        );
    }

    #[test]
    fn optional_phase_volume_components_remain_optional() {
        let volumes = PatchPhaseVolumes::new(
            crate::quantity::VolumeCubicMetre::new(0.0).unwrap(),
            crate::quantity::VolumeCubicMetre::new(0.0).unwrap(),
            crate::quantity::VolumeCubicMetre::new(0.0).unwrap(),
            crate::quantity::VolumeCubicMetre::new(0.0).unwrap(),
            None,
        ).unwrap();
        let view = PhaseVolumesView::from(&volumes);
        assert_eq!(view.aqueous_m3, 0.0);
        assert_eq!(view.unoccupied_non_liquid_m3, None);
    }
}
