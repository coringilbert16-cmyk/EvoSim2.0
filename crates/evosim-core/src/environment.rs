//! Finite hexagonal environment geometry and patch-local state.
//!
//! Axial coordinates define topology only. Physical dimensions are derived
//! from the configured centre-to-centre spacing and effective depth.

use crate::{
    identity::{BoundaryDefinitionId, PatchId, WorldId},
    material::MaterialInventoryEntry,
    quantity::{LengthMetre, PhValue, PressurePascal, TemperatureKelvin, VolumeCubicMetre},
};
use std::collections::HashSet;
use std::fmt;

const AXIAL_NEIGHBORS: [(i32, i32); 6] = [(1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)];

/// Integer axial lattice coordinate. A coordinate is not a patch identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PatchCoordinate {
    q: i32,
    r: i32,
}

impl PatchCoordinate {
    pub const fn new(q: i32, r: i32) -> Self {
        Self { q, r }
    }
    pub const fn q(self) -> i32 {
        self.q
    }
    pub const fn r(self) -> i32 {
        self.r
    }

    pub fn cube(self) -> (i64, i64, i64) {
        let x = i64::from(self.q);
        let z = i64::from(self.r);
        (x, -x - z, z)
    }

    pub fn distance(self, other: Self) -> u64 {
        let (ax, ay, az) = self.cube();
        let (bx, by, bz) = other.cube();
        (ax - bx)
            .unsigned_abs()
            .max((ay - by).unsigned_abs())
            .max((az - bz).unsigned_abs())
    }

    pub fn adjacent_coordinates(self) -> Vec<Self> {
        AXIAL_NEIGHBORS
            .iter()
            .filter_map(|(dq, dr)| {
                let q = i32::try_from(i64::from(self.q) + i64::from(*dq)).ok()?;
                let r = i32::try_from(i64::from(self.r) + i64::from(*dr)).ok()?;
                Some(Self::new(q, r))
            })
            .collect()
    }
}

/// Continuous world-frame origin, in metres, for axial coordinate (0, 0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldOrigin {
    x: f64,
    y: f64,
}

impl WorldOrigin {
    pub fn new(x: f64, y: f64) -> Result<Self, EnvironmentError> {
        if !x.is_finite() || !y.is_finite() {
            return Err(EnvironmentError::InvalidGeometry);
        }
        Ok(Self { x, y })
    }
    pub const fn x(self) -> f64 {
        self.x
    }
    pub const fn y(self) -> f64 {
        self.y
    }
}

/// Pointy-top regular hex geometry. Centre spacing d and effective depth h
/// are the only independent physical dimensions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldGeometry {
    center_distance: LengthMetre,
    effective_depth: LengthMetre,
    origin: WorldOrigin,
}

impl WorldGeometry {
    pub fn new(
        center_distance: LengthMetre,
        effective_depth: LengthMetre,
        origin: WorldOrigin,
    ) -> Result<Self, EnvironmentError> {
        if center_distance.value() <= 0.0 || effective_depth.value() <= 0.0 {
            return Err(EnvironmentError::InvalidGeometry);
        }
        let geometry = Self {
            center_distance,
            effective_depth,
            origin,
        };
        // Validate all derived primary dimensions, including effective volume.
        if !geometry.patch_area().is_finite()
            || !geometry.patch_volume().is_finite()
            || !geometry.side_length().is_finite()
        {
            return Err(EnvironmentError::InvalidGeometry);
        }
        Ok(geometry)
    }

    pub const fn center_distance(self) -> LengthMetre {
        self.center_distance
    }
    pub const fn effective_depth(self) -> LengthMetre {
        self.effective_depth
    }
    pub const fn origin(self) -> WorldOrigin {
        self.origin
    }

    pub fn side_length(self) -> f64 {
        self.center_distance.value() / 3.0_f64.sqrt()
    }
    pub fn flat_to_flat_diameter(self) -> f64 {
        self.center_distance.value()
    }
    pub fn point_to_point_diameter(self) -> f64 {
        2.0 * self.center_distance.value() / 3.0_f64.sqrt()
    }
    pub fn patch_area(self) -> f64 {
        3.0_f64.sqrt() * 0.5 * self.center_distance.value().powi(2)
    }
    pub fn shared_edge_length(self) -> f64 {
        self.side_length()
    }
    pub fn patch_volume(self) -> f64 {
        self.patch_area() * self.effective_depth.value()
    }
    pub fn patch_volume_quantity(self) -> Result<VolumeCubicMetre, EnvironmentError> {
        VolumeCubicMetre::new(self.patch_volume()).map_err(|_| EnvironmentError::InvalidGeometry)
    }

    /// Axial-to-world mapping for pointy-top hexes; +X is east and +Y north.
    pub fn patch_center(self, coordinate: PatchCoordinate) -> Result<(f64, f64), EnvironmentError> {
        let q = f64::from(coordinate.q);
        let r = f64::from(coordinate.r);
        let d = self.center_distance.value();
        let x = self.origin.x + d * (q + r / 2.0);
        let y = self.origin.y + d * (3.0_f64.sqrt() / 2.0) * r;
        if !x.is_finite() || !y.is_finite() {
            return Err(EnvironmentError::CoordinateOverflow);
        }
        Ok((x, y))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryCondition {
    Closed,
    Open,
    Reservoir { definition_id: BoundaryDefinitionId },
}

/// Twelve equally spaced organism headings. This is deliberately independent
/// of the six patch-neighbour directions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum OrganismHeading {
    H0 = 0,
    H30 = 1,
    H60 = 2,
    H90 = 3,
    H120 = 4,
    H150 = 5,
    H180 = 6,
    H210 = 7,
    H240 = 8,
    H270 = 9,
    H300 = 10,
    H330 = 11,
}

impl OrganismHeading {
    pub const fn degrees(self) -> u16 {
        (self as u16) * 30
    }
    pub const fn radians(self) -> f64 {
        (self as u8 as f64) * std::f64::consts::PI / 6.0
    }
}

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
            if !seen.insert(entry.material_id().clone()) {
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

/// A world is an explicit finite set. Missing axial coordinates are absent;
/// no bounding rectangle or implicit patch generation is used.
#[derive(Debug, Clone, PartialEq)]
pub struct World {
    id: WorldId,
    geometry: WorldGeometry,
    boundary: BoundaryCondition,
    patches: Vec<Patch>,
}

impl World {
    pub fn new(
        id: WorldId,
        geometry: WorldGeometry,
        boundary: BoundaryCondition,
        patches: Vec<Patch>,
    ) -> Result<Self, EnvironmentError> {
        if patches.is_empty() {
            return Err(EnvironmentError::EmptyWorld);
        }
        let mut ids = HashSet::with_capacity(patches.len());
        let mut coordinates = HashSet::with_capacity(patches.len());
        for patch in &patches {
            if !ids.insert(patch.id().clone()) {
                return Err(EnvironmentError::DuplicatePatchId);
            }
            if !coordinates.insert(patch.coordinate()) {
                return Err(EnvironmentError::DuplicatePatchCoordinate);
            }
            geometry.patch_center(patch.coordinate())?;
        }
        Ok(Self {
            id,
            geometry,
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
    pub fn boundary(&self) -> &BoundaryCondition {
        &self.boundary
    }
    pub fn patches(&self) -> &[Patch] {
        &self.patches
    }
    pub fn patch_at(&self, coordinate: PatchCoordinate) -> Option<&Patch> {
        self.patches
            .iter()
            .find(|patch| patch.coordinate() == coordinate)
    }

    /// Return only extant adjacent patches, in the contract's canonical order.
    pub fn neighbor_patches(
        &self,
        coordinate: PatchCoordinate,
    ) -> Result<Vec<&Patch>, EnvironmentError> {
        if self.patch_at(coordinate).is_none() {
            return Err(EnvironmentError::CoordinateNotPresent);
        }
        Ok(coordinate
            .adjacent_coordinates()
            .iter()
            .filter_map(|neighbor| self.patch_at(*neighbor))
            .collect())
    }

    pub fn neighbor_coordinates(
        &self,
        coordinate: PatchCoordinate,
    ) -> Result<Vec<PatchCoordinate>, EnvironmentError> {
        if self.patch_at(coordinate).is_none() {
            return Err(EnvironmentError::CoordinateNotPresent);
        }
        Ok(coordinate
            .adjacent_coordinates()
            .into_iter()
            .filter(|neighbor| self.patch_at(*neighbor).is_some())
            .collect())
    }

    pub fn is_connected(&self) -> bool {
        let Some(first) = self.patches.first() else {
            return false;
        };
        let mut visited = HashSet::new();
        let mut pending = vec![first.coordinate()];
        while let Some(coordinate) = pending.pop() {
            if !visited.insert(coordinate) {
                continue;
            }
            if let Ok(neighbors) = self.neighbor_coordinates(coordinate) {
                pending.extend(
                    neighbors
                        .into_iter()
                        .filter(|neighbor| !visited.contains(neighbor)),
                );
            }
        }
        visited.len() == self.patches.len()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvironmentError {
    InvalidGeometry,
    CoordinateOverflow,
    EmptyWorld,
    CoordinateNotPresent,
    DuplicatePatchId,
    DuplicatePatchCoordinate,
    DuplicateMaterialInventoryEntry,
}

impl fmt::Display for EnvironmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidGeometry => {
                f.write_str("hex geometry dimensions must be finite and positive")
            }
            Self::CoordinateOverflow => {
                f.write_str("axial coordinate maps outside finite physical coordinates")
            }
            Self::EmptyWorld => f.write_str("a finite world must contain at least one patch"),
            Self::CoordinateNotPresent => {
                f.write_str("axial coordinate is not present in this world")
            }
            Self::DuplicatePatchId => f.write_str("patch identifiers must be unique in a world"),
            Self::DuplicatePatchCoordinate => {
                f.write_str("each axial coordinate may identify only one patch")
            }
            Self::DuplicateMaterialInventoryEntry => {
                f.write_str("patch contains a duplicate material inventory entry")
            }
        }
    }
}
impl std::error::Error for EnvironmentError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        identity::MaterialDefinitionId,
        quantity::{AmountOfSubstanceMol, LengthMetre, MaterialQuantity},
    };

    fn geometry() -> WorldGeometry {
        WorldGeometry::new(
            LengthMetre::new(1.0).unwrap(),
            LengthMetre::new(2.0).unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
        )
        .unwrap()
    }

    fn conditions() -> EnvironmentalConditions {
        EnvironmentalConditions::new(
            TemperatureKelvin::new(293.15).unwrap(),
            PhValue::new(7.2).unwrap(),
            Some(PressurePascal::new(101_325.0).unwrap()),
        )
    }

    fn patch(q: i32, r: i32, id: &str) -> Patch {
        Patch::new(
            PatchId::new(id).unwrap(),
            PatchCoordinate::new(q, r),
            Vec::new(),
            conditions(),
        )
        .unwrap()
    }

    #[test]
    fn axial_neighbor_offsets_are_exactly_six_and_symmetric() {
        let origin = PatchCoordinate::new(0, 0);
        let expected = [
            PatchCoordinate::new(1, 0),
            PatchCoordinate::new(1, -1),
            PatchCoordinate::new(0, -1),
            PatchCoordinate::new(-1, 0),
            PatchCoordinate::new(-1, 1),
            PatchCoordinate::new(0, 1),
        ];
        assert_eq!(origin.adjacent_coordinates(), expected.to_vec());
        for neighbor in expected {
            assert!(neighbor.adjacent_coordinates().contains(&origin));
            assert_eq!(origin.distance(neighbor), 1);
        }
        assert_eq!(origin.distance(PatchCoordinate::new(2, -1)), 2);
        assert_eq!(
            PatchCoordinate::new(i32::MAX, 0)
                .adjacent_coordinates()
                .len(),
            4
        );
    }

    #[test]
    fn finite_world_returns_only_present_neighbors_and_never_wraps() {
        let world = World::new(
            WorldId::new("world").unwrap(),
            geometry(),
            BoundaryCondition::Closed,
            vec![
                patch(0, 0, "center"),
                patch(1, 0, "east"),
                patch(0, 1, "north"),
            ],
        )
        .unwrap();
        assert_eq!(
            world
                .neighbor_coordinates(PatchCoordinate::new(0, 0))
                .unwrap(),
            vec![PatchCoordinate::new(1, 0), PatchCoordinate::new(0, 1)]
        );
        assert!(world.patch_at(PatchCoordinate::new(50, 50)).is_none());
        assert_eq!(
            world.neighbor_coordinates(PatchCoordinate::new(50, 50)),
            Err(EnvironmentError::CoordinateNotPresent)
        );
    }

    #[test]
    fn arbitrary_finite_sets_allow_holes_and_disconnected_components() {
        let world = World::new(
            WorldId::new("irregular").unwrap(),
            geometry(),
            BoundaryCondition::Closed,
            vec![patch(0, 0, "a"), patch(1, 0, "b"), patch(5, 5, "c")],
        )
        .unwrap();
        assert_eq!(world.patches().len(), 3);
        assert!(!world.is_connected());
    }

    #[test]
    fn rejects_empty_world_and_duplicate_ids_or_coordinates() {
        assert_eq!(
            World::new(
                WorldId::new("empty").unwrap(),
                geometry(),
                BoundaryCondition::Closed,
                vec![]
            )
            .unwrap_err(),
            EnvironmentError::EmptyWorld
        );
        assert_eq!(
            World::new(
                WorldId::new("dup-id").unwrap(),
                geometry(),
                BoundaryCondition::Closed,
                vec![patch(0, 0, "same"), patch(1, 0, "same")]
            )
            .unwrap_err(),
            EnvironmentError::DuplicatePatchId
        );
        assert_eq!(
            World::new(
                WorldId::new("dup-coord").unwrap(),
                geometry(),
                BoundaryCondition::Closed,
                vec![patch(0, 0, "a"), patch(0, 0, "b")]
            )
            .unwrap_err(),
            EnvironmentError::DuplicatePatchCoordinate
        );
    }

    #[test]
    fn pointy_top_physical_geometry_uses_one_independent_scale() {
        let g = geometry();
        assert!((g.side_length() - 1.0 / 3.0_f64.sqrt()).abs() < 1e-12);
        assert_eq!(g.flat_to_flat_diameter(), 1.0);
        assert!((g.point_to_point_diameter() - 2.0 / 3.0_f64.sqrt()).abs() < 1e-12);
        assert!((g.patch_area() - 3.0_f64.sqrt() / 2.0).abs() < 1e-12);
        assert!((g.patch_volume() - 3.0_f64.sqrt()).abs() < 1e-12);
        assert!((g.shared_edge_length() - g.side_length()).abs() < 1e-12);
    }

    #[test]
    fn axial_physical_mapping_obeys_origin_and_pointy_top_orientation() {
        let g = WorldGeometry::new(
            LengthMetre::new(2.0).unwrap(),
            LengthMetre::new(1.0).unwrap(),
            WorldOrigin::new(10.0, -3.0).unwrap(),
        )
        .unwrap();
        assert_eq!(
            g.patch_center(PatchCoordinate::new(0, 0)).unwrap(),
            (10.0, -3.0)
        );
        let (x, y) = g.patch_center(PatchCoordinate::new(1, 0)).unwrap();
        assert_eq!(x, 12.0);
        assert_eq!(y, -3.0);
        let (x, y) = g.patch_center(PatchCoordinate::new(0, 1)).unwrap();
        assert_eq!(x, 11.0);
        assert!((y - (-3.0 + 3.0_f64.sqrt())).abs() < 1e-12);
    }

    #[test]
    fn all_six_axial_neighbors_are_exactly_one_center_spacing_apart() {
        let g = WorldGeometry::new(
            LengthMetre::new(2.75).unwrap(),
            LengthMetre::new(1.0).unwrap(),
            WorldOrigin::new(-4.0, 8.0).unwrap(),
        )
        .unwrap();
        let center = g.patch_center(PatchCoordinate::new(0, 0)).unwrap();
        for neighbor in PatchCoordinate::new(0, 0).adjacent_coordinates() {
            let position = g.patch_center(neighbor).unwrap();
            let distance = (position.0 - center.0).hypot(position.1 - center.1);
            assert!((distance - g.center_distance().value()).abs() < 1e-12);
        }
    }

    #[test]
    fn twelve_headings_are_distinct_and_independent_of_patch_neighbors() {
        let headings = [
            OrganismHeading::H0,
            OrganismHeading::H30,
            OrganismHeading::H60,
            OrganismHeading::H90,
            OrganismHeading::H120,
            OrganismHeading::H150,
            OrganismHeading::H180,
            OrganismHeading::H210,
            OrganismHeading::H240,
            OrganismHeading::H270,
            OrganismHeading::H300,
            OrganismHeading::H330,
        ];
        assert_eq!(
            headings.map(OrganismHeading::degrees),
            [0, 30, 60, 90, 120, 150, 180, 210, 240, 270, 300, 330]
        );
        assert_eq!(PatchCoordinate::new(0, 0).adjacent_coordinates().len(), 6);
    }

    #[test]
    fn rejects_nonpositive_or_nonfinite_geometry() {
        assert!(WorldGeometry::new(
            LengthMetre::new(0.0).unwrap(),
            LengthMetre::new(1.0).unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap()
        )
        .is_err());
        assert!(LengthMetre::new(f64::INFINITY).is_err());
        assert!(WorldOrigin::new(f64::NAN, 0.0).is_err());
    }

    #[test]
    fn patch_inventory_keeps_material_identity_and_quantity_basis() {
        let id = MaterialDefinitionId::new("material:glucose").unwrap();
        let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap());
        let entry = MaterialInventoryEntry::new(id.clone(), 2, quantity).unwrap();
        let patch = Patch::new(
            PatchId::new("patch").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![entry],
            conditions(),
        )
        .unwrap();
        assert_eq!(patch.material_inventories()[0].material_id(), &id);
        assert_eq!(patch.material_inventories()[0].quantity(), quantity);
    }

    #[test]
    fn duplicate_material_inventory_identity_is_rejected() {
        let id = MaterialDefinitionId::new("material:glucose").unwrap();
        let first = MaterialInventoryEntry::new(id.clone(), 1, MaterialQuantity::Count(1)).unwrap();
        let second = MaterialInventoryEntry::new(
            id,
            2,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        )
        .unwrap();
        assert_eq!(
            Patch::new(
                PatchId::new("patch").unwrap(),
                PatchCoordinate::new(0, 0),
                vec![first, second],
                conditions()
            )
            .unwrap_err(),
            EnvironmentError::DuplicateMaterialInventoryEntry
        );
    }
}
