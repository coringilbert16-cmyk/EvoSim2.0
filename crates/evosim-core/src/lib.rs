//! Authoritative, UI-independent EvoSim2.0 simulation kernel.
//!
//! This foundation currently provides a clock and typed run identity only.
//! Biological rules will be introduced through explicit domain modules.

use std::fmt;

pub mod configuration;
pub mod environment;
pub mod identity;
pub mod material;
pub mod quantity;

use identity::RunId;

pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const STATE_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimulationError {
    TickOverflow,
    InvalidSnapshot(String),
}

impl fmt::Display for SimulationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TickOverflow => write!(f, "simulation tick overflow"),
            Self::InvalidSnapshot(message) => write!(f, "invalid snapshot: {message}"),
        }
    }
}

impl std::error::Error for SimulationError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimulationConfig {
    pub seed: u64,
    pub run_id: RunId,
}

impl SimulationConfig {
    pub fn new(seed: u64, run_id: RunId) -> Self {
        Self { seed, run_id }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimulationState {
    pub schema_version: u32,
    pub engine_version: String,
    pub run_id: RunId,
    pub seed: u64,
    pub tick: u64,
}

impl SimulationState {
    pub fn initialize(config: SimulationConfig) -> Self {
        Self {
            schema_version: STATE_SCHEMA_VERSION,
            engine_version: ENGINE_VERSION.to_owned(),
            run_id: config.run_id,
            seed: config.seed,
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

    pub fn snapshot(&self) -> SimulationSnapshot {
        SimulationSnapshot {
            schema_version: self.schema_version,
            engine_version: self.engine_version.clone(),
            run_id: self.run_id.clone(),
            seed: self.seed,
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
        Ok(Self {
            schema_version: snapshot.schema_version,
            engine_version: snapshot.engine_version,
            run_id: snapshot.run_id,
            seed: snapshot.seed,
            tick: snapshot.tick,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimulationSnapshot {
    pub schema_version: u32,
    pub engine_version: String,
    pub run_id: RunId,
    pub seed: u64,
    pub tick: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_run_starts_at_zero_and_advances() {
        let config = SimulationConfig::new(42, RunId::new("test-run").unwrap());
        let mut state = SimulationState::initialize(config);
        assert_eq!(state.tick, 0);
        state.step().unwrap();
        assert_eq!(state.tick, 1);
    }

    #[test]
    fn snapshot_round_trip_preserves_state() {
        let config = SimulationConfig::new(7, RunId::new("round-trip").unwrap());
        let mut state = SimulationState::initialize(config);
        state.step().unwrap();
        state.step().unwrap();
        let restored = SimulationState::restore(state.snapshot()).unwrap();
        assert_eq!(restored, state);
    }

    #[test]
    fn rejects_unknown_snapshot_schema() {
        let snapshot = SimulationSnapshot {
            schema_version: STATE_SCHEMA_VERSION + 1,
            engine_version: "future".into(),
            run_id: RunId::new("test").unwrap(),
            seed: 1,
            tick: 0,
        };
        assert!(SimulationState::restore(snapshot).is_err());
    }

    #[test]
    fn rejects_tick_overflow_without_mutating_state() {
        let config = SimulationConfig::new(1, RunId::new("overflow").unwrap());
        let mut state = SimulationState::initialize(config);
        state.tick = u64::MAX;
        let before = state.clone();
        assert_eq!(state.step(), Err(SimulationError::TickOverflow));
        assert_eq!(state, before);
    }
}
