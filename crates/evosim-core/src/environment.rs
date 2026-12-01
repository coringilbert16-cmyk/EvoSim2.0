//! Environment-owned spatial world state and finite local inventories.
//! This module defines geometry and patch identity only; it does not invent
//! environmental concentrations, aqueous volumes, chemistry or biology.

use crate::{
    identity::{BoundaryDefinitionId, PatchId, WorldId},
    material::MaterialInventoryEntry,
    quantity::{LengthMetre, PhValue, PressurePascal, TemperatureKelvin},
};
use std::collections::HashSet;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PatchCoordinate {
    x: u32,
    y: u32,
}

impl PatchCoordinate {
    pub const fn new(x: u32, y: u32) -> Self {
        Self { x, y }
    }

    pub const fn x(self) -> u32 {
        self.x
    }

    pub const fn y(self) -> u32 {
        self.y
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldGeometry {
    columns: u32,
    rows: u32,
    patch_width: LengthMetre,
    patch_height: LengthMetre,
    effective_depth: LengthMetre,
}

impl WorldGeometry {
    pub fn new(
        columns: u32,
        rows: u32,
        patch_width: LengthMetre,
        patch_height: LengthMetre,
        effective_depth: LengthMetre,
    ) -> Result<Self, EnvironmentError> {
        if columns == 0
            || rows == 0
            || patch_width.value() <= 0.0
            || patch_height.value() <= 0.0
            || effective_depth.value() <= 0.0
        {
            return Err(EnvironmentError::InvalidGeometry);
        }
        Ok(Self {
            columns,
            rows,
            patch_width,
            patch_height,
            effective_depth,
        })
    }

    pub const fn columns(self) -> u32 {
        self.columns
    }

    pub const fn rows(self) -> u32 {
        self.rows
    }

    pub const fn patch_width(self) -> LengthMetre {
        self.patch_width
    }

    pub const fn patch_height(self) -> LengthMetre {
        self.patch_height
    }

    pub const fn effective_depth(self) -> LengthMetre {
        self.effective_depth
    }

    pub fn patch_count(self) -> usize {
        (self.columns as usize) * (self.rows as usize)
    }

    pub const fn contains(self, c: PatchCoordinate) -> bool {
        c.x < self.columns && c.y < self.rows
    }

    /// Finite row-major adjacency. Edges never wrap around.
    pub fn neighbors(
        self,
        c: PatchCoordinate,
        topology: NeighborhoodTopology,
    ) -> Result<Vec<PatchCoordinate>, EnvironmentError> {
        if !self.contains(c) {
            return Err(EnvironmentError::CoordinateOutOfBounds);
        }
        let mut result = Vec::with_capacity(match topology {
            NeighborhoodTopology::FourDirectional => 4,
            NeighborhoodTopology::EightDirectional => 8,
        });
        for dy in -1_i64..=1 {
            for dx in -1_i64..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                if topology == NeighborhoodTopology::FourDirectional && dx != 0 && dy != 0 {
                    continue;
                }
                let x = c.x as i64 + dx;
                let y = c.y as i64 + dy;
                if x >= 0 && y >= 0 && x < self.columns as i64 && y < self.rows as i64 {
                    result.push(PatchCoordinate::new(x as u32, y as u32));
                }
            }
        }
        Ok(result)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NeighborhoodTopology {
    FourDirectional,
    EightDirectional,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoundaryCondition {
    Closed,
    Open,
    Reservoir { definition_id: BoundaryDefinitionId },
}

/// Patch-local physical and chemical conditions. Salinity and water
/// availability are intentionally derived from material inventories and
/// aqueous volume; they are not independent stored quantities.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnvironmentalConditions {
    temperature: TemperatureKelvin,
    ph: PhValue,
    pressure: Option<PressurePascal>,
}

impl EnvironmentalConditions {
    pub const fn new(
        temperature: TemperatureKelvin,
        ph: PhValue,
        pressure: Option<PressurePascal>,
    ) -> Self {
        Self {
            temperature,
            ph,
            pressure,
        }
    }

    pub const fn temperature(self) -> TemperatureKelvin {
        self.temperature
    }

    pub const fn ph(self) -> PhValue {
        self.ph
    }

    pub const fn pressure(self) -> Option<PressurePascal> {
        self.pressure
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Patch {
    id: PatchId,
    coordinate: PatchCoordinate,
    material_inventories: Vec<MaterialInventoryEntry>,
    conditions: EnvironmentalConditions,
}

impl Patch {
    pub fn new(
        id: PatchId,
        coordinate: PatchCoordinate,
        material_inventories: Vec<MaterialInventoryEntry>,
        conditions: EnvironmentalConditions,
    ) -> Result<Self, EnvironmentError> {
        let mut seen = HashSet::new();
        for entry in &material_inventories {
            let key = entry.material_id().clone();
            if !seen.insert(key) {
                return Err(EnvironmentError::DuplicateMaterialInventoryEntry);
            }
        }
        Ok(Self {
            id,
            coordinate,
            material_inventories,
            conditions,
        })
    }

    pub fn id(&self) -> &PatchId {
        &self.id
    }

    pub const fn coordinate(&self) -> PatchCoordinate {
        self.coordinate
    }

    pub fn material_inventories(&self) -> &[MaterialInventoryEntry] {
        &self.material_inventories
    }

    pub const fn conditions(&self) -> EnvironmentalConditions {
        self.conditions
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct World {
    id: WorldId,
    geometry: WorldGeometry,
    topology: NeighborhoodTopology,
    boundary: BoundaryCondition,
    patches: Vec<Patch>,
}

impl World {
    pub fn new(
        id: WorldId,
        geometry: WorldGeometry,
        topology: NeighborhoodTopology,
        boundary: BoundaryCondition,
        patches: Vec<Patch>,
    ) -> Result<Self, EnvironmentError> {
        if patches.len() != geometry.patch_count() {
            return Err(EnvironmentError::PatchCountMismatch {
                expected: geometry.patch_count(),
                actual: patches.len(),
            });
        }
        let mut ids = HashSet::with_capacity(patches.len());
        let mut coordinates = HashSet::with_capacity(patches.len());
        for patch in &patches {
            if !geometry.contains(patch.coordinate()) {
                return Err(EnvironmentError::CoordinateOutOfBounds);
            }
            if !ids.insert(patch.id().clone()) {
                return Err(EnvironmentError::DuplicatePatchId);
            }
            if !coordinates.insert(patch.coordinate()) {
                return Err(EnvironmentError::DuplicatePatchCoordinate);
            }
        }
        Ok(Self {
            id,
            geometry,
            topology,
            boundary,
            patches,
        })
    }

    pub fn id(&self) -> &WorldId {
        &self.id
    }

    pub const fn geometry(&self) -> WorldGeometry {
        self.geometry
    }

    pub const fn topology(&self) -> NeighborhoodTopology {
        self.topology
    }

    pub fn boundary(&self) -> &BoundaryCondition {
        &self.boundary
    }

    pub fn patches(&self) -> &[Patch] {
        &self.patches
    }

    pub fn patch_at(&self, c: PatchCoordinate) -> Option<&Patch> {
        self.patches.iter().find(|p| p.coordinate() == c)
    }

    pub fn neighbor_patches(&self, c: PatchCoordinate) -> Result<Vec<&Patch>, EnvironmentError> {
        self.geometry
            .neighbors(c, self.topology)?
            .into_iter()
            .map(|neighbor| {
                self.patch_at(neighbor)
                    .ok_or(EnvironmentError::IncompleteWorld)
            })
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvironmentError {
    InvalidGeometry,
    PatchCountMismatch { expected: usize, actual: usize },
    CoordinateOutOfBounds,
    DuplicatePatchId,
    DuplicatePatchCoordinate,
    DuplicateMaterialInventoryEntry,
    IncompleteWorld,
}

impl fmt::Display for EnvironmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidGeometry => f.write_str("world geometry dimensions must be positive"),
            Self::PatchCountMismatch { expected, actual } => {
                write!(f, "world requires {expected} patches, received {actual}")
            }
            Self::CoordinateOutOfBounds => {
                f.write_str("patch coordinate is outside world geometry")
            }
            Self::DuplicatePatchId => f.write_str("patch identifiers must be unique in a world"),
            Self::DuplicatePatchCoordinate => {
                f.write_str("each world coordinate must identify exactly one patch")
            }
            Self::DuplicateMaterialInventoryEntry => {
                f.write_str("patch contains a duplicate material inventory entry")
            }
            Self::IncompleteWorld => f.write_str("world is missing a required patch"),
        }
    }
}

impl std::error::Error for EnvironmentError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        identity::MaterialDefinitionId,
        quantity::{\n            AmountOfSubstanceMol, MaterialQuantity, PhValue, PressurePascal, TemperatureKelvin,\n        },
    };

    fn geometry(columns: u32, rows: u32) -> WorldGeometry {
        WorldGeometry::new(
            columns,
            rows,
            LengthMetre::new(0.5e-6).unwrap(),
            LengthMetre::new(0.5e-6).unwrap(),
            LengthMetre::new(5.0e-6).unwrap(),
        )
        .unwrap()
    }

    // Approved Step 7.11B.3J reference-condition fixture (20 °C, pH 7.2,
    // 101.325 kPa); this is explicit test data, not a constructor default.
    fn conditions() -> EnvironmentalConditions {
        EnvironmentalConditions::new(
            TemperatureKelvin::new(293.15).unwrap(),
            PhValue::new(7.2).unwrap(),
            Some(PressurePascal::new(101_325.0).unwrap()),
        )
    }

    fn patches(columns: u32, rows: u32) -> Vec<Patch> {
        let mut result = Vec::new();
        for y in 0..rows {
            for x in 0..columns {
                result.push(
                    Patch::new(
                        PatchId::new(format!("patch-{x}-{y}")).unwrap(),
                        PatchCoordinate::new(x, y),
                        Vec::new(),
                        conditions(),
                    )
                    .unwrap(),
                );
            }
        }
        result
    }

    #[test]
    fn rejects_zero_or_nonpositive_geometry() {
        assert_eq!(
            WorldGeometry::new(
                0,
                1,
                LengthMetre::new(1.0).unwrap(),
                LengthMetre::new(1.0).unwrap(),
                LengthMetre::new(1.0).unwrap()
            ),
            Err(EnvironmentError::InvalidGeometry)
        );
    }

    #[test]
    fn constructs_complete_finite_world() {
        let world = World::new(
            WorldId::new("world-1").unwrap(),
            geometry(3, 2),
            NeighborhoodTopology::EightDirectional,
            BoundaryCondition::Closed,
            patches(3, 2),
        )
        .unwrap();
        assert_eq!(world.geometry().patch_count(), 6);
        assert_eq!(world.patches().len(), 6);
        let conditions = world.patches()[0].conditions();
        assert!((conditions.temperature().value() - 293.15).abs() < 1e-12);
        assert_eq!(conditions.ph().value(), 7.2);
        assert_eq!(conditions.pressure().unwrap().value(), 101_325.0);
    }

    #[test]
    fn rejects_missing_duplicate_and_out_of_bounds_patches() {
        assert!(matches!(
            World::new(
                WorldId::new("missing").unwrap(),
                geometry(2, 2),
                NeighborhoodTopology::EightDirectional,
                BoundaryCondition::Closed,
                patches(2, 2)[..3].to_vec()
            ),
            Err(EnvironmentError::PatchCountMismatch { .. })
        ));
        let mut duplicate = patches(2, 2);
        duplicate[3] = Patch::new(
            PatchId::new("other-id").unwrap(),
            PatchCoordinate::new(0, 0),
            Vec::new(),
            conditions(),
        )
        .unwrap();
        assert_eq!(
            World::new(
                WorldId::new("duplicate-coordinate").unwrap(),
                geometry(2, 2),
                NeighborhoodTopology::EightDirectional,
                BoundaryCondition::Closed,
                duplicate
            )
            .unwrap_err(),
            EnvironmentError::DuplicatePatchCoordinate
        );
        let mut outside = patches(2, 2);
        outside[3] = Patch::new(
            PatchId::new("outside").unwrap(),
            PatchCoordinate::new(2, 0),
            Vec::new(),
            conditions(),
        )
        .unwrap();
        assert_eq!(
            World::new(
                WorldId::new("outside-world").unwrap(),
                geometry(2, 2),
                NeighborhoodTopology::EightDirectional,
                BoundaryCondition::Closed,
                outside
            )
            .unwrap_err(),
            EnvironmentError::CoordinateOutOfBounds
        );
    }

    #[test]
    fn rejects_duplicate_patch_ids() {
        let mut duplicate = patches(2, 2);
        duplicate[3] = Patch::new(
            PatchId::new("patch-0-0").unwrap(),
            PatchCoordinate::new(1, 1),
            Vec::new(),
            conditions(),
        )
        .unwrap();
        assert_eq!(
            World::new(
                WorldId::new("duplicate-id").unwrap(),
                geometry(2, 2),
                NeighborhoodTopology::EightDirectional,
                BoundaryCondition::Closed,
                duplicate
            )
            .unwrap_err(),
            EnvironmentError::DuplicatePatchId
        );
    }

    #[test]
    fn neighbors_respect_finite_edges_without_wraparound() {
        let g = geometry(3, 3);
        assert_eq!(
            g.neighbors(
                PatchCoordinate::new(0, 0),
                NeighborhoodTopology::EightDirectional
            )
            .unwrap(),
            vec![
                PatchCoordinate::new(1, 0),
                PatchCoordinate::new(0, 1),
                PatchCoordinate::new(1, 1)
            ]
        );
        assert_eq!(
            g.neighbors(
                PatchCoordinate::new(0, 0),
                NeighborhoodTopology::FourDirectional
            )
            .unwrap()
            .len(),
            2
        );
    }

    #[test]
    fn patch_inventory_preserves_material_identity_and_basis() {
        let id = MaterialDefinitionId::new("material:glucose").unwrap();
        let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap());
        let entry = MaterialInventoryEntry::new(id.clone(), 2, quantity).unwrap();
        let patch = Patch::new(
            PatchId::new("patch-0-0").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![entry],
            conditions(),
        )
        .unwrap();
        assert_eq!(patch.material_inventories().len(), 1);
        assert_eq!(patch.material_inventories()[0].material_id(), &id);
        assert_eq!(patch.material_inventories()[0].quantity(), quantity);
    }

    #[test]
    fn rejects_multiple_inventory_entries_for_same_material_identity() {
        let id = MaterialDefinitionId::new("material:glucose").unwrap();
        let count_entry =
            MaterialInventoryEntry::new(id.clone(), 1, MaterialQuantity::Count(1)).unwrap();
        let amount_entry = MaterialInventoryEntry::new(
            id,
            2,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        )
        .unwrap();
        assert_eq!(
            Patch::new(
                PatchId::new("patch-0-0").unwrap(),
                PatchCoordinate::new(0, 0),
                vec![count_entry, amount_entry],
                conditions()
            )
            .unwrap_err(),
            EnvironmentError::DuplicateMaterialInventoryEntry
        );
    }

    #[test]
    fn reference_profile_geometry_is_representable_without_becoming_a_limit() {
        let reference = geometry(40, 40);
        assert_eq!(reference.patch_count(), 1_600);
        assert_eq!(reference.patch_width().value(), 0.5e-6);
        assert_eq!(reference.effective_depth().value(), 5.0e-6);
    }
}
