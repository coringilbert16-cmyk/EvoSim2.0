//! Single authoritative biological/environmental state root.
//!
//! The world, organism aggregates and spatial occupancy index live together so
//! a candidate operation can stage cross-owner effects as one VersionedState
//! value. Occupancy is an index derived from the organisms' explicit spatial
//! states and is rebuilt/validated as organisms enter this root.

use std::fmt;

use crate::{
    environment::{EnvironmentError, SpatialOccupancy, World},
    organism::OrganismStateAggregate,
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
        ).map_err(RuntimeStateError::SpatialOccupancy)?;
        self.organisms.push(organism);
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeStateError {
    SpatialOccupancy(EnvironmentError),
}

impl fmt::Display for RuntimeStateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SpatialOccupancy(error) => write!(f, "organism cannot be registered in runtime state: {error}"),
        }
    }
}
impl std::error::Error for RuntimeStateError {}
