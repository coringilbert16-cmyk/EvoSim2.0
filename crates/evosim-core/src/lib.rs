//! Authoritative, UI-independent EvoSim2.0 simulation kernel.
//!
//! This foundation owns run provenance, an initial validated world, and the
//! simulation clock. It does not yet execute biological or environmental
//! processes.

use std::fmt;

pub mod configuration;
pub mod environment;
pub mod identity;
pub mod material;
pub mod quantity;

use configuration::{
    ConfigurationError, EnvironmentConfiguration, RunConfiguration, RunParameterSet,
};
use environment::World;
use identity::RunId;

pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const STATE_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimulationError {
    TickOverflow,
    UnsupportedConfigurationSchema { actual: u32, expected: u32 },
    InvalidConfiguration(ConfigurationError),
    InvalidSnapshot(String),
}

impl fmt::Display for SimulationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TickOverflow => write!(f, "simulation tick overflow"),
            Self::UnsupportedConfigurationSchema { actual, expected } => write!(
                f,
                "configuration schema {actual} is not supported (expected {expected})"
            ),
            Self::InvalidConfiguration(error) => {
                write!(f, "invalid run configuration: {error}")
            }
            Self::InvalidSnapshot(message) => write!(f, "invalid snapshot: {message}"),
        }
    }
}

impl std::error::Error for SimulationError {}

/// Validated run setup. Its environment and version pins are copied from one
/// immutable environment configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct SimulationConfig {
    run_configuration: RunConfiguration,
    initial_world: World,
}

impl SimulationConfig {
    pub fn new<P: RunParameterSet>(
        run_id: RunId,
        seed: u64,
        environment: &EnvironmentConfiguration<P>,
    ) -> Result<Self, SimulationError> {
        let actual_schema = environment.schema_version().value();
        if actual_schema != STATE_SCHEMA_VERSION {
            return Err(SimulationError::UnsupportedConfigurationSchema {
                actual: actual_schema,
                expected: STATE_SCHEMA_VERSION,
            });
        }
        Ok(Self {
            run_configuration: RunConfiguration::new(run_id, seed, environment)
                .map_err(SimulationError::InvalidConfiguration)?,
            initial_world: environment.initial_world().clone(),
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SimulationState {
    schema_version: u32,
    engine_version: String,
    run_configuration: RunConfiguration,
    world: World,
    tick: u64,
}

impl SimulationState {
    pub fn initialize(config: SimulationConfig) -> Self {
        Self {
            schema_version: STATE_SCHEMA_VERSION,
            engine_version: ENGINE_VERSION.to_owned(),
            run_configuration: config.run_configuration,
            world: config.initial_world,
            tick: 0,
        }
    }

    /// Advance the foundation clock by one discrete tick.
    /// This does not yet execute biological or environmental processes.
    pub fn step(&mut self) -> Result<(), SimulationError> {
        self.tick = self
            .tick
            .checked_add(1)
            .ok_or(SimulationError::TickOverflow)?;
        Ok(())
    }

    pub const fn schema_version(&self) -> u32 {
        self.schema_version
    }

    pub fn engine_version(&self) -> &str {
        &self.engine_version
    }

    pub fn run_configuration(&self) -> &RunConfiguration {
        &self.run_configuration
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub const fn tick(&self) -> u64 {
        self.tick
    }

    pub fn snapshot(&self) -> SimulationSnapshot {
        SimulationSnapshot {
            schema_version: self.schema_version,
            engine_version: self.engine_version.clone(),
            run_configuration: self.run_configuration.clone(),
            world: self.world.clone(),
            tick: self.tick,
        }
    }

    pub fn restore(snapshot: SimulationSnapshot) -> Result<Self, SimulationError> {
        if snapshot.schema_version != STATE_SCHEMA_VERSION {
            return Err(SimulationError::InvalidSnapshot(format!(
                "schema {} is not supported (expected {})",
                snapshot.schema_version, STATE_SCHEMA_VERSION
            )));
        }
        if snapshot.run_configuration.schema_version().value() != snapshot.schema_version {
            return Err(SimulationError::InvalidSnapshot(
                "run configuration schema does not match snapshot schema".into(),
            ));
        }
        if snapshot.engine_version != ENGINE_VERSION {
            return Err(SimulationError::InvalidSnapshot(format!(
                "engine version {} is not supported (expected {})",
                snapshot.engine_version, ENGINE_VERSION
            )));
        }
        Ok(Self {
            schema_version: snapshot.schema_version,
            engine_version: snapshot.engine_version,
            run_configuration: snapshot.run_configuration,
            world: snapshot.world,
            tick: snapshot.tick,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SimulationSnapshot {
    schema_version: u32,
    engine_version: String,
    run_configuration: RunConfiguration,
    world: World,
    tick: u64,
}

impl SimulationSnapshot {
    pub const fn schema_version(&self) -> u32 {
        self.schema_version
    }

    pub fn run_configuration(&self) -> &RunConfiguration {
        &self.run_configuration
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub const fn tick(&self) -> u64 {
        self.tick
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        configuration::{
            ConfigurationParameter, EnvironmentConfiguration, EnvironmentConfigurationMetadata,
            ParameterProvenance, ParameterStatus,
        },
        environment::{
            BoundaryCondition, NeighborhoodTopology, Patch, PatchCoordinate, World, WorldGeometry,
        },
        identity::{
            CatalogVersionId, ConfigurationId, ConfigurationVersionId, ModelVersionId, ParameterId,
            PatchId, ProfileId, SchemaVersion, WorldId,
        },
        quantity::LengthMetre,
    };

    fn environment_configuration(
        schema_version: u32,
    ) -> EnvironmentConfiguration<Vec<ConfigurationParameter<()>>> {
        let geometry = WorldGeometry::new(
            1,
            1,
            LengthMetre::new(0.5e-6).unwrap(),
            LengthMetre::new(0.5e-6).unwrap(),
            LengthMetre::new(5.0e-6).unwrap(),
        )
        .unwrap();
        let patch = Patch::new(
            PatchId::new("patch-0-0").unwrap(),
            PatchCoordinate::new(0, 0),
            Vec::new(),
        )
        .unwrap();
        let world = World::new(
            WorldId::new("world-1").unwrap(),
            geometry,
            NeighborhoodTopology::EightDirectional,
            BoundaryCondition::Closed,
            vec![patch],
        )
        .unwrap();
        EnvironmentConfiguration::new(
            EnvironmentConfigurationMetadata::new(
                ConfigurationId::new("environment:test").unwrap(),
                ConfigurationVersionId::new("environment:test:v1").unwrap(),
                ModelVersionId::new("model:v1").unwrap(),
                CatalogVersionId::new("catalog:v1").unwrap(),
                SchemaVersion::new(schema_version),
                ProfileId::new("profile:test").unwrap(),
            )
            .unwrap(),
            vec![ConfigurationParameter::new(
                ParameterId::new("parameter:test-profile-marker").unwrap(),
                ParameterStatus::Approved,
                Some(()),
                ParameterProvenance::new(
                    "1",
                    "unit test",
                    "explicit marker proving the test profile is non-empty",
                    ProfileId::new("profile:test").unwrap(),
                )
                .unwrap(),
                true,
            )
            .unwrap()],
            world,
        )
    }

    fn simulation_config(seed: u64, run_id: &str) -> SimulationConfig {
        SimulationConfig::new(
            RunId::new(run_id).unwrap(),
            seed,
            &environment_configuration(STATE_SCHEMA_VERSION),
        )
        .unwrap()
    }

    #[test]
    fn new_run_starts_at_zero_and_advances() {
        let mut state = SimulationState::initialize(simulation_config(42, "test-run"));
        assert_eq!(state.tick(), 0);
        state.step().unwrap();
        assert_eq!(state.tick(), 1);
        assert_eq!(state.run_configuration().seed(), 42);
        assert_eq!(state.run_configuration().run_id().as_str(), "test-run");
        assert_eq!(state.world().patches().len(), 1);
    }

    #[test]
    fn snapshot_round_trip_preserves_run_pins_world_and_clock() {
        let mut state = SimulationState::initialize(simulation_config(7, "round-trip"));
        state.step().unwrap();
        state.step().unwrap();
        let restored = SimulationState::restore(state.snapshot()).unwrap();
        assert_eq!(restored, state);
        assert_eq!(
            restored
                .run_configuration()
                .configuration_version_id()
                .as_str(),
            "environment:test:v1"
        );
    }

    #[test]
    fn rejects_unknown_snapshot_schema() {
        let mut snapshot = SimulationState::initialize(simulation_config(1, "test")).snapshot();
        snapshot.schema_version = STATE_SCHEMA_VERSION + 1;
        assert!(SimulationState::restore(snapshot).is_err());
    }

    #[test]
    fn rejects_snapshot_with_mismatched_configuration_schema() {
        let mut snapshot = SimulationState::initialize(simulation_config(1, "test")).snapshot();
        snapshot.run_configuration = RunConfiguration::new(
            RunId::new("test").unwrap(),
            1,
            &environment_configuration(STATE_SCHEMA_VERSION + 1),
        )
        .unwrap();
        assert!(SimulationState::restore(snapshot).is_err());
    }

    #[test]
    fn rejects_snapshot_from_another_engine_version() {
        let mut snapshot = SimulationState::initialize(simulation_config(1, "test")).snapshot();
        snapshot.engine_version = "future-engine".into();
        assert!(SimulationState::restore(snapshot).is_err());
    }

    #[test]
    fn rejects_unsupported_environment_configuration_schema() {
        assert_eq!(
            SimulationConfig::new(
                RunId::new("unsupported").unwrap(),
                1,
                &environment_configuration(STATE_SCHEMA_VERSION + 1),
            )
            .unwrap_err(),
            SimulationError::UnsupportedConfigurationSchema {
                actual: STATE_SCHEMA_VERSION + 1,
                expected: STATE_SCHEMA_VERSION,
            }
        );
    }

    #[test]
    fn rejects_tick_overflow_without_mutating_state() {
        let mut state = SimulationState::initialize(simulation_config(1, "overflow"));
        state.tick = u64::MAX;
        let before = state.clone();
        assert_eq!(state.step(), Err(SimulationError::TickOverflow));
        assert_eq!(state, before);
    }
}
