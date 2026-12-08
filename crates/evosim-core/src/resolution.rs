//! Adaptive, mixed-resolution material representation.
//!
//! Resolution is selected by run/state/process policy, not by organism type.
//! This first vertical slice deliberately handles conservative mass-basis
//! refinement from evidence-backed heterogeneous compositions. It does not
//! infer missing constituents, convert mass to moles, or mutate runtime state.
//! Traceability: docs/ADAPTIVE-RESOLUTION-FOUNDATION-PLAN.md (ARF-1/ARF-2).

use crate::{
    aggregate_feasible_set::ExactDerivedAggregateComposition,
    material::{
        CompositionCharacterization, HeterogeneousComposition, MaterialCatalog,
        MaterialCatalogError, MaterialConstituentFraction, MaterialDefinitionError,
        MaterialInventoryEntry, MaterialMassFraction,
    },
    quantity::{MassKg, MaterialQuantity, MaterialQuantityBasis, MaterialQuantityInterval, QuantityError},
};
use std::{collections::HashSet, sync::Arc};

/// Extensible representation granularity, ordered from coarse to fine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ResolutionLevel {
    AggregatePool,
    FunctionalSubpool,
    IdentifiedMaterial,
    DetailedChemicalSpecies,
}

/// Run-level defaults and bounds. A state or process may request a finer level
/// only within these limits. The policy is independent of organism identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdaptiveResolutionPolicy {
    schema_version: u32,
    minimum_level: ResolutionLevel,
    default_level: ResolutionLevel,
    maximum_level: ResolutionLevel,
    refinement_enabled: bool,
    coarsening_enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolutionPolicyError {
    ZeroSchemaVersion,
    DefaultExceedsMaximum,
    MinimumExceedsDefault,
    OverrideWidensParent,
}

impl AdaptiveResolutionPolicy {
    pub fn new(
        schema_version: u32,
        minimum_level: ResolutionLevel,
        default_level: ResolutionLevel,
        maximum_level: ResolutionLevel,
        refinement_enabled: bool,
        coarsening_enabled: bool,
    ) -> Result<Self, ResolutionPolicyError> {
        if schema_version == 0 {
            return Err(ResolutionPolicyError::ZeroSchemaVersion);
        }
        if minimum_level > default_level {
            return Err(ResolutionPolicyError::MinimumExceedsDefault);
        }
        if default_level > maximum_level {
            return Err(ResolutionPolicyError::DefaultExceedsMaximum);
        }
        Ok(Self {
            schema_version,
            minimum_level,
            default_level,
            maximum_level,
            refinement_enabled,
            coarsening_enabled,
        })
    }

    pub const fn schema_version(self) -> u32 { self.schema_version }
    pub const fn minimum_level(self) -> ResolutionLevel { self.minimum_level }
    pub const fn default_level(self) -> ResolutionLevel { self.default_level }
    pub const fn maximum_level(self) -> ResolutionLevel { self.maximum_level }
    pub const fn refinement_enabled(self) -> bool { self.refinement_enabled }
    pub const fn coarsening_enabled(self) -> bool { self.coarsening_enabled }

    pub fn permits_level(self, level: ResolutionLevel) -> bool {
        level >= self.minimum_level && level <= self.maximum_level
    }

    pub fn permits_refinement_from(self, current: ResolutionLevel, target: ResolutionLevel) -> bool {
        self.refinement_enabled
            && self.permits_level(current)
            && target > current
            && target <= self.maximum_level
    }

    pub fn permits_coarsening_from(self, current: ResolutionLevel, target: ResolutionLevel) -> bool {
        self.coarsening_enabled
            && self.permits_level(current)
            && target < current
            && target >= self.minimum_level
    }
}

/// Optional state- or process-scoped changes to an inherited run policy.
/// Overrides may narrow the run's allowed resolution envelope, never widen it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AdaptiveResolutionPolicyOverride {
    minimum_level: Option<ResolutionLevel>,
    default_level: Option<ResolutionLevel>,
    maximum_level: Option<ResolutionLevel>,
    refinement_enabled: Option<bool>,
    coarsening_enabled: Option<bool>,
}

impl AdaptiveResolutionPolicyOverride {
    pub const fn new() -> Self {
        Self {
            minimum_level: None,
            default_level: None,
            maximum_level: None,
            refinement_enabled: None,
            coarsening_enabled: None,
        }
    }

    pub const fn with_minimum_level(mut self, level: ResolutionLevel) -> Self {
        self.minimum_level = Some(level);
        self
    }

    pub const fn with_default_level(mut self, level: ResolutionLevel) -> Self {
        self.default_level = Some(level);
        self
    }

    pub const fn with_maximum_level(mut self, level: ResolutionLevel) -> Self {
        self.maximum_level = Some(level);
        self
    }

    pub const fn with_refinement_enabled(mut self, enabled: bool) -> Self {
        self.refinement_enabled = Some(enabled);
        self
    }

    pub const fn with_coarsening_enabled(mut self, enabled: bool) -> Self {
        self.coarsening_enabled = Some(enabled);
        self
    }

    /// Resolve this override over an inherited policy. A child scope cannot
    /// re-enable a disabled transition or escape the parent's level bounds.
    pub fn apply_to(
        self,
        inherited: AdaptiveResolutionPolicy,
    ) -> Result<AdaptiveResolutionPolicy, ResolutionPolicyError> {
        let minimum = self.minimum_level.unwrap_or(inherited.minimum_level);
        let maximum = self.maximum_level.unwrap_or(inherited.maximum_level);
        let refinement = self.refinement_enabled.unwrap_or(inherited.refinement_enabled);
        let coarsening = self.coarsening_enabled.unwrap_or(inherited.coarsening_enabled);

        if minimum < inherited.minimum_level || maximum > inherited.maximum_level
            || (refinement && !inherited.refinement_enabled)
            || (coarsening && !inherited.coarsening_enabled)
        {
            return Err(ResolutionPolicyError::OverrideWidensParent);
        }

        AdaptiveResolutionPolicy::new(
            inherited.schema_version,
            minimum,
            self.default_level.unwrap_or(inherited.default_level),
            maximum,
            refinement,
            coarsening,
        )
    }
}

/// Provenance for a characterized composition. Fractions without a source and
/// context are not sufficient evidence for an adaptive refinement operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompositionEvidence {
    source_reference: String,
    context: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompositionEvidenceError {
    EmptySourceReference,
    EmptyContext,
}

impl CompositionEvidence {
    pub fn new(
        source_reference: impl Into<String>,
        context: impl Into<String>,
    ) -> Result<Self, CompositionEvidenceError> {
        let source_reference = source_reference.into();
        let context = context.into();
        if source_reference.trim().is_empty() {
            return Err(CompositionEvidenceError::EmptySourceReference);
        }
        if context.trim().is_empty() {
            return Err(CompositionEvidenceError::EmptyContext);
        }
        Ok(Self { source_reference, context })
    }

    pub fn source_reference(&self) -> &str { &self.source_reference }
    pub fn context(&self) -> &str { &self.context }
}

/// Composition and its provenance travel together. Existing composition
/// fractions are mass fractions; no other quantity basis is implied.
#[derive(Debug, Clone, PartialEq)]
pub struct EvidencedComposition {
    composition: HeterogeneousComposition,
    evidence: CompositionEvidence,
}

impl EvidencedComposition {
    pub fn new(
        composition: HeterogeneousComposition,
        evidence: CompositionEvidence,
    ) -> Self {
        Self { composition, evidence }
    }

    pub fn composition(&self) -> &HeterogeneousComposition { &self.composition }
    pub fn evidence(&self) -> &CompositionEvidence { &self.evidence }
}

/// Evidence-backed basis-explicit composition. Its basis must match the
/// aggregate pool's absolute total quantity.
#[derive(Debug, Clone, PartialEq)]
pub struct EvidencedQuantityComposition {
    composition: BoundedQuantityComposition,
    evidence: CompositionEvidence,
}

impl EvidencedQuantityComposition {
    pub fn new(
        composition: BoundedQuantityComposition,
        evidence: CompositionEvidence,
    ) -> Self {
        Self { composition, evidence }
    }

    pub fn composition(&self) -> &BoundedQuantityComposition { &self.composition }
    pub fn evidence(&self) -> &CompositionEvidence { &self.evidence }
}

/// A bounded, dimensionless mass-fraction interval for one constituent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundedMassFraction {
    minimum: f64,
    maximum: f64,
}

impl BoundedMassFraction {
    pub fn new(minimum: f64, maximum: f64) -> Result<Self, BoundedCompositionError> {
        if !minimum.is_finite() || !maximum.is_finite()
            || minimum < 0.0 || maximum > 1.0 || minimum > maximum
        {
            return Err(BoundedCompositionError::InvalidFractionBounds);
        }
        Ok(Self { minimum, maximum })
    }
    pub const fn minimum(self) -> f64 { self.minimum }
    pub const fn maximum(self) -> f64 { self.maximum }
}

/// Exact material identity plus a bounded mass fraction.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundedConstituentFraction {
    material_id: crate::identity::MaterialDefinitionId,
    material_version: u32,
    fraction: BoundedMassFraction,
}

impl BoundedConstituentFraction {
    pub fn new(
        material_id: crate::identity::MaterialDefinitionId,
        material_version: u32,
        fraction: BoundedMassFraction,
    ) -> Result<Self, BoundedCompositionError> {
        if material_version == 0 { return Err(BoundedCompositionError::ZeroMaterialVersion); }
        Ok(Self { material_id, material_version, fraction })
    }
    pub fn material_id(&self) -> &crate::identity::MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn fraction(&self) -> BoundedMassFraction { self.fraction }
}

/// Jointly feasible mass-fraction intervals. Unlike independent interval
/// arithmetic, construction checks whether all constituent bounds can coexist
/// on the composition simplex. For complete compositions, the feasible set
/// must admit a sum of exactly one. Partial compositions retain an explicit
/// unknown remainder, whose bounds are derived from the joint constraints.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundedComposition {
    characterization: CompositionCharacterization,
    constituents: Vec<BoundedConstituentFraction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundedCompositionError {
    EmptyComposition,
    InvalidFractionBounds,
    ZeroMaterialVersion,
    DuplicateMaterialVersion,
    InfeasibleCompleteComposition,
    InfeasiblePartialComposition,
}

impl BoundedComposition {
    pub fn new(
        characterization: CompositionCharacterization,
        constituents: Vec<BoundedConstituentFraction>,
    ) -> Result<Self, BoundedCompositionError> {
        if constituents.is_empty() { return Err(BoundedCompositionError::EmptyComposition); }
        let mut seen = HashSet::with_capacity(constituents.len());
        let lower: f64 = constituents.iter().map(|c| c.fraction.minimum()).sum();
        let upper: f64 = constituents.iter().map(|c| c.fraction.maximum()).sum();
        if constituents.iter().any(|c| !seen.insert((c.material_id.clone(), c.material_version))) {
            return Err(BoundedCompositionError::DuplicateMaterialVersion);
        }
        if !lower.is_finite() || !upper.is_finite() || lower > 1.0 + 1e-9 {
            return Err(BoundedCompositionError::InfeasiblePartialComposition);
        }
        match characterization {
            CompositionCharacterization::Complete if upper < 1.0 - 1e-9 =>
                return Err(BoundedCompositionError::InfeasibleCompleteComposition),
            CompositionCharacterization::Partial if lower > 1.0 + 1e-9 =>
                return Err(BoundedCompositionError::InfeasiblePartialComposition),
            _ => {}
        }
        Ok(Self { characterization, constituents })
    }
    pub const fn characterization(&self) -> CompositionCharacterization { self.characterization }
    pub fn constituents(&self) -> &[BoundedConstituentFraction] { &self.constituents }

    /// Fraction bounds for the unidentified remainder. Bounds are coupled to
    /// the constituent simplex: [max(0, 1-sum(maxima)), 1-sum(minima)].
    pub fn unresolved_remainder_fraction(&self) -> Result<BoundedMassFraction, BoundedCompositionError> {
        if self.characterization == CompositionCharacterization::Complete {
            return Ok(BoundedMassFraction { minimum: 0.0, maximum: 0.0 });
        }
        let lower: f64 = self.constituents.iter().map(|c| c.fraction.minimum()).sum();
        let upper: f64 = self.constituents.iter().map(|c| c.fraction.maximum()).sum();
        BoundedMassFraction::new((1.0 - upper).max(0.0), (1.0 - lower).max(0.0))
    }
}

/// A dimensionless constituent fraction whose conserved basis is explicit.
/// The fraction is relative to amount, mass, or count; no cross-basis
/// conversion is implied by this representation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundedQuantityFraction {
    minimum: f64,
    maximum: f64,
}

impl BoundedQuantityFraction {
    pub fn new(minimum: f64, maximum: f64) -> Result<Self, BoundedCompositionError> {
        if !minimum.is_finite() || !maximum.is_finite()
            || minimum < 0.0 || maximum > 1.0 || minimum > maximum
        {
            return Err(BoundedCompositionError::InvalidFractionBounds);
        }
        Ok(Self { minimum, maximum })
    }

    pub const fn minimum(self) -> f64 { self.minimum }
    pub const fn maximum(self) -> f64 { self.maximum }
}

/// Exact material identity plus a fraction on one declared quantity basis.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundedQuantityConstituentFraction {
    material_id: crate::identity::MaterialDefinitionId,
    material_version: u32,
    fraction: BoundedQuantityFraction,
}

impl BoundedQuantityConstituentFraction {
    pub fn new(
        material_id: crate::identity::MaterialDefinitionId,
        material_version: u32,
        fraction: BoundedQuantityFraction,
    ) -> Result<Self, BoundedCompositionError> {
        if material_version == 0 { return Err(BoundedCompositionError::ZeroMaterialVersion); }
        Ok(Self { material_id, material_version, fraction })
    }

    pub fn material_id(&self) -> &crate::identity::MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn fraction(&self) -> BoundedQuantityFraction { self.fraction }
}

/// Jointly feasible composition fractions on an explicit conserved quantity
/// basis. This is a representation contract only: refinement and conversion
/// require basis-specific conservation proofs and are not inferred here.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundedQuantityComposition {
    basis: MaterialQuantityBasis,
    characterization: CompositionCharacterization,
    constituents: Vec<BoundedQuantityConstituentFraction>,
}

impl BoundedQuantityComposition {
    pub fn new(
        basis: MaterialQuantityBasis,
        characterization: CompositionCharacterization,
        constituents: Vec<BoundedQuantityConstituentFraction>,
    ) -> Result<Self, BoundedCompositionError> {
        if constituents.is_empty() { return Err(BoundedCompositionError::EmptyComposition); }
        let mut seen = HashSet::with_capacity(constituents.len());
        let lower: f64 = constituents.iter().map(|c| c.fraction.minimum()).sum();
        let upper: f64 = constituents.iter().map(|c| c.fraction.maximum()).sum();
        if constituents.iter().any(|c| !seen.insert((c.material_id.clone(), c.material_version))) {
            return Err(BoundedCompositionError::DuplicateMaterialVersion);
        }
        if !lower.is_finite() || !upper.is_finite() || lower > 1.0 + 1e-9 {
            return Err(BoundedCompositionError::InfeasiblePartialComposition);
        }
        if characterization == CompositionCharacterization::Complete && upper < 1.0 - 1e-9 {
            return Err(BoundedCompositionError::InfeasibleCompleteComposition);
        }
        Ok(Self { basis, characterization, constituents })
    }

    pub const fn basis(&self) -> MaterialQuantityBasis { self.basis }
    pub const fn characterization(&self) -> CompositionCharacterization { self.characterization }
    pub fn constituents(&self) -> &[BoundedQuantityConstituentFraction] { &self.constituents }

    pub fn unresolved_remainder_fraction(&self) -> Result<BoundedQuantityFraction, BoundedCompositionError> {
        if self.characterization == CompositionCharacterization::Complete {
            return Ok(BoundedQuantityFraction { minimum: 0.0, maximum: 0.0 });
        }
        let lower: f64 = self.constituents.iter().map(|c| c.fraction.minimum()).sum();
        let upper: f64 = self.constituents.iter().map(|c| c.fraction.maximum()).sum();
        BoundedQuantityFraction::new((1.0 - upper).max(0.0), (1.0 - lower).max(0.0))
    }
}

/// A bounded constituent allocation; its interval is not an independently
/// spendable quantity because allocations share a joint composition constraint.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundedMaterialAllocation {
    material_id: crate::identity::MaterialDefinitionId,
    material_version: u32,
    quantity: MaterialQuantityInterval,
}
impl BoundedMaterialAllocation {
    pub fn material_id(&self) -> &crate::identity::MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn quantity(&self) -> MaterialQuantityInterval { self.quantity }
}

/// Explicit operational identity state after a resolution transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolutionIdentityAvailability {
    /// Exact identities and quantities are represented; operation-specific
    /// eligibility, ownership and conservation checks still apply.
    IdentifiedConstituentsAddressable,
    /// Identities are jointly bounded; individual marginal maxima are not spendable.
    JointlyBoundedConstituentsNonOperational,
    /// Identities survive only as aggregate composition evidence, not as transaction inputs.
    AggregateCompositionOnly,
}

/// What the transition did to information. This is not a probability or
/// quality score: it states which identity/uncertainty semantics survive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolutionInformationEffect {
    UnresolvedRemainderPreserved,
    JointCompositionConstraintsPreserved,
    OperationalIdentitySuppressed,
    OperationalIdentitySuppressedJointConstraintsPreserved,
}

/// Durable, dimensioned account of information retained or made unavailable
/// by a refinement/coarsening transition. The unresolved remainder is always
/// an interval, including degenerate intervals for exact proposals.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolutionInformationRecord {
    source_resolution: ResolutionLevel,
    target_resolution: ResolutionLevel,
    identified_constituent_count: usize,
    unresolved_remainder: MaterialQuantityInterval,
    characterization: CompositionCharacterization,
    identity_availability: ResolutionIdentityAvailability,
    effect: ResolutionInformationEffect,
    evidence: CompositionEvidence,
    previous: Option<Box<ResolutionInformationRecord>>,
}

impl ResolutionInformationRecord {
    #[allow(clippy::too_many_arguments)]
    fn new(
        source_resolution: ResolutionLevel,
        target_resolution: ResolutionLevel,
        identified_constituent_count: usize,
        unresolved_remainder: MaterialQuantityInterval,
        characterization: CompositionCharacterization,
        identity_availability: ResolutionIdentityAvailability,
        effect: ResolutionInformationEffect,
        evidence: CompositionEvidence,
    ) -> Self {
        Self { source_resolution, target_resolution, identified_constituent_count, unresolved_remainder, characterization, identity_availability, effect, evidence, previous: None }
    }
    pub const fn source_resolution(&self) -> ResolutionLevel { self.source_resolution }
    pub const fn target_resolution(&self) -> ResolutionLevel { self.target_resolution }
    pub const fn identified_constituent_count(&self) -> usize { self.identified_constituent_count }
    pub const fn unresolved_remainder(&self) -> MaterialQuantityInterval { self.unresolved_remainder }
    pub const fn characterization(&self) -> CompositionCharacterization { self.characterization }
    pub const fn identity_availability(&self) -> ResolutionIdentityAvailability { self.identity_availability }
    pub const fn effect(&self) -> ResolutionInformationEffect { self.effect }
    pub fn evidence(&self) -> &CompositionEvidence { &self.evidence }
    pub fn previous(&self) -> Option<&ResolutionInformationRecord> { self.previous.as_deref() }

    fn with_previous(mut self, previous: Option<ResolutionInformationRecord>) -> Self {
        self.previous = previous.map(Box::new);
        self
    }

    fn with_identified_constituent_count(&self, count: usize) -> Self {
        Self::new(
            self.source_resolution, self.target_resolution, count,
            self.unresolved_remainder, self.characterization,
            self.identity_availability, self.effect, self.evidence.clone(),
        ).with_previous(self.previous.as_deref().cloned())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundedMassRefinementProposal {
    source_total: MaterialQuantityInterval,
    allocations: Vec<BoundedMaterialAllocation>,
    unresolved_remainder: MaterialQuantityInterval,
    characterization: CompositionCharacterization,
    joint_composition: BoundedComposition,
    evidence: CompositionEvidence,
    information: ResolutionInformationRecord,
}
impl BoundedMassRefinementProposal {
    pub const fn source_total(&self) -> MaterialQuantityInterval { self.source_total }
    pub fn allocations(&self) -> &[BoundedMaterialAllocation] { &self.allocations }
    pub const fn unresolved_remainder(&self) -> MaterialQuantityInterval { self.unresolved_remainder }
    pub const fn characterization(&self) -> CompositionCharacterization { self.characterization }
    pub fn joint_composition(&self) -> &BoundedComposition { &self.joint_composition }
    pub fn evidence(&self) -> &CompositionEvidence { &self.evidence }
    pub fn information(&self) -> &ResolutionInformationRecord { &self.information }
}

/// Persistent interval-valued mixed-resolution pool state. The constituent
/// bounds remain coupled by the retained composition simplex; consumers must
/// use the shared source total and must not independently spend each upper bound.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundedMixedResolutionPool {
    source_total: MaterialQuantityInterval,
    allocations: Vec<BoundedMaterialAllocation>,
    unresolved_remainder: MaterialQuantityInterval,
    characterization: CompositionCharacterization,
    joint_composition: BoundedComposition,
    evidence: CompositionEvidence,
    information: ResolutionInformationRecord,
    partition_lineage: Option<Arc<BoundedPoolPartitionLineage>>,
    partition_side: Option<BoundedPoolPartitionSide>,
}

/// Which complementary destination a bounded partition pool represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundedPoolPartitionSide { First, Second }

/// Shared lineage carried by both materialized destination pools after a split.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundedPoolPartitionLineage {
    partition_id: String,
    source_total: MaterialQuantityInterval,
    source_unresolved_remainder: MaterialQuantityInterval,
    first_fraction_bits: u64,
    second_fraction_bits: u64,
}

impl BoundedPoolPartitionLineage {
    pub fn partition_id(&self) -> &str { &self.partition_id }
    pub const fn source_total(&self) -> MaterialQuantityInterval { self.source_total }
    pub const fn source_unresolved_remainder(&self) -> MaterialQuantityInterval { self.source_unresolved_remainder }
    pub fn first_fraction(&self) -> f64 { f64::from_bits(self.first_fraction_bits) }
    pub fn second_fraction(&self) -> f64 { f64::from_bits(self.second_fraction_bits) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundedPoolPartitionError {
    InvalidPartitionId,
    InvalidFraction,
    Quantity(QuantityError),
}

impl From<QuantityError> for BoundedPoolPartitionError {
    fn from(error: QuantityError) -> Self { Self::Quantity(error) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundedMixedPoolError {
    EmptyPool,
    UnsupportedQuantityBasis,
    InvalidCompleteRemainder,
    Quantity(QuantityError),
}

impl BoundedMixedResolutionPool {
    /// Materialize a verifier-derived exact composition as a persistent
    /// bounded pool. This path preserves the original source total, every
    /// bounded constituent fraction, the shared simplex, characterization,
    /// and unresolved remainder. It is intentionally available only for the
    /// exact derived-composition proof type, never arbitrary caller intervals.
    pub fn from_exact_derived_composition(
        derived: &ExactDerivedAggregateComposition,
    ) -> Result<Self, BoundedMixedPoolError> {
        let source_total = derived.source_total();
        if source_total.minimum().basis() != MaterialQuantityBasis::Mass
            || source_total.maximum().basis() != MaterialQuantityBasis::Mass
        {
            return Err(BoundedMixedPoolError::UnsupportedQuantityBasis);
        }

        let composition = derived.composition();
        let allocations = composition.constituents().iter().map(|constituent| {
            let fraction = constituent.fraction();
            let quantity = source_total.checked_scale_fraction_interval(
                fraction.minimum(), fraction.maximum(),
            ).map_err(BoundedMixedPoolError::Quantity)?;
            Ok(BoundedMaterialAllocation {
                material_id: constituent.material_id().clone(),
                material_version: constituent.material_version(),
                quantity,
            })
        }).collect::<Result<Vec<_>, BoundedMixedPoolError>>()?;

        let remainder_fraction = composition.unresolved_remainder_fraction()
            .map_err(|_| BoundedMixedPoolError::InvalidCompleteRemainder)?;
        let unresolved_remainder = source_total.checked_scale_fraction_interval(
            remainder_fraction.minimum(), remainder_fraction.maximum(),
        ).map_err(BoundedMixedPoolError::Quantity)?;

        let evidence = CompositionEvidence::new(
            derived.source_evidence().source_reference(),
            format!(
                "exact proof-carrying aggregate output composition; catalog {}; method {}",
                derived.proof().catalog_version().as_str(),
                derived.proof().method(),
            ),
        ).map_err(|_| BoundedMixedPoolError::InvalidCompleteRemainder)?;
        let information = ResolutionInformationRecord::new(
            ResolutionLevel::AggregatePool,
            ResolutionLevel::IdentifiedMaterial,
            allocations.len(),
            unresolved_remainder,
            composition.characterization(),
            ResolutionIdentityAvailability::JointlyBoundedConstituentsNonOperational,
            ResolutionInformationEffect::JointCompositionConstraintsPreserved,
            evidence.clone(),
        );

        Self::from_refinement_proposal(BoundedMassRefinementProposal {
            source_total,
            allocations,
            unresolved_remainder,
            characterization: composition.characterization(),
            joint_composition: composition.clone(),
            evidence,
            information,
        })
    }

    pub fn from_refinement_proposal(
        proposal: BoundedMassRefinementProposal,
    ) -> Result<Self, BoundedMixedPoolError> {
        if proposal.allocations.is_empty() {
            return Err(BoundedMixedPoolError::EmptyPool);
        }
        if proposal.source_total.minimum().basis() != MaterialQuantityBasis::Mass
            || proposal.source_total.maximum().basis() != MaterialQuantityBasis::Mass
            || proposal.unresolved_remainder.minimum().basis() != MaterialQuantityBasis::Mass
            || proposal.unresolved_remainder.maximum().basis() != MaterialQuantityBasis::Mass
        {
            return Err(BoundedMixedPoolError::UnsupportedQuantityBasis);
        }
        if proposal.characterization == CompositionCharacterization::Complete
            && (proposal.unresolved_remainder.minimum() != MaterialQuantity::Mass(
                    MassKg::new(0.0).expect("zero mass is valid"))
                || proposal.unresolved_remainder.maximum() != MaterialQuantity::Mass(
                    MassKg::new(0.0).expect("zero mass is valid")))
        {
            return Err(BoundedMixedPoolError::InvalidCompleteRemainder);
        }
        Ok(Self {
            source_total: proposal.source_total,
            allocations: proposal.allocations,
            unresolved_remainder: proposal.unresolved_remainder,
            characterization: proposal.characterization,
            joint_composition: proposal.joint_composition,
            evidence: proposal.evidence,
            information: proposal.information,
            partition_lineage: None,
            partition_side: None,
        })
    }

    pub const fn source_total(&self) -> MaterialQuantityInterval { self.source_total }
    pub fn allocations(&self) -> &[BoundedMaterialAllocation] { &self.allocations }
    pub const fn unresolved_remainder(&self) -> MaterialQuantityInterval { self.unresolved_remainder }
    pub const fn characterization(&self) -> CompositionCharacterization { self.characterization }
    pub fn joint_composition(&self) -> &BoundedComposition { &self.joint_composition }
    pub fn evidence(&self) -> &CompositionEvidence { &self.evidence }
    pub fn information(&self) -> &ResolutionInformationRecord { &self.information }

    /// Split this persistent bounded mixed pool into two destination pools.
    /// Every absolute constituent interval and the unresolved remainder use the
    /// same exact fraction/complement. Both outputs retain the same joint
    /// composition and share one Arc-backed lineage record.
    pub fn partition(
        &self,
        partition_id: impl Into<String>,
        first_fraction: f64,
    ) -> Result<(Self, Self), BoundedPoolPartitionError> {
        let partition_id = partition_id.into();
        if partition_id.trim().is_empty() {
            return Err(BoundedPoolPartitionError::InvalidPartitionId);
        }
        if !first_fraction.is_finite()
            || !(0.0..=1.0).contains(&first_fraction)
            || first_fraction == 0.0
            || first_fraction == 1.0
        {
            return Err(BoundedPoolPartitionError::InvalidFraction);
        }
        let second_fraction = 1.0 - first_fraction;
        let scale = |quantity: MaterialQuantityInterval, fraction: f64| {
            quantity.checked_scale_fraction_interval(fraction, fraction)
                .map_err(BoundedPoolPartitionError::Quantity)
        };
        let first_total = scale(self.source_total, first_fraction)?;
        let second_total = scale(self.source_total, second_fraction)?;
        let first_remainder = scale(self.unresolved_remainder, first_fraction)?;
        let second_remainder = scale(self.unresolved_remainder, second_fraction)?;
        let first_allocations = self.allocations.iter().map(|allocation| {
            Ok(BoundedMaterialAllocation {
                material_id: allocation.material_id.clone(),
                material_version: allocation.material_version,
                quantity: scale(allocation.quantity, first_fraction)?,
            })
        }).collect::<Result<Vec<_>, BoundedPoolPartitionError>>()?;
        let second_allocations = self.allocations.iter().map(|allocation| {
            Ok(BoundedMaterialAllocation {
                material_id: allocation.material_id.clone(),
                material_version: allocation.material_version,
                quantity: scale(allocation.quantity, second_fraction)?,
            })
        }).collect::<Result<Vec<_>, BoundedPoolPartitionError>>()?;
        let lineage = Arc::new(BoundedPoolPartitionLineage {
            partition_id,
            source_total: self.source_total,
            source_unresolved_remainder: self.unresolved_remainder,
            first_fraction_bits: first_fraction.to_bits(),
            second_fraction_bits: second_fraction.to_bits(),
        });
        let information_for = |remainder| {
            ResolutionInformationRecord::new(
                self.information.source_resolution(),
                self.information.target_resolution(),
                self.allocations.len(),
                remainder,
                self.characterization,
                self.information.identity_availability(),
                self.information.effect(),
                self.evidence.clone(),
            ).with_previous(Some(self.information.clone()))
        };
        let first = Self {
            source_total: first_total,
            allocations: first_allocations,
            unresolved_remainder: first_remainder,
            characterization: self.characterization,
            joint_composition: self.joint_composition.clone(),
            evidence: self.evidence.clone(),
            information: information_for(first_remainder),
            partition_lineage: Some(Arc::clone(&lineage)),
            partition_side: Some(BoundedPoolPartitionSide::First),
        };
        let second = Self {
            source_total: second_total,
            allocations: second_allocations,
            unresolved_remainder: second_remainder,
            characterization: self.characterization,
            joint_composition: self.joint_composition.clone(),
            evidence: self.evidence.clone(),
            information: information_for(second_remainder),
            partition_lineage: Some(lineage),
            partition_side: Some(BoundedPoolPartitionSide::Second),
        };
        Ok((first, second))
    }

    pub fn partition_lineage(&self) -> Option<&BoundedPoolPartitionLineage> {
        self.partition_lineage.as_deref()
    }
    pub const fn partition_side(&self) -> Option<BoundedPoolPartitionSide> { self.partition_side }
    pub fn has_complementary_partition_lineage(&self, other: &Self) -> bool {
        match (&self.partition_lineage, &other.partition_lineage, self.partition_side, other.partition_side) {
            (Some(left), Some(right), Some(left_side), Some(right_side)) =>
                Arc::ptr_eq(left, right) && left_side != right_side,
            _ => false,
        }
    }

    pub fn shares_partition_lineage_with(&self, other: &Self) -> bool {
        match (&self.partition_lineage, &other.partition_lineage) {
            (Some(first), Some(second)) => Arc::ptr_eq(first, second),
            _ => false,
        }
    }

    /// Coarsening is lossless with respect to the retained uncertainty model:
    /// it returns the same total, composition bounds, remainder and evidence.
    /// No point estimate or invented constituent is produced.
    pub fn coarsen_to_aggregate(&self) -> BoundedAggregatePool {
        let information = ResolutionInformationRecord::new(
            ResolutionLevel::IdentifiedMaterial, ResolutionLevel::AggregatePool,
            self.allocations.len(), self.unresolved_remainder, self.characterization,
            ResolutionIdentityAvailability::AggregateCompositionOnly,
            ResolutionInformationEffect::OperationalIdentitySuppressedJointConstraintsPreserved,
            self.evidence.clone(),
        ).with_previous(Some(self.information.clone()));
        BoundedAggregatePool {
            total: self.source_total,
            characterization: self.characterization,
            evidence: self.evidence.clone(),
            identified_constituent_count: self.allocations.len(),
            unresolved_remainder: self.unresolved_remainder,
            joint_composition: self.joint_composition.clone(),
            information,
            partition_lineage: self.partition_lineage.clone(),
        }
    }
}

/// Coarse view retaining interval total and composition uncertainty metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundedAggregatePool {
    total: MaterialQuantityInterval,
    characterization: CompositionCharacterization,
    evidence: CompositionEvidence,
    identified_constituent_count: usize,
    unresolved_remainder: MaterialQuantityInterval,
    joint_composition: BoundedComposition,
    information: ResolutionInformationRecord,
    partition_lineage: Option<Arc<BoundedPoolPartitionLineage>>,
}
impl BoundedAggregatePool {
    pub const fn total(&self) -> MaterialQuantityInterval { self.total }
    pub const fn characterization(&self) -> CompositionCharacterization { self.characterization }
    pub fn evidence(&self) -> &CompositionEvidence { &self.evidence }
    pub const fn identified_constituent_count(&self) -> usize { self.identified_constituent_count }
    pub const fn unresolved_remainder(&self) -> MaterialQuantityInterval { self.unresolved_remainder }
    pub fn joint_composition(&self) -> &BoundedComposition { &self.joint_composition }
    pub fn information(&self) -> &ResolutionInformationRecord { &self.information }
    pub fn partition_lineage(&self) -> Option<&BoundedPoolPartitionLineage> { self.partition_lineage.as_deref() }
}

/// A resource pool with identified material entries plus a separately
/// quantified remainder whose constituents are not known. The remainder is
/// never distributed across guessed identities.
#[derive(Debug, Clone, PartialEq)]
pub struct MixedResolutionPool {
    identified: Vec<MaterialInventoryEntry>,
    unresolved_remainder: MaterialQuantity,
    evidence: CompositionEvidence,
    characterization: CompositionCharacterization,
    information: ResolutionInformationRecord,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MixedResolutionPoolError {
    EmptyPool,
    DuplicateMaterialVersion,
    Quantity(QuantityError),
}

impl MixedResolutionPool {
    /// Backwards-compatible mass-basis constructor.
    pub fn new(
        identified: Vec<MaterialInventoryEntry>,
        unresolved_remainder: MassKg,
        evidence: CompositionEvidence,
    ) -> Result<Self, MixedResolutionPoolError> {
        Self::new_with_quantity_remainder(
            identified, MaterialQuantity::Mass(unresolved_remainder), evidence,
        )
    }

    /// Construct a mixed pool with an explicitly dimensioned unresolved
    /// remainder. Its basis may differ from identified constituents when the
    /// unknown material cannot be assigned a common unit; total_quantity then
    /// remains unavailable rather than inventing a conversion.
    pub fn new_with_quantity_remainder(
        identified: Vec<MaterialInventoryEntry>,
        unresolved_remainder: MaterialQuantity,
        evidence: CompositionEvidence,
    ) -> Result<Self, MixedResolutionPoolError> {
        let characterization = if unresolved_remainder.is_positive() {
            CompositionCharacterization::Partial
        } else {
            CompositionCharacterization::Complete
        };
        Self::new_with_quantity_remainder_and_characterization(
            identified, unresolved_remainder, evidence, characterization,
        )
    }

    /// Backwards-compatible mass-basis constructor with explicit
    /// characterization.
    pub fn new_with_characterization(
        identified: Vec<MaterialInventoryEntry>,
        unresolved_remainder: MassKg,
        evidence: CompositionEvidence,
        characterization: CompositionCharacterization,
    ) -> Result<Self, MixedResolutionPoolError> {
        Self::new_with_quantity_remainder_and_characterization(
            identified, MaterialQuantity::Mass(unresolved_remainder), evidence, characterization,
        )
    }

    pub fn new_with_quantity_remainder_and_characterization(
        identified: Vec<MaterialInventoryEntry>,
        unresolved_remainder: MaterialQuantity,
        evidence: CompositionEvidence,
        characterization: CompositionCharacterization,
    ) -> Result<Self, MixedResolutionPoolError> {
        if identified.is_empty() && unresolved_remainder.is_zero() {
            return Err(MixedResolutionPoolError::EmptyPool);
        }
        if characterization == CompositionCharacterization::Complete
            && unresolved_remainder.is_positive()
        {
            return Err(MixedResolutionPoolError::EmptyPool);
        }
        for (index, entry) in identified.iter().enumerate() {
            if identified[..index].iter().any(|prior| {
                prior.material_id() == entry.material_id()
                    && prior.material_version() == entry.material_version()
            }) {
                return Err(MixedResolutionPoolError::DuplicateMaterialVersion);
            }
        }
        // Identified constituents and the unresolved remainder may use
        // different physical bases when the unknown fraction cannot be
        // assigned a molecular identity. In that case total_quantity()
        // correctly remains unavailable, while exact identified entries can
        // still be transacted without converting the unresolved remainder.
        let remainder_interval = MaterialQuantityInterval::new(
            unresolved_remainder, unresolved_remainder,
        ).map_err(MixedResolutionPoolError::Quantity)?;
        let information = ResolutionInformationRecord::new(
            ResolutionLevel::IdentifiedMaterial, ResolutionLevel::IdentifiedMaterial,
            identified.len(), remainder_interval, characterization,
            ResolutionIdentityAvailability::IdentifiedConstituentsAddressable,
            ResolutionInformationEffect::UnresolvedRemainderPreserved, evidence.clone(),
        );
        Ok(Self { identified, unresolved_remainder, evidence, characterization, information })
    }

    pub fn identified(&self) -> &[MaterialInventoryEntry] { &self.identified }
    pub const fn unresolved_remainder(&self) -> MaterialQuantity { self.unresolved_remainder }
    pub const fn has_unresolved_remainder(&self) -> bool { self.unresolved_remainder.is_positive() }
    pub fn evidence(&self) -> &CompositionEvidence { &self.evidence }
    pub const fn characterization(&self) -> CompositionCharacterization { self.characterization }
    pub fn information(&self) -> &ResolutionInformationRecord { &self.information }

    /// Replace identified entries while retaining the pool's original
    /// refinement/coarsening information record and unresolved remainder.
    pub fn with_identified_entries(
        &self,
        identified: Vec<MaterialInventoryEntry>,
    ) -> Result<Self, MixedResolutionPoolError> {
        let mut pool = Self::new_with_quantity_remainder_and_characterization(
            identified, self.unresolved_remainder, self.evidence.clone(), self.characterization,
        )?;
        pool.information = self.information.with_identified_constituent_count(pool.identified.len());
        Ok(pool)
    }

    /// Build a persistent mixed pool from a validated exact refinement proposal.
    /// The proposal's source/target transition record is preserved verbatim.
    pub fn from_refinement_proposal(proposal: MassRefinementProposal) -> Result<Self, MixedResolutionPoolError> {
        let mut pool = Self::new_with_quantity_remainder_and_characterization(
            proposal.allocations, MaterialQuantity::Mass(proposal.unresolved_remainder),
            proposal.evidence, proposal.characterization,
        )?;
        pool.information = proposal.information;
        Ok(pool)
    }

    pub fn total_quantity(&self) -> Result<MaterialQuantity, MixedResolutionPoolError> {
        let mut total = self.unresolved_remainder;
        for entry in &self.identified {
            total = total.checked_add(entry.quantity())
                .map_err(MixedResolutionPoolError::Quantity)?;
        }
        Ok(total)
    }

    /// Coarsening remains deliberately mass-specific because composition
    /// fractions in this representation are mass fractions. Molar/count pools
    /// can remain mixed and transact at their native basis, but are not
    /// converted into mass-fraction composition without additional evidence.
    pub fn propose_mass_coarsening(
        &self,
        policy: AdaptiveResolutionPolicy,
    ) -> Result<CoarseningProposal, CoarseningError> {
        if !policy.permits_coarsening_from(
            ResolutionLevel::IdentifiedMaterial,
            ResolutionLevel::AggregatePool,
        ) {
            return Err(CoarseningError::CoarseningNotPermitted);
        }
        if !matches!(self.unresolved_remainder, MaterialQuantity::Mass(_))
            || self.identified.iter().any(|entry| !matches!(entry.quantity(), MaterialQuantity::Mass(_)))
        {
            return Err(CoarseningError::UnsupportedQuantityBasis);
        }
        let source_total = self.total_quantity()
            .map_err(|error| CoarseningError::MixedPool(format!("{error:?}")))?;
        let MaterialQuantity::Mass(total_mass) = source_total else {
            return Err(CoarseningError::UnsupportedQuantityBasis);
        };
        if total_mass.value() <= 0.0 || self.identified.is_empty() {
            return Err(CoarseningError::InsufficientIdentifiedMass);
        }
        let known_total = self.identified.iter().try_fold(
            MassKg::new(0.0).map_err(CoarseningError::Quantity)?,
            |sum, entry| {
                let MaterialQuantity::Mass(mass) = entry.quantity() else {
                    return Err(CoarseningError::UnsupportedQuantityBasis);
                };
                sum.checked_add(mass).map_err(CoarseningError::Quantity)
            },
        )?;
        let mut fractions = Vec::with_capacity(self.identified.len());
        let mut allocated_known = MassKg::new(0.0).map_err(CoarseningError::Quantity)?;
        for (index, entry) in self.identified.iter().enumerate() {
            let MaterialQuantity::Mass(mass) = entry.quantity() else {
                return Err(CoarseningError::UnsupportedQuantityBasis);
            };
            let fraction = if index + 1 == self.identified.len() {
                known_total.checked_sub(allocated_known)
                    .map_err(CoarseningError::Quantity)?.value() / total_mass.value()
            } else {
                allocated_known = allocated_known.checked_add(mass)
                    .map_err(CoarseningError::Quantity)?;
                mass.value() / total_mass.value()
            };
            fractions.push(MaterialConstituentFraction::new(
                entry.material_id().clone(),
                entry.material_version(),
                MaterialMassFraction::new(fraction)
                    .map_err(CoarseningError::MaterialDefinition)?,
            ).map_err(CoarseningError::MaterialDefinition)?);
        }
        let MaterialQuantity::Mass(remainder_mass) = self.unresolved_remainder else {
            return Err(CoarseningError::UnsupportedQuantityBasis);
        };
        let characterization = if remainder_mass.value() > 0.0 {
            CompositionCharacterization::Partial
        } else {
            self.characterization
        };
        let composition = HeterogeneousComposition::new(characterization, fractions)
            .map_err(CoarseningError::MaterialDefinition)?;
        let unresolved_interval = MaterialQuantityInterval::new(
            MaterialQuantity::Mass(remainder_mass), MaterialQuantity::Mass(remainder_mass),
        ).map_err(CoarseningError::Quantity)?;
        let information = ResolutionInformationRecord::new(
            ResolutionLevel::IdentifiedMaterial, ResolutionLevel::AggregatePool,
            self.identified.len(), unresolved_interval, characterization,
            ResolutionIdentityAvailability::AggregateCompositionOnly,
            ResolutionInformationEffect::OperationalIdentitySuppressed, self.evidence.clone(),
        ).with_previous(Some(self.information.clone()));
        let aggregate = AdaptiveMaterialPool::new_with_information(
            ResolutionLevel::AggregatePool,
            source_total,
            Some(EvidencedComposition::new(composition, self.evidence.clone())),
            information.clone(),
        ).map_err(|_| CoarseningError::UnsupportedQuantityBasis)?;
        Ok(CoarseningProposal { source_total, aggregate, evidence: self.evidence.clone(), information })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CoarseningProposal {
    source_total: MaterialQuantity,
    aggregate: AdaptiveMaterialPool,
    evidence: CompositionEvidence,
    information: ResolutionInformationRecord,
}

impl CoarseningProposal {
    pub const fn source_total(&self) -> MaterialQuantity { self.source_total }
    pub fn aggregate(&self) -> &AdaptiveMaterialPool { &self.aggregate }
    pub fn evidence(&self) -> &CompositionEvidence { &self.evidence }
    pub fn information(&self) -> &ResolutionInformationRecord { &self.information }
}

#[derive(Debug, Clone, PartialEq)]
pub enum CoarseningError {
    CoarseningNotPermitted,
    UnsupportedQuantityBasis,
    InsufficientIdentifiedMass,
    Quantity(QuantityError),
    MaterialDefinition(MaterialDefinitionError),
    MixedPool(String),
}

/// One aggregate or sub-pool with an absolute, dimensioned total quantity.
/// Optional composition never replaces this conserved total.
#[derive(Debug, Clone, PartialEq)]
pub struct AdaptiveMaterialPool {
    resolution: ResolutionLevel,
    total_quantity: MaterialQuantity,
    composition: Option<EvidencedComposition>,
    quantity_composition: Option<EvidencedQuantityComposition>,
    information: Option<ResolutionInformationRecord>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdaptivePoolError {
    CompositionRequiresMassQuantity,
    InformationResolutionMismatch,
    InformationQuantityBasisMismatch,
    QuantityCompositionBasisMismatch,
}

impl AdaptiveMaterialPool {
    pub fn new(
        resolution: ResolutionLevel,
        total_quantity: MaterialQuantity,
        composition: Option<EvidencedComposition>,
    ) -> Result<Self, AdaptivePoolError> {
        if composition.is_some() && total_quantity.basis() != MaterialQuantityBasis::Mass {
            return Err(AdaptivePoolError::CompositionRequiresMassQuantity);
        }
        Ok(Self {
            resolution, total_quantity, composition,
            quantity_composition: None, information: None,
        })
    }

    /// Construct an aggregate pool with amount-, mass- or count-basis
    /// composition. No conversion is inferred from the selected basis.
    pub fn new_with_quantity_composition(
        resolution: ResolutionLevel,
        total_quantity: MaterialQuantity,
        composition: EvidencedQuantityComposition,
    ) -> Result<Self, AdaptivePoolError> {
        if composition.composition().basis() != total_quantity.basis() {
            return Err(AdaptivePoolError::QuantityCompositionBasisMismatch);
        }
        Ok(Self {
            resolution,
            total_quantity,
            composition: None,
            quantity_composition: Some(composition),
            information: None,
        })
    }

    pub fn new_with_information(
        resolution: ResolutionLevel,
        total_quantity: MaterialQuantity,
        composition: Option<EvidencedComposition>,
        information: ResolutionInformationRecord,
    ) -> Result<Self, AdaptivePoolError> {
        if information.target_resolution() != resolution {
            return Err(AdaptivePoolError::InformationResolutionMismatch);
        }
        if information.unresolved_remainder().minimum().basis() != total_quantity.basis()
            || information.unresolved_remainder().maximum().basis() != total_quantity.basis() {
            return Err(AdaptivePoolError::InformationQuantityBasisMismatch);
        }
        let mut pool = Self::new(resolution, total_quantity, composition)?;
        pool.information = Some(information);
        Ok(pool)
    }

    pub const fn resolution(&self) -> ResolutionLevel { self.resolution }
    pub const fn total_quantity(&self) -> MaterialQuantity { self.total_quantity }
    pub fn composition(&self) -> Option<&EvidencedComposition> { self.composition.as_ref() }
    pub fn quantity_composition(&self) -> Option<&EvidencedQuantityComposition> {
        self.quantity_composition.as_ref()
    }
    pub fn information(&self) -> Option<&ResolutionInformationRecord> { self.information.as_ref() }

    /// Propose amount-of-substance refinement from a basis-matched joint
    /// composition. Count-basis refinement remains unavailable until discrete
    /// integer-lattice feasibility is implemented.
    pub fn propose_amount_refinement(
        &self,
        policy: AdaptiveResolutionPolicy,
        catalog: &MaterialCatalog,
    ) -> Result<BoundedQuantityRefinementProposal, BoundedRefinementError> {
        if !policy.permits_level(self.resolution) {
            return Err(BoundedRefinementError::CurrentResolutionOutsidePolicy);
        }
        if !policy.permits_refinement_from(self.resolution, ResolutionLevel::IdentifiedMaterial) {
            return Err(BoundedRefinementError::RefinementNotPermitted);
        }
        let composition = self.quantity_composition.as_ref()
            .ok_or(BoundedRefinementError::MissingQuantityComposition)?;
        if composition.composition().basis() != MaterialQuantityBasis::AmountOfSubstance {
            return Err(BoundedRefinementError::UnsupportedQuantityBasis);
        }
        let MaterialQuantity::Amount(total) = self.total_quantity else {
            return Err(BoundedRefinementError::UnsupportedQuantityBasis);
        };
        let source_total = MaterialQuantityInterval::new(
            MaterialQuantity::Amount(total),
            MaterialQuantity::Amount(total),
        ).map_err(BoundedRefinementError::Quantity)?;
        let mut allocations = Vec::with_capacity(composition.composition().constituents().len());
        for constituent in composition.composition().constituents() {
            catalog.resolve_definition(constituent.material_id(), constituent.material_version())
                .ok_or_else(|| BoundedRefinementError::UnknownMaterial {
                    material_id: constituent.material_id().clone(),
                    material_version: constituent.material_version(),
                })?;
            let fraction = constituent.fraction();
            let quantity = source_total.checked_scale_fraction_interval(
                fraction.minimum(), fraction.maximum(),
            ).map_err(BoundedRefinementError::Quantity)?;
            allocations.push(BoundedMaterialAllocation {
                material_id: constituent.material_id().clone(),
                material_version: constituent.material_version(),
                quantity,
            });
        }
        let remainder_fraction = composition.composition()
            .unresolved_remainder_fraction()
            .map_err(BoundedRefinementError::Composition)?;
        let unresolved_remainder = source_total.checked_scale_fraction_interval(
            remainder_fraction.minimum(), remainder_fraction.maximum(),
        ).map_err(BoundedRefinementError::Quantity)?;
        Ok(BoundedQuantityRefinementProposal {
            source_total,
            allocations,
            unresolved_remainder,
            composition: composition.composition().clone(),
            evidence: composition.evidence().clone(),
        })
    }

    /// Propose uncertainty-aware refinement from jointly feasible fraction
    /// bounds. This is a pure proposal: no inventory is mutated. Constituent
    /// intervals are coupled and must not be summed as independent maxima.
    pub fn propose_bounded_mass_refinement(
        &self,
        policy: AdaptiveResolutionPolicy,
        composition: &BoundedComposition,
        evidence: CompositionEvidence,
        catalog: &MaterialCatalog,
    ) -> Result<BoundedMassRefinementProposal, BoundedRefinementError> {
        if self.quantity_composition.is_some() {
            return Err(BoundedRefinementError::UnsupportedQuantityBasis);
        }
        if !policy.permits_level(self.resolution) {
            return Err(BoundedRefinementError::CurrentResolutionOutsidePolicy);
        }
        if !policy.permits_refinement_from(self.resolution, ResolutionLevel::IdentifiedMaterial) {
            return Err(BoundedRefinementError::RefinementNotPermitted);
        }
        let MaterialQuantity::Mass(total) = self.total_quantity else {
            return Err(BoundedRefinementError::UnsupportedQuantityBasis);
        };
        let source_total = MaterialQuantityInterval::new(
            MaterialQuantity::Mass(total), MaterialQuantity::Mass(total),
        ).map_err(BoundedRefinementError::Quantity)?;
        let mut allocations = Vec::with_capacity(composition.constituents.len());
        for constituent in &composition.constituents {
            catalog.resolve_definition(&constituent.material_id, constituent.material_version)
                .ok_or_else(|| BoundedRefinementError::UnknownMaterial {
                    material_id: constituent.material_id.clone(),
                    material_version: constituent.material_version,
                })?;
            let fraction = constituent.fraction;
            let quantity = source_total.checked_scale_fraction_interval(
                fraction.minimum, fraction.maximum,
            ).map_err(BoundedRefinementError::Quantity)?;
            allocations.push(BoundedMaterialAllocation {
                material_id: constituent.material_id.clone(),
                material_version: constituent.material_version,
                quantity,
            });
        }
        let remainder_fraction = composition.unresolved_remainder_fraction()
            .map_err(BoundedRefinementError::Composition)?;
        let unresolved_remainder = source_total.checked_scale_fraction_interval(
            remainder_fraction.minimum, remainder_fraction.maximum,
        ).map_err(BoundedRefinementError::Quantity)?;
        let information = ResolutionInformationRecord::new(
            self.resolution, ResolutionLevel::IdentifiedMaterial, allocations.len(),
            unresolved_remainder, composition.characterization,
            ResolutionIdentityAvailability::JointlyBoundedConstituentsNonOperational,
            ResolutionInformationEffect::JointCompositionConstraintsPreserved,
            evidence.clone(),
        ).with_previous(self.information.clone());
        Ok(BoundedMassRefinementProposal {
            source_total,
            allocations,
            unresolved_remainder,
            characterization: composition.characterization,
            joint_composition: composition.clone(),
            evidence,
            information,
        })
    }

    /// Propose an exact-ID material refinement without mutating this pool.
    /// Partial composition leaves an explicit uncharacterized remainder.
    /// A complete composition must allocate the entire total quantity.
    pub fn propose_mass_refinement(
        &self,
        policy: AdaptiveResolutionPolicy,
        catalog: &MaterialCatalog,
    ) -> Result<MassRefinementProposal, RefinementError> {
        if self.quantity_composition.is_some() {
            return Err(RefinementError::UnsupportedQuantityBasis);
        }
        if !policy.permits_level(self.resolution) {
            return Err(RefinementError::CurrentResolutionOutsidePolicy);
        }
        if !policy.permits_refinement_from(self.resolution, ResolutionLevel::IdentifiedMaterial) {
            return Err(RefinementError::RefinementNotPermitted);
        }
        let evidenced = self.composition.as_ref()
            .ok_or(RefinementError::CompositionEvidenceRequired)?;
        let total = match self.total_quantity {
            MaterialQuantity::Mass(value) => value,
            _ => return Err(RefinementError::UnsupportedQuantityBasis),
        };

        let composition = evidenced.composition();
        let constituents = composition.constituents();
        let mut allocations = Vec::with_capacity(constituents.len());
        let mut allocated_so_far = MassKg::new(0.0).map_err(RefinementError::Quantity)?;
        for (index, constituent) in constituents.iter().enumerate() {
            catalog.resolve_definition(
                constituent.material_id(),
                constituent.material_version(),
            ).ok_or_else(|| RefinementError::UnknownMaterial {
                material_id: constituent.material_id().clone(),
                material_version: constituent.material_version(),
            })?;

            // Allocate the final characterized constituent by subtraction to
            // make complete compositions reconcile exactly to the source total.
            let quantity = if index + 1 == constituents.len()
                && composition.characterization() == CompositionCharacterization::Complete
            {
                total.checked_sub(allocated_so_far).map_err(RefinementError::Quantity)?
            } else {
                let amount = total.value() * constituent.mass_fraction().value();
                let mass = MassKg::new(amount).map_err(RefinementError::Quantity)?;
                allocated_so_far = allocated_so_far.checked_add(mass)
                    .map_err(RefinementError::Quantity)?;
                mass
            };
            if index + 1 == constituents.len()
                && composition.characterization() == CompositionCharacterization::Complete
            {
                allocated_so_far = allocated_so_far.checked_add(quantity)
                    .map_err(RefinementError::Quantity)?;
            }
            allocations.push(MaterialInventoryEntry::new(
                constituent.material_id().clone(),
                constituent.material_version(),
                MaterialQuantity::Mass(quantity),
            ).map_err(|_| RefinementError::InvalidMaterialEntry)?);
        }

        let unresolved_remainder = total.checked_sub(allocated_so_far)
            .map_err(RefinementError::Quantity)?;
        let unresolved_interval = MaterialQuantityInterval::new(
            MaterialQuantity::Mass(unresolved_remainder), MaterialQuantity::Mass(unresolved_remainder),
        ).map_err(RefinementError::Quantity)?;
        let evidence = evidenced.evidence().clone();
        let information = ResolutionInformationRecord::new(
            self.resolution, ResolutionLevel::IdentifiedMaterial, allocations.len(),
            unresolved_interval, composition.characterization(),
            ResolutionIdentityAvailability::IdentifiedConstituentsAddressable,
            ResolutionInformationEffect::UnresolvedRemainderPreserved, evidence.clone(),
        ).with_previous(self.information.clone());
        Ok(MassRefinementProposal {
            source_total: self.total_quantity,
            allocations,
            unresolved_remainder,
            characterization: composition.characterization(),
            evidence,
            information,
        })
    }
}

/// Pure proposal only. The runtime/transaction coordinator must validate and
/// commit any state replacement; this module never changes owner state.
#[derive(Debug, Clone, PartialEq)]
pub struct MassRefinementProposal {
    source_total: MaterialQuantity,
    allocations: Vec<MaterialInventoryEntry>,
    unresolved_remainder: MassKg,
    characterization: CompositionCharacterization,
    evidence: CompositionEvidence,
    information: ResolutionInformationRecord,
}

impl MassRefinementProposal {
    pub const fn source_total(&self) -> MaterialQuantity { self.source_total }
    pub fn allocations(&self) -> &[MaterialInventoryEntry] { &self.allocations }
    pub const fn unresolved_remainder(&self) -> MassKg { self.unresolved_remainder }
    pub const fn characterization(&self) -> CompositionCharacterization { self.characterization }
    pub fn evidence(&self) -> &CompositionEvidence { &self.evidence }
    pub fn information(&self) -> &ResolutionInformationRecord { &self.information }
}

#[derive(Debug, Clone, PartialEq)]
pub enum BoundedRefinementError {
    RefinementNotPermitted,
    CurrentResolutionOutsidePolicy,
    UnsupportedQuantityBasis,
    UnknownMaterial { material_id: crate::identity::MaterialDefinitionId, material_version: u32 },
    Quantity(QuantityError),
    Composition(BoundedCompositionError),
    MissingQuantityComposition,
}

/// Pure, amount-of-substance refinement proposal. Constituent and remainder
/// intervals share one joint composition simplex and are not independently
/// spendable without a downstream allocation proof.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundedQuantityRefinementProposal {
    source_total: MaterialQuantityInterval,
    allocations: Vec<BoundedMaterialAllocation>,
    unresolved_remainder: MaterialQuantityInterval,
    composition: BoundedQuantityComposition,
    evidence: CompositionEvidence,
}

impl BoundedQuantityRefinementProposal {
    pub const fn source_total(&self) -> MaterialQuantityInterval { self.source_total }
    pub fn allocations(&self) -> &[BoundedMaterialAllocation] { &self.allocations }
    pub const fn unresolved_remainder(&self) -> MaterialQuantityInterval { self.unresolved_remainder }
    pub fn composition(&self) -> &BoundedQuantityComposition { &self.composition }
    pub fn evidence(&self) -> &CompositionEvidence { &self.evidence }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RefinementError {
    RefinementNotPermitted,
    CurrentResolutionOutsidePolicy,
    CompositionEvidenceRequired,
    UnsupportedQuantityBasis,
    UnknownMaterial {
        material_id: crate::identity::MaterialDefinitionId,
        material_version: u32,
    },
    InvalidMaterialEntry,
    Quantity(QuantityError),
    Catalog(MaterialCatalogError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        identity::{CatalogVersionId, MaterialDefinitionId},
        material::{
            CompositionCharacterization, MaterialConstituentFraction,
            MaterialDefinition, MaterialInventoryEntry, MaterialMassFraction,
        },
        quantity::{AmountOfSubstanceMol, MassKg, MaterialQuantity},
    };

    fn policy() -> AdaptiveResolutionPolicy {
        AdaptiveResolutionPolicy::new(
            1, ResolutionLevel::AggregatePool, ResolutionLevel::AggregatePool, ResolutionLevel::DetailedChemicalSpecies,
            true, true,
        ).unwrap()
    }

    fn catalog() -> (MaterialCatalog, MaterialDefinitionId, MaterialDefinitionId) {
        let a = MaterialDefinitionId::new("test.constituent.a").unwrap();
        let b = MaterialDefinitionId::new("test.constituent.b").unwrap();
        let definitions = vec![
            MaterialDefinition::new(a.clone(), 1, "Constituent A").unwrap(),
            MaterialDefinition::new(b.clone(), 1, "Constituent B").unwrap(),
        ];
        (MaterialCatalog::new(
            CatalogVersionId::new("test.catalog.v1").unwrap(), definitions, vec![],
        ).unwrap(), a, b)
    }

    fn composition(
        a: &MaterialDefinitionId,
        b: &MaterialDefinitionId,
        characterization: CompositionCharacterization,
    ) -> EvidencedComposition {
        let fractions = vec![
            MaterialConstituentFraction::new(
                a.clone(), 1, MaterialMassFraction::new(0.25).unwrap(),
            ).unwrap(),
            MaterialConstituentFraction::new(
                b.clone(), 1, MaterialMassFraction::new(
                    if characterization == CompositionCharacterization::Complete { 0.75 } else { 0.50 }
                ).unwrap(),
            ).unwrap(),
        ];
        EvidencedComposition::new(
            HeterogeneousComposition::new(characterization, fractions).unwrap(),
            CompositionEvidence::new("fixture:composition-01", "unit test mixture").unwrap(),
        )
    }

    fn mass_value(quantity: MaterialQuantity) -> f64 {
        match quantity {
            MaterialQuantity::Mass(mass) => mass.value(),
            _ => panic!("mass quantity expected"),
        }
    }

    fn bounded_composition(a: &MaterialDefinitionId, b: &MaterialDefinitionId) -> BoundedComposition {
        BoundedComposition::new(
            CompositionCharacterization::Partial,
            vec![
                BoundedConstituentFraction::new(
                    a.clone(), 1, BoundedMassFraction::new(0.2, 0.4).unwrap(),
                ).unwrap(),
                BoundedConstituentFraction::new(
                    b.clone(), 1, BoundedMassFraction::new(0.3, 0.5).unwrap(),
                ).unwrap(),
            ],
        ).unwrap()
    }

    #[test]
    fn bounded_composition_enforces_joint_feasibility_and_derives_unknown_remainder() {
        let (catalog, a, b) = catalog();
        let partial = bounded_composition(&a, &b);
        let remainder_fraction = partial.unresolved_remainder_fraction().unwrap();
        assert!((remainder_fraction.minimum() - 0.1).abs() < 1e-12);
        assert!((remainder_fraction.maximum() - 0.5).abs() < 1e-12);

        let impossible_complete = BoundedComposition::new(
            CompositionCharacterization::Complete,
            vec![
                BoundedConstituentFraction::new(a.clone(), 1, BoundedMassFraction::new(0.1, 0.2).unwrap()).unwrap(),
                BoundedConstituentFraction::new(b.clone(), 1, BoundedMassFraction::new(0.3, 0.4).unwrap()).unwrap(),
            ],
        );
        assert_eq!(impossible_complete, Err(BoundedCompositionError::InfeasibleCompleteComposition));

        let infeasible_partial = BoundedComposition::new(
            CompositionCharacterization::Partial,
            vec![
                BoundedConstituentFraction::new(a, 1, BoundedMassFraction::new(0.7, 0.9).unwrap()).unwrap(),
                BoundedConstituentFraction::new(b, 1, BoundedMassFraction::new(0.4, 0.5).unwrap()).unwrap(),
            ],
        );
        assert_eq!(infeasible_partial, Err(BoundedCompositionError::InfeasiblePartialComposition));
        let _ = catalog;
    }

    #[test]
    fn bounded_mass_refinement_preserves_joint_remainder_bounds_and_exact_total() {
        let (catalog, a, b) = catalog();
        let pool = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(10.0).unwrap()),
            None,
        ).unwrap();
        let proposal = pool.propose_bounded_mass_refinement(
            policy(),
            &bounded_composition(&a, &b),
            CompositionEvidence::new("fixture:bounded", "joint simplex test").unwrap(),
            &catalog,
        ).unwrap();
        assert_eq!(proposal.source_total().minimum(), MaterialQuantity::Mass(MassKg::new(10.0).unwrap()));
        assert_eq!(proposal.allocations()[0].quantity().minimum(), MaterialQuantity::Mass(MassKg::new(2.0).unwrap()));
        assert_eq!(proposal.allocations()[0].quantity().maximum(), MaterialQuantity::Mass(MassKg::new(4.0).unwrap()));
        assert_eq!(proposal.allocations()[1].quantity().minimum(), MaterialQuantity::Mass(MassKg::new(3.0).unwrap()));
        assert_eq!(proposal.allocations()[1].quantity().maximum(), MaterialQuantity::Mass(MassKg::new(5.0).unwrap()));
        let MaterialQuantity::Mass(remainder_min) = proposal.unresolved_remainder().minimum() else { panic!("mass interval expected"); };
        let MaterialQuantity::Mass(remainder_max) = proposal.unresolved_remainder().maximum() else { panic!("mass interval expected"); };
        assert!((remainder_min.value() - 1.0).abs() < 1e-12);
        assert!((remainder_max.value() - 5.0).abs() < 1e-12);
        assert_eq!(proposal.characterization(), CompositionCharacterization::Partial);
        assert_eq!(proposal.information().source_resolution(), ResolutionLevel::AggregatePool);
        assert_eq!(proposal.information().target_resolution(), ResolutionLevel::IdentifiedMaterial);
        assert_eq!(proposal.information().identity_availability(), ResolutionIdentityAvailability::JointlyBoundedConstituentsNonOperational);
        assert_eq!(proposal.information().effect(), ResolutionInformationEffect::JointCompositionConstraintsPreserved);
        assert_eq!(proposal.information().unresolved_remainder(), proposal.unresolved_remainder());
    }

    #[test]
    fn bounded_mixed_pool_round_trip_coarsening_preserves_total_uncertainty_and_remainder() {
        let (catalog, a, b) = catalog();
        let pool = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(10.0).unwrap()),
            None,
        ).unwrap();
        let proposal = pool.propose_bounded_mass_refinement(
            policy(),
            &bounded_composition(&a, &b),
            CompositionEvidence::new("fixture:bounded", "round-trip").unwrap(),
            &catalog,
        ).unwrap();
        let mixed = BoundedMixedResolutionPool::from_refinement_proposal(proposal).unwrap();
        let coarse = mixed.coarsen_to_aggregate();
        assert_eq!(coarse.total(), mixed.source_total());
        assert_eq!(coarse.unresolved_remainder(), mixed.unresolved_remainder());
        assert_eq!(coarse.characterization(), mixed.characterization());
        assert_eq!(coarse.evidence(), mixed.evidence());
        assert_eq!(coarse.joint_composition(), mixed.joint_composition());
        assert_eq!(coarse.identified_constituent_count(), 2);
        assert_eq!(mixed.allocations().len(), 2);
        assert_eq!(mixed.information().identity_availability(), ResolutionIdentityAvailability::JointlyBoundedConstituentsNonOperational);
        assert_eq!(coarse.information().source_resolution(), ResolutionLevel::IdentifiedMaterial);
        assert_eq!(coarse.information().target_resolution(), ResolutionLevel::AggregatePool);
        assert_eq!(coarse.information().identity_availability(), ResolutionIdentityAvailability::AggregateCompositionOnly);
        assert_eq!(coarse.information().effect(), ResolutionInformationEffect::OperationalIdentitySuppressedJointConstraintsPreserved);
        assert_eq!(coarse.information().unresolved_remainder(), coarse.unresolved_remainder());
        assert_eq!(coarse.information().previous(), Some(mixed.information()));
    }

    #[test]
    fn bounded_mixed_pool_partition_materializes_two_shared_lineage_destinations() {
        let (catalog, a, b) = catalog();
        let pool = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(10.0).unwrap()),
            None,
        ).unwrap();
        let proposal = pool.propose_bounded_mass_refinement(
            policy(),
            &bounded_composition(&a, &b),
            CompositionEvidence::new("fixture:bounded-partition", "shared lineage partition").unwrap(),
            &catalog,
        ).unwrap();
        let source = BoundedMixedResolutionPool::from_refinement_proposal(proposal).unwrap();
        let (first, second) = source.partition("partition:bounded-01", 0.3).unwrap();

        assert!((mass_value(first.source_total().minimum()) - 3.0).abs() < 1e-12);
        assert!((mass_value(first.source_total().maximum()) - 3.0).abs() < 1e-12);
        assert!((mass_value(second.source_total().minimum()) - 7.0).abs() < 1e-12);
        assert!((mass_value(second.source_total().maximum()) - 7.0).abs() < 1e-12);
        assert!((mass_value(first.allocations()[0].quantity().minimum()) - 0.6).abs() < 1e-12);
        assert!((mass_value(first.allocations()[0].quantity().maximum()) - 1.2).abs() < 1e-12);
        assert!((mass_value(first.unresolved_remainder().minimum()) - 0.3).abs() < 1e-12);
        assert!((mass_value(first.unresolved_remainder().maximum()) - 1.5).abs() < 1e-12);
        assert!((mass_value(second.unresolved_remainder().minimum()) - 0.7).abs() < 1e-12);
        assert!((mass_value(second.unresolved_remainder().maximum()) - 3.5).abs() < 1e-12);
        assert_eq!(first.joint_composition(), source.joint_composition());
        assert_eq!(second.joint_composition(), source.joint_composition());
        assert_eq!(first.evidence(), source.evidence());
        assert_eq!(second.evidence(), source.evidence());
        assert!(first.shares_partition_lineage_with(&second));
        let lineage = first.partition_lineage().unwrap();
        assert_eq!(lineage.partition_id(), "partition:bounded-01");
        assert_eq!(lineage.source_total(), source.source_total());
        assert_eq!(lineage.source_unresolved_remainder(), source.unresolved_remainder());
        assert_eq!(lineage.first_fraction(), 0.3);
        assert_eq!(lineage.second_fraction(), 0.7);
        assert_eq!(first.information().previous(), Some(source.information()));
        assert_eq!(second.information().previous(), Some(source.information()));

        let first_coarse = first.coarsen_to_aggregate();
        assert_eq!(first_coarse.partition_lineage().unwrap().partition_id(), "partition:bounded-01");
    }

    #[test]
    fn bounded_mixed_pool_partition_rejects_invalid_fraction_and_identity() {
        let (catalog, a, b) = catalog();
        let pool = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(10.0).unwrap()),
            None,
        ).unwrap();
        let proposal = pool.propose_bounded_mass_refinement(
            policy(),
            &bounded_composition(&a, &b),
            CompositionEvidence::new("fixture:bounded-partition", "invalid partition checks").unwrap(),
            &catalog,
        ).unwrap();
        let source = BoundedMixedResolutionPool::from_refinement_proposal(proposal).unwrap();
        assert_eq!(source.partition("partition:bad", 0.0), Err(BoundedPoolPartitionError::InvalidFraction));
        assert_eq!(source.partition("  ", 0.5), Err(BoundedPoolPartitionError::InvalidPartitionId));
    }

    #[test]
    fn bounded_mixed_pool_rejects_non_mass_quantity_basis() {
        let evidence = CompositionEvidence::new("fixture", "basis check").unwrap();
        let zero = MaterialQuantityInterval::new(
            MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(0.0).unwrap()),
            MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(0.0).unwrap()),
        ).unwrap();
        let proposal = BoundedMassRefinementProposal {
            source_total: zero,
            allocations: vec![BoundedMaterialAllocation {
                material_id: MaterialDefinitionId::new("test.material").unwrap(),
                material_version: 1,
                quantity: zero,
            }],
            unresolved_remainder: zero,
            characterization: CompositionCharacterization::Complete,
            joint_composition: BoundedComposition::new(
                CompositionCharacterization::Complete,
                vec![BoundedConstituentFraction::new(
                    MaterialDefinitionId::new("test.material").unwrap(), 1,
                    BoundedMassFraction::new(1.0, 1.0).unwrap(),
                ).unwrap()],
            ).unwrap(),
            evidence: evidence.clone(),
            information: ResolutionInformationRecord::new(
                ResolutionLevel::AggregatePool, ResolutionLevel::IdentifiedMaterial, 1,
                zero, CompositionCharacterization::Complete,
                ResolutionIdentityAvailability::JointlyBoundedConstituentsNonOperational,
                ResolutionInformationEffect::JointCompositionConstraintsPreserved, evidence,
            ),
        };
        assert_eq!(
            BoundedMixedResolutionPool::from_refinement_proposal(proposal),
            Err(BoundedMixedPoolError::UnsupportedQuantityBasis)
        );
    }

    #[test]
    fn complete_mass_composition_refines_to_exact_versioned_materials() {
        let (catalog, a, b) = catalog();
        let pool = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(8.0).unwrap()),
            Some(composition(&a, &b, CompositionCharacterization::Complete)),
        ).unwrap();

        let proposal = pool.propose_mass_refinement(policy(), &catalog).unwrap();
        assert_eq!(proposal.allocations().len(), 2);
        assert_eq!(proposal.allocations()[0].material_id(), &a);
        assert_eq!(proposal.allocations()[0].quantity(), MaterialQuantity::Mass(MassKg::new(2.0).unwrap()));
        assert_eq!(proposal.allocations()[1].material_id(), &b);
        assert_eq!(proposal.allocations()[1].quantity(), MaterialQuantity::Mass(MassKg::new(6.0).unwrap()));
        assert_eq!(proposal.unresolved_remainder(), MassKg::new(0.0).unwrap());
        assert_eq!(proposal.source_total(), MaterialQuantity::Mass(MassKg::new(8.0).unwrap()));
        assert_eq!(proposal.information().identity_availability(), ResolutionIdentityAvailability::IdentifiedConstituentsAddressable);
        assert_eq!(proposal.information().effect(), ResolutionInformationEffect::UnresolvedRemainderPreserved);
        assert_eq!(proposal.information().source_resolution(), ResolutionLevel::AggregatePool);
        assert_eq!(proposal.information().target_resolution(), ResolutionLevel::IdentifiedMaterial);
    }

    #[test]
    fn partial_composition_preserves_unknown_remainder_instead_of_inventing_species() {
        let (catalog, a, b) = catalog();
        let pool = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(10.0).unwrap()),
            Some(composition(&a, &b, CompositionCharacterization::Partial)),
        ).unwrap();

        let proposal = pool.propose_mass_refinement(policy(), &catalog).unwrap();
        assert_eq!(proposal.allocations()[0].quantity(), MaterialQuantity::Mass(MassKg::new(2.5).unwrap()));
        assert_eq!(proposal.allocations()[1].quantity(), MaterialQuantity::Mass(MassKg::new(5.0).unwrap()));
        assert_eq!(proposal.unresolved_remainder(), MassKg::new(2.5).unwrap());
    }

    #[test]
    fn missing_composition_evidence_blocks_refinement() {
        let (catalog, _, _) = catalog();
        let pool = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(4.0).unwrap()),
            None,
        ).unwrap();
        assert_eq!(
            pool.propose_mass_refinement(policy(), &catalog),
            Err(RefinementError::CompositionEvidenceRequired),
        );
    }

    #[test]
    fn refinement_rejects_unavailable_exact_material_version() {
        let (catalog, a, b) = catalog();
        let bad = MaterialDefinitionId::new("missing.material").unwrap();
        let evidenced = EvidencedComposition::new(
            HeterogeneousComposition::new(
                CompositionCharacterization::Complete,
                vec![
                    MaterialConstituentFraction::new(
                        a, 1, MaterialMassFraction::new(0.5).unwrap(),
                    ).unwrap(),
                    MaterialConstituentFraction::new(
                        bad, 9, MaterialMassFraction::new(0.5).unwrap(),
                    ).unwrap(),
                ],
            ).unwrap(),
            CompositionEvidence::new("fixture:bad", "missing exact catalog version").unwrap(),
        );
        let pool = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(2.0).unwrap()),
            Some(evidenced),
        ).unwrap();
        assert!(matches!(
            pool.propose_mass_refinement(policy(), &catalog),
            Err(RefinementError::UnknownMaterial { .. })
        ));
        let _ = b;
    }

    #[test]
    fn refinement_is_disabled_or_bounded_by_policy() {
        let (catalog, a, b) = catalog();
        let pool = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(2.0).unwrap()),
            Some(composition(&a, &b, CompositionCharacterization::Complete)),
        ).unwrap();
        let disabled = AdaptiveResolutionPolicy::new(
            1, ResolutionLevel::AggregatePool, ResolutionLevel::AggregatePool, ResolutionLevel::AggregatePool, false, false,
        ).unwrap();
        assert_eq!(
            pool.propose_mass_refinement(disabled, &catalog),
            Err(RefinementError::RefinementNotPermitted),
        );
    }

    #[test]
    fn composition_is_not_silently_applied_to_molar_or_count_quantities() {
        let (catalog, a, b) = catalog();
        let evidenced = composition(&a, &b, CompositionCharacterization::Complete);
        assert_eq!(
            AdaptiveMaterialPool::new(
                ResolutionLevel::AggregatePool,
                MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(1.0).unwrap()),
                Some(evidenced),
            ),
            Err(AdaptivePoolError::CompositionRequiresMassQuantity),
        );
        let _ = catalog;
    }


    #[test]
    fn pool_resolution_must_fall_within_policy_bounds() {
        let (catalog, a, b) = catalog();
        let pool = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(2.0).unwrap()),
            Some(composition(&a, &b, CompositionCharacterization::Complete)),
        ).unwrap();
        let policy = AdaptiveResolutionPolicy::new(
            1, ResolutionLevel::FunctionalSubpool, ResolutionLevel::FunctionalSubpool,
            ResolutionLevel::IdentifiedMaterial, true, true,
        ).unwrap();
        assert_eq!(
            pool.propose_mass_refinement(policy, &catalog),
            Err(RefinementError::CurrentResolutionOutsidePolicy),
        );
    }

    #[test]
    fn mixed_pool_retains_native_molar_remainder_without_mass_conversion() {
        let glutamate = MaterialDefinitionId::new("material:l-glutamate").unwrap();
        let identified = MaterialInventoryEntry::new(
            glutamate, 1, MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
        ).unwrap();
        let evidence = CompositionEvidence::new(
            "evidence:molar-mixed-pool", "molar-basis unresolved substrate remainder",
        ).unwrap();
        let mixed = MixedResolutionPool::new_with_quantity_remainder(
            vec![identified],
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
            evidence,
        ).unwrap();
        assert_eq!(mixed.unresolved_remainder(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()));
        assert_eq!(mixed.total_quantity().unwrap(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap()));
        assert!(mixed.has_unresolved_remainder());
        assert_eq!(mixed.propose_mass_coarsening(policy()), Err(CoarseningError::UnsupportedQuantityBasis));

        let counted = MaterialInventoryEntry::new(
            MaterialDefinitionId::new("material:counted-constituent").unwrap(),
            1,
            MaterialQuantity::Count(4),
        ).unwrap();
        let count_pool = MixedResolutionPool::new_with_quantity_remainder(
            vec![counted],
            MaterialQuantity::Count(6),
            CompositionEvidence::new("evidence:count-mixed-pool", "unresolved discrete count remainder").unwrap(),
        ).unwrap();
        assert_eq!(count_pool.total_quantity().unwrap(), MaterialQuantity::Count(10));
        assert_eq!(count_pool.unresolved_remainder(), MaterialQuantity::Count(6));
    }

    #[test]
    fn partial_refinement_and_coarsening_round_trip_preserves_known_and_unknown_mass() {
        let (catalog, a, b) = catalog();
        let aggregate = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(10.0).unwrap()),
            Some(composition(&a, &b, CompositionCharacterization::Partial)),
        ).unwrap();
        let refined = aggregate.propose_mass_refinement(policy(), &catalog).unwrap();
        let mixed = MixedResolutionPool::from_refinement_proposal(refined.clone()).unwrap();
        assert_eq!(mixed.information(), refined.information());
        let updated_mixed = mixed.with_identified_entries(mixed.identified()[..1].to_vec()).unwrap();
        assert_eq!(updated_mixed.information().identified_constituent_count(), 1);
        assert_eq!(updated_mixed.information().source_resolution(), mixed.information().source_resolution());
        assert_eq!(updated_mixed.information().effect(), mixed.information().effect());
        assert_eq!(updated_mixed.information().previous(), mixed.information().previous());
        let unresolved_only = mixed.with_identified_entries(Vec::new()).unwrap();
        assert!(unresolved_only.identified().is_empty());
        assert_eq!(unresolved_only.unresolved_remainder(), mixed.unresolved_remainder());
        assert_eq!(unresolved_only.information().identified_constituent_count(), 0);
        assert_eq!(mixed.total_quantity().unwrap(), MaterialQuantity::Mass(MassKg::new(10.0).unwrap()));

        let coarsened = mixed.propose_mass_coarsening(policy()).unwrap();
        assert_eq!(coarsened.source_total(), MaterialQuantity::Mass(MassKg::new(10.0).unwrap()));
        assert_eq!(coarsened.aggregate().total_quantity(), MaterialQuantity::Mass(MassKg::new(10.0).unwrap()));
        let evidenced = coarsened.aggregate().composition().unwrap();
        assert_eq!(evidenced.composition().characterization(), CompositionCharacterization::Partial);
        assert_eq!(evidenced.composition().constituents().len(), 2);
        assert_eq!(evidenced.evidence().source_reference(), "fixture:composition-01");
        assert_eq!(coarsened.information().identity_availability(), ResolutionIdentityAvailability::AggregateCompositionOnly);
        assert_eq!(coarsened.information().effect(), ResolutionInformationEffect::OperationalIdentitySuppressed);
        assert_eq!(coarsened.information().previous(), Some(mixed.information()));
        assert_eq!(coarsened.aggregate().information(), Some(coarsened.information()));
        assert_eq!(
            AdaptiveMaterialPool::new_with_information(
                ResolutionLevel::IdentifiedMaterial, coarsened.source_total(),
                coarsened.aggregate().composition().cloned(), coarsened.information().clone(),
            ),
            Err(AdaptivePoolError::InformationResolutionMismatch),
        );
        assert_eq!(
            AdaptiveMaterialPool::new_with_information(
                ResolutionLevel::AggregatePool,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(10.0).unwrap()),
                None, coarsened.information().clone(),
            ),
            Err(AdaptivePoolError::InformationQuantityBasisMismatch),
        );

        let refined_again = coarsened.aggregate().propose_mass_refinement(policy(), &catalog).unwrap();
        assert_eq!(refined_again.allocations(), refined.allocations());
        assert_eq!(refined_again.unresolved_remainder(), MassKg::new(2.5).unwrap());
        assert_eq!(refined_again.information().previous(), Some(coarsened.information()));
    }

    #[test]
    fn complete_mixed_pool_coarsens_without_leaving_a_phantom_remainder() {
        let (catalog, a, b) = catalog();
        let aggregate = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(8.0).unwrap()),
            Some(composition(&a, &b, CompositionCharacterization::Complete)),
        ).unwrap();
        let refined = aggregate.propose_mass_refinement(policy(), &catalog).unwrap();
        let mixed = MixedResolutionPool::new(
            refined.allocations().to_vec(),
            MassKg::new(0.0).unwrap(),
            refined.evidence().clone(),
        ).unwrap();
        let coarsened = mixed.propose_mass_coarsening(policy()).unwrap();
        assert_eq!(
            coarsened.aggregate().composition().unwrap().composition().characterization(),
            CompositionCharacterization::Complete,
        );
        assert_eq!(coarsened.aggregate().total_quantity(), MaterialQuantity::Mass(MassKg::new(8.0).unwrap()));
    }

    #[test]
    fn mixed_pool_rejects_duplicate_material_versions_and_non_mass_entries() {
        let id = MaterialDefinitionId::new("mixed.duplicate").unwrap();
        let entry = MaterialInventoryEntry::new(
            id.clone(), 1, MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
        ).unwrap();
        let evidence = CompositionEvidence::new("fixture:mixed", "validation").unwrap();
        assert!(matches!(
            MixedResolutionPool::new(vec![entry.clone(), entry], MassKg::new(1.0).unwrap(), evidence.clone()),
            Err(MixedResolutionPoolError::DuplicateMaterialVersion),
        ));
        let non_mass = MaterialInventoryEntry::new(
            id, 2, MaterialQuantity::Count(1),
        ).unwrap();
        let mixed = MixedResolutionPool::new(
            vec![non_mass], MassKg::new(1.0).unwrap(), evidence,
        ).unwrap();
        assert_eq!(
            mixed.propose_mass_coarsening(policy()),
            Err(CoarseningError::UnsupportedQuantityBasis),
        );
    }

    #[test]
    fn bounded_quantity_composition_preserves_amount_and_count_bases_without_conversion() {
        use crate::quantity::MaterialQuantityBasis;

        let amount = BoundedQuantityComposition::new(
            MaterialQuantityBasis::AmountOfSubstance,
            CompositionCharacterization::Partial,
            vec![
                BoundedQuantityConstituentFraction::new(
                    MaterialDefinitionId::new("molecule:a").unwrap(),
                    1,
                    BoundedQuantityFraction::new(0.2, 0.4).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        assert_eq!(amount.basis(), MaterialQuantityBasis::AmountOfSubstance);
        assert_eq!(
            amount.unresolved_remainder_fraction().unwrap(),
            BoundedQuantityFraction::new(0.6, 0.8).unwrap(),
        );

        let count = BoundedQuantityComposition::new(
            MaterialQuantityBasis::Count,
            CompositionCharacterization::Complete,
            vec![
                BoundedQuantityConstituentFraction::new(
                    MaterialDefinitionId::new("particle:a").unwrap(),
                    1,
                    BoundedQuantityFraction::new(0.25, 0.75).unwrap(),
                ).unwrap(),
                BoundedQuantityConstituentFraction::new(
                    MaterialDefinitionId::new("particle:b").unwrap(),
                    1,
                    BoundedQuantityFraction::new(0.25, 0.75).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        assert_eq!(count.basis(), MaterialQuantityBasis::Count);
        assert_eq!(
            count.unresolved_remainder_fraction().unwrap(),
            BoundedQuantityFraction::new(0.0, 0.0).unwrap(),
        );
    }

    #[test]
    fn amount_basis_refinement_proposal_preserves_joint_allocations_and_remainder() {
        let (catalog, a, b) = catalog();
        let composition = BoundedQuantityComposition::new(
            MaterialQuantityBasis::AmountOfSubstance,
            CompositionCharacterization::Partial,
            vec![
                BoundedQuantityConstituentFraction::new(
                    a,
                    1,
                    BoundedQuantityFraction::new(0.25, 0.5).unwrap(),
                ).unwrap(),
                BoundedQuantityConstituentFraction::new(
                    b,
                    1,
                    BoundedQuantityFraction::new(0.25, 0.5).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        let pool = AdaptiveMaterialPool::new_with_quantity_composition(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(10.0).unwrap()),
            EvidencedQuantityComposition::new(
                composition,
                CompositionEvidence::new("fixture:amount-refinement", "amount basis refinement").unwrap(),
            ),
        ).unwrap();

        let proposal = pool.propose_amount_refinement(policy(), &catalog).unwrap();
        assert_eq!(
            proposal.source_total().minimum(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(10.0).unwrap()),
        );
        assert_eq!(proposal.allocations().len(), 2);
        assert_eq!(
            proposal.allocations()[0].quantity().minimum(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.5).unwrap()),
        );
        assert_eq!(
            proposal.allocations()[0].quantity().maximum(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap()),
        );
        assert_eq!(
            proposal.unresolved_remainder().minimum(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
        );
        assert_eq!(
            proposal.unresolved_remainder().maximum(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap()),
        );
        assert_eq!(proposal.composition().basis(), MaterialQuantityBasis::AmountOfSubstance);
        assert_eq!(proposal.evidence().source_reference(), "fixture:amount-refinement");
    }

    #[test]
    fn count_basis_refinement_remains_fail_closed_without_integer_lattice_solver() {
        let composition = BoundedQuantityComposition::new(
            MaterialQuantityBasis::Count,
            CompositionCharacterization::Complete,
            vec![
                BoundedQuantityConstituentFraction::new(
                    MaterialDefinitionId::new("particle:count-refinement").unwrap(),
                    1,
                    BoundedQuantityFraction::new(1.0, 1.0).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        let pool = AdaptiveMaterialPool::new_with_quantity_composition(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Count(10),
            EvidencedQuantityComposition::new(
                composition,
                CompositionEvidence::new("fixture:count-refinement", "discrete count").unwrap(),
            ),
        ).unwrap();
        assert_eq!(
            pool.propose_amount_refinement(policy(), &catalog().0),
            Err(BoundedRefinementError::UnsupportedQuantityBasis),
        );
    }

    #[test]
    fn adaptive_pool_retains_basis_explicit_composition_without_cross_basis_conversion() {
        let amount_composition = BoundedQuantityComposition::new(
            MaterialQuantityBasis::AmountOfSubstance,
            CompositionCharacterization::Complete,
            vec![
                BoundedQuantityConstituentFraction::new(
                    MaterialDefinitionId::new("molecule:pool-a").unwrap(),
                    1,
                    BoundedQuantityFraction::new(1.0, 1.0).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        let amount_pool = AdaptiveMaterialPool::new_with_quantity_composition(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
            EvidencedQuantityComposition::new(
                amount_composition,
                CompositionEvidence::new("fixture:amount-pool", "amount-basis composition").unwrap(),
            ),
        ).unwrap();
        assert_eq!(amount_pool.total_quantity().basis(), MaterialQuantityBasis::AmountOfSubstance);
        assert_eq!(
            amount_pool.quantity_composition().unwrap().composition().basis(),
            MaterialQuantityBasis::AmountOfSubstance,
        );
        assert_eq!(
            amount_pool.propose_mass_refinement(policy(), &catalog().0),
            Err(RefinementError::UnsupportedQuantityBasis),
        );

        let count_composition = BoundedQuantityComposition::new(
            MaterialQuantityBasis::Count,
            CompositionCharacterization::Complete,
            vec![
                BoundedQuantityConstituentFraction::new(
                    MaterialDefinitionId::new("particle:pool-a").unwrap(),
                    1,
                    BoundedQuantityFraction::new(1.0, 1.0).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        let count_pool = AdaptiveMaterialPool::new_with_quantity_composition(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Count(12),
            EvidencedQuantityComposition::new(
                count_composition,
                CompositionEvidence::new("fixture:count-pool", "count-basis composition").unwrap(),
            ),
        ).unwrap();
        assert_eq!(count_pool.total_quantity(), MaterialQuantity::Count(12));
        assert_eq!(
            count_pool.quantity_composition().unwrap().composition().basis(),
            MaterialQuantityBasis::Count,
        );
    }

    #[test]
    fn adaptive_pool_rejects_quantity_composition_basis_mismatch() {
        let composition = BoundedQuantityComposition::new(
            MaterialQuantityBasis::Count,
            CompositionCharacterization::Complete,
            vec![
                BoundedQuantityConstituentFraction::new(
                    MaterialDefinitionId::new("particle:mismatch").unwrap(),
                    1,
                    BoundedQuantityFraction::new(1.0, 1.0).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        assert_eq!(
            AdaptiveMaterialPool::new_with_quantity_composition(
                ResolutionLevel::AggregatePool,
                MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
                EvidencedQuantityComposition::new(
                    composition,
                    CompositionEvidence::new("fixture:basis-mismatch", "basis mismatch").unwrap(),
                ),
            ),
            Err(AdaptivePoolError::QuantityCompositionBasisMismatch),
        );
    }

    #[test]
    fn bounded_quantity_composition_rejects_infeasible_simplex_and_duplicate_materials() {
        let id = MaterialDefinitionId::new("molecule:duplicate").unwrap();
        let fraction = BoundedQuantityFraction::new(0.2, 0.3).unwrap();
        let first = BoundedQuantityConstituentFraction::new(id.clone(), 1, fraction).unwrap();
        let duplicate = BoundedQuantityConstituentFraction::new(id, 1, fraction).unwrap();
        assert_eq!(
            BoundedQuantityComposition::new(
                MaterialQuantityBasis::AmountOfSubstance,
                CompositionCharacterization::Complete,
                vec![first.clone()],
            ),
            Err(BoundedCompositionError::InfeasibleCompleteComposition),
        );
        assert_eq!(
            BoundedQuantityComposition::new(
                MaterialQuantityBasis::AmountOfSubstance,
                CompositionCharacterization::Partial,
                vec![first, duplicate],
            ),
            Err(BoundedCompositionError::DuplicateMaterialVersion),
        );
    }

    #[test]
    fn policy_rejects_default_above_maximum() {
        assert_eq!(
            AdaptiveResolutionPolicy::new(
                1, ResolutionLevel::AggregatePool, ResolutionLevel::DetailedChemicalSpecies, ResolutionLevel::IdentifiedMaterial,
                true, true,
            ),
            Err(ResolutionPolicyError::DefaultExceedsMaximum),
        );
    }
    #[test]
    fn policy_override_inherits_unspecified_values_and_can_narrow_child_scope() {
        let parent = policy();
        let child = AdaptiveResolutionPolicyOverride::new()
            .with_minimum_level(ResolutionLevel::FunctionalSubpool)
            .with_default_level(ResolutionLevel::IdentifiedMaterial)
            .with_maximum_level(ResolutionLevel::IdentifiedMaterial)
            .with_coarsening_enabled(false)
            .apply_to(parent)
            .unwrap();
        assert_eq!(child.schema_version(), parent.schema_version());
        assert_eq!(child.minimum_level(), ResolutionLevel::FunctionalSubpool);
        assert_eq!(child.default_level(), ResolutionLevel::IdentifiedMaterial);
        assert_eq!(child.maximum_level(), ResolutionLevel::IdentifiedMaterial);
        assert!(child.refinement_enabled());
        assert!(!child.coarsening_enabled());
    }

    #[test]
    fn policy_override_cannot_widen_parent_bounds_or_reenable_disabled_transitions() {
        let parent = AdaptiveResolutionPolicy::new(
            3,
            ResolutionLevel::FunctionalSubpool,
            ResolutionLevel::IdentifiedMaterial,
            ResolutionLevel::DetailedChemicalSpecies,
            false,
            false,
        ).unwrap();
        for override_policy in [
            AdaptiveResolutionPolicyOverride::new()
                .with_minimum_level(ResolutionLevel::AggregatePool),
            AdaptiveResolutionPolicyOverride::new()
                .with_maximum_level(ResolutionLevel::DetailedChemicalSpecies)
                .with_refinement_enabled(true),
            AdaptiveResolutionPolicyOverride::new()
                .with_coarsening_enabled(true),
        ] {
            assert_eq!(
                override_policy.apply_to(parent),
                Err(ResolutionPolicyError::OverrideWidensParent),
            );
        }
    }

    #[test]
    fn nested_state_then_process_overrides_cannot_escape_run_policy() {
        let run = policy();
        let state = AdaptiveResolutionPolicyOverride::new()
            .with_maximum_level(ResolutionLevel::IdentifiedMaterial)
            .apply_to(run)
            .unwrap();
        let process = AdaptiveResolutionPolicyOverride::new()
            .with_default_level(ResolutionLevel::FunctionalSubpool)
            .with_refinement_enabled(false)
            .apply_to(state)
            .unwrap();
        assert_eq!(process.maximum_level(), ResolutionLevel::IdentifiedMaterial);
        assert_eq!(process.default_level(), ResolutionLevel::FunctionalSubpool);
        assert!(!process.refinement_enabled());
    }

}
