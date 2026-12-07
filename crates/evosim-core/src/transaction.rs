//! Authoritative transaction record metadata and in-memory uniqueness index.
//!
//! These records describe an accepted commit; this module does not apply state
//! changes or provide atomic persistence/concurrency control. See Transformation
//! Matrix Register §10.19(C–F) (AUD-089).

use std::collections::HashSet;
use std::fmt;

use crate::identity::{
    OperationRequestId, SnapshotId, TransactionId, TransformationDefinitionId,
};
use crate::operation_execution::{OperationExecution, OperationExecutionError, OperationExecutionEventKind};
use crate::request::{OperationRequest, OperationRequestError, OperationRequestOutcome};
use crate::transformation::{TransformationPhaseVolumeCategory, TransformationPhaseVolumeDirection, TransformationPhaseVolumeDisposition, TransformationPhaseVolumeEffect};

/// Authoritative state domain included in one atomic transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StateChangeDomain {
    MaterialInventory,
    Constituent,
    Energy,
    Structure,
    PhaseVolume,
    HeritableInformation,
    OwnershipAllocation,
    Other,
}

/// Reference to one complete domain-specific state-change record.
/// The referenced record carries the actual values and accounting basis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateChangeReference {
    domain: StateChangeDomain,
    reference: String,
}

impl StateChangeReference {
    pub fn new(
        domain: StateChangeDomain,
        reference: impl Into<String>,
    ) -> Result<Self, TransactionError> {
        let reference = reference.into();
        if reference.trim().is_empty() {
            return Err(TransactionError::EmptyRequiredReference);
        }
        Ok(Self { domain, reference })
    }
    pub const fn domain(&self) -> StateChangeDomain { self.domain }
    pub fn reference(&self) -> &str { &self.reference }
}

/// One owner/domain included in the commit boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommitScopeDomain {
    Organism,
    Environment,
    Candidate,
    Inventory,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitScopeReference {
    domain: CommitScopeDomain,
    reference: String,
}

impl CommitScopeReference {
    pub fn new(
        domain: CommitScopeDomain,
        reference: impl Into<String>,
    ) -> Result<Self, TransactionError> {
        let reference = reference.into();
        if reference.trim().is_empty() {
            return Err(TransactionError::EmptyRequiredReference);
        }
        Ok(Self { domain, reference })
    }
    pub const fn domain(&self) -> CommitScopeDomain { self.domain }
    pub fn reference(&self) -> &str { &self.reference }
}

/// Immutable phase-volume state-change payload retained with its AUD-089 transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseVolumeEffectRecord {
    patch_owner_ref: String,
    category: TransformationPhaseVolumeCategory,
    disposition: PhaseVolumeEffectRecordDisposition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhaseVolumeEffectRecordDisposition {
    Supported {
        direction: TransformationPhaseVolumeDirection,
        magnitude_m3_bits: u64,
        state_change_reference: String,
        physical_basis: String,
        provenance: String,
    },
    ExplicitNoEffect { evidence: String },
    Unresolved { reason: String },
}

impl PhaseVolumeEffectRecord {
    pub fn from_effect(effect: &TransformationPhaseVolumeEffect) -> Self {
        let disposition = match effect.disposition() {
            TransformationPhaseVolumeDisposition::Supported {
                direction, magnitude, state_change_reference, physical_basis, provenance,
            } => PhaseVolumeEffectRecordDisposition::Supported {
                direction: *direction,
                magnitude_m3_bits: magnitude.value().to_bits(),
                state_change_reference: state_change_reference.clone(),
                physical_basis: physical_basis.clone(),
                provenance: provenance.clone(),
            },
            TransformationPhaseVolumeDisposition::ExplicitNoEffect { evidence } =>
                PhaseVolumeEffectRecordDisposition::ExplicitNoEffect { evidence: evidence.clone() },
            TransformationPhaseVolumeDisposition::Unresolved { reason } =>
                PhaseVolumeEffectRecordDisposition::Unresolved { reason: reason.clone() },
        };
        Self {
            patch_owner_ref: effect.patch_owner_ref().to_owned(),
            category: effect.category(),
            disposition,
        }
    }

    pub fn patch_owner_ref(&self) -> &str { &self.patch_owner_ref }
    pub const fn category(&self) -> TransformationPhaseVolumeCategory { self.category }
    pub fn disposition(&self) -> &PhaseVolumeEffectRecordDisposition { &self.disposition }
}

/// Complete record of one successful underlying operation commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    id: TransactionId,
    request_id: OperationRequestId,
    operation_execution_id: crate::identity::OperationExecutionId,
    definition_id: TransformationDefinitionId,
    definition_version: String,
    commit_scope: Vec<CommitScopeReference>,
    state_basis_reference: String,
    state_changes: Vec<StateChangeReference>,
    conservation_accounting_references: Vec<String>,
    resulting_state_reference: String,
    commit_evidence_reference: String,
    commit_order_reference: String,
    phase_volume_effects: Vec<PhaseVolumeEffectRecord>,
}

impl Transaction {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: TransactionId,
        request: &OperationRequest,
        execution: &OperationExecution,
        commit_scope: Vec<CommitScopeReference>,
        state_basis_reference: impl Into<String>,
        state_changes: Vec<StateChangeReference>,
        conservation_accounting_references: Vec<String>,
        resulting_state_reference: impl Into<String>,
        commit_evidence_reference: impl Into<String>,
        commit_order_reference: impl Into<String>,
    ) -> Result<Self, TransactionError> {
        if execution.request_id() != request.id() {
            return Err(TransactionError::ExecutionRequestMismatch);
        }
        let state_basis_reference = state_basis_reference.into();
        let resulting_state_reference = resulting_state_reference.into();
        let commit_evidence_reference = commit_evidence_reference.into();
        let commit_order_reference = commit_order_reference.into();
        if state_basis_reference.trim().is_empty()
            || resulting_state_reference.trim().is_empty()
            || commit_evidence_reference.trim().is_empty()
            || commit_order_reference.trim().is_empty()
            || commit_scope.is_empty()
            || state_changes.is_empty()
            || conservation_accounting_references.iter().any(|reference| reference.trim().is_empty())
        {
            return Err(TransactionError::IncompleteCommitRecord);
        }
        Ok(Self {
            id,
            request_id: request.id().clone(),
            operation_execution_id: execution.id().clone(),
            definition_id: request.definition_id().clone(),
            definition_version: request.definition_version().to_owned(),
            commit_scope,
            state_basis_reference,
            state_changes,
            conservation_accounting_references,
            resulting_state_reference,
            commit_evidence_reference,
            commit_order_reference,
            phase_volume_effects: Vec::new(),
        })
    }

    pub fn id(&self) -> &TransactionId { &self.id }
    pub fn request_id(&self) -> &OperationRequestId { &self.request_id }
    pub fn operation_execution_id(&self) -> &crate::identity::OperationExecutionId {
        &self.operation_execution_id
    }
    pub fn definition_id(&self) -> &TransformationDefinitionId { &self.definition_id }
    pub fn definition_version(&self) -> &str { &self.definition_version }
    pub fn commit_scope(&self) -> &[CommitScopeReference] { &self.commit_scope }
    pub fn state_basis_reference(&self) -> &str { &self.state_basis_reference }
    pub fn state_changes(&self) -> &[StateChangeReference] { &self.state_changes }
    pub fn conservation_accounting_references(&self) -> &[String] {
        &self.conservation_accounting_references
    }
    pub fn resulting_state_reference(&self) -> &str { &self.resulting_state_reference }
    pub fn commit_evidence_reference(&self) -> &str { &self.commit_evidence_reference }
    pub fn commit_order_reference(&self) -> &str { &self.commit_order_reference }
    pub fn phase_volume_effects(&self) -> &[PhaseVolumeEffectRecord] { &self.phase_volume_effects }
    pub fn with_phase_volume_effects(
        mut self,
        effects: &[TransformationPhaseVolumeEffect],
    ) -> Self {
        self.phase_volume_effects = effects.iter().map(PhaseVolumeEffectRecord::from_effect).collect();
        self
    }
    pub fn matches_phase_volume_effects(&self, effects: &[TransformationPhaseVolumeEffect]) -> bool {
        self.phase_volume_effects == effects.iter().map(PhaseVolumeEffectRecord::from_effect).collect::<Vec<_>>()
    }
}

/// In-memory uniqueness index for accepted Transaction records.
///
/// This prevents duplicate registrations within this instance only. It is not
/// a durable/global idempotency mechanism and is not atomic with state mutation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TransactionRegistry {
    transactions: Vec<Transaction>,
    transaction_ids: HashSet<TransactionId>,
    request_ids: HashSet<OperationRequestId>,
}

impl TransactionRegistry {
    pub fn register(&mut self, transaction: Transaction) -> Result<(), TransactionError> {
        if self.transaction_ids.contains(transaction.id()) {
            return Err(TransactionError::DuplicateTransactionId);
        }
        if self.request_ids.contains(transaction.request_id()) {
            return Err(TransactionError::RequestAlreadyCommitted);
        }
        self.transaction_ids.insert(transaction.id().clone());
        self.request_ids.insert(transaction.request_id().clone());
        self.transactions.push(transaction);
        Ok(())
    }

    pub fn transactions(&self) -> &[Transaction] { &self.transactions }

    pub fn for_request(&self, request_id: &OperationRequestId) -> Option<&Transaction> {
        self.transactions.iter().find(|transaction| transaction.request_id() == request_id)
    }
}

/// In-memory versioned authoritative state and transaction history.
///
/// The commit method stages every fallible metadata update before replacing
/// state, request outcome, execution history and transaction index. Exclusive
/// `&mut` access serializes this instance; durable/concurrent persistence and
/// domain-specific candidate validation remain separate responsibilities.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionedState<S> {
    revision: SnapshotId,
    value: S,
    transactions: TransactionRegistry,
}

impl<S> VersionedState<S> {
    pub fn new(revision: SnapshotId, value: S) -> Self {
        Self {
            revision,
            value,
            transactions: TransactionRegistry::default(),
        }
    }

    pub fn revision(&self) -> &SnapshotId { &self.revision }
    pub fn value(&self) -> &S { &self.value }
    pub fn transactions(&self) -> &TransactionRegistry { &self.transactions }

    /// Atomically replace the state value and append its authoritative commit
    /// record plus request/execution outcome history in this in-memory owner.
    ///
    /// The candidate value must already have passed domain-specific validation.
    /// This method checks the basis/result references and all cross-record links,
    /// then stages every fallible operation on clones before applying any change.
    pub fn commit(
        &mut self,
        expected_basis: &SnapshotId,
        resulting_revision: SnapshotId,
        candidate_value: S,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<(), AtomicCommitError> {
        if expected_basis != &self.revision {
            return Err(AtomicCommitError::StaleStateBasis);
        }
        if expected_basis == &resulting_revision {
            return Err(AtomicCommitError::UnchangedStateRevision);
        }
        if transaction.state_basis_reference() != expected_basis.as_str()
            || transaction.resulting_state_reference() != resulting_revision.as_str()
        {
            return Err(AtomicCommitError::TransactionStateReferenceMismatch);
        }
        if transaction.request_id() != request.id() {
            return Err(AtomicCommitError::RequestLinkMismatch);
        }
        if transaction.operation_execution_id() != execution.id()
            || execution.request_id() != request.id()
        {
            return Err(AtomicCommitError::ExecutionLinkMismatch);
        }

        // Stage every operation that can fail before touching authoritative state.
        let mut next_transactions = self.transactions.clone();
        next_transactions.register(transaction.clone())?;

        let mut next_request = request.clone();
        next_request.record_outcome(OperationRequestOutcome::Committed)?;

        let mut next_execution = execution.clone();
        next_execution.append_event(OperationExecutionEventKind::OutcomeRecorded {
            outcome: OperationRequestOutcome::Committed,
            transaction_id: Some(transaction.id().clone()),
        })?;

        // No fallible work remains: publish the complete in-memory commit.
        // Move the prior value out without dropping it until all new records
        // and the new revision are installed; a user-defined Drop on S cannot
        // interrupt publication halfway through.
        let previous_value = std::mem::replace(&mut self.value, candidate_value);
        self.revision = resulting_revision;
        self.transactions = next_transactions;
        *request = next_request;
        *execution = next_execution;
        drop(previous_value);
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtomicCommitError {
    StaleStateBasis,
    UnchangedStateRevision,
    TransactionStateReferenceMismatch,
    RequestLinkMismatch,
    ExecutionLinkMismatch,
    Transaction(TransactionError),
    RequestOutcome(OperationRequestError),
    ExecutionHistory(OperationExecutionError),
}

impl From<TransactionError> for AtomicCommitError {
    fn from(error: TransactionError) -> Self { Self::Transaction(error) }
}
impl From<OperationRequestError> for AtomicCommitError {
    fn from(error: OperationRequestError) -> Self { Self::RequestOutcome(error) }
}
impl From<OperationExecutionError> for AtomicCommitError {
    fn from(error: OperationExecutionError) -> Self { Self::ExecutionHistory(error) }
}

impl fmt::Display for AtomicCommitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StaleStateBasis => f.write_str("transaction state basis is stale"),
            Self::UnchangedStateRevision => f.write_str("committed state must have a distinct resulting revision"),
            Self::TransactionStateReferenceMismatch => f.write_str("transaction basis/result references do not match the commit revisions"),
            Self::RequestLinkMismatch => f.write_str("transaction does not belong to the supplied OperationRequest"),
            Self::ExecutionLinkMismatch => f.write_str("transaction and OperationExecution do not link to the supplied OperationRequest"),
            Self::Transaction(error) => write!(f, "transaction registration failed: {error}"),
            Self::RequestOutcome(error) => write!(f, "request outcome update failed: {error}"),
            Self::ExecutionHistory(error) => write!(f, "execution history update failed: {error}"),
        }
    }
}
impl std::error::Error for AtomicCommitError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionError {
    EmptyRequiredReference,
    IncompleteCommitRecord,
    ExecutionRequestMismatch,
    DuplicateTransactionId,
    RequestAlreadyCommitted,
}

impl fmt::Display for TransactionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRequiredReference => f.write_str("transaction reference must not be blank"),
            Self::IncompleteCommitRecord => f.write_str("transaction requires scope, state basis, state changes, resulting state, commit evidence and order references"),
            Self::ExecutionRequestMismatch => f.write_str("transaction execution must reference the same OperationRequest"),
            Self::DuplicateTransactionId => f.write_str("transaction identity already exists in this registry"),
            Self::RequestAlreadyCommitted => f.write_str("OperationRequest already has a successful transaction in this registry"),
        }
    }
}
impl std::error::Error for TransactionError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{
        ExecutionAttemptId, InvalidId, OperationExecutionId, ProcessExecutionId, SnapshotId,
    };
    use crate::operation_execution::{OperationExecutionEvent, OperationExecutionEventKind};
    use crate::request::{OperationRequestOrigin, OperationRequestOutcome};

    fn id<T>(value: &str, constructor: impl FnOnce(String) -> Result<T, InvalidId>) -> T {
        constructor(value.to_owned()).expect("valid test identity")
    }

    fn request() -> OperationRequest {
        OperationRequest::new(
            id("request-1", crate::identity::OperationRequestId::new),
            id("d1", TransformationDefinitionId::new),
            "v1",
            OperationRequestOrigin::Process {
                process_execution_id: id("process-1", ProcessExecutionId::new),
                execution_attempt_id: id("attempt-1", ExecutionAttemptId::new),
            },
            vec!["environment:patch-1/glucose".to_owned()],
            vec!["organism:1/R6".to_owned()],
        ).expect("request")
    }

    fn execution(request: &OperationRequest) -> OperationExecution {
        OperationExecution::new(
            id("execution-1", OperationExecutionId::new),
            request.id().clone(),
            Some(id("attempt-1", ExecutionAttemptId::new)),
            "state:snapshot-10",
        ).expect("execution")
    }

    fn transaction(request: &OperationRequest, execution: &OperationExecution) -> Transaction {
        Transaction::new(
            id("transaction-1", TransactionId::new),
            request,
            execution,
            vec![
                CommitScopeReference::new(CommitScopeDomain::Environment, "patch-1").expect("scope"),
                CommitScopeReference::new(CommitScopeDomain::Organism, "organism-1").expect("scope"),
            ],
            "state:before-10",
            vec![
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:environment-debit").expect("change"),
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:organism-credit").expect("change"),
            ],
            vec!["conservation:glucose-transfer".to_owned()],
            "state:after-10",
            "commit-evidence:10",
            "commit-order:10",
        ).expect("transaction")
    }

    #[test]
    fn transaction_pins_request_execution_definition_and_both_state_references() {
        let request = request();
        let execution = execution(&request);
        let transaction = transaction(&request, &execution);
        assert_eq!(transaction.request_id(), request.id());
        assert_eq!(transaction.operation_execution_id(), execution.id());
        assert_eq!(transaction.definition_version(), "v1");
        assert_eq!(transaction.state_basis_reference(), "state:before-10");
        assert_eq!(transaction.resulting_state_reference(), "state:after-10");
        assert_eq!(transaction.state_changes().len(), 2);
    }

    #[test]
    fn transaction_rejects_an_execution_for_a_different_request() {
        let request = request();
        let other_request = OperationRequest::new(
            id("request-2", crate::identity::OperationRequestId::new),
            id("d1", TransformationDefinitionId::new),
            "v1",
            OperationRequestOrigin::External { context: "manual".to_owned() },
            Vec::new(),
            Vec::new(),
        ).expect("other request");
        let execution = execution(&other_request);
        assert_eq!(
            Transaction::new(
                id("transaction-2", TransactionId::new),
                &request,
                &execution,
                vec![CommitScopeReference::new(CommitScopeDomain::Organism, "organism-1").expect("scope")],
                "before",
                vec![StateChangeReference::new(StateChangeDomain::Energy, "change:ATP").expect("change")],
                Vec::new(),
                "after",
                "evidence",
                "order",
            ),
            Err(TransactionError::ExecutionRequestMismatch)
        );
    }

    #[test]
    fn transaction_requires_complete_state_and_commit_references() {
        let request = request();
        let execution = execution(&request);
        assert_eq!(
            Transaction::new(
                id("transaction-2", TransactionId::new),
                &request,
                &execution,
                Vec::new(),
                "before",
                Vec::new(),
                Vec::new(),
                "after",
                "evidence",
                "order",
            ),
            Err(TransactionError::IncompleteCommitRecord)
        );
    }

    #[test]
    fn registry_allows_at_most_one_transaction_per_request() {
        let request = request();
        let execution = execution(&request);
        let transaction = transaction(&request, &execution);
        let duplicate_request_transaction = Transaction::new(
            id("transaction-2", TransactionId::new),
            &request,
            &execution,
            vec![CommitScopeReference::new(CommitScopeDomain::Organism, "organism-1").expect("scope")],
            "before",
            vec![StateChangeReference::new(StateChangeDomain::Energy, "change:ATP").expect("change")],
            Vec::new(),
            "after",
            "evidence",
            "order",
        ).expect("transaction");
        let mut registry = TransactionRegistry::default();
        registry.register(transaction).expect("first");
        assert_eq!(registry.register(duplicate_request_transaction), Err(TransactionError::RequestAlreadyCommitted));
        assert_eq!(registry.transactions().len(), 1);
        assert!(registry.for_request(request.id()).is_some());
    }

    #[test]
    fn committed_outcome_event_can_be_linked_to_transaction_identity() {
        let request = request();
        let execution = execution(&request);
        let transaction = transaction(&request, &execution);
        let mut execution = execution;
        execution.append_event(OperationExecutionEventKind::OutcomeRecorded {
            outcome: OperationRequestOutcome::Committed,
            transaction_id: Some(transaction.id().clone()),
        }).expect("committed outcome link");
    }
    #[test]
    fn atomic_commit_updates_state_request_execution_and_transaction_history_together() {
        let basis = id("state:before-10", SnapshotId::new);
        let resulting = id("state:after-10", SnapshotId::new);
        let mut state = VersionedState::new(basis.clone(), "before".to_owned());
        let mut request = request();
        let mut execution = execution(&request);
        let transaction = transaction(&request, &execution);

        state.commit(
            &basis,
            resulting.clone(),
            "after".to_owned(),
            &mut request,
            &mut execution,
            transaction,
        ).expect("atomic commit");

        assert_eq!(state.value(), "after");
        assert_eq!(state.revision(), &resulting);
        assert_eq!(state.transactions().transactions().len(), 1);
        assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
        assert!(matches!(
            execution.events().last().map(OperationExecutionEvent::kind),
            Some(OperationExecutionEventKind::OutcomeRecorded {
                outcome: OperationRequestOutcome::Committed,
                transaction_id: Some(_),
            })
        ));
    }

    #[test]
    fn stale_basis_rejects_commit_without_partial_metadata_or_state_changes() {
        let basis = id("state:before-10", SnapshotId::new);
        let current = id("state:other", SnapshotId::new);
        let resulting = id("state:after-10", SnapshotId::new);
        let mut state = VersionedState::new(current, "unchanged".to_owned());
        let mut request = request();
        let mut execution = execution(&request);
        let transaction = transaction(&request, &execution);

        assert_eq!(
            state.commit(&basis, resulting, "candidate".to_owned(), &mut request, &mut execution, transaction),
            Err(AtomicCommitError::StaleStateBasis)
        );
        assert_eq!(state.value(), "unchanged");
        assert_eq!(state.transactions().transactions().len(), 0);
        assert_eq!(request.latest_outcome(), None);
        assert!(execution.events().is_empty());
    }

    #[test]
    fn indeterminate_request_cannot_commit_until_reconciliation() {
        let basis = id("state:before-10", SnapshotId::new);
        let resulting = id("state:after-10", SnapshotId::new);
        let mut state = VersionedState::new(basis.clone(), "unchanged".to_owned());
        let mut request = request();
        request.record_outcome(OperationRequestOutcome::Indeterminate).expect("indeterminate");
        let mut execution = execution(&request);
        let transaction = transaction(&request, &execution);

        assert_eq!(
            state.commit(&basis, resulting, "candidate".to_owned(), &mut request, &mut execution, transaction),
            Err(AtomicCommitError::RequestOutcome(OperationRequestError::ReconciliationRequired))
        );
        assert_eq!(state.value(), "unchanged");
        assert_eq!(state.transactions().transactions().len(), 0);
        assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Indeterminate));
        assert!(execution.events().is_empty());
    }

}
