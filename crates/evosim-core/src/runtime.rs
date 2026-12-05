//! Single authoritative biological/environmental state root.
//!
//! The world, organism aggregates and spatial occupancy index live together so
//! a candidate operation can stage cross-owner effects as one VersionedState
//! value. Occupancy is an index derived from the organisms' explicit spatial
//! states and is rebuilt/validated as organisms enter this root.

use std::fmt;

use crate::{
    environment::{EnvironmentError, PatchCoordinate, SpatialOccupancy, World},
    identity::{MaterialDefinitionId, OrganismId, PatchId},
    material::{MaterialDefinitionError, MaterialInventoryEntry},
    organism::{
        InternalResourceType, OrganismMaterialState, OrganismStateAggregate,
        OrganismStateAggregateError, ResourcePoolContents, ResourcePoolError,
    },
    quantity::{MaterialQuantity, QuantityError},
};

#[derive(Debug, Clone, PartialEq)]
pub struct SimulationRuntimeState {
    world: World,
    organisms: Vec<OrganismStateAggregate>,
    spatial_occupancy: SpatialOccupancy,
}

impl SimulationRuntimeState {
    pub fn new(world: World) -> Self {
        Self {
            world,
            organisms: Vec::new(),
            spatial_occupancy: SpatialOccupancy::new(),
        }
    }

    pub fn world(&self) -> &World { &self.world }
    pub fn organisms(&self) -> &[OrganismStateAggregate] { &self.organisms }
    pub fn spatial_occupancy(&self) -> &SpatialOccupancy { &self.spatial_occupancy }

    /// Add a complete organism aggregate and register its explicit footprint.
    /// The caller normally invokes this on a cloned candidate state which is
    /// later published through the SimulationState transaction coordinator.
    pub fn register_organism(
        &mut self,
        organism: OrganismStateAggregate,
    ) -> Result<(), RuntimeStateError> {
        self.spatial_occupancy.register(
            &self.world,
            organism.organism_id().clone(),
            organism.spatial_state().clone(),
        ).map_err(RuntimeStateError::Environment)?;
        self.organisms.push(organism);
        Ok(())
    }

    /// Stage an equal-quantity transfer from one local patch inventory directly
    /// into the organism's R6 pool. This changes only the candidate runtime
    /// value; authoritative publication still requires AUD-089 commit.
    ///
    /// This is an accounting primitive, not proof of D1 physical feasibility:
    /// realizer function, gradient, uptake capacity and operation eligibility
    /// must be evaluated by the biological operation layer.
    pub fn stage_material_transfer_to_r6(
        &mut self,
        patch_coordinate: PatchCoordinate,
        organism_id: &OrganismId,
        material_id: &MaterialDefinitionId,
        material_version: u32,
        quantity: MaterialQuantity,
    ) -> Result<MaterialTransferReceipt, RuntimeStateError> {
        if !material_quantity_is_positive(quantity) {
            return Err(RuntimeStateError::NonPositiveTransfer);
        }

        let organism_index = self.organisms.iter()
            .position(|organism| organism.organism_id() == organism_id)
            .ok_or(RuntimeStateError::OrganismNotFound)?;
        let patch = self.world.patch_at(patch_coordinate)
            .ok_or(RuntimeStateError::Environment(EnvironmentError::CoordinateNotPresent))?;
        let source_patch_id = patch.id().clone();
        let source_index = patch.material_inventories().iter()
            .position(|entry| entry.material_id() == material_id)
            .ok_or(RuntimeStateError::SourceMaterialNotFound)?;
        let source_entry = &patch.material_inventories()[source_index];
        if source_entry.material_version() != material_version {
            return Err(RuntimeStateError::MaterialVersionMismatch);
        }

        let source_remainder = source_entry.quantity().checked_sub(quantity)?;
        let mut source_entries = patch.material_inventories().to_vec();
        if material_quantity_is_zero(source_remainder) {
            source_entries.remove(source_index);
        } else {
            source_entries[source_index] = MaterialInventoryEntry::new(
                material_id.clone(),
                material_version,
                source_remainder,
            )?;
        }
        let replacement_patch = patch.clone().with_material_inventories(source_entries)?;
        let replacement_world = self.world.replace_patch(replacement_patch)?;

        let organism = &self.organisms[organism_index];
        let r6 = organism.materials().resources().pool(InternalResourceType::UsableCarbohydrates);
        let mut destination_entries = match r6.contents() {
            ResourcePoolContents::Present(entries) => entries.clone(),
            ResourcePoolContents::ExplicitlyAbsent => Vec::new(),
            ResourcePoolContents::Unresolved => return Err(RuntimeStateError::UnresolvedR6),
        };
        if let Some(destination_index) = destination_entries.iter()
            .position(|entry| entry.material_id() == material_id)
        {
            let destination_entry = &destination_entries[destination_index];
            if destination_entry.material_version() != material_version {
                return Err(RuntimeStateError::MaterialVersionMismatch);
            }
            let destination_quantity = destination_entry.quantity().checked_add(quantity)?;
            destination_entries[destination_index] = MaterialInventoryEntry::new(
                material_id.clone(),
                material_version,
                destination_quantity,
            )?;
        } else {
            destination_entries.push(MaterialInventoryEntry::new(
                material_id.clone(),
                material_version,
                quantity,
            )?);
        }

        let resources = organism.materials().resources().with_pool_contents(
            InternalResourceType::UsableCarbohydrates,
            ResourcePoolContents::Present(destination_entries),
        )?;
        let materials = organism.materials().with_resources(resources)?;
        let replacement_organism = organism.with_materials(materials)?;

        // Publish only into this candidate after both owners have been rebuilt
        // and validated. No fallible work remains after the first assignment.
        self.world = replacement_world;
        self.organisms[organism_index] = replacement_organism;

        Ok(MaterialTransferReceipt {
            source_patch_id,
            organism_id: organism_id.clone(),
            material_id: material_id.clone(),
            material_version,
            quantity,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaterialTransferReceipt {
    source_patch_id: PatchId,
    organism_id: OrganismId,
    material_id: MaterialDefinitionId,
    material_version: u32,
    quantity: MaterialQuantity,
}

impl MaterialTransferReceipt {
    pub fn source_patch_id(&self) -> &PatchId { &self.source_patch_id }
    pub fn organism_id(&self) -> &OrganismId { &self.organism_id }
    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn quantity(&self) -> MaterialQuantity { self.quantity }
}

fn material_quantity_is_positive(quantity: MaterialQuantity) -> bool {
    match quantity {
        MaterialQuantity::Amount(value) => value.value() > 0.0,
        MaterialQuantity::Mass(value) => value.value() > 0.0,
        MaterialQuantity::Count(value) => value > 0,
    }
}

fn material_quantity_is_zero(quantity: MaterialQuantity) -> bool {
    match quantity {
        MaterialQuantity::Amount(value) => value.value() == 0.0,
        MaterialQuantity::Mass(value) => value.value() == 0.0,
        MaterialQuantity::Count(value) => value == 0,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeStateError {
    Environment(EnvironmentError),
    OrganismNotFound,
    SourceMaterialNotFound,
    MaterialVersionMismatch,
    UnresolvedR6,
    NonPositiveTransfer,
    Quantity(QuantityError),
    MaterialDefinition(MaterialDefinitionError),
    ResourcePool(ResourcePoolError),
    OrganismState(OrganismStateAggregateError),
}

impl From<QuantityError> for RuntimeStateError {
    fn from(error: QuantityError) -> Self { Self::Quantity(error) }
}
impl From<MaterialDefinitionError> for RuntimeStateError {
    fn from(error: MaterialDefinitionError) -> Self { Self::MaterialDefinition(error) }
}
impl From<ResourcePoolError> for RuntimeStateError {
    fn from(error: ResourcePoolError) -> Self { Self::ResourcePool(error) }
}
impl From<OrganismStateAggregateError> for RuntimeStateError {
    fn from(error: OrganismStateAggregateError) -> Self { Self::OrganismState(error) }
}

impl fmt::Display for RuntimeStateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Environment(error) => write!(f, "runtime environment validation failed: {error}"),
            Self::OrganismNotFound => f.write_str("transfer destination organism is not present in runtime state"),
            Self::SourceMaterialNotFound => f.write_str("source patch does not contain the requested material"),
            Self::MaterialVersionMismatch => f.write_str("source and destination material definition versions must match exactly"),
            Self::UnresolvedR6 => f.write_str("R6 contents are unresolved; transfer cannot safely credit them"),
            Self::NonPositiveTransfer => f.write_str("material transfer quantity must be positive"),
            Self::Quantity(error) => write!(f, "material transfer quantity validation failed: {error}"),
            Self::MaterialDefinition(error) => write!(f, "material inventory entry validation failed: {error}"),
            Self::ResourcePool(error) => write!(f, "organism resource pool validation failed: {error}"),
            Self::OrganismState(error) => write!(f, "organism aggregate validation failed: {error}"),
        }
    }
}
impl std::error::Error for RuntimeStateError {}
