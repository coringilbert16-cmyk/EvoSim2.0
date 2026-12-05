//! Append-only handling history for one OperationRequest execution.
//!
//! This is metadata and reference history only. It does not evaluate, propose,
//! arbitrate, execute or commit state changes. See Transformation Matrix
//! Register §10.19(B) (AUD-089).

use std::fmt;

use crate::identity::{
    ExecutionAttemptId, OperationExecutionId, OperationRequestId, TransactionId,
};
use crate::request::OperationRequestOutcome;

/// One ordered event in an OperationExecution's append-only history.
/// Result, proposal and diagnostic bodies remain separately referenced because
/// their complete schemas are not yet established.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationExecutionEventKind {
    EvaluationCompleted { result_reference: String },
    ProposalRecorded { proposal_reference: String },
    ArbitrationCompleted { result_reference: String },
    DiagnosticRecorded { diagnostic_reference: String },
    OutcomeRecorded {
        outcome: OperationRequestOutcome,
        transaction_id: Option<TransactionId>,
    },
}

/// Event sequence is local ordering metadata, not a simulation tick or wall-clock time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationExecutionEvent {
    sequence: u64,
    kind: OperationExecutionEventKind,
}

/// One distinct handling/evaluation/execution history record for a request.
/// A later handling of the same request creates another OperationExecution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationExecution {
    id: OperationExecutionId,
    request_id: OperationRequestId,
    execution_attempt_id: Option<ExecutionAttemptId>,
    evaluation_context_reference: String,
    events: Vec<OperationExecutionEvent>,
}

impl OperationExecution {
    pub fn new(
        id: OperationExecutionId,
        request_id: OperationRequestId,
        execution_attempt_id: Option<ExecutionAttemptId>,
        evaluation_context_reference: impl Into<String>,
    ) -> Result<Self, OperationExecutionError> {
        let evaluation_context_reference = evaluation_context_reference.into();
        if evaluation_context_reference.trim().is_empty() {
            return Err(OperationExecutionError::EmptyEvaluationContext);
        }
        Ok(Self {
            id,
            request_id,
            execution_attempt_id,
            evaluation_context_reference,
            events: Vec::new(),
        })
    }

    /// Append a history event without overwriting prior evaluation or diagnostics.
    pub fn append_event(
        &mut self,
        kind: OperationExecutionEventKind,
    ) -> Result<&OperationExecutionEvent, OperationExecutionError> {
        validate_event(&kind)?;
        let sequence = u64::try_from(self.events.len())
            .ok()
            .and_then(|count| count.checked_add(1))
            .ok_or(OperationExecutionError::EventSequenceOverflow)?;
        self.events.push(OperationExecutionEvent { sequence, kind });
        Ok(self.events.last().expect("event was just appended"))
    }

    pub fn id(&self) -> &OperationExecutionId { &self.id }
    pub fn request_id(&self) -> &OperationRequestId { &self.request_id }
    pub fn execution_attempt_id(&self) -> Option<&ExecutionAttemptId> {
        self.execution_attempt_id.as_ref()
    }
    pub fn evaluation_context_reference(&self) -> &str {
        &self.evaluation_context_reference
    }
    pub fn events(&self) -> &[OperationExecutionEvent] { &self.events }
}

impl OperationExecutionEvent {
    pub const fn sequence(&self) -> u64 { self.sequence }
    pub fn kind(&self) -> &OperationExecutionEventKind { &self.kind }
}

fn validate_event(kind: &OperationExecutionEventKind) -> Result<(), OperationExecutionError> {
    match kind {
        OperationExecutionEventKind::EvaluationCompleted { result_reference }
        | OperationExecutionEventKind::ArbitrationCompleted { result_reference } => {
            if result_reference.trim().is_empty() {
                return Err(OperationExecutionError::EmptyEventReference);
            }
        }
        OperationExecutionEventKind::ProposalRecorded { proposal_reference } => {
            if proposal_reference.trim().is_empty() {
                return Err(OperationExecutionError::EmptyEventReference);
            }
        }
        OperationExecutionEventKind::DiagnosticRecorded { diagnostic_reference } => {
            if diagnostic_reference.trim().is_empty() {
                return Err(OperationExecutionError::EmptyEventReference);
            }
        }
        OperationExecutionEventKind::OutcomeRecorded { outcome, transaction_id } => {
            let committed = *outcome == OperationRequestOutcome::Committed;
            if committed != transaction_id.is_some() {
                return Err(OperationExecutionError::TransactionOutcomeMismatch);
            }
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationExecutionError {
    EmptyEvaluationContext,
    EmptyEventReference,
    TransactionOutcomeMismatch,
    EventSequenceOverflow,
}

impl fmt::Display for OperationExecutionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyEvaluationContext => f.write_str("operation execution requires an evaluation context reference"),
            Self::EmptyEventReference => f.write_str("operation execution event reference must not be blank"),
            Self::TransactionOutcomeMismatch => f.write_str("only a Committed outcome may reference a transaction, and every Committed outcome must reference one"),
            Self::EventSequenceOverflow => f.write_str("operation execution event sequence overflow"),
        }
    }
}
impl std::error::Error for OperationExecutionError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{InvalidId, TransformationDefinitionId};

    fn id<T>(value: &str, constructor: impl FnOnce(String) -> Result<T, InvalidId>) -> T {
        constructor(value.to_owned()).expect("valid test identity")
    }

    fn execution() -> OperationExecution {
        OperationExecution::new(
            id("execution-1", OperationExecutionId::new),
            id("request-1", OperationRequestId::new),
            Some(id("attempt-1", ExecutionAttemptId::new)),
            "snapshot:42",
        ).expect("valid execution")
    }

    #[test]
    fn execution_retains_request_attempt_and_evaluation_context_links() {
        let execution = execution();
        assert_eq!(execution.request_id().as_str(), "request-1");
        assert_eq!(execution.execution_attempt_id().expect("attempt").as_str(), "attempt-1");
        assert_eq!(execution.evaluation_context_reference(), "snapshot:42");
    }

    #[test]
    fn events_are_append_only_and_receive_ordered_sequences() {
        let mut execution = execution();
        execution.append_event(OperationExecutionEventKind::EvaluationCompleted {
            result_reference: "evaluation:eligible".to_owned(),
        }).expect("evaluation");
        execution.append_event(OperationExecutionEventKind::ProposalRecorded {
            proposal_reference: "proposal:1".to_owned(),
        }).expect("proposal");
        execution.append_event(OperationExecutionEventKind::DiagnosticRecorded {
            diagnostic_reference: "diagnostic:none".to_owned(),
        }).expect("diagnostic");
        assert_eq!(execution.events().len(), 3);
        assert_eq!(execution.events()[0].sequence(), 1);
        assert_eq!(execution.events()[2].sequence(), 3);
    }

    #[test]
    fn transaction_reference_exists_only_for_committed_outcome() {
        let mut execution = execution();
        assert_eq!(
            execution.append_event(OperationExecutionEventKind::OutcomeRecorded {
                outcome: OperationRequestOutcome::Committed,
                transaction_id: None,
            }),
            Err(OperationExecutionError::TransactionOutcomeMismatch)
        );
        assert_eq!(
            execution.append_event(OperationExecutionEventKind::OutcomeRecorded {
                outcome: OperationRequestOutcome::Deferred,
                transaction_id: Some(id("transaction-1", TransactionId::new)),
            }),
            Err(OperationExecutionError::TransactionOutcomeMismatch)
        );
        execution.append_event(OperationExecutionEventKind::OutcomeRecorded {
            outcome: OperationRequestOutcome::Committed,
            transaction_id: Some(id("transaction-1", TransactionId::new)),
        }).expect("committed outcome");
    }

    #[test]
    fn required_context_and_event_references_must_not_be_blank() {
        assert_eq!(
            OperationExecution::new(
                id("execution-2", OperationExecutionId::new),
                id("request-1", OperationRequestId::new),
                None,
                "  ",
            ),
            Err(OperationExecutionError::EmptyEvaluationContext)
        );
        let mut execution = execution();
        assert_eq!(
            execution.append_event(OperationExecutionEventKind::ProposalRecorded {
                proposal_reference: " ".to_owned(),
            }),
            Err(OperationExecutionError::EmptyEventReference)
        );
    }
}
