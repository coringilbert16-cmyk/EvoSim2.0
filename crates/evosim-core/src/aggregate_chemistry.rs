//! Typed, non-executable contract records for aggregate-native chemistry.
//!
//! This first implementation increment defines the accounting boundary only.
//! It deliberately does not claim to prove an operation over a bounded
//! composition, stage inventory, or authorize runtime mutation. A separate
//! verifier must establish the complete feasible-set mapping before any
//! proposal built from these records can become executable.

use crate::{
    aggregate_feasible_set::AggregateFeasibleSetProof,
    identity::{ProfileId, TransformationDefinitionId},
    organism::MaterialDefinitionReference,
    quantity::{AmountOfSubstanceMol, EnergyJoule, MaterialQuantity, MaterialQuantityBasis, MaterialQuantityInterval},
    transformation::{
        TransformationAccountingLocation, TransformationPhaseVolumeDisposition,
        TransformationPhaseVolumeEffect,
    },
};

/// Operation family is explicit so ownership partitioning cannot be mistaken
/// for chemical conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregateChemicalOperationKind {
    ChemicalConversion,
}

/// Immutable identity and authorization scope for one aggregate chemical
/// operation. Catalog membership and version pinning are runtime checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregateChemicalEffectDefinition {
    definition_id: TransformationDefinitionId,
    definition_version: u32,
    profile_id: ProfileId,
    operation_kind: AggregateChemicalOperationKind,
}

impl AggregateChemicalEffectDefinition {
    pub fn new(
        definition_id: TransformationDefinitionId,
        definition_version: u32,
        profile_id: ProfileId,
        operation_kind: AggregateChemicalOperationKind,
    ) -> Result<Self, AggregateChemicalEffectError> {
        if definition_version == 0 {
            return Err(AggregateChemicalEffectError::ZeroDefinitionVersion);
        }
        Ok(Self { definition_id, definition_version, profile_id, operation_kind })
    }

    pub fn definition_id(&self) -> &TransformationDefinitionId { &self.definition_id }
    pub const fn definition_version(&self) -> u32 { self.definition_version }
    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub const fn operation_kind(&self) -> AggregateChemicalOperationKind { self.operation_kind }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregateInputDisposition {
    Consumed,
    Transferred,
    Retained,
    Observed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregateOutputDisposition {
    Product,
    Intermediate,
    Coproduct,
    RecoverableOutput,
    Residual,
    Waste,
    StructuralIncorporation,
}

/// One fully identified input port effect. Quantity bounds remain intervals;
/// no midpoint or independently spendable marginal maximum is selected here.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregateChemicalInput {
    port_id: String,
    owner_ref: String,
    material: MaterialDefinitionReference,
    quantity: MaterialQuantityInterval,
    disposition: AggregateInputDisposition,
    accounting_location: Option<TransformationAccountingLocation>,
}

impl AggregateChemicalInput {
    pub fn new(
        port_id: impl Into<String>,
        owner_ref: impl Into<String>,
        material: MaterialDefinitionReference,
        quantity: MaterialQuantityInterval,
        disposition: AggregateInputDisposition,
    ) -> Result<Self, AggregateChemicalEffectError> {
        let port_id = port_id.into();
        let owner_ref = owner_ref.into();
        if port_id.trim().is_empty() || owner_ref.trim().is_empty() {
            return Err(AggregateChemicalEffectError::EmptyReference);
        }
        if !quantity.maximum().is_positive() {
            return Err(AggregateChemicalEffectError::NonPositiveQuantity);
        }
        Ok(Self { port_id, owner_ref, material, quantity, disposition, accounting_location: None })
    }

    /// Attach the typed inventory domain used to resolve this owner at runtime.
    /// Proof binding rejects ports that have not declared an accounting location.
    pub fn with_accounting_location(mut self, location: TransformationAccountingLocation) -> Self {
        self.accounting_location = Some(location);
        self
    }

    pub fn accounting_location(&self) -> Option<TransformationAccountingLocation> { self.accounting_location }
    pub fn port_id(&self) -> &str { &self.port_id }
    pub fn owner_ref(&self) -> &str { &self.owner_ref }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub const fn quantity(&self) -> MaterialQuantityInterval { self.quantity }
    pub const fn disposition(&self) -> AggregateInputDisposition { self.disposition }
}

/// One fully identified output port effect, including coproducts and residuals.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregateChemicalOutput {
    port_id: String,
    owner_ref: String,
    material: MaterialDefinitionReference,
    quantity: MaterialQuantityInterval,
    disposition: AggregateOutputDisposition,
    accounting_location: Option<TransformationAccountingLocation>,
}

impl AggregateChemicalOutput {
    pub fn new(
        port_id: impl Into<String>,
        owner_ref: impl Into<String>,
        material: MaterialDefinitionReference,
        quantity: MaterialQuantityInterval,
        disposition: AggregateOutputDisposition,
    ) -> Result<Self, AggregateChemicalEffectError> {
        let port_id = port_id.into();
        let owner_ref = owner_ref.into();
        if port_id.trim().is_empty() || owner_ref.trim().is_empty() {
            return Err(AggregateChemicalEffectError::EmptyReference);
        }
        if !quantity.maximum().is_positive() {
            return Err(AggregateChemicalEffectError::NonPositiveQuantity);
        }
        Ok(Self { port_id, owner_ref, material, quantity, disposition, accounting_location: None })
    }

    /// Attach the typed inventory domain used to resolve this owner at runtime.
    /// Proof binding rejects ports that have not declared an accounting location.
    pub fn with_accounting_location(mut self, location: TransformationAccountingLocation) -> Self {
        self.accounting_location = Some(location);
        self
    }

    pub fn accounting_location(&self) -> Option<TransformationAccountingLocation> { self.accounting_location }
    pub fn port_id(&self) -> &str { &self.port_id }
    pub fn owner_ref(&self) -> &str { &self.owner_ref }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub const fn quantity(&self) -> MaterialQuantityInterval { self.quantity }
    pub const fn disposition(&self) -> AggregateOutputDisposition { self.disposition }
}

/// Energy is accounted separately from material mass/amount. A non-neutral
/// effect requires an evidence reference; neutral must also be explicit.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregateEnergyEffect {
    consumed_joules: EnergyJoule,
    produced_joules: EnergyJoule,
    evidence_reference: String,
}

impl AggregateEnergyEffect {
    pub fn new(
        consumed_joules: EnergyJoule,
        produced_joules: EnergyJoule,
        evidence_reference: impl Into<String>,
    ) -> Result<Self, AggregateChemicalEffectError> {
        let evidence_reference = evidence_reference.into();
        if consumed_joules.value() < 0.0 || produced_joules.value() < 0.0
            || evidence_reference.trim().is_empty()
        {
            return Err(AggregateChemicalEffectError::InvalidSideEffect);
        }
        Ok(Self { consumed_joules, produced_joules, evidence_reference })
    }

    pub const fn consumed_joules(&self) -> EnergyJoule { self.consumed_joules }
    pub const fn produced_joules(&self) -> EnergyJoule { self.produced_joules }
    pub fn evidence_reference(&self) -> &str { &self.evidence_reference }
}

/// Physical joule effects are not ATP. This binding identifies the finite,
/// profile-scoped owner and state-change record that must be staged separately.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregatePhysicalEnergyEffect {
    owner_ref: String,
    state_change_reference: String,
    evidence_reference: String,
}

impl AggregatePhysicalEnergyEffect {
    pub fn new(
        owner_ref: impl Into<String>,
        state_change_reference: impl Into<String>,
        evidence_reference: impl Into<String>,
    ) -> Result<Self, AggregateChemicalEffectError> {
        let owner_ref = owner_ref.into();
        let state_change_reference = state_change_reference.into();
        let evidence_reference = evidence_reference.into();
        if owner_ref.trim().is_empty()
            || state_change_reference.trim().is_empty()
            || evidence_reference.trim().is_empty()
        {
            return Err(AggregateChemicalEffectError::InvalidSideEffect);
        }
        Ok(Self { owner_ref, state_change_reference, evidence_reference })
    }

    pub fn owner_ref(&self) -> &str { &self.owner_ref }
    pub fn state_change_reference(&self) -> &str { &self.state_change_reference }
    pub fn evidence_reference(&self) -> &str { &self.evidence_reference }
}

/// ATP is the model's spendable intracellular energy currency and is
/// intentionally distinct from physical energy measured in joules.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregateAtpEffect {
    owner_ref: String,
    consumed: AmountOfSubstanceMol,
    produced: AmountOfSubstanceMol,
    state_change_reference: String,
    evidence_reference: String,
}

impl AggregateAtpEffect {
    pub fn new(
        owner_ref: impl Into<String>,
        consumed: AmountOfSubstanceMol,
        produced: AmountOfSubstanceMol,
        state_change_reference: impl Into<String>,
        evidence_reference: impl Into<String>,
    ) -> Result<Self, AggregateChemicalEffectError> {
        let owner_ref = owner_ref.into();
        let state_change_reference = state_change_reference.into();
        let evidence_reference = evidence_reference.into();
        if owner_ref.trim().is_empty()
            || state_change_reference.trim().is_empty()
            || evidence_reference.trim().is_empty()
        {
            return Err(AggregateChemicalEffectError::InvalidSideEffect);
        }
        Ok(Self {
            owner_ref, consumed, produced, state_change_reference, evidence_reference,
        })
    }

    pub fn owner_ref(&self) -> &str { &self.owner_ref }
    pub const fn consumed(&self) -> AmountOfSubstanceMol { self.consumed }
    pub const fn produced(&self) -> AmountOfSubstanceMol { self.produced }
    pub fn state_change_reference(&self) -> &str { &self.state_change_reference }
    pub fn evidence_reference(&self) -> &str { &self.evidence_reference }
    pub fn is_neutral(&self) -> bool {
        self.consumed.value() == 0.0 && self.produced.value() == 0.0
    }
}

/// Cofactor inventory effects are explicit material effects, but remain in a
/// separate ledger from the principal reaction material dispositions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregateCofactorDirection {
    Consumed,
    Produced,
    Retained,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AggregateCofactorEffect {
    owner_ref: String,
    material: MaterialDefinitionReference,
    quantity: MaterialQuantityInterval,
    direction: AggregateCofactorDirection,
    accounting_location: Option<TransformationAccountingLocation>,
    state_change_reference: Option<String>,
    evidence_reference: String,
}

impl AggregateCofactorEffect {
    pub fn new(
        owner_ref: impl Into<String>,
        material: MaterialDefinitionReference,
        quantity: MaterialQuantityInterval,
        direction: AggregateCofactorDirection,
        evidence_reference: impl Into<String>,
    ) -> Result<Self, AggregateChemicalEffectError> {
        let owner_ref = owner_ref.into();
        let evidence_reference = evidence_reference.into();
        if owner_ref.trim().is_empty() || evidence_reference.trim().is_empty()
            || !quantity.maximum().is_positive()
        {
            return Err(AggregateChemicalEffectError::InvalidSideEffect);
        }
        Ok(Self {
            owner_ref, material, quantity, direction,
            accounting_location: None, state_change_reference: None, evidence_reference,
        })
    }

    /// Cofactor ownership is explicit and must resolve to this exact runtime
    /// accounting domain before the effect can be staged.
    pub fn with_accounting_location(
        mut self,
        location: TransformationAccountingLocation,
    ) -> Self {
        self.accounting_location = Some(location);
        self
    }

    pub fn owner_ref(&self) -> &str { &self.owner_ref }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub const fn quantity(&self) -> MaterialQuantityInterval { self.quantity }
    pub const fn direction(&self) -> AggregateCofactorDirection { self.direction }
    pub const fn accounting_location(&self) -> Option<TransformationAccountingLocation> {
        self.accounting_location
    }
    pub fn with_state_change_reference(mut self, reference: impl Into<String>) -> Self {
        self.state_change_reference = Some(reference.into());
        self
    }
    pub fn state_change_reference(&self) -> Option<&str> {
        self.state_change_reference.as_deref()
    }
    pub fn evidence_reference(&self) -> &str { &self.evidence_reference }
}

/// Evidence pointer describing a proposed proof. This is provenance only,
/// not a proof token and not runtime authorization. In particular, a caller
/// cannot make a proposal executable by setting descriptive booleans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregateFeasibleSetEvidence {
    source_snapshot_ref: String,
    proof_reference: String,
    method_reference: String,
}

impl AggregateFeasibleSetEvidence {
    pub fn new(
        source_snapshot_ref: impl Into<String>,
        proof_reference: impl Into<String>,
        method_reference: impl Into<String>,
    ) -> Result<Self, AggregateChemicalEffectError> {
        let source_snapshot_ref = source_snapshot_ref.into();
        let proof_reference = proof_reference.into();
        let method_reference = method_reference.into();
        if source_snapshot_ref.trim().is_empty()
            || proof_reference.trim().is_empty()
            || method_reference.trim().is_empty()
        {
            return Err(AggregateChemicalEffectError::EmptyReference);
        }
        Ok(Self { source_snapshot_ref, proof_reference, method_reference })
    }

    pub fn source_snapshot_ref(&self) -> &str { &self.source_snapshot_ref }
    pub fn proof_reference(&self) -> &str { &self.proof_reference }
    pub fn method_reference(&self) -> &str { &self.method_reference }
}

/// Structurally complete, but deliberately non-executable, aggregate chemical
/// proposal. Construction validates structure and dimensions only. A
/// verifier-created feasible-set proof must be bound separately; runtime
/// catalog authorization, side-effect validation and atomicity remain later gates.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregateChemicalEffectProposal {
    definition: AggregateChemicalEffectDefinition,
    inputs: Vec<AggregateChemicalInput>,
    outputs: Vec<AggregateChemicalOutput>,
    energy: AggregateEnergyEffect,
    atp_effect: Option<AggregateAtpEffect>,
    physical_energy_effect: Option<AggregatePhysicalEnergyEffect>,
    cofactors: Vec<AggregateCofactorEffect>,
    phase_volume_effects: Vec<TransformationPhaseVolumeEffect>,
    feasible_set_evidence: AggregateFeasibleSetEvidence,
}

impl AggregateChemicalEffectProposal {
    /// Bind the structural proposal to a verifier-created feasible-set proof.
    /// The returned object is still non-executable: runtime authorization,
    /// side-effect validation and atomic candidate publication are separate gates.
    pub fn bind_feasible_set_proof(
        self,
        proof: AggregateFeasibleSetProof,
    ) -> Result<VerifiedAggregateChemicalEffect, AggregateChemicalEffectError> {
        if self.inputs.iter().any(|input| input.accounting_location().is_none())
            || self.outputs.iter().any(|output| output.accounting_location().is_none())
        {
            return Err(AggregateChemicalEffectError::MissingAccountingLocation);
        }

        if self.feasible_set_evidence.source_snapshot_ref()
            != proof.source_evidence().source_reference()
            || self.feasible_set_evidence.method_reference() != proof.method()
        {
            return Err(AggregateChemicalEffectError::FeasibleSetProofEvidenceMismatch);
        }

        let mass_inputs: Vec<_> = self.inputs.iter().filter(|input|
            input.quantity().minimum().basis() == MaterialQuantityBasis::Mass
                && input.quantity().maximum().basis() == MaterialQuantityBasis::Mass
        ).collect();
        let mass_outputs: Vec<_> = self.outputs.iter().filter(|output|
            output.quantity().minimum().basis() == MaterialQuantityBasis::Mass
                && output.quantity().maximum().basis() == MaterialQuantityBasis::Mass
        ).collect();
        let molar_inputs: Vec<_> = self.inputs.iter().filter(|input|
            input.quantity().minimum().basis() == MaterialQuantityBasis::AmountOfSubstance
                && input.quantity().maximum().basis() == MaterialQuantityBasis::AmountOfSubstance
        ).collect();
        let molar_outputs: Vec<_> = self.outputs.iter().filter(|output|
            output.quantity().minimum().basis() == MaterialQuantityBasis::AmountOfSubstance
                && output.quantity().maximum().basis() == MaterialQuantityBasis::AmountOfSubstance
        ).collect();
        if mass_inputs.len() != proof.input_bounds().len()
            || mass_outputs.len() != proof.output_bounds().len()
            || molar_inputs.len() != proof.molar_identity_transfers().len()
            || molar_outputs.len() != proof.molar_identity_transfers().len()
        {
            return Err(AggregateChemicalEffectError::FeasibleSetProofPortMismatch);
        }

        for (material, quantity) in proof.input_bounds() {
            let matches: Vec<_> = mass_inputs.iter().filter(|input| input.material() == material).collect();
            if matches.len() != 1
                || matches[0].disposition() != AggregateInputDisposition::Consumed
                || matches[0].quantity() != *quantity
            {
                return Err(AggregateChemicalEffectError::FeasibleSetProofInputMismatch);
            }
        }

        for bound in proof.output_bounds() {
            let matches: Vec<_> = mass_outputs.iter().filter(|output| {
                output.material() == bound.material() && output.disposition() == bound.disposition()
            }).collect();
            if matches.len() != 1 || matches[0].quantity() != bound.quantity() {
                return Err(AggregateChemicalEffectError::FeasibleSetProofOutputMismatch);
            }
        }

        for transfer in proof.molar_identity_transfers() {
            let inputs: Vec<_> = molar_inputs.iter().filter(|input|
                input.port_id() == transfer.input_port_id()
            ).collect();
            let outputs: Vec<_> = molar_outputs.iter().filter(|output|
                output.port_id() == transfer.output_port_id()
            ).collect();
            let expected_quantity = MaterialQuantity::Amount(transfer.quantity());
            if inputs.len() != 1
                || outputs.len() != 1
                || inputs[0].owner_ref() != transfer.input_owner_ref()
                || outputs[0].owner_ref() != transfer.output_owner_ref()
                || inputs[0].accounting_location() != Some(transfer.input_location())
                || outputs[0].accounting_location() != Some(transfer.output_location())
                || inputs[0].material() != transfer.material()
                || outputs[0].material() != transfer.material()
                || inputs[0].disposition() != AggregateInputDisposition::Consumed
                || inputs[0].quantity().minimum() != expected_quantity
                || inputs[0].quantity().maximum() != expected_quantity
                || outputs[0].quantity().minimum() != expected_quantity
                || outputs[0].quantity().maximum() != expected_quantity
                || !matches!(
                    outputs[0].disposition(),
                    AggregateOutputDisposition::Product | AggregateOutputDisposition::Coproduct
                )
            {
                return Err(AggregateChemicalEffectError::FeasibleSetProofInputMismatch);
            }
        }

        Ok(VerifiedAggregateChemicalEffect { proposal: self, proof })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        definition: AggregateChemicalEffectDefinition,
        inputs: Vec<AggregateChemicalInput>,
        outputs: Vec<AggregateChemicalOutput>,
        energy: AggregateEnergyEffect,
        cofactors: Vec<AggregateCofactorEffect>,
        phase_volume_effects: Vec<TransformationPhaseVolumeEffect>,
        feasible_set_evidence: AggregateFeasibleSetEvidence,
    ) -> Result<Self, AggregateChemicalEffectError> {
        if inputs.is_empty() || outputs.is_empty() {
            return Err(AggregateChemicalEffectError::MissingMaterialDisposition);
        }
        let mut input_ports = std::collections::HashSet::new();
        for input in &inputs {
            if !input_ports.insert(input.port_id()) {
                return Err(AggregateChemicalEffectError::DuplicateInputPort);
            }
        }
        let mut output_ports = std::collections::HashSet::new();
        for output in &outputs {
            if !output_ports.insert(output.port_id()) {
                return Err(AggregateChemicalEffectError::DuplicateOutputPort);
            }
        }
        if cofactors.iter().any(|effect| effect.quantity().minimum().basis()
            != effect.quantity().maximum().basis())
        {
            return Err(AggregateChemicalEffectError::IncompatibleCofactorQuantityBasis);
        }
        if phase_volume_effects.iter().any(|effect| matches!(
            effect.disposition(), TransformationPhaseVolumeDisposition::Unresolved { .. }
        )) {
            return Err(AggregateChemicalEffectError::UnresolvedPhaseVolumeEffect);
        }
        Ok(Self {
            definition, inputs, outputs, energy, atp_effect: None, physical_energy_effect: None, cofactors,
            phase_volume_effects, feasible_set_evidence,
        })
    }

    pub fn with_atp_effect(mut self, effect: AggregateAtpEffect) -> Self {
        self.atp_effect = Some(effect);
        self
    }

    pub fn with_energy_effect(mut self, effect: AggregateEnergyEffect) -> Self {
        self.energy = effect;
        self
    }

    pub fn with_physical_energy_effect(
        mut self,
        effect: AggregatePhysicalEnergyEffect,
    ) -> Self {
        self.physical_energy_effect = Some(effect);
        self
    }

    pub fn with_cofactor_effect(mut self, effect: AggregateCofactorEffect) -> Self {
        self.cofactors.push(effect);
        self
    }

    pub fn with_phase_volume_effects(
        mut self,
        effects: Vec<TransformationPhaseVolumeEffect>,
    ) -> Self {
        self.phase_volume_effects = effects;
        self
    }

    pub fn definition(&self) -> &AggregateChemicalEffectDefinition { &self.definition }
    pub fn atp_effect(&self) -> Option<&AggregateAtpEffect> { self.atp_effect.as_ref() }
    pub fn physical_energy_effect(&self) -> Option<&AggregatePhysicalEnergyEffect> { self.physical_energy_effect.as_ref() }
    pub fn inputs(&self) -> &[AggregateChemicalInput] { &self.inputs }
    pub fn outputs(&self) -> &[AggregateChemicalOutput] { &self.outputs }
    pub fn energy(&self) -> &AggregateEnergyEffect { &self.energy }
    pub fn cofactors(&self) -> &[AggregateCofactorEffect] { &self.cofactors }
    pub fn phase_volume_effects(&self) -> &[TransformationPhaseVolumeEffect] { &self.phase_volume_effects }
    pub fn feasible_set_evidence(&self) -> &AggregateFeasibleSetEvidence { &self.feasible_set_evidence }

    /// A structural proposal is never executable, even after proof binding.
    /// Runtime authorization and atomic candidate publication are separate gates.
    pub const fn is_runtime_executable(&self) -> bool { false }
}


/// A proposal whose material ports have been reconciled against a
/// verifier-created complete-feasible-set proof. This binding is not runtime
/// authorization and cannot be committed until the runtime gate is implemented.
#[derive(Debug, Clone, PartialEq)]
pub struct VerifiedAggregateChemicalEffect {
    proposal: AggregateChemicalEffectProposal,
    proof: AggregateFeasibleSetProof,
}

impl VerifiedAggregateChemicalEffect {
    pub fn proposal(&self) -> &AggregateChemicalEffectProposal { &self.proposal }
    pub fn proof(&self) -> &AggregateFeasibleSetProof { &self.proof }
    pub const fn is_runtime_executable(&self) -> bool { false }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregateChemicalEffectError {
    ZeroDefinitionVersion,
    EmptyReference,
    NonPositiveQuantity,
    InvalidSideEffect,
    MissingMaterialDisposition,
    DuplicateInputPort,
    DuplicateOutputPort,
    IncompatibleCofactorQuantityBasis,
    UnresolvedPhaseVolumeEffect,
    MissingAccountingLocation,
    UnsupportedEnergyBasis,
    FeasibleSetProofEvidenceMismatch,
    FeasibleSetProofPortMismatch,
    FeasibleSetProofInputMismatch,
    FeasibleSetProofOutputMismatch,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        identity::{MaterialDefinitionId, ProfileId, TransformationDefinitionId},
        organism::MaterialDefinitionReference,
        quantity::{AmountOfSubstanceMol, MaterialQuantity},
        transformation::TransformationAccountingLocation,
    };

    fn amount_interval(minimum: f64, maximum: f64) -> MaterialQuantityInterval {
        MaterialQuantityInterval::new(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(minimum).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(maximum).unwrap()),
        ).unwrap()
    }

    fn material(id: &str) -> MaterialDefinitionReference {
        MaterialDefinitionReference::new(MaterialDefinitionId::new(id).unwrap(), 1).unwrap()
    }

    #[test]
    fn proposal_records_all_disposition_ledgers_without_authorizing_execution() {
        let definition = AggregateChemicalEffectDefinition::new(
            TransformationDefinitionId::new("test.aggregate-conversion").unwrap(),
            1,
            ProfileId::new("profile:test").unwrap(),
            AggregateChemicalOperationKind::ChemicalConversion,
        ).unwrap();
        let input = AggregateChemicalInput::new(
            "substrate", "owner:source", material("material:substrate"),
            amount_interval(1.0, 2.0), AggregateInputDisposition::Consumed,
        ).unwrap().with_accounting_location(TransformationAccountingLocation::OrganismAcquiredMaterial);
        let output = AggregateChemicalOutput::new(
            "product", "owner:product", material("material:product"),
            amount_interval(0.5, 1.0), AggregateOutputDisposition::Product,
        ).unwrap().with_accounting_location(TransformationAccountingLocation::OrganismProductInventory);
        let energy = AggregateEnergyEffect::new(
            EnergyJoule::new(0.0).unwrap(), EnergyJoule::new(0.0).unwrap(),
            "evidence:neutral-energy",
        ).unwrap();
        let evidence = AggregateFeasibleSetEvidence::new(
            "snapshot:1", "proof:pending", "method:pending",
        ).unwrap();
        let proposal = AggregateChemicalEffectProposal::new(
            definition, vec![input], vec![output], energy, Vec::new(),
            Vec::new(), evidence,
        ).unwrap();

        assert_eq!(proposal.inputs().len(), 1);
        assert_eq!(proposal.outputs().len(), 1);
        assert_eq!(proposal.energy().consumed_joules().value(), 0.0);
        assert!(!proposal.is_runtime_executable());
    }

    #[test]
    fn proposal_preserves_each_ports_explicit_quantity_basis() {
        let definition = AggregateChemicalEffectDefinition::new(
            TransformationDefinitionId::new("test.aggregate-conversion").unwrap(),
            1,
            ProfileId::new("profile:test").unwrap(),
            AggregateChemicalOperationKind::ChemicalConversion,
        ).unwrap();
        let input = AggregateChemicalInput::new(
            "substrate", "owner:source", material("material:substrate"),
            amount_interval(1.0, 2.0), AggregateInputDisposition::Consumed,
        ).unwrap().with_accounting_location(TransformationAccountingLocation::OrganismAcquiredMaterial);
        let mass = MaterialQuantityInterval::new(
            MaterialQuantity::Mass(crate::quantity::MassKg::new(1.0).unwrap()),
            MaterialQuantity::Mass(crate::quantity::MassKg::new(2.0).unwrap()),
        ).unwrap();
        let output = AggregateChemicalOutput::new(
            "product", "owner:product", material("material:product"),
            mass, AggregateOutputDisposition::Product,
        ).unwrap().with_accounting_location(TransformationAccountingLocation::OrganismProductInventory);
        let energy = AggregateEnergyEffect::new(
            EnergyJoule::new(0.0).unwrap(), EnergyJoule::new(0.0).unwrap(),
            "evidence:neutral-energy",
        ).unwrap();
        let evidence = AggregateFeasibleSetEvidence::new(
            "snapshot:1", "proof:pending", "method:pending",
        ).unwrap();
        let proposal = AggregateChemicalEffectProposal::new(
            definition, vec![input], vec![output], energy, Vec::new(),
            Vec::new(), evidence,
        ).unwrap();

        assert_eq!(proposal.inputs()[0].quantity().minimum().basis(),
            crate::quantity::MaterialQuantityBasis::AmountOfSubstance);
        assert_eq!(proposal.outputs()[0].quantity().minimum().basis(),
            crate::quantity::MaterialQuantityBasis::Mass);
        assert!(!proposal.is_runtime_executable());
    }
    #[test]
    fn aggregate_atp_effect_is_explicitly_owned_and_separate_from_joules() {
        let effect = AggregateAtpEffect::new(
            "organism:1/atp",
            AmountOfSubstanceMol::new(0.25).unwrap(),
            AmountOfSubstanceMol::new(0.05).unwrap(),
            "state-change:atp:reaction-1",
            "evidence:atp-per-extent",
        ).unwrap();

        assert_eq!(effect.owner_ref(), "organism:1/atp");
        assert_eq!(effect.consumed().value(), 0.25);
        assert_eq!(effect.produced().value(), 0.05);
        assert_eq!(effect.state_change_reference(), "state-change:atp:reaction-1");
        assert!(!effect.is_neutral());
    }

    #[test]
    fn cofactor_effect_requires_an_explicit_accounting_location_for_runtime_recording() {
        let effect = AggregateCofactorEffect::new(
            "organism:1/cytosol",
            material("material:cofactor"),
            amount_interval(0.1, 0.1),
            AggregateCofactorDirection::Consumed,
            "evidence:cofactor-stoichiometry",
        ).unwrap();

        assert_eq!(effect.accounting_location(), None);
        let located = effect.with_accounting_location(
            TransformationAccountingLocation::OrganismCytosolicSolutes,
        );
        assert_eq!(
            located.accounting_location(),
            Some(TransformationAccountingLocation::OrganismCytosolicSolutes),
        );
    }

    #[test]
    fn physical_energy_binding_requires_owner_state_change_and_evidence() {
        let binding = AggregatePhysicalEnergyEffect::new(
            "organism:1/d3-gradient",
            "state-change:aggregate-gradient-energy",
            "evidence:d3-gradient-work",
        ).unwrap();
        assert_eq!(binding.owner_ref(), "organism:1/d3-gradient");
        assert_eq!(binding.state_change_reference(), "state-change:aggregate-gradient-energy");
        assert_eq!(binding.evidence_reference(), "evidence:d3-gradient-work");
        assert!(AggregatePhysicalEnergyEffect::new("", "state-change:energy", "evidence:energy").is_err());
        assert!(AggregatePhysicalEnergyEffect::new("organism:1/d3-gradient", "", "evidence:energy").is_err());
    }

}
