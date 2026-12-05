//! Approved orchestration lifecycle for one execution attempt.
//!
//! These transitions change orchestration metadata only. They do not mutate
//! authoritative biological or environmental state. See
//! Transformation Matrix Register §10.13 (AUD-083/AUD-084).

use std::fmt;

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

    /// Validate and return the next lifecycle state. This is deliberately a
    /// pure metadata transition; it has no biological state effects.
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
    pub const fn from(self) -> ExecutionAttemptState {
        self.from
    }

    pub const fn to(self) -> ExecutionAttemptState {
        self.to
    }
}

impl fmt::Display for ExecutionAttemptTransitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "execution attempt cannot transition from {:?} to {:?}",
            self.from, self.to
        )
    }
}

impl std::error::Error for ExecutionAttemptTransitionError {}

#[cfg(test)]
mod tests {
    use super::*;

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

        for (from, to) in permitted {
            assert_eq!(from.transition_to(to), Ok(to));
        }
    }

    #[test]
    fn execution_attempt_cannot_skip_required_evaluation_or_resume_terminal_states() {
        let invalid = [
            (ExecutionAttemptState::Pending, ExecutionAttemptState::InProgress),
            (ExecutionAttemptState::Deferred, ExecutionAttemptState::InProgress),
            (ExecutionAttemptState::Interrupted, ExecutionAttemptState::InProgress),
            (ExecutionAttemptState::Failed, ExecutionAttemptState::Evaluating),
            (ExecutionAttemptState::Completed, ExecutionAttemptState::Evaluating),
            (ExecutionAttemptState::Completed, ExecutionAttemptState::Failed),
        ];

        for (from, to) in invalid {
            assert_eq!(
                from.transition_to(to),
                Err(ExecutionAttemptTransitionError { from, to })
            );
        }
    }

    #[test]
    fn failed_and_completed_attempt_states_are_terminal() {
        for terminal in [ExecutionAttemptState::Failed, ExecutionAttemptState::Completed] {
            for next in [
                ExecutionAttemptState::Pending,
                ExecutionAttemptState::Evaluating,
                ExecutionAttemptState::InProgress,
                ExecutionAttemptState::Deferred,
                ExecutionAttemptState::Interrupted,
                ExecutionAttemptState::Completed,
                ExecutionAttemptState::Failed,
            ] {
                assert!(!terminal.can_transition_to(next));
            }
        }
    }

    #[test]
    fn interrupted_and_deferred_attempts_must_be_reevaluated() {
        assert!(ExecutionAttemptState::Deferred
            .can_transition_to(ExecutionAttemptState::Evaluating));
        assert!(ExecutionAttemptState::Interrupted
            .can_transition_to(ExecutionAttemptState::Evaluating));
        assert!(!ExecutionAttemptState::Deferred
            .can_transition_to(ExecutionAttemptState::InProgress));
        assert!(!ExecutionAttemptState::Interrupted
            .can_transition_to(ExecutionAttemptState::InProgress));
    }
}
