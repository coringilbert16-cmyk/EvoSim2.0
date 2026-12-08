//! Conservative aggregate-native partition proposals.
//!
//! This module deliberately stops before runtime mutation. It proves a
//! composition-preserving split of an aggregate pool using one shared
//! dimensionless fraction for the total and unresolved remainder. Both
//! destinations retain the same joint composition constraints, evidence,
//! information history, and source-linked lineage. No constituent identity is
//! inferred and no marginal composition bound becomes independently spendable.
//!
//! Transaction attachment, owner staging, and material disposition ledgers
//! are separate BCC161 stages and are not implied by constructing this value.

use std::sync::Arc;

use crate::{
    identity::{InvalidId, ProfileId, SnapshotId, TransformationDefinitionId},
    material::CompositionCharacterization,
    quantity::{MaterialQuantityInterval, QuantityError},
    resolution::{BoundedAggregatePartitionLineage, BoundedAggregatePartitionSide, BoundedAggregatePool, BoundedComposition, CompositionEvidence, ResolutionInformationRecord},
    transaction::{
        AggregatePartitionRecord, AtomicCommitError, Transaction, VersionedState,
    },
    operation_execution::OperationExecution,
    request::OperationRequest,
};

/// Caller-assigned identity for one partition event. Identity allocation is
/// owned by the invoking definition/runtime; this module does not mint IDs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AggregatePartitionId(String);

impl AggregatePartitionId {
    pub fn new(value: impl Into<String>) -> Result<Self, InvalidId> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(InvalidId);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Stable statement of the common source and complementary split. Both
/// outputs carry the same shared lineage object, not independently generated
/// records that could drift apart.
pub use crate::resolution::BoundedAggregatePartitionLineage as AggregatePartitionLineage;

/// Which side of the same partition a destination represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregatePartitionSide {
    First,
    Second,
}

/// One conservative destination view. The joint composition and information
/// record are retained intact; only absolute total and unresolved remainder
/// are scaled by the common partition fraction.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregatePartitionDestination {
    side: AggregatePartitionSide,
    total: MaterialQuantityInterval,
    unresolved_remainder: MaterialQuantityInterval,
    characterization: CompositionCharacterization,
    joint_composition: BoundedComposition,
    evidence: CompositionEvidence,
    information: ResolutionInformationRecord,
    lineage: Arc<AggregatePartitionLineage>,
}

impl AggregatePartitionDestination {
    pub const fn side(&self) -> AggregatePartitionSide { self.side }
    pub const fn total(&self) -> MaterialQuantityInterval { self.total }
    pub const fn unresolved_remainder(&self) -> MaterialQuantityInterval {
        self.unresolved_remainder
    }
    pub const fn characterization(&self) -> CompositionCharacterization {
        self.characterization
    }
    pub fn joint_composition(&self) -> &BoundedComposition { &self.joint_composition }
    pub fn evidence(&self) -> &CompositionEvidence { &self.evidence }
    pub fn information(&self) -> &ResolutionInformationRecord { &self.information }
    pub fn lineage(&self) -> &AggregatePartitionLineage { &self.lineage }
    pub fn shares_lineage_with(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.lineage, &other.lineage)
    }
}

/// Pure proposal for a two-way aggregate partition. Constructing this value
/// does not mutate a pool, reserve material, publish a transaction, or commit
/// owner state.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregatePartitionProposal {
    source: BoundedAggregatePool,
    definition: Option<AggregatePartitionDefinition>,
    first: AggregatePartitionDestination,
    second: AggregatePartitionDestination,
}

/// Immutable transformation identity and profile scope for an aggregate
/// partition. This is a provenance pin; catalog authorization is validated by
/// the runtime/profile coordinator, not inferred by this value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregatePartitionDefinition {
    definition_id: TransformationDefinitionId,
    definition_version: String,
    profile_id: ProfileId,
}

impl AggregatePartitionDefinition {
    pub fn new(
        definition_id: TransformationDefinitionId,
        definition_version: impl Into<String>,
        profile_id: ProfileId,
    ) -> Result<Self, AggregatePartitionError> {
        let definition_version = definition_version.into();
        if definition_version.trim().is_empty() {
            return Err(AggregatePartitionError::InvalidDefinitionVersion);
        }
        Ok(Self { definition_id, definition_version, profile_id })
    }
    pub fn definition_id(&self) -> &TransformationDefinitionId { &self.definition_id }
    pub fn definition_version(&self) -> &str { &self.definition_version }
    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregatePartitionError {
    InvalidFraction,
    InvalidDefinitionVersion,
    IncompatibleTotalAndRemainderBasis,
    Quantity(QuantityError),
}

impl From<QuantityError> for AggregatePartitionError {
    fn from(value: QuantityError) -> Self { Self::Quantity(value) }
}

impl AggregatePartitionProposal {
    /// Split the source by an exact first-destination fraction. The second
    /// destination receives its exact complement. Interval endpoints are
    /// scaled monotonically; discrete count quantities fail closed whenever
    /// either endpoint cannot be allocated as an exact integer.
    pub fn from_aggregate(
        source: &BoundedAggregatePool,
        partition_id: AggregatePartitionId,
        first_fraction: f64,
    ) -> Result<Self, AggregatePartitionError> {
        if !first_fraction.is_finite() || !(0.0..=1.0).contains(&first_fraction)
            || first_fraction == 0.0 || first_fraction == 1.0
        {
            return Err(AggregatePartitionError::InvalidFraction);
        }

        let source_total = source.total();
        let source_remainder = source.unresolved_remainder();
        if source_total.minimum().basis() != source_remainder.minimum().basis()
            || source_total.maximum().basis() != source_remainder.maximum().basis()
        {
            return Err(AggregatePartitionError::IncompatibleTotalAndRemainderBasis);
        }

        let second_fraction = 1.0 - first_fraction;
        let first_total = scale_interval(source_total, first_fraction)?;
        let second_total = scale_interval(source_total, second_fraction)?;
        let first_remainder = scale_interval(source_remainder, first_fraction)?;
        let second_remainder = scale_interval(source_remainder, second_fraction)?;

        let lineage = Arc::new(BoundedAggregatePartitionLineage::new(
            partition_id.as_str(), source_total, source_remainder,
            first_fraction, second_fraction,
        ));

        let make_destination = |side, total, unresolved_remainder| {
            AggregatePartitionDestination {
                side,
                total,
                unresolved_remainder,
                characterization: source.characterization(),
                joint_composition: source.joint_composition().clone(),
                evidence: source.evidence().clone(),
                information: source.information().partitioned_with_remainder(
                    unresolved_remainder, source.identified_constituent_count(),
                ),
                lineage: Arc::clone(&lineage),
            }
        };

        Ok(Self {
            source: source.clone(),
            definition: None,
            first: make_destination(
                AggregatePartitionSide::First,
                first_total,
                first_remainder,
            ),
            second: make_destination(
                AggregatePartitionSide::Second,
                second_total,
                second_remainder,
            ),
        })
    }

    pub fn for_definition(
        source: &BoundedAggregatePool,
        partition_id: AggregatePartitionId,
        first_fraction: f64,
        definition: AggregatePartitionDefinition,
    ) -> Result<Self, AggregatePartitionError> {
        let mut proposal = Self::from_aggregate(source, partition_id, first_fraction)?;
        proposal.definition = Some(definition);
        Ok(proposal)
    }

    pub fn definition(&self) -> Option<&AggregatePartitionDefinition> {
        self.definition.as_ref()
    }

    pub fn source(&self) -> &BoundedAggregatePool { &self.source }
    pub fn first(&self) -> &AggregatePartitionDestination { &self.first }
    pub fn second(&self) -> &AggregatePartitionDestination { &self.second }
    pub fn shares_lineage(&self) -> bool { self.first.shares_lineage_with(&self.second) }
}

fn scale_interval(
    interval: MaterialQuantityInterval,
    fraction: f64,
) -> Result<MaterialQuantityInterval, AggregatePartitionError> {
    Ok(interval.checked_scale_fraction_interval(fraction, fraction)?)
}

/// One named owner of an aggregate pool in the versioned aggregate-owner
/// registry. Owner references are opaque, caller-defined stable identities.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregatePoolOwner {
    owner_reference: String,
    pool: BoundedAggregatePool,
}

impl AggregatePoolOwner {
    pub fn new(
        owner_reference: impl Into<String>,
        pool: BoundedAggregatePool,
    ) -> Result<Self, AggregatePartitionStageError> {
        let owner_reference = owner_reference.into();
        if owner_reference.trim().is_empty() {
            return Err(AggregatePartitionStageError::InvalidOwnerReference);
        }
        Ok(Self { owner_reference, pool })
    }
    pub fn owner_reference(&self) -> &str { &self.owner_reference }
    pub fn pool(&self) -> &BoundedAggregatePool { &self.pool }
}

/// The complete ownership and accounting endpoints for one partition.
/// Bundling them prevents callers from omitting a destination or using
/// inconsistent references between staging and transaction evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregatePartitionOwnerReferences {
    source_owner_reference: String,
    first_owner_reference: String,
    second_owner_reference: String,
    state_change_reference: String,
    conservation_reference: String,
}

impl AggregatePartitionOwnerReferences {
    pub fn new(
        source_owner_reference: impl Into<String>,
        first_owner_reference: impl Into<String>,
        second_owner_reference: impl Into<String>,
        state_change_reference: impl Into<String>,
        conservation_reference: impl Into<String>,
    ) -> Result<Self, AggregatePartitionStageError> {
        let value = Self {
            source_owner_reference: source_owner_reference.into(),
            first_owner_reference: first_owner_reference.into(),
            second_owner_reference: second_owner_reference.into(),
            state_change_reference: state_change_reference.into(),
            conservation_reference: conservation_reference.into(),
        };
        if value.source_owner_reference.trim().is_empty()
            || value.first_owner_reference.trim().is_empty()
            || value.second_owner_reference.trim().is_empty()
            || value.state_change_reference.trim().is_empty()
            || value.conservation_reference.trim().is_empty()
            || value.source_owner_reference == value.first_owner_reference
            || value.source_owner_reference == value.second_owner_reference
            || value.first_owner_reference == value.second_owner_reference
        {
            return Err(AggregatePartitionStageError::InvalidOwnerReference);
        }
        Ok(value)
    }

    pub fn source_owner_reference(&self) -> &str { &self.source_owner_reference }
    pub fn first_owner_reference(&self) -> &str { &self.first_owner_reference }
    pub fn second_owner_reference(&self) -> &str { &self.second_owner_reference }
    pub fn state_change_reference(&self) -> &str { &self.state_change_reference }
    pub fn conservation_reference(&self) -> &str { &self.conservation_reference }
}

/// Minimal generic owner ledger for aggregate pools. The simulation runtime
/// can embed this registry as an owner domain without coupling partition
/// semantics to a particular organism or environmental compartment.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AggregatePoolOwnerRegistry {
    owners: Vec<AggregatePoolOwner>,
}

impl AggregatePoolOwnerRegistry {
    pub fn new(owners: Vec<AggregatePoolOwner>) -> Result<Self, AggregatePartitionStageError> {
        for (index, owner) in owners.iter().enumerate() {
            if owners[..index].iter().any(|prior| prior.owner_reference == owner.owner_reference) {
                return Err(AggregatePartitionStageError::DuplicateOwnerReference);
            }
        }
        Ok(Self { owners })
    }

    pub fn owners(&self) -> &[AggregatePoolOwner] { &self.owners }
    pub fn owner(&self, owner_reference: &str) -> Option<&AggregatePoolOwner> {
        self.owners.iter().find(|owner| owner.owner_reference == owner_reference)
    }

    fn stage_partition(
        &self,
        references: &AggregatePartitionOwnerReferences,
        proposal: &AggregatePartitionProposal,
    ) -> Result<(Self, AggregatePartitionRecord), AggregatePartitionStageError> {
        if proposal.definition().is_none() {
            return Err(AggregatePartitionStageError::DefinitionRequired);
        }
        let source_owner_reference = references.source_owner_reference();
        let first_owner_reference = references.first_owner_reference();
        let second_owner_reference = references.second_owner_reference();
        let source_index = self.owners.iter().position(|owner| owner.owner_reference == source_owner_reference)
            .ok_or(AggregatePartitionStageError::SourceOwnerNotFound)?;
        if self.owners.iter().any(|owner| owner.owner_reference == first_owner_reference
            || owner.owner_reference == second_owner_reference)
        {
            return Err(AggregatePartitionStageError::DestinationOwnerAlreadyExists);
        }
        if self.owners[source_index].pool != *proposal.source() {
            return Err(AggregatePartitionStageError::SourceSnapshotMismatch);
        }
        let first_pool = BoundedAggregatePool::from_partitioned_parts(
            proposal.first.total(),
            proposal.first.unresolved_remainder(),
            proposal.first.characterization(),
            proposal.first.joint_composition().clone(),
            proposal.first.evidence().clone(),
            proposal.first.information().clone(),
            proposal.source.identified_constituent_count(),
            Arc::clone(&proposal.first.lineage),
            BoundedAggregatePartitionSide::First,
        );
        let second_pool = BoundedAggregatePool::from_partitioned_parts(
            proposal.second.total(),
            proposal.second.unresolved_remainder(),
            proposal.second.characterization(),
            proposal.second.joint_composition().clone(),
            proposal.second.evidence().clone(),
            proposal.second.information().clone(),
            proposal.source.identified_constituent_count(),
            Arc::clone(&proposal.second.lineage),
            BoundedAggregatePartitionSide::Second,
        );
        let record = AggregatePartitionRecord::new(
            source_owner_reference,
            first_owner_reference,
            second_owner_reference,
            references.state_change_reference(),
            references.conservation_reference(),
            proposal,
        )?;
        let mut owners = self.owners.clone();
        owners.remove(source_index);
        owners.push(AggregatePoolOwner::new(first_owner_reference, first_pool)?);
        owners.push(AggregatePoolOwner::new(second_owner_reference, second_pool)?);
        Ok((Self { owners }, record))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregatePartitionStageError {
    InvalidOwnerReference,
    DuplicateOwnerReference,
    DefinitionRequired,
    SourceOwnerNotFound,
    DestinationOwnerAlreadyExists,
    SourceSnapshotMismatch,
    StaleStateBasis,
    TransactionRecordMismatch,
    Transaction(crate::transaction::TransactionError),
}

impl From<crate::transaction::TransactionError> for AggregatePartitionStageError {
    fn from(value: crate::transaction::TransactionError) -> Self { Self::Transaction(value) }
}

/// Revision-pinned candidate containing both destination owners and the exact
/// transaction evidence that must accompany publication.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregatePartitionCandidate {
    expected_basis: SnapshotId,
    owners: AggregatePoolOwnerRegistry,
    record: AggregatePartitionRecord,
}

impl AggregatePartitionCandidate {
    pub fn owners(&self) -> &AggregatePoolOwnerRegistry { &self.owners }
    pub fn record(&self) -> &AggregatePartitionRecord { &self.record }
    pub fn expected_basis(&self) -> &SnapshotId { &self.expected_basis }
}

impl VersionedState<AggregatePoolOwnerRegistry> {
    pub fn stage_aggregate_partition(
        &self,
        expected_basis: &SnapshotId,
        references: &AggregatePartitionOwnerReferences,
        proposal: &AggregatePartitionProposal,
    ) -> Result<AggregatePartitionCandidate, AggregatePartitionStageError> {
        if expected_basis != self.revision() {
            return Err(AggregatePartitionStageError::StaleStateBasis);
        }
        let (owners, record) = self.value().stage_partition(references, proposal)?;
        Ok(AggregatePartitionCandidate {
            expected_basis: expected_basis.clone(),
            owners,
            record,
        })
    }

    pub fn commit_aggregate_partition_candidate(
        &mut self,
        expected_basis: &SnapshotId,
        resulting_revision: SnapshotId,
        candidate: AggregatePartitionCandidate,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<(), AtomicCommitError> {
        if candidate.expected_basis != *expected_basis {
            return Err(AtomicCommitError::StaleStateBasis);
        }
        if !transaction.matches_aggregate_partition(&candidate.record) {
            return Err(AtomicCommitError::AggregatePartitionEvidenceMismatch);
        }
        self.commit_aggregate_partition(
            expected_basis,
            resulting_revision,
            candidate.owners,
            request,
            execution,
            transaction,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantity::{AmountOfSubstanceMol, MassKg, MaterialQuantity};

    fn interval(minimum: MaterialQuantity, maximum: MaterialQuantity) -> MaterialQuantityInterval {
        MaterialQuantityInterval::new(minimum, maximum).unwrap()
    }

    fn bounded_aggregate_fixture() -> BoundedAggregatePool {
        use crate::{
            identity::{CatalogVersionId, MaterialDefinitionId},
            material::{MaterialCatalog, MaterialDefinition},
            quantity::MassKg,
            resolution::{
                AdaptiveMaterialPool, AdaptiveResolutionPolicy, BoundedComposition,
                BoundedConstituentFraction, BoundedMassFraction, BoundedMixedResolutionPool,
                CompositionEvidence, ResolutionLevel,
            },
        };
        let a = MaterialDefinitionId::new("test.partition.a").unwrap();
        let b = MaterialDefinitionId::new("test.partition.b").unwrap();
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("test.partition.catalog").unwrap(),
            vec![
                MaterialDefinition::new(a.clone(), 1, "A").unwrap(),
                MaterialDefinition::new(b.clone(), 1, "B").unwrap(),
            ],
            vec![],
        ).unwrap();
        let composition = BoundedComposition::new(
            CompositionCharacterization::Partial,
            vec![
                BoundedConstituentFraction::new(
                    a, 1, BoundedMassFraction::new(0.2, 0.4).unwrap(),
                ).unwrap(),
                BoundedConstituentFraction::new(
                    b, 1, BoundedMassFraction::new(0.3, 0.5).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        let pool = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(10.0).unwrap()),
            None,
        ).unwrap();
        let policy = AdaptiveResolutionPolicy::new(
            1, ResolutionLevel::AggregatePool, ResolutionLevel::AggregatePool,
            ResolutionLevel::DetailedChemicalSpecies, true, true,
        ).unwrap();
        let refined = pool.propose_bounded_mass_refinement(
            policy,
            &composition,
            CompositionEvidence::new("test:partition-source", "aggregate partition fixture").unwrap(),
            &catalog,
        ).unwrap();
        BoundedMixedResolutionPool::from_refinement_proposal(refined).unwrap().coarsen_to_aggregate()
    }

    fn partition_definition() -> AggregatePartitionDefinition {
        use crate::identity::{ProfileId, TransformationDefinitionId};
        AggregatePartitionDefinition::new(
            TransformationDefinitionId::new("transform:aggregate-partition").unwrap(),
            "v1",
            ProfileId::new("profile:aggregate-test").unwrap(),
        ).unwrap()
    }

    fn partition_request() -> OperationRequest {
        use crate::identity::{OperationRequestId, TransformationDefinitionId};
        use crate::request::OperationRequestOrigin;
        OperationRequest::new(
            OperationRequestId::new("request:partition").unwrap(),
            TransformationDefinitionId::new("transform:aggregate-partition").unwrap(),
            "v1",
            OperationRequestOrigin::External { context: "aggregate-partition-test".to_owned() },
            vec!["inventory:source".to_owned()],
            vec!["inventory:first".to_owned(), "inventory:second".to_owned()],
        ).unwrap()
    }

    fn partition_transaction(
        request: &OperationRequest,
        execution: &OperationExecution,
        basis: &SnapshotId,
        result: &SnapshotId,
        record: AggregatePartitionRecord,
        state_change_reference: &str,
    ) -> Transaction {
        use crate::identity::TransactionId;
        use crate::transaction::{
            CommitScopeDomain, CommitScopeReference, StateChangeDomain, StateChangeReference,
        };
        Transaction::new(
            TransactionId::new("transaction:partition").unwrap(),
            request,
            execution,
            vec![
                CommitScopeReference::new(CommitScopeDomain::Inventory, record.source_owner_reference()).unwrap(),
                CommitScopeReference::new(CommitScopeDomain::Inventory, record.first_owner_reference()).unwrap(),
                CommitScopeReference::new(CommitScopeDomain::Inventory, record.second_owner_reference()).unwrap(),
            ],
            basis.as_str(),
            vec![StateChangeReference::new(StateChangeDomain::MaterialInventory, state_change_reference).unwrap()],
            vec![record.conservation_reference().to_owned()],
            result.as_str(),
            "evidence:aggregate-partition",
            "order:aggregate-partition",
        ).unwrap().with_aggregate_partition(record)
    }

    #[test]
    fn versioned_owner_candidate_commits_both_partition_destinations_once() {
        use crate::identity::OperationExecutionId;
        let source = bounded_aggregate_fixture();
        let proposal = AggregatePartitionProposal::for_definition(
            &source, AggregatePartitionId::new("partition:atomic-01").unwrap(), 0.25, partition_definition(),
        ).unwrap();
        let owners = AggregatePoolOwnerRegistry::new(vec![
            AggregatePoolOwner::new("inventory:source", source).unwrap(),
        ]).unwrap();
        let basis = SnapshotId::new("state:partition-before").unwrap();
        let resulting = SnapshotId::new("state:partition-after").unwrap();
        let mut versioned = VersionedState::new(basis.clone(), owners);
        let references = AggregatePartitionOwnerReferences::new(
            "inventory:source", "inventory:first", "inventory:second",
            "change:partition", "conservation:partition",
        ).unwrap();
        let candidate = versioned.stage_aggregate_partition(&basis, &references, &proposal).unwrap();
        assert!(candidate.owners().owner("inventory:source").is_none());
        assert!(candidate.owners().owner("inventory:first").is_some());
        assert!(candidate.owners().owner("inventory:second").is_some());

        let mut request = partition_request();
        let mut execution = OperationExecution::new(
            OperationExecutionId::new("execution:partition").unwrap(),
            request.id().clone(),
            None,
            basis.as_str(),
        ).unwrap();
        let transaction = partition_transaction(
            &request, &execution, &basis, &resulting, candidate.record().clone(),
            "change:partition",
        );
        versioned.commit_aggregate_partition_candidate(
            &basis, resulting.clone(), candidate, &mut request, &mut execution, transaction,
        ).unwrap();

        assert_eq!(versioned.revision(), &resulting);
        assert_eq!(versioned.transactions().transactions().len(), 1);
        let first = versioned.value().owner("inventory:first").unwrap().pool();
        let second = versioned.value().owner("inventory:second").unwrap().pool();
        assert_eq!(first.total().minimum(), MaterialQuantity::Mass(MassKg::new(2.5).unwrap()));
        assert_eq!(second.total().minimum(), MaterialQuantity::Mass(MassKg::new(7.5).unwrap()));
        let MaterialQuantity::Mass(first_remainder) = first.unresolved_remainder().minimum() else { panic!("mass basis expected"); };
        let MaterialQuantity::Mass(second_remainder) = second.unresolved_remainder().minimum() else { panic!("mass basis expected"); };
        assert!((first_remainder.value() - 0.25).abs() < 1.0e-12);
        assert!((second_remainder.value() - 0.75).abs() < 1.0e-12);
        assert_eq!(first.joint_composition(), second.joint_composition());
        assert_eq!(first.evidence(), second.evidence());
        assert!(first.shares_partition_lineage_with(second));
        assert_eq!(first.partition_side(), Some(BoundedAggregatePartitionSide::First));
        assert_eq!(second.partition_side(), Some(BoundedAggregatePartitionSide::Second));
        assert_eq!(first.information().unresolved_remainder(), first.unresolved_remainder());
        assert_eq!(second.information().unresolved_remainder(), second.unresolved_remainder());
    }

    #[test]
    fn aggregate_partition_transaction_mismatch_rolls_back_every_owner_and_record() {
        use crate::identity::OperationExecutionId;
        let source = bounded_aggregate_fixture();
        let proposal = AggregatePartitionProposal::for_definition(
            &source, AggregatePartitionId::new("partition:atomic-02").unwrap(), 0.5, partition_definition(),
        ).unwrap();
        let owners = AggregatePoolOwnerRegistry::new(vec![
            AggregatePoolOwner::new("inventory:source", source).unwrap(),
        ]).unwrap();
        let basis = SnapshotId::new("state:partition-rollback-before").unwrap();
        let resulting = SnapshotId::new("state:partition-rollback-after").unwrap();
        let mut versioned = VersionedState::new(basis.clone(), owners.clone());
        let references = AggregatePartitionOwnerReferences::new(
            "inventory:source", "inventory:first", "inventory:second",
            "change:partition", "conservation:partition",
        ).unwrap();
        let candidate = versioned.stage_aggregate_partition(&basis, &references, &proposal).unwrap();
        let mut request = partition_request();
        let mut execution = OperationExecution::new(
            OperationExecutionId::new("execution:partition-rollback").unwrap(),
            request.id().clone(),
            None,
            basis.as_str(),
        ).unwrap();
        let transaction = partition_transaction(
            &request, &execution, &basis, &resulting, candidate.record().clone(),
            "change:wrong",
        );
        assert_eq!(
            versioned.commit_aggregate_partition_candidate(
                &basis, resulting, candidate, &mut request, &mut execution, transaction,
            ),
            Err(crate::transaction::AtomicCommitError::AggregatePartitionEvidenceMismatch),
        );
        assert_eq!(versioned.revision(), &basis);
        assert_eq!(versioned.value(), &owners);
        assert!(versioned.transactions().transactions().is_empty());
        assert!(request.latest_outcome().is_none());
        assert!(execution.events().is_empty());
    }

    #[test]
    fn transaction_record_retains_shared_partition_lineage_and_two_owners() {
        let source = bounded_aggregate_fixture();
        let proposal = AggregatePartitionProposal::for_definition(
            &source,
            AggregatePartitionId::new("partition:test-01").unwrap(),
            0.25,
            partition_definition(),
        ).unwrap();
        let record = crate::transaction::AggregatePartitionRecord::new(
            "inventory:source",
            "inventory:destination-a",
            "inventory:destination-b",
            "change:aggregate-partition",
            "conservation:aggregate-partition",
            &proposal,
        ).unwrap();
        assert_eq!(record.partition_id(), "partition:test-01");
        assert_eq!(record.definition_id(), "transform:aggregate-partition");
        assert_eq!(record.definition_version(), "v1");
        assert_eq!(record.profile_id(), "profile:aggregate-test");
        assert_eq!(record.source_owner_reference(), "inventory:source");
        assert_eq!(record.first_owner_reference(), "inventory:destination-a");
        assert_eq!(record.second_owner_reference(), "inventory:destination-b");
        assert_eq!(record.state_change_reference(), "change:aggregate-partition");
        assert_eq!(record.conservation_reference(), "conservation:aggregate-partition");
    }

    #[test]
    fn aggregate_partition_owner_staging_rejects_unbound_proposals() {
        let source = bounded_aggregate_fixture();
        let proposal = AggregatePartitionProposal::from_aggregate(
            &source,
            AggregatePartitionId::new("partition:unbound").unwrap(),
            0.5,
        ).unwrap();
        let owners = AggregatePoolOwnerRegistry::new(vec![
            AggregatePoolOwner::new("inventory:source", source).unwrap(),
        ]).unwrap();
        let basis = SnapshotId::new("state:unbound-before").unwrap();
        let versioned = VersionedState::new(basis.clone(), owners);
        let references = AggregatePartitionOwnerReferences::new(
            "inventory:source", "inventory:first", "inventory:second",
            "change:partition", "conservation:partition",
        ).unwrap();
        assert_eq!(
            versioned.stage_aggregate_partition(&basis, &references, &proposal),
            Err(AggregatePartitionStageError::DefinitionRequired),
        );
    }

    #[test]
    fn transaction_record_rejects_duplicate_destination_owner() {
        let source = bounded_aggregate_fixture();
        let proposal = AggregatePartitionProposal::for_definition(
            &source,
            AggregatePartitionId::new("partition:test-02").unwrap(),
            0.5,
            partition_definition(),
        ).unwrap();
        assert_eq!(
            crate::transaction::AggregatePartitionRecord::new(
                "inventory:source",
                "inventory:same",
                "inventory:same",
                "change:aggregate-partition",
                "conservation:aggregate-partition",
                &proposal,
            ),
            Err(crate::transaction::TransactionError::InvalidAggregatePartitionRecord),
        );
    }

    #[test]
    fn complementary_fractions_reconstruct_both_mass_interval_endpoints() {
        let source = interval(
            MaterialQuantity::Mass(MassKg::new(10.0).unwrap()),
            MaterialQuantity::Mass(MassKg::new(20.0).unwrap()),
        );
        let first = scale_interval(source, 0.3).unwrap();
        let second = scale_interval(source, 0.7).unwrap();

        assert_eq!(
            first.minimum().checked_add(second.minimum()).unwrap(),
            source.minimum()
        );
        assert_eq!(
            first.maximum().checked_add(second.maximum()).unwrap(),
            source.maximum()
        );
    }

    #[test]
    fn complementary_fractions_reconstruct_amount_interval_endpoints() {
        let source = interval(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(8.0).unwrap()),
        );
        let first = scale_interval(source, 0.25).unwrap();
        let second = scale_interval(source, 0.75).unwrap();

        assert_eq!(
            first.minimum().checked_add(second.minimum()).unwrap(),
            source.minimum()
        );
        assert_eq!(
            first.maximum().checked_add(second.maximum()).unwrap(),
            source.maximum()
        );
    }

    #[test]
    fn discrete_count_partition_rejects_fractional_allocations() {
        let source = interval(MaterialQuantity::Count(3), MaterialQuantity::Count(9));
        assert!(matches!(
            scale_interval(source, 0.5),
            Err(AggregatePartitionError::Quantity(QuantityError::InvalidFraction))
        ));
    }

    #[test]
    fn discrete_count_partition_accepts_exact_integral_allocations() {
        let source = interval(MaterialQuantity::Count(4), MaterialQuantity::Count(12));
        let first = scale_interval(source, 0.25).unwrap();
        let second = scale_interval(source, 0.75).unwrap();

        assert_eq!(first.minimum(), MaterialQuantity::Count(1));
        assert_eq!(first.maximum(), MaterialQuantity::Count(3));
        assert_eq!(second.minimum(), MaterialQuantity::Count(3));
        assert_eq!(second.maximum(), MaterialQuantity::Count(9));
    }

    #[test]
    fn invalid_partition_fractions_are_rejected() {
        assert_eq!(
            validate_fraction(0.0),
            Err(AggregatePartitionError::InvalidFraction)
        );
        assert_eq!(
            validate_fraction(1.0),
            Err(AggregatePartitionError::InvalidFraction)
        );
        assert_eq!(
            validate_fraction(f64::NAN),
            Err(AggregatePartitionError::InvalidFraction)
        );
    }

    fn validate_fraction(value: f64) -> Result<(), AggregatePartitionError> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value)
            || value == 0.0 || value == 1.0
        {
            return Err(AggregatePartitionError::InvalidFraction);
        }
        Ok(())
    }
}
