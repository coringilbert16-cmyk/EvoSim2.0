//! Approved process-invocation and execution-attempt history primitives.
//!
//! These records are orchestration metadata only. They do not own or mutate
//! biological/environmental state, schedule work, or establish operation
//! commits. See Transformation Matrix Register §§10.13–10.16 (AUD-083–087).

use std::fmt;

use crate::identity::{
    ExecutionAttemptId, OrganismId, ProcessDefinitionId, ProcessExecutionId,
};

/// Lifecycle state of one ExecutionAttempt. ProcessExecution is the parent
/// invocation and may retain multiple attempts; a Failed attempt is never
/// reset or reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExecutionAttemptState {
    Pending,
    Evaluating,
    InProgress,
    Deferred,
    Interrupted,
    Completed,
    Failed,
}

impl ExecutionAttemptState {
    /// Whether the approved abstract lifecycle permits this transition.
    pub const fn can_transition_to(self, next: Self) -> bool {
        use ExecutionAttemptState::*;
        matches!(
            (self, next),
            (Pending, Evaluating)
                | (Evaluating, InProgress)
                | (Evaluating, Deferred)
                | (Evaluating, Completed)
                | (Evaluating, Failed)
                | (InProgress, Evaluating)
                | (InProgress, Deferred)
                | (InProgress, Interrupted)
                | (InProgress, Completed)
                | (InProgress, Failed)
                | (Deferred, Evaluating)
                | (Interrupted, Evaluating)
        )
    }

    /// Validate and return the next lifecycle state.
    pub fn transition_to(
        self,
        next: Self,
    ) -> Result<Self, ExecutionAttemptTransitionError> {
        if self.can_transition_to(next) {
            Ok(next)
        } else {
            Err(ExecutionAttemptTransitionError { from: self, to: next })
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecutionAttemptTransitionError {
    from: ExecutionAttemptState,
    to: ExecutionAttemptState,
}

impl ExecutionAttemptTransitionError {
    pub const fn from(self) -> ExecutionAttemptState { self.from }
    pub const fn to(self) -> ExecutionAttemptState { self.to }
}

impl fmt::Display for ExecutionAttemptTransitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "execution attempt cannot transition from {:?} to {:?}", self.from, self.to)
    }
}
impl std::error::Error for ExecutionAttemptTransitionError {}

/// One immutable identity and version pin for a single process invocation.
/// The attempt vector is ordered history, not a second process lifecycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessExecution {
    id: ProcessExecutionId,
    definition_id: ProcessDefinitionId,
    definition_version: String,
    organism_id: OrganismId,
    attempts: Vec<ExecutionAttempt>,
}

impl ProcessExecution {
    pub fn new(
        id: ProcessExecutionId,
        definition_id: ProcessDefinitionId,
        definition_version: impl Into<String>,
        organism_id: OrganismId,
    ) -> Result<Self, ProcessExecutionError> {
        let definition_version = definition_version.into();
        if definition_version.trim().is_empty() {
            return Err(ProcessExecutionError::EmptyDefinitionVersion);
        }
        Ok(Self { id, definition_id, definition_version, organism_id, attempts: Vec::new() })
    }

    /// Append a fresh attempt. Existing attempts are never reset or replaced.
    /// Ordinals are assigned by the parent history, starting at one.
    pub fn start_attempt(
        &mut self,
        id: ExecutionAttemptId,
    ) -> Result<&ExecutionAttempt, ProcessExecutionError> {
        if self.attempts.iter().any(|attempt| attempt.id == id) {
            return Err(ProcessExecutionError::DuplicateAttemptId);
        }
        let ordinal = u64::try_from(self.attempts.len())
            .ok()
            .and_then(|count| count.checked_add(1))
            .ok_or(ProcessExecutionError::AttemptOrdinalOverflow)?;
        self.attempts.push(ExecutionAttempt {
            id,
            ordinal,
            state: ExecutionAttemptState::Pending,
        });
        Ok(self.attempts.last().expect("attempt was just appended"))
    }

    pub fn id(&self) -> &ProcessExecutionId { &self.id }
    pub fn definition_id(&self) -> &ProcessDefinitionId { &self.definition_id }
    pub fn definition_version(&self) -> &str { &self.definition_version }
    pub fn organism_id(&self) -> &OrganismId { &self.organism_id }
    pub fn attempts(&self) -> &[ExecutionAttempt] { &self.attempts }

    pub fn attempt_mut(&mut self, id: &ExecutionAttemptId) -> Option<&mut ExecutionAttempt> {
        self.attempts.iter_mut().find(|attempt| &attempt.id == id)
    }
}

/// One effort to advance the objective of its parent ProcessExecution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionAttempt {
    id: ExecutionAttemptId,
    ordinal: u64,
    state: ExecutionAttemptState,
}

impl ExecutionAttempt {
    pub fn id(&self) -> &ExecutionAttemptId { &self.id }
    pub const fn ordinal(&self) -> u64 { self.ordinal }
    pub const fn state(&self) -> ExecutionAttemptState { self.state }

    pub fn transition_to(
        &mut self,
        next: ExecutionAttemptState,
    ) -> Result<(), ExecutionAttemptTransitionError> {
        self.state = self.state.transition_to(next)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessExecutionError {
    EmptyDefinitionVersion,
    DuplicateAttemptId,
    AttemptOrdinalOverflow,
}

impl fmt::Display for ProcessExecutionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyDefinitionVersion => f.write_str("process definition version must not be empty"),
            Self::DuplicateAttemptId => f.write_str("execution attempt identity already exists in this process execution"),
            Self::AttemptOrdinalOverflow => f.write_str("execution attempt ordinal overflow"),
        }
    }
}
impl std::error::Error for ProcessExecutionError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn id<T>(value: &str, constructor: impl FnOnce(String) -> Result<T, crate::identity::InvalidId>) -> T {
        constructor(value.to_owned()).expect("valid test identity")
    }

    fn process() -> ProcessExecution {
        ProcessExecution::new(
            id("pe-1", ProcessExecutionId::new),
            id("d8", ProcessDefinitionId::new),
            "v1",
            id("organism-1", OrganismId::new),
        ).expect("valid process execution")
    }

    #[test]
    fn every_approved_execution_attempt_transition_is_permitted() {
        let permitted = [
            (ExecutionAttemptState::Pending, ExecutionAttemptState::Evaluating),
            (ExecutionAttemptState::Evaluating, ExecutionAttemptState::InProgress),
            (ExecutionAttemptState::Evaluating, ExecutionAttemptState::Deferred),
            (ExecutionAttemptState::Evaluating, ExecutionAttemptState::Completed),
            (ExecutionAttemptState::Evaluating, ExecutionAttemptState::Failed),
            (ExecutionAttemptState::InProgress, ExecutionAttemptState::Evaluating),
            (ExecutionAttemptState::InProgress, ExecutionAttemptState::Deferred),
            (ExecutionAttemptState::InProgress, ExecutionAttemptState::Interrupted),
            (ExecutionAttemptState::InProgress, ExecutionAttemptState::Completed),
            (ExecutionAttemptState::InProgress, ExecutionAttemptState::Failed),
            (ExecutionAttemptState::Deferred, ExecutionAttemptState::Evaluating),
            (ExecutionAttemptState::Interrupted, ExecutionAttemptState::Evaluating),
        ];
        for (from, to) in permitted { assert_eq!(from.transition_to(to), Ok(to)); }
    }

    #[test]
    fn process_execution_pins_definition_and_keeps_ordered_attempt_history() {
        let mut process = process();
        let first = id("attempt-1", ExecutionAttemptId::new);
        let second = id("attempt-2", ExecutionAttemptId::new);
        assert_eq!(process.start_attempt(first.clone()).expect("first").ordinal(), 1);
        process.attempt_mut(&first).expect("first exists")
            .transition_to(ExecutionAttemptState::Evaluating).expect("valid");
        process.attempt_mut(&first).expect("first exists")
            .transition_to(ExecutionAttemptState::Failed).expect("valid");
        assert_eq!(process.start_attempt(second).expect("retry").ordinal(), 2);
        assert_eq!(process.attempts().len(), 2);
        assert_eq!(process.attempts()[0].state(), ExecutionAttemptState::Failed);
        assert_eq!(process.definition_version(), "v1");
    }

    #[test]
    fn duplicate_attempt_identity_and_blank_definition_version_are_rejected() {
        let mut process = process();
        let attempt = id("attempt-1", ExecutionAttemptId::new);
        process.start_attempt(attempt.clone()).expect("first");
        assert_eq!(process.start_attempt(attempt), Err(ProcessExecutionError::DuplicateAttemptId));
        assert_eq!(
            ProcessExecution::new(
                id("pe-2", ProcessExecutionId::new),
                id("d8", ProcessDefinitionId::new),
                "  ",
                id("organism-1", OrganismId::new),
            ),
            Err(ProcessExecutionError::EmptyDefinitionVersion)
        );
    }

    #[test]
    fn failed_attempt_is_not_resettable_but_new_attempt_can_be_appended() {
        let mut process = process();
        let first = id("attempt-1", ExecutionAttemptId::new);
        process.start_attempt(first.clone()).expect("first");
        let attempt = process.attempt_mut(&first).expect("first exists");
        attempt.transition_to(ExecutionAttemptState::Evaluating).expect("valid");
        attempt.transition_to(ExecutionAttemptState::Failed).expect("valid");
        assert!(attempt.transition_to(ExecutionAttemptState::Evaluating).is_err());
        process.start_attempt(id("attempt-2", ExecutionAttemptId::new)).expect("new attempt");
        assert_eq!(process.attempts().len(), 2);
    }
}
