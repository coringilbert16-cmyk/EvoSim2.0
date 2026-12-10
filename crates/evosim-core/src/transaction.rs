//! Authoritative transaction record metadata and in-memory uniqueness index.
//!
//! These records describe an accepted commit; this module does not apply state
//! changes or provide atomic persistence/concurrency control. See Transformation
//! Matrix Register §10.19(C–F) (AUD-089).

use std::collections::HashSet;
use std::fmt;

use crate::aggregate_chemistry::{
    AggregateCofactorDirection, AggregateInputDisposition, AggregateOutputDisposition,
    VerifiedAggregateChemicalEffect,
};
use crate::identity::{
    OperationRequestId, SnapshotId, TransactionId, TransformationDefinitionId,
};
use crate::quantity::{EnergyJoule, MaterialQuantity, MaterialQuantityBasis, MaterialQuantityInterval};
use crate::operation_execution::{OperationExecution, OperationExecutionError, OperationExecutionEventKind};
use crate::request::{OperationRequest, OperationRequestError, OperationRequestOutcome};
use crate::transformation::{
    TransformationAccountingLocation, TransformationPhaseVolumeCategory,
    TransformationPhaseVolumeDirection, TransformationPhaseVolumeDisposition,
    TransformationPhaseVolumeEffect, TransformationRegionalStructureEffect,
    RegionalStructureMaterialChange,
};
use crate::organism::{StructuralFunction, StructuralIntegrity};

/// Authoritative state domain included in one atomic transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StateChangeDomain {
    MaterialInventory,
    /// Read-only proof that a retained cofactor is present in the declared owner.
    CofactorAvailability,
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

/// Explicit non-material side-effect ledger for a pure aggregate ownership
/// partition. This operation is energy-neutral and has no cofactor ports;
/// future transformations with such effects must use a different contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregatePartitionSideEffectLedger {
    energy_delta_joules_bits: u64,
    cofactor_effect_references: Vec<String>,
}

impl AggregatePartitionSideEffectLedger {
    fn neutral() -> Self {
        Self { energy_delta_joules_bits: 0.0_f64.to_bits(), cofactor_effect_references: Vec::new() }
    }
    pub fn energy_delta(&self) -> EnergyJoule { EnergyJoule::new(f64::from_bits(self.energy_delta_joules_bits)).expect("stored energy delta is valid") }
    pub fn cofactor_effect_references(&self) -> &[String] { &self.cofactor_effect_references }
    pub fn is_energy_neutral_and_cofactor_free(&self) -> bool {
        self.energy_delta_joules_bits == 0.0_f64.to_bits() && self.cofactor_effect_references.is_empty()
    }
}

/// Typed evidence for a two-destination aggregate partition. The record
/// captures owner references, common source interval and exact complementary
/// fractions. It is not a substitute for candidate-state owner validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregatePartitionRecord {
    partition_id: String,
    definition_id: String,
    definition_version: String,
    profile_id: String,
    source_owner_reference: String,
    first_destination_owner_reference: String,
    second_destination_owner_reference: String,
    source_total: BoundedQuantitySnapshot,
    first_total: BoundedQuantitySnapshot,
    second_total: BoundedQuantitySnapshot,
    source_unresolved_remainder: BoundedQuantitySnapshot,
    first_unresolved_remainder: BoundedQuantitySnapshot,
    second_unresolved_remainder: BoundedQuantitySnapshot,
    first_fraction_bits: u64,
    second_fraction_bits: u64,
    side_effect_ledger: AggregatePartitionSideEffectLedger,
}

impl AggregatePartitionRecord {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        partition_id: impl Into<String>,
        definition_id: impl Into<String>,
        definition_version: impl Into<String>,
        profile_id: impl Into<String>,
        source_owner_reference: impl Into<String>,
        first_destination_owner_reference: impl Into<String>,
        second_destination_owner_reference: impl Into<String>,
        source_total: MaterialQuantityInterval,
        first_total: MaterialQuantityInterval,
        second_total: MaterialQuantityInterval,
        source_unresolved_remainder: MaterialQuantityInterval,
        first_unresolved_remainder: MaterialQuantityInterval,
        second_unresolved_remainder: MaterialQuantityInterval,
        first_fraction: f64,
        second_fraction: f64,
    ) -> Result<Self, TransactionError> {
        let partition_id = partition_id.into();
        let definition_id = definition_id.into();
        let definition_version = definition_version.into();
        let profile_id = profile_id.into();
        let source_owner_reference = source_owner_reference.into();
        let first_destination_owner_reference = first_destination_owner_reference.into();
        let second_destination_owner_reference = second_destination_owner_reference.into();
        if [partition_id.as_str(), definition_id.as_str(), definition_version.as_str(), profile_id.as_str(), source_owner_reference.as_str(),
            first_destination_owner_reference.as_str(), second_destination_owner_reference.as_str()]
            .iter().any(|value| value.trim().is_empty())
            || source_owner_reference == first_destination_owner_reference
            || source_owner_reference == second_destination_owner_reference
            || first_destination_owner_reference == second_destination_owner_reference
            || !first_fraction.is_finite() || !second_fraction.is_finite()
            || first_fraction <= 0.0 || second_fraction <= 0.0
            || first_fraction >= 1.0 || second_fraction >= 1.0
            || first_fraction + second_fraction != 1.0
        {
            return Err(TransactionError::InvalidAggregatePartitionRecord);
        }
        let expected_first = source_total.checked_scale_fraction_interval(first_fraction, first_fraction)
            .map_err(|_| TransactionError::InvalidAggregatePartitionRecord)?;
        let expected_second = source_total.checked_scale_fraction_interval(second_fraction, second_fraction)
            .map_err(|_| TransactionError::InvalidAggregatePartitionRecord)?;
        let expected_first_remainder = source_unresolved_remainder
            .checked_scale_fraction_interval(first_fraction, first_fraction)
            .map_err(|_| TransactionError::InvalidAggregatePartitionRecord)?;
        let expected_second_remainder = source_unresolved_remainder
            .checked_scale_fraction_interval(second_fraction, second_fraction)
            .map_err(|_| TransactionError::InvalidAggregatePartitionRecord)?;
        if first_total != expected_first || second_total != expected_second
            || first_total.checked_add(second_total)
                .map_err(|_| TransactionError::InvalidAggregatePartitionRecord)? != source_total
            || first_unresolved_remainder != expected_first_remainder
            || second_unresolved_remainder != expected_second_remainder
            || first_unresolved_remainder.checked_add(second_unresolved_remainder)
                .map_err(|_| TransactionError::InvalidAggregatePartitionRecord)? != source_unresolved_remainder
        {
            return Err(TransactionError::InvalidAggregatePartitionRecord);
        }
        Ok(Self {
            partition_id, definition_id, definition_version, profile_id,
            source_owner_reference, first_destination_owner_reference,
            second_destination_owner_reference,
            source_total: BoundedQuantitySnapshot::from_interval(source_total),
            first_total: BoundedQuantitySnapshot::from_interval(first_total),
            second_total: BoundedQuantitySnapshot::from_interval(second_total),
            source_unresolved_remainder: BoundedQuantitySnapshot::from_interval(source_unresolved_remainder),
            first_unresolved_remainder: BoundedQuantitySnapshot::from_interval(first_unresolved_remainder),
            second_unresolved_remainder: BoundedQuantitySnapshot::from_interval(second_unresolved_remainder),
            first_fraction_bits: first_fraction.to_bits(),
            second_fraction_bits: second_fraction.to_bits(),
            side_effect_ledger: AggregatePartitionSideEffectLedger::neutral(),
        })
    }

    pub fn partition_id(&self) -> &str { &self.partition_id }
    pub fn definition_id(&self) -> &str { &self.definition_id }
    pub fn definition_version(&self) -> &str { &self.definition_version }
    pub fn profile_id(&self) -> &str { &self.profile_id }
    pub fn source_owner_reference(&self) -> &str { &self.source_owner_reference }
    pub fn first_destination_owner_reference(&self) -> &str { &self.first_destination_owner_reference }
    pub fn second_destination_owner_reference(&self) -> &str { &self.second_destination_owner_reference }
    pub const fn source_total(&self) -> BoundedQuantitySnapshot { self.source_total }
    pub const fn first_total(&self) -> BoundedQuantitySnapshot { self.first_total }
    pub const fn second_total(&self) -> BoundedQuantitySnapshot { self.second_total }
    pub const fn source_unresolved_remainder(&self) -> BoundedQuantitySnapshot { self.source_unresolved_remainder }
    pub const fn first_unresolved_remainder(&self) -> BoundedQuantitySnapshot { self.first_unresolved_remainder }
    pub const fn second_unresolved_remainder(&self) -> BoundedQuantitySnapshot { self.second_unresolved_remainder }
    pub fn first_fraction(&self) -> f64 { f64::from_bits(self.first_fraction_bits) }
    pub fn second_fraction(&self) -> f64 { f64::from_bits(self.second_fraction_bits) }
    pub fn side_effect_ledger(&self) -> &AggregatePartitionSideEffectLedger { &self.side_effect_ledger }
}

/// Typed distinction between input and output accounting dispositions in
/// an aggregate-chemical transaction port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregateChemicalPortDisposition {
    Input(AggregateInputDisposition),
    Output(AggregateOutputDisposition),
}

/// One proof-bound material port retained in an aggregate chemistry
/// transaction. Quantity endpoints are bit-preserved; owner location and
/// direction-specific disposition remain typed rather than debug strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregateChemicalPortRecord {
    port_id: String,
    owner_reference: String,
    material_id: String,
    material_version: u32,
    accounting_location: TransformationAccountingLocation,
    disposition: AggregateChemicalPortDisposition,
    quantity: BoundedQuantitySnapshot,
}

impl AggregateChemicalPortRecord {
    fn from_input(input: &crate::aggregate_chemistry::AggregateChemicalInput) -> Result<Self, TransactionError> {
        let location = input.accounting_location()
            .ok_or(TransactionError::InvalidAggregateChemicalEffectRecord)?;
        Ok(Self {
            port_id: input.port_id().to_owned(),
            owner_reference: input.owner_ref().to_owned(),
            material_id: input.material().material_id().as_str().to_owned(),
            material_version: input.material().material_version(),
            accounting_location: location,
            disposition: AggregateChemicalPortDisposition::Input(input.disposition()),
            quantity: BoundedQuantitySnapshot::from_interval(input.quantity()),
        })
    }

    fn from_output(output: &crate::aggregate_chemistry::AggregateChemicalOutput) -> Result<Self, TransactionError> {
        let location = output.accounting_location()
            .ok_or(TransactionError::InvalidAggregateChemicalEffectRecord)?;
        Ok(Self {
            port_id: output.port_id().to_owned(),
            owner_reference: output.owner_ref().to_owned(),
            material_id: output.material().material_id().as_str().to_owned(),
            material_version: output.material().material_version(),
            accounting_location: location,
            disposition: AggregateChemicalPortDisposition::Output(output.disposition()),
            quantity: BoundedQuantitySnapshot::from_interval(output.quantity()),
        })
    }

    pub fn port_id(&self) -> &str { &self.port_id }
    pub fn owner_reference(&self) -> &str { &self.owner_reference }
    pub fn material_id(&self) -> &str { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn accounting_location(&self) -> TransformationAccountingLocation { self.accounting_location }
    pub const fn disposition(&self) -> AggregateChemicalPortDisposition { self.disposition }
    pub const fn quantity(&self) -> BoundedQuantitySnapshot { self.quantity }
}

/// Exact, owner-resolved cofactor effect retained in the aggregate
/// chemistry transaction. Quantities are stored as bit-exact bounded values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregateChemicalCofactorRecord {
    owner_reference: String,
    material_id: String,
    material_version: u32,
    accounting_location: TransformationAccountingLocation,
    direction: AggregateCofactorDirection,
    quantity: BoundedQuantitySnapshot,
    state_change_reference: String,
    evidence_reference: String,
}

impl AggregateChemicalCofactorRecord {
    fn from_effect(
        effect: &crate::aggregate_chemistry::AggregateCofactorEffect,
    ) -> Result<Self, TransactionError> {
        Ok(Self {
            owner_reference: effect.owner_ref().to_owned(),
            material_id: effect.material().material_id().as_str().to_owned(),
            material_version: effect.material().material_version(),
            accounting_location: effect.accounting_location()
                .ok_or(TransactionError::InvalidAggregateChemicalEffectRecord)?,
            direction: effect.direction(),
            quantity: BoundedQuantitySnapshot::from_interval(effect.quantity()),
            state_change_reference: effect.state_change_reference()
                .ok_or(TransactionError::InvalidAggregateChemicalEffectRecord)?
                .to_owned(),
            evidence_reference: effect.evidence_reference().to_owned(),
        })
    }

    pub fn owner_reference(&self) -> &str { &self.owner_reference }
    pub fn material_id(&self) -> &str { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn accounting_location(&self) -> TransformationAccountingLocation {
        self.accounting_location
    }
    pub const fn direction(&self) -> AggregateCofactorDirection { self.direction }
    pub const fn quantity(&self) -> BoundedQuantitySnapshot { self.quantity }
    pub fn state_change_reference(&self) -> &str { &self.state_change_reference }
    pub fn evidence_reference(&self) -> &str { &self.evidence_reference }
}

/// One exact source-to-output edge retained in the transaction ledger.
/// This preserves the transformation mapping instead of flattening sibling
/// outputs into an independently spendable marginal composition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregateChemicalMappingRecord {
    source_material_id: String,
    source_material_version: u32,
    output_material_id: String,
    output_material_version: u32,
    mass_yield_bits: u64,
    disposition: AggregateOutputDisposition,
}

impl AggregateChemicalMappingRecord {
    pub fn source_material_id(&self) -> &str { &self.source_material_id }
    pub const fn source_material_version(&self) -> u32 { self.source_material_version }
    pub fn output_material_id(&self) -> &str { &self.output_material_id }
    pub const fn output_material_version(&self) -> u32 { self.output_material_version }
    pub fn mass_yield_per_unit_source(&self) -> f64 { f64::from_bits(self.mass_yield_bits) }
    pub const fn disposition(&self) -> AggregateOutputDisposition { self.disposition }
}

/// Typed provenance and complete material/uncertainty ledger for one
/// verifier-bound aggregate chemical effect. This record is attached to the
/// transaction so commit validation can compare it with the staged proposal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregateChemicalEffectRecord {
    definition_id: String,
    definition_version: u32,
    profile_id: String,
    profile_version: u32,
    source_snapshot_reference: String,
    proof_reference: String,
    method_reference: String,
    material_catalog_version: String,
    source_total: BoundedQuantitySnapshot,
    source_composition: Vec<(String, u32, u64, u64)>,
    unresolved_remainder: BoundedQuantitySnapshot,
    source_to_output_mapping: Vec<AggregateChemicalMappingRecord>,
    inputs: Vec<AggregateChemicalPortRecord>,
    outputs: Vec<AggregateChemicalPortRecord>,
    energy_consumed_joules_bits: u64,
    energy_produced_joules_bits: u64,
    energy_evidence_reference: String,
    physical_energy_owner_reference: Option<String>,
    physical_energy_state_change_reference: Option<String>,
    physical_energy_effect_evidence_reference: Option<String>,
    atp_owner_reference: Option<String>,
    atp_consumed_mol_bits: Option<u64>,
    atp_produced_mol_bits: Option<u64>,
    atp_state_change_reference: Option<String>,
    atp_evidence_reference: Option<String>,
    cofactor_effect_references: Vec<String>,
    cofactor_effects: Vec<AggregateChemicalCofactorRecord>,
    phase_volume_effects: Vec<PhaseVolumeEffectRecord>,
}

impl AggregateChemicalEffectRecord {
    pub fn from_verified_effect(
        effect: &VerifiedAggregateChemicalEffect,
        profile_version: u32,
    ) -> Result<Self, TransactionError> {
        if profile_version == 0 {
            return Err(TransactionError::InvalidAggregateChemicalEffectRecord);
        }
        let proposal = effect.proposal();
        let proof = effect.proof();
        let source_to_output_mapping = proof.transformations().iter().flat_map(|rule| {
            rule.outputs().iter().map(move |output| AggregateChemicalMappingRecord {
                source_material_id: rule.source().material_id().as_str().to_owned(),
                source_material_version: rule.source().material_version(),
                output_material_id: output.material().material_id().as_str().to_owned(),
                output_material_version: output.material().material_version(),
                mass_yield_bits: output.mass_yield_per_unit_source().to_bits(),
                disposition: output.disposition(),
            })
        }).collect();
        let source_composition = proof.source_composition().constituents().iter().map(|constituent| (
            constituent.material_id().as_str().to_owned(),
            constituent.material_version(),
            constituent.fraction().minimum().to_bits(),
            constituent.fraction().maximum().to_bits(),
        )).collect();
        let inputs = proposal.inputs().iter()
            .map(AggregateChemicalPortRecord::from_input)
            .collect::<Result<Vec<_>, _>>()?;
        let outputs = proposal.outputs().iter()
            .map(AggregateChemicalPortRecord::from_output)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            definition_id: proposal.definition().definition_id().as_str().to_owned(),
            definition_version: proposal.definition().definition_version(),
            profile_id: proposal.definition().profile_id().as_str().to_owned(),
            profile_version,
            source_snapshot_reference: proposal.feasible_set_evidence().source_snapshot_ref().to_owned(),
            proof_reference: proposal.feasible_set_evidence().proof_reference().to_owned(),
            method_reference: proof.method().to_owned(),
            material_catalog_version: proof.catalog_version().as_str().to_owned(),
            source_total: BoundedQuantitySnapshot::from_interval(proof.source_total()),
            source_composition,
            unresolved_remainder: BoundedQuantitySnapshot::from_interval(proof.unresolved_remainder()),
            source_to_output_mapping,
            inputs,
            outputs,
            energy_consumed_joules_bits: proposal.energy().consumed_joules().value().to_bits(),
            energy_produced_joules_bits: proposal.energy().produced_joules().value().to_bits(),
            energy_evidence_reference: proposal.energy().evidence_reference().to_owned(),
            physical_energy_owner_reference: proposal.physical_energy_effect()
                .map(|effect| effect.owner_ref().to_owned()),
            physical_energy_state_change_reference: proposal.physical_energy_effect()
                .map(|effect| effect.state_change_reference().to_owned()),
            physical_energy_effect_evidence_reference: proposal.physical_energy_effect()
                .map(|effect| effect.evidence_reference().to_owned()),
            atp_owner_reference: proposal.atp_effect().map(|effect| effect.owner_ref().to_owned()),
            atp_consumed_mol_bits: proposal.atp_effect().map(|effect| effect.consumed().value().to_bits()),
            atp_produced_mol_bits: proposal.atp_effect().map(|effect| effect.produced().value().to_bits()),
            atp_state_change_reference: proposal.atp_effect()
                .map(|effect| effect.state_change_reference().to_owned()),
            atp_evidence_reference: proposal.atp_effect()
                .map(|effect| effect.evidence_reference().to_owned()),
            cofactor_effect_references: proposal.cofactors().iter()
                .map(|effect| effect.evidence_reference().to_owned()).collect(),
            cofactor_effects: proposal.cofactors().iter()
                .map(AggregateChemicalCofactorRecord::from_effect)
                .collect::<Result<Vec<_>, _>>()?,
            phase_volume_effects: proposal.phase_volume_effects().iter()
                .map(PhaseVolumeEffectRecord::from_effect).collect(),
        })
    }

    pub fn definition_id(&self) -> &str { &self.definition_id }
    pub const fn definition_version(&self) -> u32 { self.definition_version }
    pub fn profile_id(&self) -> &str { &self.profile_id }
    pub const fn profile_version(&self) -> u32 { self.profile_version }
    pub fn source_snapshot_reference(&self) -> &str { &self.source_snapshot_reference }
    pub fn proof_reference(&self) -> &str { &self.proof_reference }
    pub fn method_reference(&self) -> &str { &self.method_reference }
    pub fn material_catalog_version(&self) -> &str { &self.material_catalog_version }
    pub const fn source_total(&self) -> BoundedQuantitySnapshot { self.source_total }
    pub fn source_composition(&self) -> &[(String, u32, u64, u64)] { &self.source_composition }
    pub const fn unresolved_remainder(&self) -> BoundedQuantitySnapshot { self.unresolved_remainder }
    pub fn source_to_output_mapping(&self) -> &[AggregateChemicalMappingRecord] { &self.source_to_output_mapping }
    pub fn inputs(&self) -> &[AggregateChemicalPortRecord] { &self.inputs }
    pub fn outputs(&self) -> &[AggregateChemicalPortRecord] { &self.outputs }
    pub fn energy_consumed_joules(&self) -> EnergyJoule { EnergyJoule::new(f64::from_bits(self.energy_consumed_joules_bits)).expect("stored energy is valid") }
    pub fn energy_produced_joules(&self) -> EnergyJoule { EnergyJoule::new(f64::from_bits(self.energy_produced_joules_bits)).expect("stored energy is valid") }
    pub fn energy_evidence_reference(&self) -> &str { &self.energy_evidence_reference }
    pub fn physical_energy_owner_reference(&self) -> Option<&str> {
        self.physical_energy_owner_reference.as_deref()
    }
    pub fn physical_energy_state_change_reference(&self) -> Option<&str> {
        self.physical_energy_state_change_reference.as_deref()
    }
    pub fn physical_energy_effect_evidence_reference(&self) -> Option<&str> {
        self.physical_energy_effect_evidence_reference.as_deref()
    }
    pub fn atp_owner_reference(&self) -> Option<&str> { self.atp_owner_reference.as_deref() }
    pub fn atp_consumed_mol(&self) -> Option<f64> {
        self.atp_consumed_mol_bits.map(f64::from_bits)
    }
    pub fn atp_produced_mol(&self) -> Option<f64> {
        self.atp_produced_mol_bits.map(f64::from_bits)
    }
    pub fn atp_state_change_reference(&self) -> Option<&str> {
        self.atp_state_change_reference.as_deref()
    }
    pub fn atp_evidence_reference(&self) -> Option<&str> {
        self.atp_evidence_reference.as_deref()
    }
    pub fn cofactor_effect_references(&self) -> &[String] { &self.cofactor_effect_references }
    pub fn cofactor_effects(&self) -> &[AggregateChemicalCofactorRecord] { &self.cofactor_effects }
    pub fn phase_volume_effects(&self) -> &[PhaseVolumeEffectRecord] { &self.phase_volume_effects }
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

/// Exact quantity representation retained in a regional structure transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionalStructureQuantityRecord {
    AmountOfSubstanceBits(u64),
    MassBits(u64),
    Count(u64),
}

impl RegionalStructureQuantityRecord {
    fn from_quantity(quantity: MaterialQuantity) -> Self {
        match quantity {
            MaterialQuantity::Amount(value) => Self::AmountOfSubstanceBits(value.value().to_bits()),
            MaterialQuantity::Mass(value) => Self::MassBits(value.value().to_bits()),
            MaterialQuantity::Count(value) => Self::Count(value),
        }
    }
    pub const fn basis(self) -> MaterialQuantityBasis {
        match self {
            Self::AmountOfSubstanceBits(_) => MaterialQuantityBasis::AmountOfSubstance,
            Self::MassBits(_) => MaterialQuantityBasis::Mass,
            Self::Count(_) => MaterialQuantityBasis::Count,
        }
    }
    pub const fn value_bits_or_count(self) -> u64 {
        match self { Self::AmountOfSubstanceBits(v) | Self::MassBits(v) | Self::Count(v) => v }
    }
}

/// AUD-089 evidence for one exact region-localized structural material delta
/// and its condition transition. This is transaction evidence, not a second
/// material ledger; regional allocations on organism state remain authoritative.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionalStructureEffectRecord {
    structure_id: String,
    region_id: String,
    material_id: String,
    material_version: u32,
    quantity: RegionalStructureQuantityRecord,
    material_change: RegionalStructureMaterialChange,
    expected_integrity: StructuralIntegrity,
    expected_function: StructuralFunction,
    next_integrity: StructuralIntegrity,
    next_function: StructuralFunction,
}

impl RegionalStructureEffectRecord {
    pub fn from_effect(effect: &TransformationRegionalStructureEffect) -> Self {
        Self {
            structure_id: effect.structure_id().to_owned(),
            region_id: effect.region_id().to_owned(),
            material_id: effect.material_id().as_str().to_owned(),
            material_version: effect.material_version(),
            quantity: RegionalStructureQuantityRecord::from_quantity(effect.quantity()),
            material_change: effect.material_change(),
            expected_integrity: effect.expected_integrity(),
            expected_function: effect.expected_function(),
            next_integrity: effect.next_integrity(),
            next_function: effect.next_function(),
        }
    }
    pub fn structure_id(&self) -> &str { &self.structure_id }
    pub fn region_id(&self) -> &str { &self.region_id }
    pub fn material_id(&self) -> &str { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn quantity(&self) -> RegionalStructureQuantityRecord { self.quantity }
    pub const fn material_change(&self) -> RegionalStructureMaterialChange { self.material_change }
    pub const fn expected_integrity(&self) -> StructuralIntegrity { self.expected_integrity }
    pub const fn expected_function(&self) -> StructuralFunction { self.expected_function }
    pub const fn next_integrity(&self) -> StructuralIntegrity { self.next_integrity }
    pub const fn next_function(&self) -> StructuralFunction { self.next_function }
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
    aggregate_chemical_effect: Option<AggregateChemicalEffectRecord>,
    regional_structure_effects: Vec<RegionalStructureEffectRecord>,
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
            aggregate_chemical_effect: None,
            regional_structure_effects: Vec::new(),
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
    pub fn aggregate_chemical_effect(&self) -> Option<&AggregateChemicalEffectRecord> { self.aggregate_chemical_effect.as_ref() }
    pub fn regional_structure_effects(&self) -> &[RegionalStructureEffectRecord] { &self.regional_structure_effects }
    pub fn with_regional_structure_effects(
        mut self,
        effects: &[TransformationRegionalStructureEffect],
    ) -> Self {
        self.regional_structure_effects = effects.iter().map(RegionalStructureEffectRecord::from_effect).collect();
        self
    }
    pub fn matches_regional_structure_effects(
        &self,
        effects: &[TransformationRegionalStructureEffect],
    ) -> bool {
        self.regional_structure_effects == effects.iter().map(RegionalStructureEffectRecord::from_effect).collect::<Vec<_>>()
    }
    pub fn with_aggregate_chemical_effect(mut self, record: AggregateChemicalEffectRecord) -> Self {
        self.aggregate_chemical_effect = Some(record);
        self
    }
    pub fn matches_aggregate_chemical_effect(&self, record: &AggregateChemicalEffectRecord) -> bool {
        self.aggregate_chemical_effect.as_ref() == Some(record)
    }
    pub fn matches_aggregate_chemical_phase_volume_effects(
        &self,
        record: &AggregateChemicalEffectRecord,
    ) -> bool {
        self.phase_volume_effects == record.phase_volume_effects
    }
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

    #[cfg(test)]
    pub(crate) fn seed_transaction_for_test(
        &mut self,
        transaction: Transaction,
    ) -> Result<(), TransactionError> {
        self.transactions.register(transaction)
    }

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
        self.commit_inner(expected_basis, resulting_revision, candidate_value, request, execution, transaction, false, false, false)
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
        self.commit_inner(expected_basis, resulting_revision, candidate_value, request, execution, transaction, true, false, false)
    }

    /// Internal aggregate-partition publication path. Runtime callers may
    /// reach this only after proving the three owner replacements, shared
    /// lineage, profile/definition pins and conservation record.
    pub(crate) fn commit_aggregate_partition(
        &mut self,
        expected_basis: &SnapshotId,
        resulting_revision: SnapshotId,
        candidate_value: S,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<(), AtomicCommitError> {
        self.commit_inner(expected_basis, resulting_revision, candidate_value, request, execution, transaction, false, true, false)
    }

    /// Internal aggregate-chemistry publication path. The domain staging
    /// layer must validate and materialize every correlated sibling output
    /// before it can submit the matching proof-bound transaction record here.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn commit_aggregate_chemical_effect(
        &mut self,
        expected_basis: &SnapshotId,
        resulting_revision: SnapshotId,
        candidate_value: S,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
        expected_record: &AggregateChemicalEffectRecord,
    ) -> Result<(), AtomicCommitError> {
        if !transaction.matches_aggregate_chemical_effect(expected_record)
            || !transaction.matches_aggregate_chemical_phase_volume_effects(expected_record)
        {
            return Err(AtomicCommitError::AggregateChemicalEffectRecordMismatch);
        }
        // Every supported occupancy delta must be represented by its exact
        // PhaseVolume state-change reference in the same transaction.
        for effect in expected_record.phase_volume_effects() {
            if let PhaseVolumeEffectRecordDisposition::Supported {
                state_change_reference, ..
            } = effect.disposition()
            {
                if !transaction.state_changes().iter().any(|change| {
                    change.domain() == StateChangeDomain::PhaseVolume
                        && change.reference() == state_change_reference
                }) {
                    return Err(AtomicCommitError::AggregateChemicalEffectRecordMismatch);
                }
            }
        }
        if let Some(reference) = expected_record.physical_energy_state_change_reference() {
            if !transaction.state_changes().iter().any(|change| {
                change.domain() == StateChangeDomain::Energy
                    && change.reference() == reference
            }) {
                return Err(AtomicCommitError::AggregateChemicalEffectRecordMismatch);
            }
        }
        if let Some(reference) = expected_record.atp_state_change_reference() {
            if !transaction.state_changes().iter().any(|change| {
                change.domain() == StateChangeDomain::Energy
                    && change.reference() == reference
            }) {
                return Err(AtomicCommitError::AggregateChemicalEffectRecordMismatch);
            }
        }
        for effect in expected_record.cofactor_effects() {
            let expected_domain = if effect.direction() == AggregateCofactorDirection::Retained {
                StateChangeDomain::CofactorAvailability
            } else {
                StateChangeDomain::MaterialInventory
            };
            if !transaction.state_changes().iter().any(|change| {
                change.domain() == expected_domain
                    && change.reference() == effect.state_change_reference()
            }) {
                return Err(AtomicCommitError::AggregateChemicalEffectRecordMismatch);
            }
        }
        self.commit_inner(
            expected_basis, resulting_revision, candidate_value, request, execution,
            transaction, false, false, true,
        )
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
        allow_aggregate_chemical_effect: bool,
    ) -> Result<(), AtomicCommitError> {
        if let Some(record) = transaction.aggregate_partition() {
            if record.definition_id() != transaction.definition_id().as_str()
                || record.definition_version() != transaction.definition_version()
            {
                return Err(AtomicCommitError::TransactionStateReferenceMismatch);
            }
            if !allow_aggregate_partition {
                return Err(AtomicCommitError::SpecializedCommitRequired);
            }
        }
        if transaction.bounded_pool_transfer().is_some() && !allow_bounded_pool_transfer {
            return Err(AtomicCommitError::SpecializedCommitRequired);
        }
        if let Some(record) = transaction.aggregate_chemical_effect() {
            if record.definition_id() != transaction.definition_id().as_str()
                || format!("v{}", record.definition_version()) != transaction.definition_version()
            {
                return Err(AtomicCommitError::TransactionStateReferenceMismatch);
            }
            if !allow_aggregate_chemical_effect {
                return Err(AtomicCommitError::SpecializedCommitRequired);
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
    AggregatePartitionRecordMismatch,
    AggregateChemicalEffectRecordMismatch,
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
            Self::SpecializedCommitRequired => f.write_str("typed bounded-pool transfers and aggregate partitions must use their specialized candidate validator"),
            Self::AggregatePartitionRecordMismatch => f.write_str("aggregate partition transaction evidence does not match the staged partition record"),
            Self::AggregateChemicalEffectRecordMismatch => f.write_str("aggregate chemical transaction evidence does not match the staged effect record"),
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
    InvalidAggregateChemicalEffectRecord,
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
            Self::InvalidAggregatePartitionRecord => f.write_str("aggregate partition record has invalid owners, fractions, or non-conservative destination intervals"),
            Self::InvalidAggregateChemicalEffectRecord => f.write_str("aggregate chemical effect record is missing verified proof, typed ports, or exact provenance"),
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

    fn mass_interval(minimum: f64, maximum: f64) -> MaterialQuantityInterval {
        use crate::quantity::{MassKg, MaterialQuantity};
        MaterialQuantityInterval::new(
            MaterialQuantity::Mass(MassKg::new(minimum).unwrap()),
            MaterialQuantity::Mass(MassKg::new(maximum).unwrap()),
        ).unwrap()
    }

    #[test]
    fn aggregate_partition_record_requires_shared_conservative_fractional_outputs() {
        let record = AggregatePartitionRecord::new(
            "partition:1", "transform:partition", "v3", "profile:general", "owner:source", "owner:first", "owner:second",
            mass_interval(10.0, 20.0), mass_interval(3.0, 6.0),
            mass_interval(7.0, 14.0), mass_interval(2.0, 4.0),
            mass_interval(0.6, 1.2), mass_interval(1.4, 2.8), 0.3, 0.7,
        ).unwrap();
        assert_eq!(record.partition_id(), "partition:1");
        assert_eq!(record.source_owner_reference(), "owner:source");
        assert_eq!(record.first_fraction() + record.second_fraction(), 1.0);
    }

    #[test]
    fn aggregate_partition_record_rejects_independent_or_nonconservative_outputs() {
        assert_eq!(
            AggregatePartitionRecord::new(
                "partition:1", "transform:partition", "v3", "profile:general", "owner:source", "owner:first", "owner:second",
                mass_interval(10.0, 20.0), mass_interval(3.0, 6.0),
                mass_interval(6.0, 12.0), mass_interval(2.0, 4.0),
                mass_interval(0.6, 1.2), mass_interval(1.4, 2.8), 0.3, 0.7,
            ),
            Err(TransactionError::InvalidAggregatePartitionRecord),
        );
        assert_eq!(
            AggregatePartitionRecord::new(
                "partition:1", "transform:partition", "v3", "profile:general", "owner:source", "owner:first", "owner:second",
                mass_interval(10.0, 20.0), mass_interval(3.0, 6.0),
                mass_interval(7.0, 14.0), mass_interval(2.0, 4.0),
                mass_interval(0.6, 1.2), mass_interval(1.4, 2.8), 0.3, 0.6,
            ),
            Err(TransactionError::InvalidAggregatePartitionRecord),
        );
        assert_eq!(
            AggregatePartitionRecord::new(
                "partition:1", "transform:partition", "v3", "profile:general", "owner:source", "owner:first", "owner:first",
                mass_interval(10.0, 20.0), mass_interval(3.0, 6.0),
                mass_interval(7.0, 14.0), mass_interval(2.0, 4.0),
                mass_interval(0.6, 1.2), mass_interval(1.4, 2.8), 0.3, 0.7,
            ),
            Err(TransactionError::InvalidAggregatePartitionRecord),
        );
    }

    #[test]
    fn aggregate_partition_record_cannot_use_generic_commit_path() {
        let mut request = request();
        let mut execution = execution(&request);
        let record = AggregatePartitionRecord::new(
            "partition:commit-gate", "d1", "v1", "profile:general",
            "owner:source", "owner:first", "owner:second",
            mass_interval(10.0, 20.0), mass_interval(3.0, 6.0),
            mass_interval(7.0, 14.0), mass_interval(2.0, 4.0),
            mass_interval(0.6, 1.2), mass_interval(1.4, 2.8), 0.3, 0.7,
        ).unwrap();
        let transaction = transaction(&request, &execution).with_aggregate_partition(record);
        let basis = id("state:before-10", SnapshotId::new);
        let resulting = id("state:after-10", SnapshotId::new);
        let mut state = VersionedState::new(basis.clone(), ());
        assert_eq!(
            state.commit(&basis, resulting, (), &mut request, &mut execution, transaction),
            Err(AtomicCommitError::SpecializedCommitRequired),
        );
        assert_eq!(state.revision(), &basis);
        assert!(state.transactions().transactions().is_empty());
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


#[cfg(test)]
mod regional_structure_effect_record_tests {
    use super::*;
    use crate::identity::MaterialDefinitionId;
    use crate::organism::{StructuralFunction, StructuralIntegrity};
    use crate::quantity::AmountOfSubstanceMol;
    use crate::transformation::{RegionalStructureMaterialChange, TransformationRegionalStructureEffect};

    #[test]
    fn regional_structure_record_preserves_exact_typed_damage_and_repair_trace() {
        let effect = TransformationRegionalStructureEffect::new(
            "structure:founder-pg",
            "region:septal-1",
            MaterialDefinitionId::new("material:pg-subunit").unwrap(),
            7,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.125).unwrap()),
            RegionalStructureMaterialChange::Remove,
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
            StructuralIntegrity::Damaged,
            StructuralFunction::Impaired,
        ).unwrap();

        let record = RegionalStructureEffectRecord::from_effect(&effect);
        assert_eq!(record.structure_id(), "structure:founder-pg");
        assert_eq!(record.region_id(), "region:septal-1");
        assert_eq!(record.material_id(), "material:pg-subunit");
        assert_eq!(record.material_version(), 7);
        assert_eq!(
            record.quantity(),
            RegionalStructureQuantityRecord::AmountOfSubstanceBits(0.125_f64.to_bits()),
        );
        assert_eq!(record.quantity().basis(), MaterialQuantityBasis::AmountOfSubstance);
        assert_eq!(record.material_change(), RegionalStructureMaterialChange::Remove);
        assert_eq!(record.expected_integrity(), StructuralIntegrity::Intact);
        assert_eq!(record.expected_function(), StructuralFunction::Functional);
        assert_eq!(record.next_integrity(), StructuralIntegrity::Damaged);
        assert_eq!(record.next_function(), StructuralFunction::Impaired);
    }
}
