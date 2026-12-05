//! Operation-request identity and authoritative outcome vocabulary.
//!
//! This module records request metadata only. It does not evaluate operations,
//! execute transformations, reserve resources or commit simulation state.
//! See Transformation Matrix Register §§10.15–10.16 (AUD-086–087).

use std::fmt;

use crate::identity::{
    ExecutionAttemptId, OperationRequestId, ProcessExecutionId, TransformationDefinitionId,
};

/// Origin of one request. Process-originated requests retain both parent links;
/// external requests retain an explicit context rather than fictitious process ownership.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationRequestOrigin {
    Process {
        process_execution_id: ProcessExecutionId,
        execution_attempt_id: ExecutionAttemptId,
    },
    External {
        context: String,
    },
}

/// The five authoritative dispositions of an OperationRequest.
///
/// These are not OperationExecution diagnostics and do not imply that a
/// transaction exists. Only Committed corresponds to a successful commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OperationRequestOutcome {
    Committed,
    Rejected,
    Deferred,
    Failed,
    Indeterminate,
}

impl OperationRequestOutcome {
    /// Whether the request is eligible for the indicated next handling.
    /// The result is a policy classification, not proof that retry/reconciliation
    /// has occurred or that commit history has been checked.
    pub const fn handling_rule(self) -> RequestHandlingRule {
        match self {
            Self::Committed | Self::Rejected => RequestHandlingRule::Terminal,
            Self::Deferred => RequestHandlingRule::ReevaluateSameRequest,
            Self::Failed => RequestHandlingRule::RetryOnlyAfterNoCommitConfirmation,
            Self::Indeterminate => RequestHandlingRule::ReconcileBeforeAnyRetry,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestHandlingRule {
    Terminal,
    ReevaluateSameRequest,
    RetryOnlyAfterNoCommitConfirmation,
    ReconcileBeforeAnyRetry,
}

/// Immutable request envelope. Input/target references are opaque identifiers;
/// the full canonical semantic payload and fingerprinting remain unresolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationRequest {
    id: OperationRequestId,
    definition_id: TransformationDefinitionId,
    definition_version: String,
    origin: OperationRequestOrigin,
    input_references: Vec<String>,
    target_references: Vec<String>,
    outcome_history: Vec<OperationRequestOutcome>,
}

impl OperationRequest {
    pub fn new(
        id: OperationRequestId,
        definition_id: TransformationDefinitionId,
        definition_version: impl Into<String>,
        origin: OperationRequestOrigin,
        input_references: Vec<String>,
        target_references: Vec<String>,
    ) -> Result<Self, OperationRequestError> {
        let definition_version = definition_version.into();
        if definition_version.trim().is_empty() {
            return Err(OperationRequestError::EmptyDefinitionVersion);
        }
        if let OperationRequestOrigin::External { context } = &origin {
            if context.trim().is_empty() {
                return Err(OperationRequestError::EmptyExternalOrigin);
            }
        }
        if input_references.iter().any(|reference| reference.trim().is_empty())
            || target_references.iter().any(|reference| reference.trim().is_empty())
        {
            return Err(OperationRequestError::EmptyStateReference);
        }
        Ok(Self {
            id,
            definition_id,
            definition_version,
            origin,
            input_references,
            target_references,
            outcome_history: Vec::new(),
        })
    }

    /// Record the first disposition or a permitted Deferred reevaluation.
    ///
    /// Failed retry and Indeterminate reconciliation deliberately remain blocked
    /// until the transaction-history layer can supply authoritative evidence.
    pub fn record_outcome(
        &mut self,
        outcome: OperationRequestOutcome,
    ) -> Result<(), OperationRequestError> {
        if let Some(current) = self.outcome_history.last().copied() {
            match current {
                OperationRequestOutcome::Committed | OperationRequestOutcome::Rejected => {
                    return Err(OperationRequestError::TerminalOutcome);
                }
                OperationRequestOutcome::Deferred => {}
                OperationRequestOutcome::Failed => {
                    return Err(OperationRequestError::NoCommitConfirmationRequired);
                }
                OperationRequestOutcome::Indeterminate => {
                    return Err(OperationRequestError::ReconciliationRequired);
                }
            }
        }
        self.outcome_history.push(outcome);
        Ok(())
    }

    pub fn id(&self) -> &OperationRequestId { &self.id }
    pub fn definition_id(&self) -> &TransformationDefinitionId { &self.definition_id }
    pub fn definition_version(&self) -> &str { &self.definition_version }
    pub fn origin(&self) -> &OperationRequestOrigin { &self.origin }
    pub fn input_references(&self) -> &[String] { &self.input_references }
    pub fn target_references(&self) -> &[String] { &self.target_references }
    pub fn outcome_history(&self) -> &[OperationRequestOutcome] { &self.outcome_history }
    pub fn latest_outcome(&self) -> Option<OperationRequestOutcome> {
        self.outcome_history.last().copied()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationRequestError {
    EmptyDefinitionVersion,
    EmptyExternalOrigin,
    EmptyStateReference,
    TerminalOutcome,
    NoCommitConfirmationRequired,
    ReconciliationRequired,
}

impl fmt::Display for OperationRequestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyDefinitionVersion => f.write_str("operation request requires a nonblank exact definition version"),
            Self::EmptyExternalOrigin => f.write_str("external operation request requires an explicit nonblank origin context"),
            Self::EmptyStateReference => f.write_str("operation request state references must not be blank"),
            Self::TerminalOutcome => f.write_str("Committed and Rejected operation requests are terminal"),
            Self::NoCommitConfirmationRequired => f.write_str("Failed request retry requires authoritative confirmation that no commit occurred"),
            Self::ReconciliationRequired => f.write_str("Indeterminate request must be reconciled against authoritative transaction history"),
        }
    }
}
impl std::error::Error for OperationRequestError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::InvalidId;

    fn id<T>(value: &str, constructor: impl FnOnce(String) -> Result<T, InvalidId>) -> T {
        constructor(value.to_owned()).expect("valid test identity")
    }

    fn request(origin: OperationRequestOrigin) -> OperationRequest {
        OperationRequest::new(
            id("request-1", OperationRequestId::new),
            id("mvs.glucose.selective_passive_uptake", TransformationDefinitionId::new),
            "v1",
            origin,
            vec!["patch:1/glucose".to_owned()],
            vec!["organism:1/R6".to_owned()],
        ).expect("valid request")
    }

    #[test]
    fn process_origin_retains_process_and_attempt_links() {
        let request = request(OperationRequestOrigin::Process {
            process_execution_id: id("process-exec-1", ProcessExecutionId::new),
            execution_attempt_id: id("attempt-1", ExecutionAttemptId::new),
        });
        assert!(matches!(request.origin(), OperationRequestOrigin::Process { .. }));
        assert_eq!(request.input_references(), &["patch:1/glucose"]);
        assert_eq!(request.target_references(), &["organism:1/R6"]);
    }

    #[test]
    fn external_origin_must_be_explicit_and_nonblank() {
        assert_eq!(
            OperationRequest::new(
                id("request-2", OperationRequestId::new),
                id("d1", TransformationDefinitionId::new),
                "v1",
                OperationRequestOrigin::External { context: "  ".to_owned() },
                Vec::new(),
                Vec::new(),
            ),
            Err(OperationRequestError::EmptyExternalOrigin)
        );
    }

    #[test]
    fn exact_definition_version_is_required_and_pinned() {
        let request = request(OperationRequestOrigin::External { context: "test".to_owned() });
        assert_eq!(request.definition_version(), "v1");
        assert_eq!(
            OperationRequest::new(
                id("request-3", OperationRequestId::new),
                id("d1", TransformationDefinitionId::new),
                "  ",
                OperationRequestOrigin::External { context: "test".to_owned() },
                Vec::new(),
                Vec::new(),
            ),
            Err(OperationRequestError::EmptyDefinitionVersion)
        );
    }

    #[test]
    fn outcome_rules_preserve_five_distinct_authoritative_dispositions() {
        assert_eq!(OperationRequestOutcome::Committed.handling_rule(), RequestHandlingRule::Terminal);
        assert_eq!(OperationRequestOutcome::Rejected.handling_rule(), RequestHandlingRule::Terminal);
        assert_eq!(OperationRequestOutcome::Deferred.handling_rule(), RequestHandlingRule::ReevaluateSameRequest);
        assert_eq!(OperationRequestOutcome::Failed.handling_rule(), RequestHandlingRule::RetryOnlyAfterNoCommitConfirmation);
        assert_eq!(OperationRequestOutcome::Indeterminate.handling_rule(), RequestHandlingRule::ReconcileBeforeAnyRetry);
    }

    #[test]
    fn deferred_reevaluation_preserves_request_identity_and_outcome_history() {
        let mut request = request(OperationRequestOrigin::External { context: "manual invocation".to_owned() });
        let original_id = request.id().clone();
        request.record_outcome(OperationRequestOutcome::Deferred).expect("deferred");
        request.record_outcome(OperationRequestOutcome::Deferred).expect("reevaluated");
        request.record_outcome(OperationRequestOutcome::Committed).expect("committed");
        assert_eq!(request.id(), &original_id);
        assert_eq!(request.outcome_history(), &[
            OperationRequestOutcome::Deferred,
            OperationRequestOutcome::Deferred,
            OperationRequestOutcome::Committed,
        ]);
        assert_eq!(request.record_outcome(OperationRequestOutcome::Committed), Err(OperationRequestError::TerminalOutcome));
    }

    #[test]
    fn failed_and_indeterminate_requests_are_not_blindly_replayed() {
        let mut failed = request(OperationRequestOrigin::External { context: "test".to_owned() });
        failed.record_outcome(OperationRequestOutcome::Failed).expect("failed");
        assert_eq!(failed.record_outcome(OperationRequestOutcome::Deferred), Err(OperationRequestError::NoCommitConfirmationRequired));

        let mut uncertain = request(OperationRequestOrigin::External { context: "test".to_owned() });
        uncertain.record_outcome(OperationRequestOutcome::Indeterminate).expect("indeterminate");
        assert_eq!(uncertain.record_outcome(OperationRequestOutcome::Failed), Err(OperationRequestError::ReconciliationRequired));
    }
}
