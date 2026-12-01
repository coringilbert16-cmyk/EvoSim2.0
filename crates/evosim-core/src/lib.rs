//! Authoritative, UI-independent EvoSim2.0 simulation kernel.
//!
//! This first skeleton deliberately models only a deterministic clock and
//! serializable world identity. Biological rules will be introduced through
//! explicit, testable domain modules rather than GUI code.

use std::fmt;\n\npub mod identity;\n\nuse identity::RunId;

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
    pub fn new(seed: u64, run_id: impl Into<String>) -> Self {
        Self {
            seed,
            run_id: run_id.into(),
        }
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

    /// Advance the simulation clock by one discrete tick.
    /// Domain systems will later execute in a documented, deterministic order.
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
        if snapshot.run_id.trim().is_empty() {
            return Err(SimulationError::InvalidSnapshot(
                "run_id cannot be empty".into(),
            ));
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
    pub run_id: String,
    pub seed: u64,
    pub tick: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_run_starts_at_zero_and_advances() {
        let mut state = SimulationState::initialize(SimulationConfig::new(42, RunId::new("test-run").unwrap()));
        assert_eq!(state.tick, 0);
        state.step().unwrap();
        assert_eq!(state.tick, 1);
    }

    #[test]
    fn snapshot_round_trip_preserves_state() {
        let mut state = SimulationState::initialize(SimulationConfig::new(7, RunId::new("round-trip").unwrap()));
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
}
