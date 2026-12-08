//! Approved process-invocation and execution-attempt history primitives.
//!
//! These records are orchestration metadata only. They do not own or mutate
//! biological/environmental state, schedule work, or establish operation
//! commits. See Transformation Matrix Register §§10.13–10.16 (AUD-083–087).

use std::fmt;

use crate::identity::{
    ExecutionAttemptId, OperationExecutionId, OperationRequestId, OrganismId,
    ProcessDefinitionId, ProcessExecutionId, TransactionId,
};
use crate::operation_execution::{OperationExecution, OperationExecutionEventKind};
use crate::request::{OperationRequest, OperationRequestOrigin, OperationRequestOutcome};
use crate::resolution::AdaptiveResolutionPolicyOverride;

/// Evidence-linked result of evaluating one ProcessExecution objective
/// against its pinned baseline. The evaluator remains operation/domain specific.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessObjectiveAssessment {
    satisfied: bool,
    evidence_reference: String,
}

impl ProcessObjectiveAssessment {
    pub fn new(
        satisfied: bool,
        evidence_reference: impl Into<String>,
    ) -> Result<Self, ProcessExecutionError> {
        let evidence_reference = evidence_reference.into();
        if evidence_reference.trim().is_empty() {
            return Err(ProcessExecutionError::EmptyObjectiveEvidence);
        }
        Ok(Self { satisfied, evidence_reference })
    }

    pub const fn satisfied(&self) -> bool { self.satisfied }
    pub fn evidence_reference(&self) -> &str { &self.evidence_reference }
}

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
            Err(ExecutionAttemptTransitionError { from: self, to: next, objective_not_satisfied: false })
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecutionAttemptTransitionError {
    from: ExecutionAttemptState,
    to: ExecutionAttemptState,
    objective_not_satisfied: bool,
}

impl ExecutionAttemptTransitionError {
    pub const fn from(self) -> ExecutionAttemptState { self.from }
    pub const fn to(self) -> ExecutionAttemptState { self.to }
    pub const fn objective_not_satisfied(self) -> bool { self.objective_not_satisfied }
}

impl fmt::Display for ExecutionAttemptTransitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.objective_not_satisfied {
            write!(f, "execution attempt cannot complete from {:?}: its declared objective is not satisfied", self.from)
        } else {
            write!(f, "execution attempt cannot transition from {:?} to {:?}", self.from, self.to)
        }
    }
}
impl std::error::Error for ExecutionAttemptTransitionError {}

/// The four approved D8 maintenance workloads. This enum selects the
/// invocation mode only; it does not infer triggers, sequences or chemistry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum D8MaintenanceMode {
    BaselineMaintenance,
    ConditionTriggeredRepair,
    ComponentReplacement,
    TurnoverDismantling,
}

impl D8MaintenanceMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BaselineMaintenance => "baseline-maintenance",
            Self::ConditionTriggeredRepair => "condition-triggered-repair",
            Self::ComponentReplacement => "component-replacement",
            Self::TurnoverDismantling => "turnover-dismantling",
        }
    }
}

/// Versioned D8 process configuration. Objective and genome-derived
/// configuration remain explicit references; no operation plan is implied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct D8ProcessDefinition {
    id: ProcessDefinitionId,
    version: String,
    mode: D8MaintenanceMode,
    configuration_reference: String,
    objective_reference: String,
}

impl D8ProcessDefinition {
    pub fn new(
        id: ProcessDefinitionId,
        version: impl Into<String>,
        mode: D8MaintenanceMode,
        configuration_reference: impl Into<String>,
        objective_reference: impl Into<String>,
    ) -> Result<Self, ProcessExecutionError> {
        let version = version.into();
        let configuration_reference = configuration_reference.into();
        let objective_reference = objective_reference.into();
        if version.trim().is_empty() {
            return Err(ProcessExecutionError::EmptyDefinitionVersion);
        }
        if configuration_reference.trim().is_empty() || objective_reference.trim().is_empty() {
            return Err(ProcessExecutionError::EmptyProcessContextReference);
        }
        Ok(Self { id, version, mode, configuration_reference, objective_reference })
    }

    pub fn id(&self) -> &ProcessDefinitionId { &self.id }
    pub fn version(&self) -> &str { &self.version }
    pub const fn mode(&self) -> D8MaintenanceMode { self.mode }
    pub fn configuration_reference(&self) -> &str { &self.configuration_reference }
    pub fn objective_reference(&self) -> &str { &self.objective_reference }
}

/// Immutable context pinned by one ProcessExecution invocation.
/// References point to the selected genome-derived configuration, mode,
/// objective contract and evaluation baseline; this record owns no state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessExecutionContext {
    configuration_reference: String,
    mode_reference: String,
    objective_reference: String,
    baseline_reference: String,
}

impl ProcessExecutionContext {
    pub fn new(
        configuration_reference: impl Into<String>,
        mode_reference: impl Into<String>,
        objective_reference: impl Into<String>,
        baseline_reference: impl Into<String>,
    ) -> Result<Self, ProcessExecutionError> {
        let context = Self {
            configuration_reference: configuration_reference.into(),
            mode_reference: mode_reference.into(),
            objective_reference: objective_reference.into(),
            baseline_reference: baseline_reference.into(),
        };
        if [
            context.configuration_reference.as_str(),
            context.mode_reference.as_str(),
            context.objective_reference.as_str(),
            context.baseline_reference.as_str(),
        ].iter().any(|value| value.trim().is_empty()) {
            return Err(ProcessExecutionError::EmptyProcessContextReference);
        }
        Ok(context)
    }

    pub fn configuration_reference(&self) -> &str { &self.configuration_reference }
    pub fn mode_reference(&self) -> &str { &self.mode_reference }
    pub fn objective_reference(&self) -> &str { &self.objective_reference }
    pub fn baseline_reference(&self) -> &str { &self.baseline_reference }
}

/// One immutable identity and version pin for a single process invocation.
/// The attempt vector is ordered history, not a second process lifecycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessExecution {
    id: ProcessExecutionId,
    definition_id: ProcessDefinitionId,
    definition_version: String,
    organism_id: OrganismId,
    context: Option<ProcessExecutionContext>,
    adaptive_resolution_policy_override: Option<AdaptiveResolutionPolicyOverride>,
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
        Ok(Self {
            id, definition_id, definition_version, organism_id,
            context: None, adaptive_resolution_policy_override: None, attempts: Vec::new(),
        })
    }

    /// Append a fresh attempt. Existing attempts are never reset or replaced.
    /// Ordinals are assigned by the parent history, starting at one.
    /// Start one bounded D8 invocation from a versioned, explicitly selected
    /// maintenance definition and a caller-supplied authoritative baseline reference.
    pub fn from_d8_definition(
        id: ProcessExecutionId,
        organism_id: OrganismId,
        definition: &D8ProcessDefinition,
        baseline_reference: impl Into<String>,
    ) -> Result<Self, ProcessExecutionError> {
        let context = ProcessExecutionContext::new(
            definition.configuration_reference().to_owned(),
            definition.mode().as_str(),
            definition.objective_reference().to_owned(),
            baseline_reference,
        )?;
        Self::new_with_context(
            id,
            definition.id().clone(),
            definition.version().to_owned(),
            organism_id,
            context,
        )
    }

    /// Construct an invocation with its exact configuration/mode and
    /// objective/baseline references pinned at start.
    pub fn new_with_context(
        id: ProcessExecutionId,
        definition_id: ProcessDefinitionId,
        definition_version: impl Into<String>,
        organism_id: OrganismId,
        context: ProcessExecutionContext,
    ) -> Result<Self, ProcessExecutionError> {
        let mut execution = Self::new(id, definition_id, definition_version, organism_id)?;
        execution.context = Some(context);
        Ok(execution)
    }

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
            operations: Vec::new(),
            objective_assessments: Vec::new(),
        });
        Ok(self.attempts.last().expect("attempt was just appended"))
    }

    pub fn id(&self) -> &ProcessExecutionId { &self.id }
    pub fn definition_id(&self) -> &ProcessDefinitionId { &self.definition_id }
    pub fn definition_version(&self) -> &str { &self.definition_version }
    pub fn organism_id(&self) -> &OrganismId { &self.organism_id }
    pub fn context(&self) -> Option<&ProcessExecutionContext> { self.context.as_ref() }
    pub const fn adaptive_resolution_policy_override(&self) -> Option<AdaptiveResolutionPolicyOverride> {
        self.adaptive_resolution_policy_override
    }
    pub fn with_adaptive_resolution_policy_override(
        mut self,
        policy_override: AdaptiveResolutionPolicyOverride,
    ) -> Self {
        self.adaptive_resolution_policy_override = Some(policy_override);
        self
    }
    pub fn attempts(&self) -> &[ExecutionAttempt] { &self.attempts }

    pub fn attempt_mut(&mut self, id: &ExecutionAttemptId) -> Option<&mut ExecutionAttempt> {
        self.attempts.iter_mut().find(|attempt| &attempt.id == id)
    }

    /// Retain a reference to one underlying operation handled by this attempt.
    /// The process record stores identities and disposition only; authoritative
    /// material/energy effects remain owned by the operation transaction.
    pub fn record_operation(
        &mut self,
        attempt_id: &ExecutionAttemptId,
        request: &OperationRequest,
        execution: &OperationExecution,
    ) -> Result<(), ProcessExecutionError> {
        let origin_matches = matches!(
            request.origin(),
            OperationRequestOrigin::Process {
                process_execution_id,
                execution_attempt_id,
            } if process_execution_id == &self.id
                && execution_attempt_id == attempt_id
        );
        if !origin_matches {
            return Err(ProcessExecutionError::ProcessRequestLinkMismatch);
        }
        if execution.execution_attempt_id() != Some(attempt_id)
            || execution.request_id() != request.id()
        {
            return Err(ProcessExecutionError::OperationExecutionLinkMismatch);
        }
        let event = execution.events().last()
            .ok_or(ProcessExecutionError::MissingOperationOutcome)?;
        let (outcome, transaction_id) = match event.kind() {
            OperationExecutionEventKind::OutcomeRecorded { outcome, transaction_id } =>
                (*outcome, transaction_id.clone()),
            _ => return Err(ProcessExecutionError::MissingOperationOutcome),
        };
        if request.latest_outcome() != Some(outcome) {
            return Err(ProcessExecutionError::OperationOutcomeMismatch);
        }
        if self.attempts.iter().find(|attempt| &attempt.id == attempt_id)
            .ok_or(ProcessExecutionError::UnknownAttempt)?
            .operations.iter().any(|record| record.execution_id == *execution.id())
        {
            return Err(ProcessExecutionError::DuplicateOperationExecutionId);
        }
        self.attempt_mut(attempt_id)
            .ok_or(ProcessExecutionError::UnknownAttempt)?
            .operations.push(ProcessOperationReference {
                request_id: request.id().clone(),
                execution_id: execution.id().clone(),
                outcome,
                transaction_id,
            });
        Ok(())
    }
}

/// A process-level pointer to an underlying operation disposition.
/// It deliberately stores no resource effects or copied transaction payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessOperationReference {
    request_id: OperationRequestId,
    execution_id: OperationExecutionId,
    outcome: OperationRequestOutcome,
    transaction_id: Option<TransactionId>,
}

impl ProcessOperationReference {
    pub fn request_id(&self) -> &OperationRequestId { &self.request_id }
    pub fn execution_id(&self) -> &OperationExecutionId { &self.execution_id }
    pub const fn outcome(&self) -> OperationRequestOutcome { self.outcome }
    pub fn transaction_id(&self) -> Option<&TransactionId> { self.transaction_id.as_ref() }
}

/// One effort to advance the objective of its parent ProcessExecution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionAttempt {
    id: ExecutionAttemptId,
    ordinal: u64,
    state: ExecutionAttemptState,
    operations: Vec<ProcessOperationReference>,
    objective_assessments: Vec<ProcessObjectiveAssessment>,
}

impl ExecutionAttempt {
    pub fn id(&self) -> &ExecutionAttemptId { &self.id }
    pub const fn ordinal(&self) -> u64 { self.ordinal }
    pub const fn state(&self) -> ExecutionAttemptState { self.state }
    pub fn operations(&self) -> &[ProcessOperationReference] { &self.operations }
    pub fn objective_assessments(&self) -> &[ProcessObjectiveAssessment] { &self.objective_assessments }

    /// Retain an evidence-linked objective assessment made against the pinned baseline.
    pub fn record_objective_assessment(
        &mut self,
        assessment: ProcessObjectiveAssessment,
    ) -> Result<(), ProcessExecutionError> {
        if !matches!(self.state, ExecutionAttemptState::Evaluating | ExecutionAttemptState::InProgress) {
            return Err(ProcessExecutionError::ObjectiveAssessmentOutsideEvaluation);
        }
        self.objective_assessments.push(assessment);
        Ok(())
    }

    pub fn transition_to(
        &mut self,
        next: ExecutionAttemptState,
    ) -> Result<(), ExecutionAttemptTransitionError> {
        if next == ExecutionAttemptState::Completed
            && !self.objective_assessments.last().is_some_and(ProcessObjectiveAssessment::satisfied)
        {
            return Err(ExecutionAttemptTransitionError {
                from: self.state,
                to: next,
                objective_not_satisfied: true,
            });
        }
        self.state = self.state.transition_to(next)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessExecutionError {
    EmptyDefinitionVersion,
    DuplicateAttemptId,
    AttemptOrdinalOverflow,
    UnknownAttempt,
    ProcessRequestLinkMismatch,
    OperationExecutionLinkMismatch,
    MissingOperationOutcome,
    OperationOutcomeMismatch,
    DuplicateOperationExecutionId,
    EmptyProcessContextReference,
    EmptyObjectiveEvidence,
    ObjectiveAssessmentOutsideEvaluation,
}

impl fmt::Display for ProcessExecutionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyDefinitionVersion => f.write_str("process definition version must not be empty"),
            Self::DuplicateAttemptId => f.write_str("execution attempt identity already exists in this process execution"),
            Self::AttemptOrdinalOverflow => f.write_str("execution attempt ordinal overflow"),
            Self::UnknownAttempt => f.write_str("operation reference points to an unknown execution attempt"),
            Self::ProcessRequestLinkMismatch => f.write_str("operation request does not belong to this process execution and attempt"),
            Self::OperationExecutionLinkMismatch => f.write_str("operation execution does not match its request and execution attempt"),
            Self::MissingOperationOutcome => f.write_str("operation execution has no terminal outcome event"),
            Self::OperationOutcomeMismatch => f.write_str("operation request and execution outcomes do not match"),
            Self::DuplicateOperationExecutionId => f.write_str("operation execution is already recorded by this attempt"),
            Self::EmptyProcessContextReference => f.write_str("process execution context references must not be blank"),
            Self::EmptyObjectiveEvidence => f.write_str("process objective assessment requires an evidence reference"),
            Self::ObjectiveAssessmentOutsideEvaluation => f.write_str("process objective can only be assessed while its attempt is evaluating or in progress"),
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
    fn execution_attempt_cannot_complete_without_a_satisfied_objective_assessment() {
        let mut process = process();
        let attempt_id = id("attempt-objective", ExecutionAttemptId::new);
        process.start_attempt(attempt_id.clone()).expect("attempt");
        let attempt = process.attempt_mut(&attempt_id).expect("attempt exists");
        attempt.transition_to(ExecutionAttemptState::Evaluating).expect("evaluate");
        attempt.transition_to(ExecutionAttemptState::InProgress).expect("in progress");

        let error = attempt.transition_to(ExecutionAttemptState::Completed).unwrap_err();
        assert!(error.objective_not_satisfied());
        assert_eq!(attempt.state(), ExecutionAttemptState::InProgress);

        attempt.record_objective_assessment(
            ProcessObjectiveAssessment::new(false, "evidence:objective-not-yet-satisfied").unwrap(),
        ).expect("record unsatisfied assessment");
        let error = attempt.transition_to(ExecutionAttemptState::Completed).unwrap_err();
        assert!(error.objective_not_satisfied());
        assert_eq!(attempt.state(), ExecutionAttemptState::InProgress);

        attempt.record_objective_assessment(
            ProcessObjectiveAssessment::new(true, "evidence:objective-satisfied").unwrap(),
        ).expect("record satisfied assessment");
        attempt.transition_to(ExecutionAttemptState::Completed).expect("complete");
        assert_eq!(attempt.state(), ExecutionAttemptState::Completed);
        assert_eq!(attempt.objective_assessments().len(), 2);
    }

    #[test]
    fn objective_assessment_requires_evidence_and_an_active_evaluation_state() {
        assert_eq!(
            ProcessObjectiveAssessment::new(true, " "),
            Err(ProcessExecutionError::EmptyObjectiveEvidence),
        );
        let mut process = process();
        let attempt_id = id("attempt-pending-assessment", ExecutionAttemptId::new);
        process.start_attempt(attempt_id.clone()).expect("attempt");
        let result = process.attempt_mut(&attempt_id).unwrap()
            .record_objective_assessment(
                ProcessObjectiveAssessment::new(true, "evidence:premature").unwrap(),
            );
        assert_eq!(result, Err(ProcessExecutionError::ObjectiveAssessmentOutsideEvaluation));
    }

    #[test]
    fn d8_process_definition_pins_one_of_the_approved_modes_to_its_invocation() {
        let modes = [
            (D8MaintenanceMode::BaselineMaintenance, "baseline-maintenance"),
            (D8MaintenanceMode::ConditionTriggeredRepair, "condition-triggered-repair"),
            (D8MaintenanceMode::ComponentReplacement, "component-replacement"),
            (D8MaintenanceMode::TurnoverDismantling, "turnover-dismantling"),
        ];
        for (mode, expected) in modes {
            assert_eq!(mode.as_str(), expected);
        }

        let definition = D8ProcessDefinition::new(
            id("d8:maintenance", ProcessDefinitionId::new),
            "v4",
            D8MaintenanceMode::BaselineMaintenance,
            "genome-config:d8:baseline:v4",
            "objective:one-baseline-maintenance-episode",
        ).expect("D8 definition");
        let process = ProcessExecution::from_d8_definition(
            id("d8:invocation-1", ProcessExecutionId::new),
            id("organism-1", OrganismId::new),
            &definition,
            "baseline:organism-state:rev-42",
        ).expect("bounded D8 invocation");
        assert_eq!(process.definition_id(), definition.id());
        assert_eq!(process.definition_version(), "v4");
        let context = process.context().expect("pinned invocation context");
        assert_eq!(context.mode_reference(), "baseline-maintenance");
        assert_eq!(context.configuration_reference(), "genome-config:d8:baseline:v4");
        assert_eq!(context.objective_reference(), "objective:one-baseline-maintenance-episode");
        assert_eq!(context.baseline_reference(), "baseline:organism-state:rev-42");
    }

    #[test]
    fn process_execution_pins_configuration_mode_objective_and_baseline_context() {
        let context = ProcessExecutionContext::new(
            "genome-config:d8:v3",
            "baseline-maintenance",
            "objective:one-maintenance-episode",
            "baseline:organism-state:rev-42",
        ).expect("valid process context");
        let process = ProcessExecution::new_with_context(
            id("pe-context", ProcessExecutionId::new),
            id("d8", ProcessDefinitionId::new),
            "v2",
            id("organism-context", OrganismId::new),
            context,
        ).expect("process invocation");
        let pinned = process.context().expect("context retained");
        assert_eq!(pinned.configuration_reference(), "genome-config:d8:v3");
        assert_eq!(pinned.mode_reference(), "baseline-maintenance");
        assert_eq!(pinned.objective_reference(), "objective:one-maintenance-episode");
        assert_eq!(pinned.baseline_reference(), "baseline:organism-state:rev-42");
        assert_eq!(process.definition_version(), "v2");
    }

    #[test]
    fn process_execution_context_rejects_blank_references() {
        assert_eq!(
            ProcessExecutionContext::new("config", "mode", "objective", "  "),
            Err(ProcessExecutionError::EmptyProcessContextReference),
        );
    }

    #[test]
    fn process_execution_records_committed_operation_links_without_copying_effects() {
        let mut process = process();
        let attempt_id = id("attempt-1", ExecutionAttemptId::new);
        process.start_attempt(attempt_id.clone()).expect("attempt");
        let request_id = id("request-1", OperationRequestId::new);
        let definition_id = id("mvs.test.operation", crate::identity::TransformationDefinitionId::new);
        let mut request = OperationRequest::new(
            request_id.clone(), definition_id, "v1",
            OperationRequestOrigin::Process {
                process_execution_id: process.id().clone(),
                execution_attempt_id: attempt_id.clone(),
            },
            Vec::new(), Vec::new(),
        ).expect("request");
        request.record_outcome(OperationRequestOutcome::Committed).expect("outcome");
        let mut execution = OperationExecution::new(
            id("operation-execution-1", OperationExecutionId::new),
            request_id.clone(),
            Some(attempt_id.clone()),
            "test:evaluation-context",
        ).expect("execution");
        let transaction_id = id("transaction-1", TransactionId::new);
        execution.append_event(OperationExecutionEventKind::OutcomeRecorded {
            outcome: OperationRequestOutcome::Committed,
            transaction_id: Some(transaction_id.clone()),
        }).expect("outcome event");

        process.record_operation(&attempt_id, &request, &execution).expect("record");
        let records = process.attempts()[0].operations();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].outcome(), OperationRequestOutcome::Committed);
        assert_eq!(records[0].transaction_id(), Some(&transaction_id));
        assert_eq!(records[0].request_id(), &request_id);
        assert_eq!(records[0].execution_id(), execution.id());
    }

    #[test]
    fn process_execution_preserves_deferred_then_committed_handling_of_same_request() {
        let mut process = process();
        let attempt_id = id("attempt-1", ExecutionAttemptId::new);
        process.start_attempt(attempt_id.clone()).expect("attempt");
        let request_id = id("request-deferred", OperationRequestId::new);
        let mut request = OperationRequest::new(
            request_id.clone(),
            id("mvs.test.operation", crate::identity::TransformationDefinitionId::new),
            "v1",
            OperationRequestOrigin::Process {
                process_execution_id: process.id().clone(),
                execution_attempt_id: attempt_id.clone(),
            },
            Vec::new(), Vec::new(),
        ).expect("request");

        request.record_outcome(OperationRequestOutcome::Deferred).expect("deferred");
        let mut deferred = OperationExecution::new(
            id("operation-execution-deferred", OperationExecutionId::new),
            request_id.clone(), Some(attempt_id.clone()), "test:deferred",
        ).expect("execution");
        deferred.append_event(OperationExecutionEventKind::OutcomeRecorded {
            outcome: OperationRequestOutcome::Deferred, transaction_id: None,
        }).expect("event");
        process.record_operation(&attempt_id, &request, &deferred).expect("record deferred");

        request.record_outcome(OperationRequestOutcome::Committed).expect("committed");
        let mut committed = OperationExecution::new(
            id("operation-execution-committed", OperationExecutionId::new),
            request_id, Some(attempt_id.clone()), "test:reevaluated",
        ).expect("execution");
        let transaction_id = id("transaction-after-deferral", TransactionId::new);
        committed.append_event(OperationExecutionEventKind::OutcomeRecorded {
            outcome: OperationRequestOutcome::Committed,
            transaction_id: Some(transaction_id.clone()),
        }).expect("event");
        process.record_operation(&attempt_id, &request, &committed).expect("record committed");

        let records = process.attempts()[0].operations();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].outcome(), OperationRequestOutcome::Deferred);
        assert_eq!(records[0].transaction_id(), None);
        assert_eq!(records[1].outcome(), OperationRequestOutcome::Committed);
        assert_eq!(records[1].transaction_id(), Some(&transaction_id));
    }

    #[test]
    fn process_execution_rejects_operation_links_and_outcomes_that_do_not_match() {
        let mut process = process();
        let attempt_id = id("attempt-1", ExecutionAttemptId::new);
        process.start_attempt(attempt_id.clone()).expect("attempt");
        let request_id = id("request-mismatch", OperationRequestId::new);
        let mut request = OperationRequest::new(
            request_id.clone(),
            id("mvs.test.operation", crate::identity::TransformationDefinitionId::new),
            "v1",
            OperationRequestOrigin::Process {
                process_execution_id: process.id().clone(),
                execution_attempt_id: attempt_id.clone(),
            },
            Vec::new(), Vec::new(),
        ).expect("request");
        request.record_outcome(OperationRequestOutcome::Deferred).expect("outcome");
        let mut execution = OperationExecution::new(
            id("operation-execution-mismatch", OperationExecutionId::new),
            request_id, Some(attempt_id.clone()), "test:context",
        ).expect("execution");
        execution.append_event(OperationExecutionEventKind::OutcomeRecorded {
            outcome: OperationRequestOutcome::Rejected, transaction_id: None,
        }).expect("event");
        assert_eq!(
            process.record_operation(&attempt_id, &request, &execution),
            Err(ProcessExecutionError::OperationOutcomeMismatch),
        );
        assert!(process.attempts()[0].operations().is_empty());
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
