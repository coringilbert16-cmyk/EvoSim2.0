//! Finite hexagonal environment geometry and patch-local state.
//!
//! Axial coordinates define topology only. Physical dimensions are derived
//! from the configured centre-to-centre spacing and effective depth.
//! Scientific traceability: EVO-ARCH-001, EVO-WORLD-001, EVO-MOVE-001,
//! EVO-SPAT-001 and EVO-ENV-001. See `docs/DECISION-STATUS-REGISTER.md`.

use crate::{
    identity::{BoundaryDefinitionId, OrganismId, PatchId, WorldId},
    material::MaterialInventoryEntry,
    quantity::{
        AreaSquareMetre, LengthMetre, MaterialQuantity, NonNegativeVolumeInterval, PhValue, PressurePascal, TemperatureKelvin, VolumeCubicMetre,
    },
};
use std::collections::{HashMap, HashSet};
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
    side_length: LengthMetre,
    point_to_point_diameter: LengthMetre,
    patch_area: AreaSquareMetre,
    patch_volume: VolumeCubicMetre,
}

/// Approved first-profile M1 patch centre spacing (~107.457 µm), derived
/// from a 10,000 µm² regular-hex area at 100 µm effective depth.
pub const M1_REFERENCE_PATCH_CENTER_DISTANCE_METRES: f64 = 107.456_993_182_354_2e-6;
/// Approved first-profile M1 effective accounting depth (100 µm).
pub const M1_REFERENCE_PATCH_EFFECTIVE_DEPTH_METRES: f64 = 100.0e-6;

impl WorldGeometry {
    /// Construct the approved first-profile M1 reference geometry.
    ///
    /// This pins the 100 µm effective depth and centre spacing derived from
    /// the approved 1.0 nL geometric capacity. The regular-hex area is
    /// 10,000 µm²; geometric volume is 1.0 nL per patch.
    pub fn m1_reference(origin: WorldOrigin) -> Result<Self, EnvironmentError> {
        Self::new(
            LengthMetre::new(M1_REFERENCE_PATCH_CENTER_DISTANCE_METRES)
                .map_err(|_| EnvironmentError::InvalidGeometry)?,
            LengthMetre::new(M1_REFERENCE_PATCH_EFFECTIVE_DEPTH_METRES)
                .map_err(|_| EnvironmentError::InvalidGeometry)?,
            origin,
        )
    }

    pub fn new(
        center_distance: LengthMetre,
        effective_depth: LengthMetre,
        origin: WorldOrigin,
    ) -> Result<Self, EnvironmentError> {
        if center_distance.value() <= 0.0 || effective_depth.value() <= 0.0 {
            return Err(EnvironmentError::InvalidGeometry);
        }
        let sqrt_three = 3.0_f64.sqrt();
        let side_length = LengthMetre::new(center_distance.value() / sqrt_three)
            .map_err(|_| EnvironmentError::InvalidGeometry)?;
        let point_to_point_diameter = LengthMetre::new(2.0 * center_distance.value() / sqrt_three)
            .map_err(|_| EnvironmentError::InvalidGeometry)?;
        let patch_area = AreaSquareMetre::new(sqrt_three * 0.5 * center_distance.value().powi(2))
            .map_err(|_| EnvironmentError::InvalidGeometry)?;
        let patch_volume = VolumeCubicMetre::new(patch_area.value() * effective_depth.value())
            .map_err(|_| EnvironmentError::InvalidGeometry)?;
        if side_length.value() <= 0.0
            || point_to_point_diameter.value() <= 0.0
            || patch_area.value() <= 0.0
            || patch_volume.value() <= 0.0
        {
            return Err(EnvironmentError::InvalidGeometry);
        }
        Ok(Self {
            center_distance,
            effective_depth,
            origin,
            side_length,
            point_to_point_diameter,
            patch_area,
            patch_volume,
        })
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

    pub const fn side_length(self) -> LengthMetre {
        self.side_length
    }
    pub const fn flat_to_flat_diameter(self) -> LengthMetre {
        self.center_distance
    }
    pub const fn point_to_point_diameter(self) -> LengthMetre {
        self.point_to_point_diameter
    }
    pub const fn patch_area(self) -> AreaSquareMetre {
        self.patch_area
    }
    pub const fn shared_edge_length(self) -> LengthMetre {
        self.side_length
    }
    pub const fn patch_volume(self) -> VolumeCubicMetre {
        self.patch_volume
    }

    /// Axial-to-world mapping for pointy-top hexes; +X is east and +Y north.
    pub fn patch_center(
        self,
        coordinate: PatchCoordinate,
    ) -> Result<WorldPosition, EnvironmentError> {
        let q = f64::from(coordinate.q);
        let r = f64::from(coordinate.r);
        let d = self.center_distance.value();
        let x = self.origin.x + d * (q + r / 2.0);
        let y = self.origin.y + d * (3.0_f64.sqrt() / 2.0) * r;
        WorldPosition::new(x, y).map_err(|_| EnvironmentError::CoordinateOverflow)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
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

/// Physical phase receiving an explicit share of a patch material inventory.
/// This classifies allocation only; it does not imply biological availability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PatchMaterialPhase {
    Aqueous,
    MineralSolid,
    OrganicParticles,
    OtherOccupied,
}

/// One exact-version material inventory allocation to one patch phase.
#[derive(Debug, Clone, PartialEq)]
pub struct PhaseMaterialInventoryEntry {
    material_id: crate::identity::MaterialDefinitionId,
    material_version: u32,
    phase: PatchMaterialPhase,
    quantity: MaterialQuantity,
}

impl PhaseMaterialInventoryEntry {
    pub fn new(
        material_id: crate::identity::MaterialDefinitionId,
        material_version: u32,
        phase: PatchMaterialPhase,
        quantity: MaterialQuantity,
    ) -> Result<Self, EnvironmentError> {
        if material_version == 0 {
            return Err(EnvironmentError::PhaseInventoryZeroMaterialVersion);
        }
        Ok(Self { material_id, material_version, phase, quantity })
    }

    pub fn material_id(&self) -> &crate::identity::MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn phase(&self) -> PatchMaterialPhase { self.phase }
    pub const fn quantity(&self) -> MaterialQuantity { self.quantity }
}

/// Resolved per-patch phase-volume accounting.
///
/// These are explicit volumes, not values inferred from material mass. The
/// optional unoccupied/non-liquid component is present only when the selected
/// physical abstraction represents that space separately. A missing ledger is
/// distinct from a ledger whose phase volumes are explicitly zero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PatchPhaseVolumes {
    aqueous: VolumeCubicMetre,
    mineral_solid: VolumeCubicMetre,
    organic_particles: VolumeCubicMetre,
    other_occupied: VolumeCubicMetre,
    unoccupied_non_liquid: Option<VolumeCubicMetre>,
}

impl PatchPhaseVolumes {
    pub fn new(
        aqueous: VolumeCubicMetre,
        mineral_solid: VolumeCubicMetre,
        organic_particles: VolumeCubicMetre,
        other_occupied: VolumeCubicMetre,
        unoccupied_non_liquid: Option<VolumeCubicMetre>,
    ) -> Result<Self, EnvironmentError> {
        let volumes = Self {
            aqueous,
            mineral_solid,
            organic_particles,
            other_occupied,
            unoccupied_non_liquid,
        };
        // Reject arithmetic overflow at construction; capacity is checked by
        // World::new, where the patch's actual geometry is available.
        volumes.represented_volume()?;
        Ok(volumes)
    }

    pub const fn aqueous(self) -> VolumeCubicMetre {
        self.aqueous
    }

    pub const fn mineral_solid(self) -> VolumeCubicMetre {
        self.mineral_solid
    }

    pub const fn organic_particles(self) -> VolumeCubicMetre {
        self.organic_particles
    }

    pub const fn other_occupied(self) -> VolumeCubicMetre {
        self.other_occupied
    }

    pub const fn unoccupied_non_liquid(self) -> Option<VolumeCubicMetre> {
        self.unoccupied_non_liquid
    }

    /// Sum of mutually exclusive occupied phases, including aqueous volume.
    pub fn occupied_volume(self) -> Result<VolumeCubicMetre, EnvironmentError> {
        self.aqueous
            .checked_add(self.mineral_solid)
            .and_then(|sum| sum.checked_add(self.organic_particles))
            .and_then(|sum| sum.checked_add(self.other_occupied))
            .map_err(|_| EnvironmentError::PhaseVolumeArithmeticOverflow)
    }

    /// Sum of every explicitly represented phase/space category.
    pub fn represented_volume(self) -> Result<VolumeCubicMetre, EnvironmentError> {
        let occupied = self.occupied_volume()?;
        match self.unoccupied_non_liquid {
            Some(unoccupied) => occupied
                .checked_add(unoccupied)
                .map_err(|_| EnvironmentError::PhaseVolumeArithmeticOverflow),
            None => Ok(occupied),
        }
    }
}

/// Source provenance for an uncertain patch phase-volume ledger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchPhaseVolumeEvidence {
    source_reference: String,
    context: String,
}

impl PatchPhaseVolumeEvidence {
    pub fn new(
        source_reference: impl Into<String>,
        context: impl Into<String>,
    ) -> Result<Self, EnvironmentError> {
        let source_reference = source_reference.into();
        let context = context.into();
        if source_reference.trim().is_empty() || context.trim().is_empty() {
            return Err(EnvironmentError::InvalidPhaseVolumeEvidence);
        }
        Ok(Self { source_reference, context })
    }
    pub fn source_reference(&self) -> &str { &self.source_reference }
    pub fn context(&self) -> &str { &self.context }
}

/// Whether an interval-valued phase-volume ledger is guaranteed to fit
/// the geometric patch capacity or remains possible but not guaranteed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseVolumeCapacityStatus {
    GuaranteedWithinCapacity,
    PotentiallyExceedsCapacity,
    DefinitelyExceedsCapacity,
}

/// Enclosing bounds for every mutually exclusive patch phase/space category.
/// Zero-volume phases are allowed; no phase volume is inferred from another.
#[derive(Debug, Clone, PartialEq)]
pub struct PatchPhaseVolumeBounds {
    aqueous: NonNegativeVolumeInterval,
    mineral_solid: NonNegativeVolumeInterval,
    organic_particles: NonNegativeVolumeInterval,
    other_occupied: NonNegativeVolumeInterval,
    unoccupied_non_liquid: Option<NonNegativeVolumeInterval>,
    evidence: PatchPhaseVolumeEvidence,
}

impl PatchPhaseVolumeBounds {
    pub fn new(
        aqueous: NonNegativeVolumeInterval,
        mineral_solid: NonNegativeVolumeInterval,
        organic_particles: NonNegativeVolumeInterval,
        other_occupied: NonNegativeVolumeInterval,
        unoccupied_non_liquid: Option<NonNegativeVolumeInterval>,
        evidence: PatchPhaseVolumeEvidence,
    ) -> Result<Self, EnvironmentError> {
        let bounds = Self { aqueous, mineral_solid, organic_particles, other_occupied, unoccupied_non_liquid, evidence };
        bounds.represented_volume()?;
        Ok(bounds)
    }

    pub const fn aqueous(&self) -> NonNegativeVolumeInterval { self.aqueous }
    pub const fn mineral_solid(&self) -> NonNegativeVolumeInterval { self.mineral_solid }
    pub const fn organic_particles(&self) -> NonNegativeVolumeInterval { self.organic_particles }
    pub const fn other_occupied(&self) -> NonNegativeVolumeInterval { self.other_occupied }
    pub const fn unoccupied_non_liquid(&self) -> Option<NonNegativeVolumeInterval> { self.unoccupied_non_liquid }
    pub fn evidence(&self) -> &PatchPhaseVolumeEvidence { &self.evidence }

    pub fn occupied_volume(&self) -> Result<NonNegativeVolumeInterval, EnvironmentError> {
        self.aqueous.checked_add(self.mineral_solid)
            .and_then(|sum| sum.checked_add(self.organic_particles))
            .and_then(|sum| sum.checked_add(self.other_occupied))
            .map_err(|_| EnvironmentError::PhaseVolumeArithmeticOverflow)
    }

    pub fn represented_volume(&self) -> Result<NonNegativeVolumeInterval, EnvironmentError> {
        let occupied = self.occupied_volume()?;
        match self.unoccupied_non_liquid {
            Some(unoccupied) => occupied.checked_add(unoccupied)
                .map_err(|_| EnvironmentError::PhaseVolumeArithmeticOverflow),
            None => Ok(occupied),
        }
    }

    pub fn capacity_status(&self, capacity: VolumeCubicMetre) -> Result<PhaseVolumeCapacityStatus, EnvironmentError> {
        let total = self.represented_volume()?;
        Ok(if total.minimum().value() > capacity.value() {
            PhaseVolumeCapacityStatus::DefinitelyExceedsCapacity
        } else if total.maximum().value() <= capacity.value() {
            PhaseVolumeCapacityStatus::GuaranteedWithinCapacity
        } else {
            PhaseVolumeCapacityStatus::PotentiallyExceedsCapacity
        })
    }
}

fn validate_phase_material_partition(
    aggregate: &[MaterialInventoryEntry],
    allocations: &[PhaseMaterialInventoryEntry],
) -> Result<(), EnvironmentError> {
    let mut seen = HashSet::new();
    for allocation in allocations {
        let key = (allocation.material_id().clone(), allocation.material_version(), allocation.phase());
        if !seen.insert(key) {
            return Err(EnvironmentError::DuplicatePhaseMaterialAllocation);
        }
        if !aggregate.iter().any(|entry| {
            entry.material_id() == allocation.material_id()
                && entry.material_version() == allocation.material_version()
        }) {
            return Err(EnvironmentError::PhaseAllocationWithoutAggregateInventory);
        }
    }

    for inventory in aggregate {
        let matching: Vec<_> = allocations.iter().filter(|entry| {
            entry.material_id() == inventory.material_id()
                && entry.material_version() == inventory.material_version()
        }).collect();
        if matching.is_empty() {
            return Err(EnvironmentError::PhasePartitionIncomplete);
        }
        let mut total = matching[0].quantity();
        for allocation in matching.iter().skip(1) {
            total = total.checked_add(allocation.quantity())
                .map_err(|_| EnvironmentError::PhaseInventoryQuantityMismatch)?;
        }
        if total != inventory.quantity() {
            return Err(EnvironmentError::PhaseInventoryQuantityMismatch);
        }
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
pub struct Patch {
    id: PatchId,
    coordinate: PatchCoordinate,
    material_inventories: Vec<MaterialInventoryEntry>,
    conditions: EnvironmentalConditions,
    phase_volumes: Option<PatchPhaseVolumes>,
    phase_volume_bounds: Option<PatchPhaseVolumeBounds>,
    phase_material_inventories: Option<Vec<PhaseMaterialInventoryEntry>>,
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
            phase_volumes: None,
            phase_volume_bounds: None,
            phase_material_inventories: None,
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
    /// Attach a resolved phase-volume ledger. Capacity validation occurs when
    /// the patch is admitted to a World with known geometry.
    pub fn with_phase_volumes(mut self, phase_volumes: PatchPhaseVolumes) -> Self {
        self.phase_volumes = Some(phase_volumes);
        self.phase_volume_bounds = None;
        self
    }

    /// Attach interval-valued phase-volume source evidence. Exact point-valued
    /// phase volumes are cleared so the two representations cannot conflict.
    pub fn with_phase_volume_bounds(mut self, bounds: PatchPhaseVolumeBounds) -> Self {
        self.phase_volumes = None;
        self.phase_volume_bounds = Some(bounds);
        self
    }
    pub const fn phase_volumes(&self) -> Option<&PatchPhaseVolumes> {
        self.phase_volumes.as_ref()
    }
    pub const fn phase_volume_bounds(&self) -> Option<&PatchPhaseVolumeBounds> {
        self.phase_volume_bounds.as_ref()
    }

    /// Attach a complete, explicit partition of every aggregate material
    /// inventory across physical phases. No phase allocation is inferred.
    pub fn with_phase_material_inventories(
        mut self,
        allocations: Vec<PhaseMaterialInventoryEntry>,
    ) -> Result<Self, EnvironmentError> {
        validate_phase_material_partition(&self.material_inventories, &allocations)?;
        self.phase_material_inventories = Some(allocations);
        Ok(self)
    }

    pub fn phase_material_inventories(&self) -> Option<&[PhaseMaterialInventoryEntry]> {
        self.phase_material_inventories.as_deref()
    }

    /// Exact-version aqueous allocation, available only when a complete phase
    /// partition has been supplied and reconciled to aggregate patch stock.
    pub fn aqueous_material_inventory(&self) -> Option<impl Iterator<Item = &PhaseMaterialInventoryEntry>> {
        self.phase_material_inventories.as_ref().map(|entries| {
            entries.iter().filter(|entry| entry.phase() == PatchMaterialPhase::Aqueous)
        })
    }

    /// Return this patch with a replacement authoritative inventory. Identity,
    /// coordinate, conditions and resolved phase-volume state are preserved.
    pub fn with_material_inventories(
        self,
        material_inventories: Vec<MaterialInventoryEntry>,
    ) -> Result<Self, EnvironmentError> {
        let mut replacement = Self::new(
            self.id,
            self.coordinate,
            material_inventories,
            self.conditions,
        )?;
        replacement.phase_volumes = self.phase_volumes;
        replacement.phase_volume_bounds = self.phase_volume_bounds;
        if let Some(allocations) = self.phase_material_inventories {
            replacement = replacement.with_phase_material_inventories(allocations)?;
        }
        Ok(replacement)
    }
}

/// Continuous world-frame Cartesian position in metres. Coordinates may be
/// negative; this is a location, not a nonnegative physical length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldPosition {
    x: f64,
    y: f64,
}

impl WorldPosition {
    pub fn new(x_metres: f64, y_metres: f64) -> Result<Self, EnvironmentError> {
        if !x_metres.is_finite() || !y_metres.is_finite() {
            return Err(EnvironmentError::InvalidPosition);
        }
        Ok(Self {
            x: x_metres,
            y: y_metres,
        })
    }

    pub const fn x_metres(self) -> f64 {
        self.x
    }
    pub const fn y_metres(self) -> f64 {
        self.y
    }
}

/// Explicit set of patches occupied by an organism. No shape or adjacency
/// rule is inferred from this set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpatialFootprint {
    patches: Vec<PatchCoordinate>,
}

impl SpatialFootprint {
    pub fn new(mut patches: Vec<PatchCoordinate>) -> Result<Self, EnvironmentError> {
        if patches.is_empty() {
            return Err(EnvironmentError::EmptyFootprint);
        }
        patches.sort_unstable();
        if patches.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(EnvironmentError::DuplicateFootprintPatch);
        }
        Ok(Self { patches })
    }

    pub fn patches(&self) -> &[PatchCoordinate] {
        &self.patches
    }
    pub fn contains(&self, coordinate: PatchCoordinate) -> bool {
        self.patches.binary_search(&coordinate).is_ok()
    }
}

/// Spatial state is split into continuous position, twelve-way heading and
/// explicit occupied-patch footprint. The footprint is not derived from
/// position or heading.
#[derive(Debug, Clone, PartialEq)]
pub struct OrganismSpatialState {
    position: WorldPosition,
    heading: OrganismHeading,
    footprint: SpatialFootprint,
}

impl OrganismSpatialState {
    pub const fn new(
        position: WorldPosition,
        heading: OrganismHeading,
        footprint: SpatialFootprint,
    ) -> Self {
        Self {
            position,
            heading,
            footprint,
        }
    }

    pub const fn position(&self) -> WorldPosition {
        self.position
    }
    pub const fn heading(&self) -> OrganismHeading {
        self.heading
    }
    pub fn footprint(&self) -> &SpatialFootprint {
        &self.footprint
    }
}

/// Each entry is the complete occupied-patch footprint at one point in a
/// proposed path. Vector order is path-sample order; no elapsed time or sample
/// duration is implied. Repeated footprints are allowed and represent repeated
/// occupancy samples, not a movement-rate or pause rule. The caller supplies
/// the path trace; the engine does not invent interpolation or body shape.
#[derive(Debug, Clone, PartialEq)]
pub struct MovementProposal {
    destination_position: WorldPosition,
    destination_heading: OrganismHeading,
    footprint_path: Vec<SpatialFootprint>,
}

impl MovementProposal {
    pub fn new(
        destination_position: WorldPosition,
        destination_heading: OrganismHeading,
        footprint_path: Vec<SpatialFootprint>,
    ) -> Result<Self, EnvironmentError> {
        if footprint_path.is_empty() {
            return Err(EnvironmentError::EmptyMovementPath);
        }
        Ok(Self {
            destination_position,
            destination_heading,
            footprint_path,
        })
    }

    pub const fn destination_position(&self) -> WorldPosition {
        self.destination_position
    }
    pub const fn destination_heading(&self) -> OrganismHeading {
        self.destination_heading
    }
    pub fn footprint_path(&self) -> &[SpatialFootprint] {
        &self.footprint_path
    }
}

/// Authoritative for patch-occupancy membership only. This index retains the
/// latest validated spatial projection supplied by the organism owner
/// (position, heading and explicit footprint) for collision checking; it is
/// not the organism's authoritative biological/location record. Integrated
/// cross-owner changes must be committed atomically by the relevant owners.
/// Registration and movement are all-or-nothing: validation completes before
/// any occupancy is changed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpatialOccupancy {
    world_id: Option<WorldId>,
    organisms: HashMap<OrganismId, OrganismSpatialState>,
    occupied_by: HashMap<PatchCoordinate, HashSet<OrganismId>>,
}

impl SpatialOccupancy {
    pub fn new() -> Self {
        Self::default()
    }

    fn validate_footprint(
        world: &World,
        footprint: &SpatialFootprint,
    ) -> Result<(), EnvironmentError> {
        for coordinate in footprint.patches() {
            if world.patch_at(*coordinate).is_none() {
                return Err(EnvironmentError::CoordinateNotPresent);
            }
        }
        Ok(())
    }

    pub fn register(
        &mut self,
        world: &World,
        organism_id: OrganismId,
        state: OrganismSpatialState,
    ) -> Result<(), EnvironmentError> {
        if self
            .world_id
            .as_ref()
            .is_some_and(|world_id| world_id != world.id())
        {
            return Err(EnvironmentError::WorldMismatch);
        }
        if self.organisms.contains_key(&organism_id) {
            return Err(EnvironmentError::DuplicateOrganismId);
        }
        Self::validate_footprint(world, &state.footprint)?;
        for coordinate in state.footprint.patches() {
            self.occupied_by
                .entry(*coordinate)
                .or_default()
                .insert(organism_id.clone());
        }
        self.organisms.insert(organism_id, state);
        self.world_id.get_or_insert_with(|| world.id().clone());
        Ok(())
    }

    /// Validate every explicitly supplied intermediate footprint, including
    /// the destination. Existing occupancy by the moving organism is allowed;
    /// occupancy by any other organism blocks the proposal.
    pub fn validate_movement(
        &self,
        world: &World,
        organism_id: &OrganismId,
        proposal: &MovementProposal,
    ) -> Result<OrganismSpatialState, EnvironmentError> {
        if self
            .world_id
            .as_ref()
            .is_some_and(|world_id| world_id != world.id())
        {
            return Err(EnvironmentError::WorldMismatch);
        }
        let current = self
            .organisms
            .get(organism_id)
            .ok_or(EnvironmentError::OrganismNotRegistered)?;
        if proposal.footprint_path.first() != Some(&current.footprint) {
            return Err(EnvironmentError::MovementPathDoesNotStartAtCurrentFootprint);
        }
        for footprint in &proposal.footprint_path {
            Self::validate_footprint(world, footprint)?;
            // Patch footprints are a 2-D visualization/spatial index only.
            // Overlap between organisms is explicitly permitted.
        }
        let destination_footprint = proposal
            .footprint_path
            .last()
            .expect("constructor rejects an empty movement path")
            .clone();
        Ok(OrganismSpatialState::new(
            proposal.destination_position,
            proposal.destination_heading,
            destination_footprint,
        ))
    }

    /// Commit a previously validated proposal. The full path is revalidated
    /// against current occupancy before any mutation, preventing stale checks.
    pub fn move_organism(
        &mut self,
        world: &World,
        organism_id: &OrganismId,
        proposal: &MovementProposal,
    ) -> Result<(), EnvironmentError> {
        let destination = self.validate_movement(world, organism_id, proposal)?;
        let old = self
            .organisms
            .get(organism_id)
            .ok_or(EnvironmentError::OrganismNotRegistered)?;
        for coordinate in old.footprint.patches() {
            if let Some(owners) = self.occupied_by.get_mut(coordinate) {
                owners.remove(organism_id);
                if owners.is_empty() {
                    self.occupied_by.remove(coordinate);
                }
            }
        }
        for coordinate in destination.footprint.patches() {
            self.occupied_by
                .entry(*coordinate)
                .or_default()
                .insert(organism_id.clone());
        }
        self.organisms.insert(organism_id.clone(), destination);
        Ok(())
    }

    /// Return the validated spatial projection held by this occupancy index,
    /// not an authoritative organism-domain state record.
    pub fn state(&self, organism_id: &OrganismId) -> Option<&OrganismSpatialState> {
        self.organisms.get(organism_id)
    }

    /// Return all organisms whose 2-D projected footprint includes a patch.
    pub fn occupants(&self, coordinate: PatchCoordinate) -> impl Iterator<Item = &OrganismId> {
        self.occupied_by.get(&coordinate).into_iter().flat_map(|owners| owners.iter())
    }

    /// Compatibility accessor for patches with exactly one occupant. Returns
    /// None for empty patches and for overlapping footprints; use occupants().
    pub fn occupant(&self, coordinate: PatchCoordinate) -> Option<&OrganismId> {
        let owners = self.occupied_by.get(&coordinate)?;
        (owners.len() == 1).then(|| owners.iter().next()).flatten()
    }

    /// Remove the organism's spatial projection and its occupancy entries.
    /// The caller remains responsible for coordinating the organism owner's
    /// authoritative lifecycle/state transition.
    pub fn remove(&mut self, organism_id: &OrganismId) -> Option<OrganismSpatialState> {
        let state = self.organisms.remove(organism_id)?;
        for coordinate in state.footprint.patches() {
            if let Some(owners) = self.occupied_by.get_mut(coordinate) {
                owners.remove(organism_id);
                if owners.is_empty() {
                    self.occupied_by.remove(coordinate);
                }
            }
        }
        Some(state)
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
            if let Some(phase_volumes) = patch.phase_volumes() {
                if phase_volumes.represented_volume()?.value() > geometry.patch_volume().value() {
                    return Err(EnvironmentError::PhaseVolumeExceedsCapacity);
                }
            }
            if let Some(bounds) = patch.phase_volume_bounds() {
                if bounds.capacity_status(geometry.patch_volume())?
                    == PhaseVolumeCapacityStatus::DefinitelyExceedsCapacity {
                    return Err(EnvironmentError::PhaseVolumeExceedsCapacity);
                }
            }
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

    /// Return a revalidated World with exactly one existing patch replaced.
    /// The replacement must retain the original patch identity and coordinate.
    pub fn replace_patch(&self, replacement: Patch) -> Result<Self, EnvironmentError> {
        let index = self.patches.iter().position(|patch| {
            patch.id() == replacement.id() && patch.coordinate() == replacement.coordinate()
        }).ok_or(EnvironmentError::CoordinateNotPresent)?;
        let mut patches = self.patches.clone();
        patches[index] = replacement;
        Self::new(self.id.clone(), self.geometry, self.boundary.clone(), patches)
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
    PhaseInventoryZeroMaterialVersion,
    DuplicatePhaseMaterialAllocation,
    PhaseAllocationWithoutAggregateInventory,
    PhasePartitionIncomplete,
    PhaseInventoryQuantityMismatch,
    PhaseVolumeArithmeticOverflow,
    PhaseVolumeExceedsCapacity,
    InvalidPhaseVolumeEvidence,
    InvalidPosition,
    EmptyFootprint,
    DuplicateFootprintPatch,
    EmptyMovementPath,
    DuplicateOrganismId,
    OrganismNotRegistered,
    MovementPathDoesNotStartAtCurrentFootprint,
    WorldMismatch,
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
            Self::InvalidPosition => f.write_str("world position coordinates must be finite"),
            Self::EmptyFootprint => {
                f.write_str("organism footprint must occupy at least one patch")
            }
            Self::DuplicateFootprintPatch => {
                f.write_str("organism footprint cannot contain a patch more than once")
            }
            Self::EmptyMovementPath => {
                f.write_str("movement path must include at least its current footprint")
            }
            Self::DuplicateOrganismId => {
                f.write_str("organism is already registered in spatial occupancy")
            }
            Self::OrganismNotRegistered => {
                f.write_str("organism is not registered in spatial occupancy")
            }
            Self::MovementPathDoesNotStartAtCurrentFootprint => {
                f.write_str("movement path must begin at the organism's current footprint")
            }
            Self::WorldMismatch => {
                f.write_str("spatial occupancy cannot be used with a different world identity")
            }
            Self::DuplicateMaterialInventoryEntry => {
                f.write_str("patch contains a duplicate material inventory entry")
            }
            Self::PhaseInventoryZeroMaterialVersion => f.write_str("phase material allocation requires a nonzero material version"),
            Self::DuplicatePhaseMaterialAllocation => f.write_str("phase material allocation contains a duplicate material/version/phase entry"),
            Self::PhaseAllocationWithoutAggregateInventory => f.write_str("phase allocation references material/version absent from aggregate patch inventory"),
            Self::PhasePartitionIncomplete => f.write_str("phase material partition does not allocate every aggregate material inventory"),
            Self::PhaseInventoryQuantityMismatch => f.write_str("phase allocations do not exactly reconcile to aggregate material quantity and basis"),
            Self::PhaseVolumeArithmeticOverflow => {
                f.write_str("patch phase-volume accounting overflowed")
            }
            Self::PhaseVolumeExceedsCapacity => {
                f.write_str("represented patch phase volumes exceed geometric capacity")
            },
            Self::InvalidPhaseVolumeEvidence => {
                f.write_str("uncertain patch phase-volume ledger requires a source reference and context")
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
    fn phase_material_partition_reconciles_exact_material_version_and_quantity() {
        let material = MaterialDefinitionId::new("glucose").unwrap();
        let aggregate = MaterialInventoryEntry::new(
            material.clone(), 2,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(10.0).unwrap()),
        ).unwrap();
        let patch = Patch::new(
            PatchId::new("phase-partition").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![aggregate],
            conditions(),
        ).unwrap().with_phase_material_inventories(vec![
            PhaseMaterialInventoryEntry::new(
                material.clone(), 2, PatchMaterialPhase::Aqueous,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
            ).unwrap(),
            PhaseMaterialInventoryEntry::new(
                material.clone(), 2, PatchMaterialPhase::OrganicParticles,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(7.0).unwrap()),
            ).unwrap(),
        ]).unwrap();

        let aqueous: Vec<_> = patch.aqueous_material_inventory().unwrap().collect();
        assert_eq!(aqueous.len(), 1);
        assert_eq!(aqueous[0].material_id(), &material);
        assert_eq!(aqueous[0].material_version(), 2);
        assert_eq!(aqueous[0].quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()));
    }

    #[test]
    fn phase_material_partition_rejects_incomplete_duplicate_and_mismatched_allocations() {
        let material = MaterialDefinitionId::new("glucose").unwrap();
        let aggregate = MaterialInventoryEntry::new(
            material.clone(), 1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap()),
        ).unwrap();
        let base = Patch::new(
            PatchId::new("bad-phase-partition").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![aggregate],
            conditions(),
        ).unwrap();

        let allocation = || PhaseMaterialInventoryEntry::new(
            material.clone(), 1, PatchMaterialPhase::Aqueous,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap()),
        ).unwrap();
        assert_eq!(
            base.clone().with_phase_material_inventories(vec![]).unwrap_err(),
            EnvironmentError::PhasePartitionIncomplete
        );
        assert_eq!(
            base.clone().with_phase_material_inventories(vec![allocation(), allocation()]).unwrap_err(),
            EnvironmentError::DuplicatePhaseMaterialAllocation
        );
        let wrong_total = PhaseMaterialInventoryEntry::new(
            material, 1, PatchMaterialPhase::Aqueous,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap()),
        ).unwrap();
        assert_eq!(
            base.with_phase_material_inventories(vec![wrong_total]).unwrap_err(),
            EnvironmentError::PhaseInventoryQuantityMismatch
        );
    }

    #[test]
    fn phase_material_partition_never_converts_between_quantity_bases() {
        let material = MaterialDefinitionId::new("glucose").unwrap();
        let aggregate = MaterialInventoryEntry::new(
            material.clone(), 1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        ).unwrap();
        let patch = Patch::new(
            PatchId::new("basis-mismatch").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![aggregate],
            conditions(),
        ).unwrap();
        let mass_allocation = PhaseMaterialInventoryEntry::new(
            material, 1, PatchMaterialPhase::Aqueous,
            MaterialQuantity::Mass(crate::quantity::MassKg::new(1.0).unwrap()),
        ).unwrap();
        assert_eq!(
            patch.with_phase_material_inventories(vec![mass_allocation]).unwrap_err(),
            EnvironmentError::PhaseInventoryQuantityMismatch
        );
    }

    #[test]
    fn geometry_rejects_positive_inputs_whose_derived_dimensions_underflow_to_zero() {
        let smallest_positive = f64::from_bits(1);
        assert_eq!(
            WorldGeometry::new(
                LengthMetre::new(smallest_positive).unwrap(),
                LengthMetre::new(1.0).unwrap(),
                WorldOrigin::new(0.0, 0.0).unwrap(),
            ),
            Err(EnvironmentError::InvalidGeometry)
        );
        assert_eq!(
            WorldGeometry::new(
                LengthMetre::new(0.5).unwrap(),
                LengthMetre::new(smallest_positive).unwrap(),
                WorldOrigin::new(0.0, 0.0).unwrap(),
            ),
            Err(EnvironmentError::InvalidGeometry)
        );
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
        assert!((g.side_length().value() - 1.0 / 3.0_f64.sqrt()).abs() < 1e-12);
        assert_eq!(g.flat_to_flat_diameter().value(), 1.0);
        assert!((g.point_to_point_diameter().value() - 2.0 / 3.0_f64.sqrt()).abs() < 1e-12);
        assert!((g.patch_area().value() - 3.0_f64.sqrt() / 2.0).abs() < 1e-12);
        assert!((g.patch_volume().value() - 3.0_f64.sqrt()).abs() < 1e-12);
        assert!((g.shared_edge_length().value() - g.side_length().value()).abs() < 1e-12);
    }

    #[test]
    fn geometry_outputs_preserve_dimensional_quantity_types() {
        let g = geometry();
        let side_length: LengthMetre = g.side_length();
        let area: AreaSquareMetre = g.patch_area();
        let volume: VolumeCubicMetre = g.patch_volume();
        let center: WorldPosition = g.patch_center(PatchCoordinate::new(1, 0)).unwrap();

        assert!((side_length.value() - 1.0 / 3.0_f64.sqrt()).abs() < 1e-12);
        assert!((area.value() - 3.0_f64.sqrt() / 2.0).abs() < 1e-12);
        assert!((volume.value() - 3.0_f64.sqrt()).abs() < 1e-12);
        assert_eq!(center.x_metres(), 1.0);
        assert_eq!(center.y_metres(), 0.0);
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
            WorldPosition::new(10.0, -3.0).unwrap()
        );
        let east = g.patch_center(PatchCoordinate::new(1, 0)).unwrap();
        assert_eq!(east.x_metres(), 12.0);
        assert_eq!(east.y_metres(), -3.0);
        let north_east = g.patch_center(PatchCoordinate::new(0, 1)).unwrap();
        assert_eq!(north_east.x_metres(), 11.0);
        assert!((north_east.y_metres() - (-3.0 + 3.0_f64.sqrt())).abs() < 1e-12);
    }

    #[test]
    fn m1_reference_geometry_pins_approved_100_micrometre_depth_and_one_nanolitre_volume() {
        let geometry = WorldGeometry::m1_reference(WorldOrigin::new(0.0, 0.0).unwrap()).unwrap();

        assert!((geometry.center_distance().value() - 107.456_993_182_354_2e-6).abs() < 1.0e-15);
        assert!((geometry.effective_depth().value() - 100.0e-6).abs() < 1.0e-15);
        assert!((geometry.patch_area().value() - 1.0e-8).abs() < 1.0e-23);
        assert!((geometry.patch_volume().value() - 1.0e-12).abs() < 1.0e-27);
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
            let distance = (position.x_metres() - center.x_metres())
                .hypot(position.y_metres() - center.y_metres());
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

    fn spatial_world() -> World {
        World::new(
            WorldId::new("spatial-world").unwrap(),
            geometry(),
            BoundaryCondition::Closed,
            (-2..=2)
                .flat_map(|q| (-2..=2).map(move |r| (q, r)))
                .enumerate()
                .map(|(i, (q, r))| patch(q, r, &format!("p{i}")))
                .collect(),
        )
        .unwrap()
    }

    fn assert_occupancy_index_consistent(occupancy: &SpatialOccupancy) {
        let expected_occupied_count: usize = occupancy.organisms.values()
            .map(|state| state.footprint.patches().len()).sum();
        assert_eq!(occupancy.occupied_by.values().map(HashSet::len).sum::<usize>(), expected_occupied_count);
        for (organism_id, state) in &occupancy.organisms {
            for coordinate in state.footprint.patches() {
                assert!(occupancy.occupied_by.get(coordinate).is_some_and(|owners| owners.contains(organism_id)));
            }
        }
        for (coordinate, owners) in &occupancy.occupied_by {
            assert!(!owners.is_empty());
            for organism_id in owners {
                let state = occupancy.organisms.get(organism_id)
                    .expect("every patch owner must be registered");
                assert!(state.footprint.contains(*coordinate));
            }
        }
    }

    fn footprint(coords: &[(i32, i32)]) -> SpatialFootprint {
        SpatialFootprint::new(
            coords
                .iter()
                .map(|(q, r)| PatchCoordinate::new(*q, *r))
                .collect(),
        )
        .unwrap()
    }

    #[test]
    fn spatial_position_accepts_negative_world_coordinates_but_rejects_nonfinite() {
        let position = WorldPosition::new(-3.5, 2.25).unwrap();
        assert_eq!(position.x_metres(), -3.5);
        assert_eq!(position.y_metres(), 2.25);
        assert!(WorldPosition::new(f64::NAN, 0.0).is_err());
        assert!(WorldPosition::new(0.0, f64::INFINITY).is_err());
    }

    #[test]
    fn explicit_footprint_is_unique_nonempty_and_not_shape_inferred() {
        assert_eq!(
            SpatialFootprint::new(vec![]).unwrap_err(),
            EnvironmentError::EmptyFootprint
        );
        assert_eq!(
            SpatialFootprint::new(vec![PatchCoordinate::new(0, 0), PatchCoordinate::new(0, 0)])
                .unwrap_err(),
            EnvironmentError::DuplicateFootprintPatch
        );
        let f = footprint(&[(1, 0), (0, 0), (0, 1)]);
        assert_eq!(
            f.patches(),
            &[
                PatchCoordinate::new(0, 0),
                PatchCoordinate::new(0, 1),
                PatchCoordinate::new(1, 0)
            ]
        );
    }

    #[test]
    fn organism_position_heading_and_explicit_footprint_are_independent() {
        let position = WorldPosition::new(-0.25, 0.5).unwrap();
        let heading = OrganismHeading::H30;
        let initial_footprint = footprint(&[(0, 0), (1, 0)]);

        let baseline = OrganismSpatialState::new(position, heading, initial_footprint.clone());
        let moved_position = OrganismSpatialState::new(
            WorldPosition::new(4.0, -2.0).unwrap(),
            heading,
            initial_footprint.clone(),
        );
        let changed_heading =
            OrganismSpatialState::new(position, OrganismHeading::H210, initial_footprint.clone());
        let changed_footprint = OrganismSpatialState::new(position, heading, footprint(&[(0, 1)]));

        assert_ne!(baseline.position(), moved_position.position());
        assert_eq!(baseline.heading(), moved_position.heading());
        assert_eq!(baseline.footprint(), moved_position.footprint());

        assert_eq!(baseline.position(), changed_heading.position());
        assert_ne!(baseline.heading(), changed_heading.heading());
        assert_eq!(baseline.footprint(), changed_heading.footprint());

        assert_eq!(baseline.position(), changed_footprint.position());
        assert_eq!(baseline.heading(), changed_footprint.heading());
        assert_ne!(baseline.footprint(), changed_footprint.footprint());
    }

    #[test]
    fn occupancy_registration_rejects_missing_patches_and_overlap() {
        let world = spatial_world();
        let mut occupancy = SpatialOccupancy::new();
        let first = OrganismId::new("org-a").unwrap();
        let second = OrganismId::new("org-b").unwrap();
        let state = OrganismSpatialState::new(
            WorldPosition::new(-0.25, 0.5).unwrap(),
            OrganismHeading::H30,
            footprint(&[(0, 0), (1, 0)]),
        );
        occupancy
            .register(&world, first.clone(), state.clone())
            .unwrap();
        assert_eq!(
            occupancy
                .register(&world, first.clone(), state.clone())
                .unwrap_err(),
            EnvironmentError::DuplicateOrganismId
        );
        let overlap = OrganismSpatialState::new(
            WorldPosition::new(1.0, 1.0).unwrap(),
            OrganismHeading::H90,
            footprint(&[(1, 0), (1, 1)]),
        );
        occupancy.register(&world, second.clone(), overlap).unwrap();
        assert_eq!(occupancy.occupants(PatchCoordinate::new(1, 0)).count(), 2);
        assert_eq!(occupancy.occupant(PatchCoordinate::new(1, 0)), None);
        let outside = OrganismSpatialState::new(
            WorldPosition::new(10.0, 10.0).unwrap(),
            OrganismHeading::H0,
            footprint(&[(99, 99)]),
        );
        assert_eq!(
            occupancy.register(&world, OrganismId::new("outside").unwrap(), outside).unwrap_err(),
            EnvironmentError::CoordinateNotPresent
        );
    }

    #[test]
    fn movement_checks_every_supplied_full_footprint_before_atomic_commit() {
        let world = spatial_world();
        let mut occupancy = SpatialOccupancy::new();
        let moving = OrganismId::new("moving").unwrap();
        let blocker = OrganismId::new("blocker").unwrap();
        occupancy
            .register(
                &world,
                moving.clone(),
                OrganismSpatialState::new(
                    WorldPosition::new(-1.0, 0.0).unwrap(),
                    OrganismHeading::H0,
                    footprint(&[(0, 0), (1, 0)]),
                ),
            )
            .unwrap();
        occupancy
            .register(
                &world,
                blocker.clone(),
                OrganismSpatialState::new(
                    WorldPosition::new(2.0, 0.0).unwrap(),
                    OrganismHeading::H180,
                    footprint(&[(2, 0)]),
                ),
            )
            .unwrap();

        let proposal = MovementProposal::new(
            WorldPosition::new(1.0, 0.0).unwrap(),
            OrganismHeading::H30,
            vec![footprint(&[(0, 0), (1, 0)]), footprint(&[(1, 0), (2, 0)])],
        )
        .unwrap();
        let projected = occupancy.validate_movement(&world, &moving, &proposal).unwrap();
        assert_eq!(projected.footprint(), &footprint(&[(1, 0), (2, 0)]));
        assert_eq!(occupancy.occupants(PatchCoordinate::new(2, 0)).count(), 1);
        assert_eq!(
            occupancy.state(&moving).unwrap().footprint(),
            &footprint(&[(0, 0), (1, 0)])
        );
        assert_eq!(
            occupancy.occupant(PatchCoordinate::new(0, 0)),
            Some(&moving)
        );
        assert_eq!(
            occupancy.occupants(PatchCoordinate::new(2, 0)).count(),
            2
        );

        let clear_proposal = MovementProposal::new(
            WorldPosition::new(0.5, 0.5).unwrap(),
            OrganismHeading::H30,
            vec![footprint(&[(0, 0), (1, 0)]), footprint(&[(0, 1), (1, 1)])],
        )
        .unwrap();
        occupancy
            .move_organism(&world, &moving, &clear_proposal)
            .unwrap();
        assert_eq!(
            occupancy.state(&moving).unwrap().position(),
            WorldPosition::new(0.5, 0.5).unwrap()
        );
        assert_eq!(
            occupancy.state(&moving).unwrap().heading(),
            OrganismHeading::H30
        );
        assert_eq!(occupancy.occupant(PatchCoordinate::new(0, 0)), None);
        assert_eq!(occupancy.occupant(PatchCoordinate::new(1, 0)), None);
        assert_eq!(occupancy.occupant(PatchCoordinate::new(2, 0)), Some(&blocker));
        assert_eq!(
            occupancy.occupant(PatchCoordinate::new(0, 1)),
            Some(&moving)
        );
    }

    #[test]
    fn occupancy_is_bound_to_the_world_where_it_was_created() {
        let world = spatial_world();
        let other_world = World::new(
            WorldId::new("different-world").unwrap(),
            geometry(),
            BoundaryCondition::Closed,
            vec![patch(0, 0, "same-coordinate")],
        )
        .unwrap();
        let mut occupancy = SpatialOccupancy::new();
        let organism = OrganismId::new("world-bound-organism").unwrap();
        occupancy
            .register(
                &world,
                organism.clone(),
                OrganismSpatialState::new(
                    WorldPosition::new(0.0, 0.0).unwrap(),
                    OrganismHeading::H0,
                    footprint(&[(0, 0)]),
                ),
            )
            .unwrap();

        let state = OrganismSpatialState::new(
            WorldPosition::new(1.0, 0.0).unwrap(),
            OrganismHeading::H30,
            footprint(&[(0, 0)]),
        );
        assert_eq!(
            occupancy.register(&other_world, OrganismId::new("other").unwrap(), state),
            Err(EnvironmentError::WorldMismatch)
        );

        let proposal = MovementProposal::new(
            WorldPosition::new(1.0, 0.0).unwrap(),
            OrganismHeading::H30,
            vec![footprint(&[(0, 0)])],
        )
        .unwrap();
        assert_eq!(
            occupancy.validate_movement(&other_world, &organism, &proposal),
            Err(EnvironmentError::WorldMismatch)
        );
        assert_eq!(
            occupancy.occupant(PatchCoordinate::new(0, 0)),
            Some(&organism)
        );
    }

    #[test]
    fn movement_commit_preserves_all_organism_states_and_overlapping_occupancy() {
        let world = spatial_world();
        let mut occupancy = SpatialOccupancy::new();
        let moving = OrganismId::new("moving-atomic").unwrap();
        let blocker = OrganismId::new("blocker-atomic").unwrap();
        let moving_state = OrganismSpatialState::new(
            WorldPosition::new(-1.0, 0.0).unwrap(),
            OrganismHeading::H0,
            footprint(&[(0, 0), (1, 0)]),
        );
        let blocker_state = OrganismSpatialState::new(
            WorldPosition::new(2.0, 0.0).unwrap(),
            OrganismHeading::H180,
            footprint(&[(2, 0)]),
        );
        occupancy
            .register(&world, moving.clone(), moving_state.clone())
            .unwrap();
        occupancy
            .register(&world, blocker.clone(), blocker_state.clone())
            .unwrap();

        let proposal = MovementProposal::new(
            WorldPosition::new(2.0, 0.0).unwrap(),
            OrganismHeading::H90,
            vec![footprint(&[(0, 0), (1, 0)]), footprint(&[(1, 0), (2, 0)])],
        )
        .unwrap();
        occupancy.move_organism(&world, &moving, &proposal).unwrap();
        assert_eq!(occupancy.state(&moving).unwrap().footprint(), &footprint(&[(1, 0), (2, 0)]));
        assert_eq!(occupancy.state(&blocker), Some(&blocker_state));
        assert_eq!(occupancy.occupant(PatchCoordinate::new(0, 0)), None);
        assert_eq!(occupancy.occupant(PatchCoordinate::new(1, 0)), Some(&moving));
        assert_eq!(occupancy.occupants(PatchCoordinate::new(2, 0)).count(), 2);
        assert_eq!(occupancy.occupant(PatchCoordinate::new(2, 0)), None);
    }

    #[test]
    fn movement_with_partial_footprint_overlap_updates_only_changed_patches() {
        let world = spatial_world();
        let mut occupancy = SpatialOccupancy::new();
        let organism = OrganismId::new("partial-overlap").unwrap();
        occupancy
            .register(
                &world,
                organism.clone(),
                OrganismSpatialState::new(
                    WorldPosition::new(0.0, 0.0).unwrap(),
                    OrganismHeading::H0,
                    footprint(&[(0, 0), (1, 0)]),
                ),
            )
            .unwrap();
        let proposal = MovementProposal::new(
            WorldPosition::new(1.0, 0.0).unwrap(),
            OrganismHeading::H30,
            vec![footprint(&[(0, 0), (1, 0)]), footprint(&[(1, 0), (2, 0)])],
        )
        .unwrap();

        occupancy
            .move_organism(&world, &organism, &proposal)
            .unwrap();
        assert_eq!(occupancy.occupant(PatchCoordinate::new(0, 0)), None);
        assert_eq!(
            occupancy.occupant(PatchCoordinate::new(1, 0)),
            Some(&organism)
        );
        assert_eq!(
            occupancy.occupant(PatchCoordinate::new(2, 0)),
            Some(&organism)
        );
        assert_eq!(
            occupancy.state(&organism).unwrap().footprint(),
            &footprint(&[(1, 0), (2, 0)])
        );
    }

    #[test]
    fn removing_an_organism_clears_only_its_occupied_patches() {
        let world = spatial_world();
        let mut occupancy = SpatialOccupancy::new();
        let removed = OrganismId::new("removed").unwrap();
        let retained = OrganismId::new("retained").unwrap();
        let removed_state = OrganismSpatialState::new(
            WorldPosition::new(0.0, 0.0).unwrap(),
            OrganismHeading::H0,
            footprint(&[(0, 0), (1, 0)]),
        );
        occupancy
            .register(&world, removed.clone(), removed_state.clone())
            .unwrap();
        occupancy
            .register(
                &world,
                retained.clone(),
                OrganismSpatialState::new(
                    WorldPosition::new(2.0, 0.0).unwrap(),
                    OrganismHeading::H180,
                    footprint(&[(2, 0)]),
                ),
            )
            .unwrap();

        assert_eq!(occupancy.remove(&removed), Some(removed_state));
        assert!(occupancy.state(&removed).is_none());
        assert_eq!(occupancy.occupant(PatchCoordinate::new(0, 0)), None);
        assert_eq!(occupancy.occupant(PatchCoordinate::new(1, 0)), None);
        assert_eq!(
            occupancy.occupant(PatchCoordinate::new(2, 0)),
            Some(&retained)
        );
        assert_eq!(occupancy.remove(&removed), None);
    }

    #[test]
    fn failed_registration_does_not_bind_or_mutate_occupancy() {
        let world = spatial_world();
        let other_world = World::new(
            WorldId::new("registration-after-failure").unwrap(),
            geometry(),
            BoundaryCondition::Closed,
            vec![patch(0, 0, "other-patch")],
        )
        .unwrap();
        let mut occupancy = SpatialOccupancy::new();
        let invalid_state = OrganismSpatialState::new(
            WorldPosition::new(0.0, 0.0).unwrap(),
            OrganismHeading::H0,
            footprint(&[(99, 99)]),
        );
        assert_eq!(
            occupancy.register(
                &world,
                OrganismId::new("invalid-first").unwrap(),
                invalid_state,
            ),
            Err(EnvironmentError::CoordinateNotPresent)
        );

        let valid_id = OrganismId::new("valid-after-failure").unwrap();
        let valid_state = OrganismSpatialState::new(
            WorldPosition::new(0.0, 0.0).unwrap(),
            OrganismHeading::H30,
            footprint(&[(0, 0)]),
        );
        occupancy
            .register(&other_world, valid_id.clone(), valid_state.clone())
            .unwrap();
        assert_eq!(occupancy.state(&valid_id), Some(&valid_state));
        assert_eq!(
            occupancy.occupant(PatchCoordinate::new(0, 0)),
            Some(&valid_id)
        );
    }

    #[test]
    fn invalid_patch_in_a_later_movement_sample_leaves_occupancy_unchanged() {
        let world = spatial_world();
        let mut occupancy = SpatialOccupancy::new();
        let organism = OrganismId::new("invalid-path-patch").unwrap();
        let initial = OrganismSpatialState::new(
            WorldPosition::new(-0.5, 0.0).unwrap(),
            OrganismHeading::H0,
            footprint(&[(0, 0)]),
        );
        occupancy
            .register(&world, organism.clone(), initial.clone())
            .unwrap();
        let proposal = MovementProposal::new(
            WorldPosition::new(1.0, 0.0).unwrap(),
            OrganismHeading::H30,
            vec![footprint(&[(0, 0)]), footprint(&[(99, 99)])],
        )
        .unwrap();

        assert_eq!(
            occupancy.move_organism(&world, &organism, &proposal),
            Err(EnvironmentError::CoordinateNotPresent)
        );
        assert_eq!(occupancy.state(&organism), Some(&initial));
        assert_eq!(
            occupancy.occupant(PatchCoordinate::new(0, 0)),
            Some(&organism)
        );
    }

    #[test]
    fn movement_path_preserves_sample_order_and_allows_repeated_footprints() {
        let world = spatial_world();
        let mut occupancy = SpatialOccupancy::new();
        let organism = OrganismId::new("repeated-path-sample").unwrap();
        let initial_footprint = footprint(&[(0, 0)]);
        let destination_footprint = footprint(&[(1, 0)]);
        occupancy
            .register(
                &world,
                organism.clone(),
                OrganismSpatialState::new(
                    WorldPosition::new(0.0, 0.0).unwrap(),
                    OrganismHeading::H0,
                    initial_footprint.clone(),
                ),
            )
            .unwrap();
        let proposal = MovementProposal::new(
            WorldPosition::new(1.0, 0.0).unwrap(),
            OrganismHeading::H30,
            vec![
                initial_footprint.clone(),
                initial_footprint.clone(),
                destination_footprint.clone(),
            ],
        )
        .unwrap();

        assert_eq!(
            proposal.footprint_path(),
            &[
                initial_footprint.clone(),
                initial_footprint,
                destination_footprint.clone()
            ]
        );
        occupancy
            .move_organism(&world, &organism, &proposal)
            .unwrap();
        assert_eq!(
            occupancy.state(&organism).unwrap().footprint(),
            &destination_footprint
        );
    }

    #[test]
    fn occupancy_index_remains_consistent_through_adversarial_operation_sequence() {
        let world = spatial_world();
        let mut occupancy = SpatialOccupancy::new();
        let first = OrganismId::new("sequence-first").unwrap();
        let second = OrganismId::new("sequence-second").unwrap();
        let third = OrganismId::new("sequence-third").unwrap();

        occupancy
            .register(
                &world,
                first.clone(),
                OrganismSpatialState::new(
                    WorldPosition::new(0.0, 0.0).unwrap(),
                    OrganismHeading::H0,
                    footprint(&[(0, 0), (1, 0)]),
                ),
            )
            .unwrap();
        assert_occupancy_index_consistent(&occupancy);

        occupancy
            .register(
                &world,
                second.clone(),
                OrganismSpatialState::new(
                    WorldPosition::new(2.0, 0.0).unwrap(),
                    OrganismHeading::H180,
                    footprint(&[(2, 0)]),
                ),
            )
            .unwrap();
        assert_occupancy_index_consistent(&occupancy);

        occupancy.register(
            &world,
            third.clone(),
            OrganismSpatialState::new(
                WorldPosition::new(0.5, 0.5).unwrap(),
                OrganismHeading::H90,
                footprint(&[(1, 0), (2, 0)]),
            ),
        ).unwrap();
        assert_eq!(occupancy.occupants(PatchCoordinate::new(1, 0)).count(), 2);
        assert_eq!(occupancy.occupants(PatchCoordinate::new(2, 0)).count(), 2);
        assert_occupancy_index_consistent(&occupancy);

        let blocked = MovementProposal::new(
            WorldPosition::new(2.0, 0.0).unwrap(),
            OrganismHeading::H60,
            vec![footprint(&[(0, 0), (1, 0)]), footprint(&[(1, 0), (2, 0)])],
        )
        .unwrap();
        occupancy.move_organism(&world, &first, &blocked).unwrap();
        assert_eq!(occupancy.occupants(PatchCoordinate::new(2, 0)).count(), 3);
        assert_occupancy_index_consistent(&occupancy);

        let clear = MovementProposal::new(
            WorldPosition::new(0.5, 1.0).unwrap(),
            OrganismHeading::H30,
            vec![footprint(&[(1, 0), (2, 0)]), footprint(&[(0, 1), (1, 1)])],
        )
        .unwrap();
        occupancy.move_organism(&world, &first, &clear).unwrap();
        assert_occupancy_index_consistent(&occupancy);

        assert!(occupancy.remove(&second).is_some());
        assert_occupancy_index_consistent(&occupancy);
        assert!(occupancy.remove(&first).is_some());
        assert_occupancy_index_consistent(&occupancy);
        assert_eq!(occupancy.organisms.len(), 1);
        assert_eq!(occupancy.occupied_by.len(), 2);
        assert_eq!(occupancy.occupant(PatchCoordinate::new(1, 0)), Some(&third));
        assert_eq!(occupancy.occupant(PatchCoordinate::new(2, 0)), Some(&third));
        assert_eq!(occupancy.state(&third).unwrap().footprint(), &footprint(&[(1, 0), (2, 0)]));
    }

    #[test]
    fn movement_path_must_start_at_registered_footprint() {
        let world = spatial_world();
        let mut occupancy = SpatialOccupancy::new();
        let id = OrganismId::new("org").unwrap();
        occupancy
            .register(
                &world,
                id.clone(),
                OrganismSpatialState::new(
                    WorldPosition::new(0.0, 0.0).unwrap(),
                    OrganismHeading::H0,
                    footprint(&[(0, 0)]),
                ),
            )
            .unwrap();
        let proposal = MovementProposal::new(
            WorldPosition::new(1.0, 0.0).unwrap(),
            OrganismHeading::H60,
            vec![footprint(&[(1, 0)])],
        )
        .unwrap();
        assert_eq!(
            occupancy
                .validate_movement(&world, &id, &proposal)
                .unwrap_err(),
            EnvironmentError::MovementPathDoesNotStartAtCurrentFootprint
        );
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
    fn patch_phase_volume_ledger_preserves_explicit_categories_and_validates_capacity() {
        let phases = PatchPhaseVolumes::new(
            VolumeCubicMetre::new(0.8).unwrap(),
            VolumeCubicMetre::new(0.1).unwrap(),
            VolumeCubicMetre::new(0.05).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            Some(VolumeCubicMetre::new(0.2).unwrap()),
        )
        .unwrap();
        let patch = patch(0, 0, "phase-ledger").with_phase_volumes(phases);
        let world = World::new(
            WorldId::new("phase-volume-world").unwrap(),
            geometry(),
            BoundaryCondition::Closed,
            vec![patch],
        )
        .unwrap();

        let stored = world.patches()[0].phase_volumes().unwrap();
        assert_eq!(stored.aqueous().value(), 0.8);
        assert_eq!(stored.mineral_solid().value(), 0.1);
        assert_eq!(stored.organic_particles().value(), 0.05);
        assert_eq!(stored.other_occupied().value(), 0.0);
        assert_eq!(stored.unoccupied_non_liquid().unwrap().value(), 0.2);
        assert!((stored.occupied_volume().unwrap().value() - 0.95).abs() < 1e-12);
        assert!((stored.represented_volume().unwrap().value() - 1.15).abs() < 1e-12);
    }

    #[test]
    fn uncertain_phase_volume_ledger_requires_nonempty_source_provenance() {
        assert_eq!(
            PatchPhaseVolumeEvidence::new("", "bounded phase observation"),
            Err(EnvironmentError::InvalidPhaseVolumeEvidence),
        );
        assert_eq!(
            PatchPhaseVolumeEvidence::new("source:phase-volume", "  "),
            Err(EnvironmentError::InvalidPhaseVolumeEvidence),
        );
    }

    #[test]
    fn world_retains_uncertain_phase_volume_bounds_and_rejects_only_definite_overcapacity() {
        let interval = |minimum, maximum| NonNegativeVolumeInterval::new(
            VolumeCubicMetre::new(minimum).unwrap(), VolumeCubicMetre::new(maximum).unwrap(),
        ).unwrap();
        let uncertain = PatchPhaseVolumeBounds::new(
            interval(0.8, 1.5), interval(0.2, 0.5), interval(0.0, 0.0),
            interval(0.0, 0.0), None,
            PatchPhaseVolumeEvidence::new("evidence:phase-volume-bounds", "bounded phase-volume source observation").unwrap(),
        ).unwrap();
        assert_eq!(
            uncertain.capacity_status(geometry().patch_volume()).unwrap(),
            PhaseVolumeCapacityStatus::PotentiallyExceedsCapacity,
        );
        let world = World::new(
            WorldId::new("world:uncertain-phase-volume").unwrap(), geometry(),
            BoundaryCondition::Closed,
            vec![patch(0, 0, "patch:uncertain-volume").with_phase_volume_bounds(uncertain)],
        ).unwrap();
        assert_eq!(
            world.patches()[0].phase_volume_bounds().unwrap().capacity_status(geometry().patch_volume()).unwrap(),
            PhaseVolumeCapacityStatus::PotentiallyExceedsCapacity,
        );

        let definitely_over = PatchPhaseVolumeBounds::new(
            interval(1.5, 1.8), interval(0.3, 0.4), interval(0.0, 0.0),
            interval(0.0, 0.0), None,
            PatchPhaseVolumeEvidence::new("evidence:phase-volume-overcapacity", "bounded over-capacity phase-volume observation").unwrap(),
        ).unwrap();
        assert_eq!(
            World::new(
                WorldId::new("world:definite-phase-overflow").unwrap(), geometry(),
                BoundaryCondition::Closed,
                vec![patch(0, 0, "patch:definite-overflow").with_phase_volume_bounds(definitely_over)],
            ).unwrap_err(),
            EnvironmentError::PhaseVolumeExceedsCapacity,
        );
    }

    #[test]
    fn world_rejects_phase_volumes_that_exceed_patch_capacity() {
        let phases = PatchPhaseVolumes::new(
            VolumeCubicMetre::new(1.0).unwrap(),
            VolumeCubicMetre::new(0.8).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            None,
        )
        .unwrap();
        let patch = patch(0, 0, "over-capacity").with_phase_volumes(phases);
        assert_eq!(
            World::new(
                WorldId::new("over-capacity-world").unwrap(),
                geometry(),
                BoundaryCondition::Closed,
                vec![patch],
            )
            .unwrap_err(),
            EnvironmentError::PhaseVolumeExceedsCapacity
        );
    }

    #[test]
    fn world_counts_explicit_unoccupied_space_against_patch_capacity() {
        let phases = PatchPhaseVolumes::new(
            VolumeCubicMetre::new(1.0).unwrap(),
            VolumeCubicMetre::new(0.2).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            Some(VolumeCubicMetre::new(0.6).unwrap()),
        )
        .unwrap();
        let patch = patch(0, 0, "unoccupied-over-capacity").with_phase_volumes(phases);
        assert_eq!(
            World::new(
                WorldId::new("unoccupied-over-capacity-world").unwrap(),
                geometry(),
                BoundaryCondition::Closed,
                vec![patch],
            )
            .unwrap_err(),
            EnvironmentError::PhaseVolumeExceedsCapacity
        );
    }

    #[test]
    fn phase_volume_ledger_is_not_inferred_or_required_for_other_world_profiles() {
        let world = World::new(
            WorldId::new("world-without-phase-ledger").unwrap(),
            geometry(),
            BoundaryCondition::Closed,
            vec![patch(0, 0, "no-phase-ledger")],
        )
        .unwrap();
        assert!(world.patches()[0].phase_volumes().is_none());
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
