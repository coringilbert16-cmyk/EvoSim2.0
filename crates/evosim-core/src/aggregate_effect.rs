//! Conservative aggregate-native partition proposals.
//!
//! This module deliberately stops before runtime mutation. It proves a
//! composition-preserving split of an aggregate pool using one shared
//! dimensionless fraction for the total and unresolved remainder. Both
//! destinations retain the same joint composition constraints, evidence,
//! information history, and source-linked lineage. No constituent identity is
//! inferred and no marginal composition bound becomes independently spendable.
//!
//! The definition-bound proposal can emit typed transaction evidence, but it
//! does not validate profile-catalog membership, stage owner state, publish a
//! transaction, or create material disposition/energy ledgers.

use std::sync::Arc;

use crate::{
    identity::{InvalidId, ProfileId, TransformationDefinitionId},
    material::CompositionCharacterization,
    quantity::{MaterialQuantityInterval, QuantityError},
    resolution::{BoundedAggregatePool, BoundedComposition, CompositionEvidence, ResolutionInformationRecord},
    transaction::{AggregatePartitionRecord, TransactionError},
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
#[derive(Debug, Clone, PartialEq)]
pub struct AggregatePartitionLineage {
    partition_id: AggregatePartitionId,
    source_total: MaterialQuantityInterval,
    source_unresolved_remainder: MaterialQuantityInterval,
    first_fraction: f64,
    second_fraction: f64,
}

impl AggregatePartitionLineage {
    pub fn partition_id(&self) -> &AggregatePartitionId { &self.partition_id }
    pub const fn source_total(&self) -> MaterialQuantityInterval { self.source_total }
    pub const fn source_unresolved_remainder(&self) -> MaterialQuantityInterval {
        self.source_unresolved_remainder
    }
    pub const fn first_fraction(&self) -> f64 { self.first_fraction }
    pub const fn second_fraction(&self) -> f64 { self.second_fraction }
}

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
    first: AggregatePartitionDestination,
    second: AggregatePartitionDestination,
    operation: Option<AggregatePartitionOperation>,
}

/// Versioned, profile-scoped provenance for one aggregate-native partition.
/// This identity tuple is not proof that the profile catalog authorizes the
/// operation; catalog validation remains a runtime coordinator responsibility.
/// Owner references are explicit and must be pairwise distinct.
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

/// Concrete owner routing attached to a definition-owned partition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregatePartitionOperation {
    definition: AggregatePartitionDefinition,
    source_owner_ref: String,
    first_destination_owner_ref: String,
    second_destination_owner_ref: String,
}

impl AggregatePartitionOperation {
    pub fn definition(&self) -> &AggregatePartitionDefinition { &self.definition }
    pub fn source_owner_ref(&self) -> &str { &self.source_owner_ref }
    pub fn first_destination_owner_ref(&self) -> &str { &self.first_destination_owner_ref }
    pub fn second_destination_owner_ref(&self) -> &str { &self.second_destination_owner_ref }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregatePartitionError {
    InvalidFraction,
    InvalidDefinitionVersion,
    InvalidOwnerReference,
    DuplicateOwnerReference,
    OperationDefinitionRequired,
    Transaction(TransactionError),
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

        let lineage = Arc::new(AggregatePartitionLineage {
            partition_id,
            source_total,
            source_unresolved_remainder: source_remainder,
            first_fraction,
            second_fraction,
        });

        let make_destination = |side, total, unresolved_remainder| {
            AggregatePartitionDestination {
                side,
                total,
                unresolved_remainder,
                characterization: source.characterization(),
                joint_composition: source.joint_composition().clone(),
                evidence: source.evidence().clone(),
                information: source.information().clone(),
                lineage: Arc::clone(&lineage),
            }
        };

        Ok(Self {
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
            operation: None,
        })
    }

    /// Create a partition bound to an immutable profile-scoped definition and
    /// explicit source/two-destination owners. No owner is inferred from the
    /// composition or from another effect.
    pub fn for_definition(
        source: &BoundedAggregatePool,
        partition_id: AggregatePartitionId,
        first_fraction: f64,
        definition: AggregatePartitionDefinition,
        source_owner_ref: impl Into<String>,
        first_destination_owner_ref: impl Into<String>,
        second_destination_owner_ref: impl Into<String>,
    ) -> Result<Self, AggregatePartitionError> {
        let source_owner_ref = source_owner_ref.into();
        let first_destination_owner_ref = first_destination_owner_ref.into();
        let second_destination_owner_ref = second_destination_owner_ref.into();
        validate_owner_references(
            &source_owner_ref,
            &first_destination_owner_ref,
            &second_destination_owner_ref,
        )?;
        let mut proposal = Self::from_aggregate(source, partition_id, first_fraction)?;
        proposal.operation = Some(AggregatePartitionOperation {
            definition,
            source_owner_ref,
            first_destination_owner_ref,
            second_destination_owner_ref,
        });
        Ok(proposal)
    }

    pub fn operation(&self) -> Option<&AggregatePartitionOperation> { self.operation.as_ref() }

    /// Convert the definition-bound proposal into typed transaction evidence.
    /// Unbound mathematical proposals cannot be attached to an authoritative
    /// transaction because their owner routing is absent.
    pub fn transaction_record(&self) -> Result<AggregatePartitionRecord, AggregatePartitionError> {
        let operation = self.operation.as_ref()
            .ok_or(AggregatePartitionError::OperationDefinitionRequired)?;
        AggregatePartitionRecord::new(
            self.first.lineage.partition_id.as_str(),
            operation.definition().definition_id().as_str(),
            operation.definition().definition_version(),
            operation.definition().profile_id().as_str(),
            operation.source_owner_ref(),
            operation.first_destination_owner_ref(),
            operation.second_destination_owner_ref(),
            self.first.lineage.source_total,
            self.first.total,
            self.second.total,
            self.first.lineage.source_unresolved_remainder,
            self.first.unresolved_remainder,
            self.second.unresolved_remainder,
            self.first.lineage.first_fraction,
            self.first.lineage.second_fraction,
        ).map_err(AggregatePartitionError::Transaction)
    }

    pub fn first(&self) -> &AggregatePartitionDestination { &self.first }
    pub fn second(&self) -> &AggregatePartitionDestination { &self.second }
    pub fn shares_lineage(&self) -> bool { self.first.shares_lineage_with(&self.second) }
}

fn validate_owner_references(
    source: &str,
    first: &str,
    second: &str,
) -> Result<(), AggregatePartitionError> {
    if source.trim().is_empty() || first.trim().is_empty() || second.trim().is_empty() {
        return Err(AggregatePartitionError::InvalidOwnerReference);
    }
    if source == first || source == second || first == second {
        return Err(AggregatePartitionError::DuplicateOwnerReference);
    }
    Ok(())
}

fn scale_interval(
    interval: MaterialQuantityInterval,
    fraction: f64,
) -> Result<MaterialQuantityInterval, AggregatePartitionError> {
    Ok(interval.checked_scale_fraction_interval(fraction, fraction)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantity::{AmountOfSubstanceMol, MassKg, MaterialQuantity};

    fn interval(minimum: MaterialQuantity, maximum: MaterialQuantity) -> MaterialQuantityInterval {
        MaterialQuantityInterval::new(minimum, maximum).unwrap()
    }

    #[test]
    fn definition_requires_a_nonblank_version_and_retains_profile_scope() {
        let id = TransformationDefinitionId::new("transform:partition").unwrap();
        let profile = ProfileId::new("profile:general").unwrap();
        assert_eq!(
            AggregatePartitionDefinition::new(id.clone(), "  ", profile.clone()),
            Err(AggregatePartitionError::InvalidDefinitionVersion),
        );
        let definition = AggregatePartitionDefinition::new(id.clone(), "v3", profile.clone()).unwrap();
        assert_eq!(definition.definition_id(), &id);
        assert_eq!(definition.definition_version(), "v3");
        assert_eq!(definition.profile_id(), &profile);
    }

    #[test]
    fn partition_owner_routing_requires_three_distinct_nonblank_owners() {
        assert_eq!(
            validate_owner_references("", "destination:a", "destination:b"),
            Err(AggregatePartitionError::InvalidOwnerReference),
        );
        assert_eq!(
            validate_owner_references("source", "source", "destination:b"),
            Err(AggregatePartitionError::DuplicateOwnerReference),
        );
        assert_eq!(
            validate_owner_references("source", "destination:a", "destination:a"),
            Err(AggregatePartitionError::DuplicateOwnerReference),
        );
        assert_eq!(
            validate_owner_references("source", "destination:a", "destination:b"),
            Ok(()),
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
