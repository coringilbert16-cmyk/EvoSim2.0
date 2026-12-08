//! Authoritative transaction record metadata and in-memory uniqueness index.
//!
//! These records describe an accepted commit; this module does not apply state
//! changes or provide atomic persistence/concurrency control. See Transformation
//! Matrix Register §10.19(C–F) (AUD-089).

use std::collections::HashSet;
use std::fmt;

use crate::identity::{
    OperationRequestId, ProfileId, SnapshotId, TransactionId, TransformationDefinitionId,
};
use crate::operation_execution::{OperationExecution, OperationExecutionError, OperationExecutionEventKind};
use crate::request::{OperationRequest, OperationRequestError, OperationRequestOutcome};
use crate::transformation::{TransformationPhaseVolumeCategory, TransformationPhaseVolumeDirection, TransformationPhaseVolumeDisposition, TransformationPhaseVolumeEffect};
use crate::aggregate_effect::{AggregatePartitionProposal, AggregatePartitionSide};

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

/// Exact, equality-safe snapshot of an absolute bounded quantity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundedQuantitySnapshot {
    AmountOfSubstance { minimum_bits: u64, maximum_bits: u64 },
    Mass { minimum_bits: u64, maximum_bits: u64 },
    Count { minimum: u64, maximum: u64 },
}

impl BoundedQuantitySnapshot {
    pub(crate) fn from_interval(interval: crate::quantity::MaterialQuantityInterval) -> Self {
        use crate::quantity::MaterialQuantity;
        match (interval.minimum(), interval.maximum()) {
            (MaterialQuantity::Amount(minimum), MaterialQuantity::Amount(maximum)) => Self::AmountOfSubstance {
                minimum_bits: minimum.value().to_bits(), maximum_bits: maximum.value().to_bits(),
            },
            (MaterialQuantity::Mass(minimum), MaterialQuantity::Mass(maximum)) => Self::Mass {
                minimum_bits: minimum.value().to_bits(), maximum_bits: maximum.value().to_bits(),
            },
            (MaterialQuantity::Count(minimum), MaterialQuantity::Count(maximum)) => Self::Count { minimum, maximum },
            _ => unreachable!("validated quantity intervals have one basis"),
        }
    }
}

/// One immutable node in the resolution-information lineage retained by a
/// committed aggregate partition. Previous records are flattened oldest-first
/// so the transaction remains Eq-compatible and self-contained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolutionInformationSnapshot {
    source_resolution: crate::resolution::ResolutionLevel,
    target_resolution: crate::resolution::ResolutionLevel,
    identified_constituent_count: usize,
    unresolved_remainder: BoundedQuantitySnapshot,
    characterization: crate::material::CompositionCharacterization,
    identity_availability: crate::resolution::ResolutionIdentityAvailability,
    effect: crate::resolution::ResolutionInformationEffect,
    evidence_source_reference: String,
    evidence_context: String,
}

impl ResolutionInformationSnapshot {
    fn from_record(record: &crate::resolution::ResolutionInformationRecord) -> Self {
        Self {
            source_resolution: record.source_resolution(),
            target_resolution: record.target_resolution(),
            identified_constituent_count: record.identified_constituent_count(),
            unresolved_remainder: BoundedQuantitySnapshot::from_interval(record.unresolved_remainder()),
            characterization: record.characterization(),
            identity_availability: record.identity_availability(),
            effect: record.effect(),
            evidence_source_reference: record.evidence().source_reference().to_owned(),
            evidence_context: record.evidence().context().to_owned(),
        }
    }
}

/// Immutable typed proof of a two-destination aggregate partition. Both
/// destination snapshots share one partition ID and one exact coefficient
/// pair; joint composition bounds remain one coupled feasible set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregatePartitionRecord {
    partition_id: String,
    definition_id: String,
    definition_version: String,
    profile_id: String,
    source_owner_reference: String,
    first_owner_reference: String,
    second_owner_reference: String,
    state_change_reference: String,
    conservation_reference: String,
    source_total: BoundedQuantitySnapshot,
    source_unresolved_remainder: BoundedQuantitySnapshot,
    first_total: BoundedQuantitySnapshot,
    second_total: BoundedQuantitySnapshot,
    first_unresolved_remainder: BoundedQuantitySnapshot,
    second_unresolved_remainder: BoundedQuantitySnapshot,
    first_fraction_bits: u64,
    second_fraction_bits: u64,
    characterization: crate::material::CompositionCharacterization,
    joint_composition: Vec<(String, u32, u64, u64)>,
    evidence_source_reference: String,
    evidence_context: String,
    information_history: Vec<ResolutionInformationSnapshot>,
}

impl AggregatePartitionRecord {
    pub fn new(
        source_owner_reference: impl Into<String>,
        first_owner_reference: impl Into<String>,
        second_owner_reference: impl Into<String>,
        state_change_reference: impl Into<String>,
        conservation_reference: impl Into<String>,
        proposal: &AggregatePartitionProposal,
    ) -> Result<Self, TransactionError> {
        let source_owner_reference = source_owner_reference.into();
        let first_owner_reference = first_owner_reference.into();
        let second_owner_reference = second_owner_reference.into();
        let state_change_reference = state_change_reference.into();
        let conservation_reference = conservation_reference.into();
        if source_owner_reference.trim().is_empty()
            || first_owner_reference.trim().is_empty()
            || second_owner_reference.trim().is_empty()
            || source_owner_reference == first_owner_reference
            || source_owner_reference == second_owner_reference
            || first_owner_reference == second_owner_reference
            || state_change_reference.trim().is_empty()
            || conservation_reference.trim().is_empty()
            || proposal.definition().is_none()
            || !proposal.shares_lineage()
            || proposal.first().side() != AggregatePartitionSide::First
            || proposal.second().side() != AggregatePartitionSide::Second
        {
            return Err(TransactionError::InvalidAggregatePartitionRecord);
        }
        let lineage = proposal.first().lineage();
        let definition = proposal.definition().ok_or(TransactionError::InvalidAggregatePartitionRecord)?;
        let joint_composition = proposal.first().joint_composition().constituents().iter().map(|item| (
            item.material_id().as_str().to_owned(),
            item.material_version(),
            item.fraction().minimum().to_bits(),
            item.fraction().maximum().to_bits(),
        )).collect();
        let mut information_history = Vec::new();
        let mut cursor = Some(proposal.first().information());
        while let Some(record) = cursor {
            information_history.push(ResolutionInformationSnapshot::from_record(record));
            cursor = record.previous();
        }
        information_history.reverse();
        Ok(Self {
            partition_id: lineage.partition_id().to_owned(),
            definition_id: definition.definition_id().as_str().to_owned(),
            definition_version: definition.definition_version().to_owned(),
            profile_id: definition.profile_id().as_str().to_owned(),
            source_owner_reference,
            first_owner_reference,
            second_owner_reference,
            state_change_reference,
            conservation_reference,
            source_total: BoundedQuantitySnapshot::from_interval(lineage.source_total()),
            source_unresolved_remainder: BoundedQuantitySnapshot::from_interval(lineage.source_unresolved_remainder()),
            first_total: BoundedQuantitySnapshot::from_interval(proposal.first().total()),
            second_total: BoundedQuantitySnapshot::from_interval(proposal.second().total()),
            first_unresolved_remainder: BoundedQuantitySnapshot::from_interval(proposal.first().unresolved_remainder()),
            second_unresolved_remainder: BoundedQuantitySnapshot::from_interval(proposal.second().unresolved_remainder()),
            first_fraction_bits: lineage.first_fraction().to_bits(),
            second_fraction_bits: lineage.second_fraction().to_bits(),
            characterization: proposal.first().characterization(),
            joint_composition,
            evidence_source_reference: proposal.first().evidence().source_reference().to_owned(),
            evidence_context: proposal.first().evidence().context().to_owned(),
            information_history,
        })
    }

    pub fn partition_id(&self) -> &str { &self.partition_id }
    pub fn definition_id(&self) -> &str { &self.definition_id }
    pub fn definition_version(&self) -> &str { &self.definition_version }
    pub fn profile_id(&self) -> &str { &self.profile_id }
    pub fn source_owner_reference(&self) -> &str { &self.source_owner_reference }
    pub fn first_owner_reference(&self) -> &str { &self.first_owner_reference }
    pub fn second_owner_reference(&self) -> &str { &self.second_owner_reference }
    pub fn state_change_reference(&self) -> &str { &self.state_change_reference }
    pub fn conservation_reference(&self) -> &str { &self.conservation_reference }
}

/// Immutable typed proof of a whole bounded-pool ownership transfer.
/// Floating values are retained by their exact IEEE-754 bit patterns so the
/// transaction registry can continue to provide Eq semantics without rounding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedPoolTransferRecord {
    organism_id: String,
    source_resource_ordinal: u8,
    destination_resource_ordinal: u8,
    source_owner_reference: String,
    destination_owner_reference: String,
    source_total: BoundedQuantitySnapshot,
    allocations: Vec<(String, u32, BoundedQuantitySnapshot)>,
    unresolved_remainder: BoundedQuantitySnapshot,
    characterization: crate::material::CompositionCharacterization,
    joint_composition: Vec<(String, u32, u64, u64)>,
    evidence_source_reference: String,
    evidence_context: String,
    state_change_reference: String,
    conservation_reference: String,
}

impl BoundedPoolTransferRecord {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        organism_id: impl Into<String>,
        source_resource_ordinal: u8,
        destination_resource_ordinal: u8,
        source_owner_reference: impl Into<String>,
        destination_owner_reference: impl Into<String>,
        state_change_reference: impl Into<String>,
        conservation_reference: impl Into<String>,
        pool: &crate::resolution::BoundedMixedResolutionPool,
    ) -> Result<Self, TransactionError> {
        let organism_id = organism_id.into();
        let source_owner_reference = source_owner_reference.into();
        let destination_owner_reference = destination_owner_reference.into();
        let state_change_reference = state_change_reference.into();
        let conservation_reference = conservation_reference.into();
        if organism_id.trim().is_empty() || source_owner_reference.trim().is_empty()
            || destination_owner_reference.trim().is_empty() || state_change_reference.trim().is_empty()
            || conservation_reference.trim().is_empty() || source_resource_ordinal == 0
            || source_resource_ordinal > 10 || destination_resource_ordinal == 0
            || destination_resource_ordinal > 10 || source_resource_ordinal == destination_resource_ordinal
        { return Err(TransactionError::InvalidBoundedPoolTransferRecord); }
        let allocations = pool.allocations().iter().map(|allocation| (
            allocation.material_id().as_str().to_owned(), allocation.material_version(),
            BoundedQuantitySnapshot::from_interval(allocation.quantity()),
        )).collect();
        let joint_composition = pool.joint_composition().constituents().iter().map(|constituent| (
            constituent.material_id().as_str().to_owned(), constituent.material_version(),
            constituent.fraction().minimum().to_bits(), constituent.fraction().maximum().to_bits(),
        )).collect();
        Ok(Self {
            organism_id, source_resource_ordinal, destination_resource_ordinal,
            source_owner_reference, destination_owner_reference,
            source_total: BoundedQuantitySnapshot::from_interval(pool.source_total()),
            allocations,
            unresolved_remainder: BoundedQuantitySnapshot::from_interval(pool.unresolved_remainder()),
            characterization: pool.characterization(), joint_composition,
            evidence_source_reference: pool.evidence().source_reference().to_owned(),
            evidence_context: pool.evidence().context().to_owned(),
            state_change_reference, conservation_reference,
        })
    }

    pub fn organism_id(&self) -> &str { &self.organism_id }
    pub const fn source_resource_ordinal(&self) -> u8 { self.source_resource_ordinal }
    pub const fn destination_resource_ordinal(&self) -> u8 { self.destination_resource_ordinal }
    pub fn source_owner_reference(&self) -> &str { &self.source_owner_reference }
    pub fn destination_owner_reference(&self) -> &str { &self.destination_owner_reference }
    pub fn state_change_reference(&self) -> &str { &self.state_change_reference }
    pub fn conservation_reference(&self) -> &str { &self.conservation_reference }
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
    bounded_pool_transfer: Option<BoundedPoolTransferRecord>,
    aggregate_partition: Option<AggregatePartitionRecord>,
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
            bounded_pool_transfer: None,
            aggregate_partition: None,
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
    pub fn bounded_pool_transfer(&self) -> Option<&BoundedPoolTransferRecord> { self.bounded_pool_transfer.as_ref() }
    pub fn aggregate_partition(&self) -> Option<&AggregatePartitionRecord> { self.aggregate_partition.as_ref() }
    pub fn with_aggregate_partition(mut self, record: AggregatePartitionRecord) -> Self {
        self.aggregate_partition = Some(record);
        self
    }
    pub fn matches_aggregate_partition(&self, record: &AggregatePartitionRecord) -> bool {
        self.aggregate_partition.as_ref() == Some(record)
    }
    pub fn with_bounded_pool_transfer(mut self, record: BoundedPoolTransferRecord) -> Self {
        self.bounded_pool_transfer = Some(record);
        self
    }
    pub fn matches_bounded_pool_transfer(&self, record: &BoundedPoolTransferRecord) -> bool {
        self.bounded_pool_transfer.as_ref() == Some(record)
    }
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
        self.commit_inner(expected_basis, resulting_revision, candidate_value, request, execution, transaction, false, false)
    }

    /// Internal coordinator entry point reserved for the domain-specific bounded
    /// transfer validator. Ordinary callers cannot bypass candidate verification.
    pub(crate) fn commit_bounded_pool_transfer(
        &mut self,
        expected_basis: &SnapshotId,
        resulting_revision: SnapshotId,
        candidate_value: S,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<(), AtomicCommitError> {
        self.commit_inner(expected_basis, resulting_revision, candidate_value, request, execution, transaction, true, false)
    }

    /// Internal publication path called only by the revision-pinned
    /// aggregate owner coordinator after both destination owners are staged.
    pub(crate) fn commit_aggregate_partition(
        &mut self,
        expected_basis: &SnapshotId,
        resulting_revision: SnapshotId,
        candidate_value: S,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<(), AtomicCommitError> {
        self.commit_inner(expected_basis, resulting_revision, candidate_value, request, execution, transaction, false, true)
    }

    #[allow(clippy::too_many_arguments)]
    fn commit_inner(
        &mut self,
        expected_basis: &SnapshotId,
        resulting_revision: SnapshotId,
        candidate_value: S,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
        allow_bounded_pool_transfer: bool,
        allow_aggregate_partition: bool,
    ) -> Result<(), AtomicCommitError> {
        if transaction.bounded_pool_transfer().is_some() && !allow_bounded_pool_transfer {
            return Err(AtomicCommitError::SpecializedCommitRequired);
        }
        if transaction.aggregate_partition().is_some() && !allow_aggregate_partition {
            return Err(AtomicCommitError::SpecializedCommitRequired);
        }
        if transaction.bounded_pool_transfer().is_some() && transaction.aggregate_partition().is_some() {
            return Err(AtomicCommitError::SpecializedCommitRequired);
        }
        if let Some(record) = transaction.aggregate_partition() {
            if record.definition_id() != transaction.definition_id().as_str()
                || record.definition_version() != transaction.definition_version()
            {
                return Err(AtomicCommitError::AggregatePartitionEvidenceMismatch);
            }
            let has_source_owner = transaction.commit_scope().iter()
                .any(|scope| scope.reference() == record.source_owner_reference());
            let has_first_owner = transaction.commit_scope().iter()
                .any(|scope| scope.reference() == record.first_owner_reference());
            let has_second_owner = transaction.commit_scope().iter()
                .any(|scope| scope.reference() == record.second_owner_reference());
            let has_state_change = transaction.state_changes().iter()
                .any(|change| change.reference() == record.state_change_reference());
            let has_conservation = transaction.conservation_accounting_references().iter()
                .any(|reference| reference == record.conservation_reference());
            if !has_source_owner || !has_first_owner || !has_second_owner || !has_state_change || !has_conservation {
                return Err(AtomicCommitError::AggregatePartitionEvidenceMismatch);
            }
        }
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
    SpecializedCommitRequired,
    AggregatePartitionEvidenceMismatch,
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
            Self::SpecializedCommitRequired => f.write_str("typed bounded-pool transfers and aggregate partitions must use their specialized candidate validators"),
            Self::AggregatePartitionEvidenceMismatch => f.write_str("aggregate partition transaction must include the source and both destination owners, its state-change reference, and its conservation reference"),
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
    InvalidBoundedPoolTransferRecord,
    InvalidAggregatePartitionRecord,
}

impl fmt::Display for TransactionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRequiredReference => f.write_str("transaction reference must not be blank"),
            Self::IncompleteCommitRecord => f.write_str("transaction requires scope, state basis, state changes, resulting state, commit evidence and order references"),
            Self::ExecutionRequestMismatch => f.write_str("transaction execution must reference the same OperationRequest"),
            Self::DuplicateTransactionId => f.write_str("transaction identity already exists in this registry"),
            Self::RequestAlreadyCommitted => f.write_str("OperationRequest already has a successful transaction in this registry"),
            Self::InvalidBoundedPoolTransferRecord => f.write_str("bounded-pool transfer record has invalid owner, resource, or accounting references"),
            Self::InvalidAggregatePartitionRecord => f.write_str("aggregate partition record requires two distinct owners, shared lineage, and complete accounting references"),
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
