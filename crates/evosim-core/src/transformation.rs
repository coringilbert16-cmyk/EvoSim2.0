//! One shared, profile-scoped transformation contract and proposal validator.
//!
//! This module owns no biological state and performs no commits. Definition-
//! specific evaluators determine whether an operation can proceed and propose
//! an extent; the shared engine validates that proposal against the same typed
//! ports, ownership locations, material accounting and ATP rules for every
//! functional category. AUD-089 publication remains owned by the simulation
//! state/transaction coordinator.

use std::collections::HashSet;

use crate::{
    identity::{
        CapabilityId, MaterialDefinitionId, OperationRequestId, ProfileId, SnapshotId,
        TransformationDefinitionId,
    },
    organism::{InternalResourceType, MaterialDefinitionReference},
    quantity::{AmountOfSubstanceMol, MaterialQuantity, MaterialQuantityBasis},
    request::OperationRequest,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransformationFunctionalCategory {
    AcquisitionAndRelease,
    BreakdownAndConversion,
    EnergyTransformation,
    Synthesis,
    AssemblyAndConstruction,
    InformationCopyingInheritanceAndReproduction,
    TurnoverRecyclingAndRepair,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransformationAccountingLocation {
    EnvironmentalMaterial,
    OrganismAcquiredMaterial,
    OrganismResourcePool(InternalResourceType),
    OrganismProductInventory,
    AssembledStructure,
    EnvironmentalOutput,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransformationInputDisposition {
    Consumed,
    Transferred,
    Retained,
    Observed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransformationOutputKind {
    TransferredMaterial,
    Product,
    Intermediate,
    Coproduct,
    Residual,
    Waste,
    StructuralIncorporation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformationInputPort {
    id: String,
    location: TransformationAccountingLocation,
    material: MaterialDefinitionReference,
    quantity_basis: MaterialQuantityBasis,
    required: bool,
    disposition: TransformationInputDisposition,
}

impl TransformationInputPort {
    pub fn new(
        id: impl Into<String>,
        location: TransformationAccountingLocation,
        material: MaterialDefinitionReference,
        quantity_basis: MaterialQuantityBasis,
        required: bool,
        disposition: TransformationInputDisposition,
    ) -> Result<Self, TransformationDefinitionError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(TransformationDefinitionError::EmptyPortId);
        }
        Ok(Self {
            id,
            location,
            material,
            quantity_basis,
            required,
            disposition,
        })
    }

    pub fn id(&self) -> &str { &self.id }
    pub const fn location(&self) -> TransformationAccountingLocation { self.location }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub const fn quantity_basis(&self) -> MaterialQuantityBasis { self.quantity_basis }
    pub const fn required(&self) -> bool { self.required }
    pub const fn disposition(&self) -> TransformationInputDisposition { self.disposition }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformationOutputPort {
    id: String,
    location: TransformationAccountingLocation,
    material: MaterialDefinitionReference,
    quantity_basis: MaterialQuantityBasis,
    required: bool,
    kind: TransformationOutputKind,
}

impl TransformationOutputPort {
    pub fn new(
        id: impl Into<String>,
        location: TransformationAccountingLocation,
        material: MaterialDefinitionReference,
        quantity_basis: MaterialQuantityBasis,
        required: bool,
        kind: TransformationOutputKind,
    ) -> Result<Self, TransformationDefinitionError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(TransformationDefinitionError::EmptyPortId);
        }
        Ok(Self {
            id,
            location,
            material,
            quantity_basis,
            required,
            kind,
        })
    }

    pub fn id(&self) -> &str { &self.id }
    pub const fn location(&self) -> TransformationAccountingLocation { self.location }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub const fn quantity_basis(&self) -> MaterialQuantityBasis { self.quantity_basis }
    pub const fn required(&self) -> bool { self.required }
    pub const fn kind(&self) -> TransformationOutputKind { self.kind }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformationKineticSpecification {
    /// A definition-specific evaluator supplies an explicit, snapshot-bound
    /// extent. This does not imply a calibrated rate law or sustained flux.
    EvidenceBoundExtent,
    /// No executable kinetic/extent rule has been established.
    Unresolved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformationAccountingRule {
    /// Matter moves without changing identity or represented composition.
    IdentityPreservingTransfer,
    /// Material conversion requires a balanced ledger for every represented
    /// constituent selected by the configured rule.
    ConstituentBalancedConversion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformationAtpSpecification {
    Neutral,
    Unresolved,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformationDefinition {
    id: TransformationDefinitionId,
    version: u32,
    profile_id: ProfileId,
    category: TransformationFunctionalCategory,
    purpose: String,
    inputs: Vec<TransformationInputPort>,
    outputs: Vec<TransformationOutputPort>,
    required_capabilities: Vec<(CapabilityId, u32)>,
    kinetics: TransformationKineticSpecification,
    accounting: TransformationAccountingRule,
    atp: TransformationAtpSpecification,
}

impl TransformationDefinition {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: TransformationDefinitionId,
        version: u32,
        profile_id: ProfileId,
        category: TransformationFunctionalCategory,
        purpose: impl Into<String>,
        inputs: Vec<TransformationInputPort>,
        outputs: Vec<TransformationOutputPort>,
        required_capabilities: Vec<(CapabilityId, u32)>,
        kinetics: TransformationKineticSpecification,
        accounting: TransformationAccountingRule,
        atp: TransformationAtpSpecification,
    ) -> Result<Self, TransformationDefinitionError> {
        let purpose = purpose.into();
        if version == 0 {
            return Err(TransformationDefinitionError::ZeroDefinitionVersion);
        }
        if purpose.trim().is_empty() {
            return Err(TransformationDefinitionError::EmptyPurpose);
        }
        if inputs.is_empty() || outputs.is_empty() {
            return Err(TransformationDefinitionError::MissingPorts);
        }
        let mut port_ids = HashSet::new();
        for port in &inputs {
            if !port_ids.insert(port.id().to_owned()) {
                return Err(TransformationDefinitionError::DuplicatePortId);
            }
        }
        for port in &outputs {
            if !port_ids.insert(port.id().to_owned()) {
                return Err(TransformationDefinitionError::DuplicatePortId);
            }
        }
        let mut capabilities = HashSet::new();
        for (capability_id, capability_version) in &required_capabilities {
            if *capability_version == 0 {
                return Err(TransformationDefinitionError::ZeroCapabilityVersion);
            }
            if !capabilities.insert((capability_id.clone(), *capability_version)) {
                return Err(TransformationDefinitionError::DuplicateCapabilityRequirement);
            }
        }
        if accounting == TransformationAccountingRule::IdentityPreservingTransfer {
            if inputs.len() != 1 || outputs.len() != 1 {
                return Err(TransformationDefinitionError::InvalidIdentityTransferPorts);
            }
            let input = &inputs[0];
            let output = &outputs[0];
            if input.material() != output.material()
                || input.quantity_basis() != output.quantity_basis()
                || input.disposition() != TransformationInputDisposition::Transferred
                || output.kind() != TransformationOutputKind::TransferredMaterial
                || input.location() == output.location()
            {
                return Err(TransformationDefinitionError::InvalidIdentityTransferPorts);
            }
        }
        Ok(Self {
            id,
            version,
            profile_id,
            category,
            purpose,
            inputs,
            outputs,
            required_capabilities,
            kinetics,
            accounting,
            atp,
        })
    }

    pub fn id(&self) -> &TransformationDefinitionId { &self.id }
    pub const fn version(&self) -> u32 { self.version }
    pub fn version_label(&self) -> String { format!("v{}", self.version) }
    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub const fn category(&self) -> TransformationFunctionalCategory { self.category }
    pub fn purpose(&self) -> &str { &self.purpose }
    pub fn inputs(&self) -> &[TransformationInputPort] { &self.inputs }
    pub fn outputs(&self) -> &[TransformationOutputPort] { &self.outputs }
    pub fn required_capabilities(&self) -> &[(CapabilityId, u32)] { &self.required_capabilities }
    pub const fn kinetics(&self) -> TransformationKineticSpecification { self.kinetics }
    pub const fn accounting(&self) -> TransformationAccountingRule { self.accounting }
    pub const fn atp(&self) -> TransformationAtpSpecification { self.atp }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformationDefinitionError {
    ZeroDefinitionVersion,
    EmptyPurpose,
    MissingPorts,
    EmptyPortId,
    DuplicatePortId,
    ZeroCapabilityVersion,
    DuplicateCapabilityRequirement,
    InvalidIdentityTransferPorts,
}

impl std::fmt::Display for TransformationDefinitionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroDefinitionVersion => f.write_str("transformation definition version must be greater than zero"),
            Self::EmptyPurpose => f.write_str("transformation definition purpose must not be blank"),
            Self::MissingPorts => f.write_str("transformation definition requires typed input and output ports"),
            Self::EmptyPortId => f.write_str("transformation port ID must not be blank"),
            Self::DuplicatePortId => f.write_str("transformation port IDs must be unique across inputs and outputs"),
            Self::ZeroCapabilityVersion => f.write_str("required capability definition version must be greater than zero"),
            Self::DuplicateCapabilityRequirement => f.write_str("transformation definition repeats a capability requirement"),
            Self::InvalidIdentityTransferPorts => f.write_str("identity-preserving transfer requires one matching material input/output pair at different accounting locations"),
        }
    }
}
impl std::error::Error for TransformationDefinitionError {}

#[derive(Debug, Clone, PartialEq)]
pub struct TransformationMaterialTransfer {
    input_port_id: String,
    output_port_id: String,
    source_owner_ref: String,
    destination_owner_ref: String,
    material: MaterialDefinitionReference,
    quantity: MaterialQuantity,
}

impl TransformationMaterialTransfer {
    pub fn new(
        input_port_id: impl Into<String>,
        output_port_id: impl Into<String>,
        source_owner_ref: impl Into<String>,
        destination_owner_ref: impl Into<String>,
        material: MaterialDefinitionReference,
        quantity: MaterialQuantity,
    ) -> Result<Self, TransformationProposalError> {
        let input_port_id = input_port_id.into();
        let output_port_id = output_port_id.into();
        let source_owner_ref = source_owner_ref.into();
        let destination_owner_ref = destination_owner_ref.into();
        if input_port_id.trim().is_empty()
            || output_port_id.trim().is_empty()
            || source_owner_ref.trim().is_empty()
            || destination_owner_ref.trim().is_empty()
        {
            return Err(TransformationProposalError::EmptyReference);
        }
        if !material_quantity_is_positive(quantity) {
            return Err(TransformationProposalError::NonPositiveQuantity);
        }
        Ok(Self {
            input_port_id,
            output_port_id,
            source_owner_ref,
            destination_owner_ref,
            material,
            quantity,
        })
    }

    pub fn input_port_id(&self) -> &str { &self.input_port_id }
    pub fn output_port_id(&self) -> &str { &self.output_port_id }
    pub fn source_owner_ref(&self) -> &str { &self.source_owner_ref }
    pub fn destination_owner_ref(&self) -> &str { &self.destination_owner_ref }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub const fn quantity(&self) -> MaterialQuantity { self.quantity }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TransformationConstituentBalance {
    constituent_id: String,
    input_quantity: MaterialQuantity,
    output_quantity: MaterialQuantity,
}

impl TransformationConstituentBalance {
    pub fn new(
        constituent_id: impl Into<String>,
        input_quantity: MaterialQuantity,
        output_quantity: MaterialQuantity,
    ) -> Result<Self, TransformationProposalError> {
        let constituent_id = constituent_id.into();
        if constituent_id.trim().is_empty() {
            return Err(TransformationProposalError::EmptyReference);
        }
        if input_quantity.basis() != output_quantity.basis() {
            return Err(TransformationProposalError::QuantityBasisMismatch);
        }
        Ok(Self { constituent_id, input_quantity, output_quantity })
    }
    pub fn constituent_id(&self) -> &str { &self.constituent_id }
    pub const fn input_quantity(&self) -> MaterialQuantity { self.input_quantity }
    pub const fn output_quantity(&self) -> MaterialQuantity { self.output_quantity }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransformationAtpEffect {
    consumed: AmountOfSubstanceMol,
    produced: AmountOfSubstanceMol,
}

impl TransformationAtpEffect {
    pub const fn new(
        consumed: AmountOfSubstanceMol,
        produced: AmountOfSubstanceMol,
    ) -> Self { Self { consumed, produced } }
    pub const fn neutral() -> Self {
        Self {
            consumed: AmountOfSubstanceMol::new(0.0).expect("zero is a valid amount"),
            produced: AmountOfSubstanceMol::new(0.0).expect("zero is a valid amount"),
        }
    }
    pub const fn consumed(self) -> AmountOfSubstanceMol { self.consumed }
    pub const fn produced(self) -> AmountOfSubstanceMol { self.produced }
    pub fn is_neutral(self) -> bool { self.consumed.value() == 0.0 && self.produced.value() == 0.0 }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TransformationProposal {
    request_id: OperationRequestId,
    definition_id: TransformationDefinitionId,
    definition_version: u32,
    snapshot_id: SnapshotId,
    extent: MaterialQuantity,
    material_transfers: Vec<TransformationMaterialTransfer>,
    constituent_balances: Vec<TransformationConstituentBalance>,
    atp_effect: TransformationAtpEffect,
}

impl TransformationProposal {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        request_id: OperationRequestId,
        definition_id: TransformationDefinitionId,
        definition_version: u32,
        snapshot_id: SnapshotId,
        extent: MaterialQuantity,
        material_transfers: Vec<TransformationMaterialTransfer>,
        constituent_balances: Vec<TransformationConstituentBalance>,
        atp_effect: TransformationAtpEffect,
    ) -> Result<Self, TransformationProposalError> {
        if definition_version == 0 {
            return Err(TransformationProposalError::ZeroDefinitionVersion);
        }
        if !material_quantity_is_positive(extent) {
            return Err(TransformationProposalError::NonPositiveQuantity);
        }
        if material_transfers.is_empty() {
            return Err(TransformationProposalError::MissingMaterialTransfers);
        }
        Ok(Self {
            request_id,
            definition_id,
            definition_version,
            snapshot_id,
            extent,
            material_transfers,
            constituent_balances,
            atp_effect,
        })
    }
    pub fn request_id(&self) -> &OperationRequestId { &self.request_id }
    pub fn definition_id(&self) -> &TransformationDefinitionId { &self.definition_id }
    pub const fn definition_version(&self) -> u32 { self.definition_version }
    pub fn snapshot_id(&self) -> &SnapshotId { &self.snapshot_id }
    pub const fn extent(&self) -> MaterialQuantity { self.extent }
    pub fn material_transfers(&self) -> &[TransformationMaterialTransfer] { &self.material_transfers }
    pub fn constituent_balances(&self) -> &[TransformationConstituentBalance] { &self.constituent_balances }
    pub const fn atp_effect(&self) -> TransformationAtpEffect { self.atp_effect }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformationProposalError {
    ZeroDefinitionVersion,
    EmptyReference,
    NonPositiveQuantity,
    QuantityBasisMismatch,
    MissingMaterialTransfers,
}
impl std::fmt::Display for TransformationProposalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroDefinitionVersion => f.write_str("transformation proposal requires a positive definition version"),
            Self::EmptyReference => f.write_str("transformation proposal references must not be blank"),
            Self::NonPositiveQuantity => f.write_str("transformation proposal quantities must be positive"),
            Self::QuantityBasisMismatch => f.write_str("transformation proposal quantities must use the same basis"),
            Self::MissingMaterialTransfers => f.write_str("transformation proposal requires at least one material transfer"),
        }
    }
}
impl std::error::Error for TransformationProposalError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformationEvaluationOutcome {
    Proposed,
    Infeasible,
    Deferred,
    EvaluationError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformationValidationStatus {
    Valid,
    Invalid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformationEvaluationReason {
    RequestDefinitionMismatch,
    ProfileMismatch,
    SnapshotMismatch,
    MissingProposal,
    UnexpectedProposal,
    KineticsUnresolved,
    AtpSpecificationUnresolved,
    UnknownInputPort,
    UnknownOutputPort,
    PortMaterialMismatch,
    PortQuantityBasisMismatch,
    MissingRequiredPortTransfer,
    IdentityTransferMismatch,
    ConstituentAccountingMissing,
    ConstituentImbalance,
    AtpEffectMismatch,
    InvalidRuleResult,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TransformationRuleResult {
    outcome: TransformationEvaluationOutcome,
    proposal: Option<TransformationProposal>,
    reason: Option<TransformationEvaluationReason>,
}

impl TransformationRuleResult {
    pub fn proposed(proposal: TransformationProposal) -> Self {
        Self { outcome: TransformationEvaluationOutcome::Proposed, proposal: Some(proposal), reason: None }
    }
    pub fn infeasible(reason: TransformationEvaluationReason) -> Self {
        Self { outcome: TransformationEvaluationOutcome::Infeasible, proposal: None, reason: Some(reason) }
    }
    pub fn deferred(reason: TransformationEvaluationReason) -> Self {
        Self { outcome: TransformationEvaluationOutcome::Deferred, proposal: None, reason: Some(reason) }
    }
    pub fn evaluation_error(reason: TransformationEvaluationReason) -> Self {
        Self { outcome: TransformationEvaluationOutcome::EvaluationError, proposal: None, reason: Some(reason) }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TransformationEvaluation {
    request_id: OperationRequestId,
    definition_id: TransformationDefinitionId,
    definition_version: u32,
    snapshot_id: SnapshotId,
    validation_status: TransformationValidationStatus,
    outcome: TransformationEvaluationOutcome,
    reason: Option<TransformationEvaluationReason>,
    proposal: Option<TransformationProposal>,
}

impl TransformationEvaluation {
    fn invalid(
        request: &OperationRequest,
        definition: &TransformationDefinition,
        snapshot: &SnapshotId,
        reason: TransformationEvaluationReason,
    ) -> Self {
        Self {
            request_id: request.id().clone(),
            definition_id: definition.id().clone(),
            definition_version: definition.version(),
            snapshot_id: snapshot.clone(),
            validation_status: TransformationValidationStatus::Invalid,
            outcome: TransformationEvaluationOutcome::EvaluationError,
            reason: Some(reason),
            proposal: None,
        }
    }

    fn valid(
        request: &OperationRequest,
        definition: &TransformationDefinition,
        snapshot: &SnapshotId,
        outcome: TransformationEvaluationOutcome,
        reason: Option<TransformationEvaluationReason>,
        proposal: Option<TransformationProposal>,
    ) -> Self {
        Self {
            request_id: request.id().clone(),
            definition_id: definition.id().clone(),
            definition_version: definition.version(),
            snapshot_id: snapshot.clone(),
            validation_status: TransformationValidationStatus::Valid,
            outcome,
            reason,
            proposal,
        }
    }

    pub fn request_id(&self) -> &OperationRequestId { &self.request_id }
    pub fn definition_id(&self) -> &TransformationDefinitionId { &self.definition_id }
    pub const fn definition_version(&self) -> u32 { self.definition_version }
    pub fn snapshot_id(&self) -> &SnapshotId { &self.snapshot_id }
    pub const fn validation_status(&self) -> TransformationValidationStatus { self.validation_status }
    pub const fn outcome(&self) -> TransformationEvaluationOutcome { self.outcome }
    pub const fn reason(&self) -> Option<TransformationEvaluationReason> { self.reason }
    pub fn proposal(&self) -> Option<&TransformationProposal> { self.proposal.as_ref() }
    pub const fn is_proposed(&self) -> bool {
        matches!(self.validation_status, TransformationValidationStatus::Valid)
            && matches!(self.outcome, TransformationEvaluationOutcome::Proposed)
    }
}

/// Stateless common validation/evaluation boundary. Operation-specific
/// evaluators provide a rule result; this engine enforces shared request,
/// snapshot, port, material, constituent and ATP contracts for every category.
pub struct TransformationEngine;

impl TransformationEngine {
    pub fn evaluate(
        definition: &TransformationDefinition,
        request: &OperationRequest,
        active_profile: &ProfileId,
        snapshot: &SnapshotId,
        rule_result: TransformationRuleResult,
    ) -> TransformationEvaluation {
        if request.definition_id() != definition.id()
            || request.definition_version() != definition.version_label()
        {
            return TransformationEvaluation::invalid(
                request, definition, snapshot,
                TransformationEvaluationReason::RequestDefinitionMismatch,
            );
        }
        if definition.profile_id() != active_profile {
            return TransformationEvaluation::invalid(
                request, definition, snapshot,
                TransformationEvaluationReason::ProfileMismatch,
            );
        }
        if rule_result.outcome != TransformationEvaluationOutcome::Proposed {
            if rule_result.proposal.is_some() {
                return TransformationEvaluation::invalid(
                    request, definition, snapshot,
                    TransformationEvaluationReason::InvalidRuleResult,
                );
            }
            return TransformationEvaluation::valid(
                request, definition, snapshot, rule_result.outcome,
                rule_result.reason, None,
            );
        }
        let Some(proposal) = rule_result.proposal else {
            return TransformationEvaluation::invalid(
                request, definition, snapshot,
                TransformationEvaluationReason::MissingProposal,
            );
        };
        if proposal.request_id() != request.id()
            || proposal.definition_id() != definition.id()
            || proposal.definition_version() != definition.version()
        {
            return TransformationEvaluation::invalid(
                request, definition, snapshot,
                TransformationEvaluationReason::RequestDefinitionMismatch,
            );
        }
        if proposal.snapshot_id() != snapshot {
            return TransformationEvaluation::invalid(
                request, definition, snapshot,
                TransformationEvaluationReason::SnapshotMismatch,
            );
        }
        if definition.kinetics() == TransformationKineticSpecification::Unresolved {
            return TransformationEvaluation::valid(
                request, definition, snapshot,
                TransformationEvaluationOutcome::Deferred,
                Some(TransformationEvaluationReason::KineticsUnresolved),
                None,
            );
        }
        if definition.atp() == TransformationAtpSpecification::Unresolved {
            return TransformationEvaluation::valid(
                request, definition, snapshot,
                TransformationEvaluationOutcome::Deferred,
                Some(TransformationEvaluationReason::AtpSpecificationUnresolved),
                None,
            );
        }
        if let Err(reason) = validate_proposal(definition, &proposal) {
            return TransformationEvaluation::invalid(request, definition, snapshot, reason);
        }
        TransformationEvaluation::valid(
            request, definition, snapshot,
            TransformationEvaluationOutcome::Proposed, None, Some(proposal),
        )
    }
}

fn validate_proposal(
    definition: &TransformationDefinition,
    proposal: &TransformationProposal,
) -> Result<(), TransformationEvaluationReason> {
    let mut used_inputs = HashSet::new();
    let mut used_outputs = HashSet::new();
    for transfer in proposal.material_transfers() {
        let input = definition.inputs().iter()
            .find(|port| port.id() == transfer.input_port_id())
            .ok_or(TransformationEvaluationReason::UnknownInputPort)?;
        let output = definition.outputs().iter()
            .find(|port| port.id() == transfer.output_port_id())
            .ok_or(TransformationEvaluationReason::UnknownOutputPort)?;
        if input.material() != transfer.material() || output.material() != transfer.material() {
            return Err(TransformationEvaluationReason::PortMaterialMismatch);
        }
        if input.quantity_basis() != transfer.quantity().basis()
            || output.quantity_basis() != transfer.quantity().basis()
        {
            return Err(TransformationEvaluationReason::PortQuantityBasisMismatch);
        }
        used_inputs.insert(input.id());
        used_outputs.insert(output.id());
    }
    if definition.inputs().iter().any(|port| port.required() && !used_inputs.contains(port.id()))
        || definition.outputs().iter().any(|port| port.required() && !used_outputs.contains(port.id()))
    {
        return Err(TransformationEvaluationReason::MissingRequiredPortTransfer);
    }
    match definition.accounting() {
        TransformationAccountingRule::IdentityPreservingTransfer => {
            if proposal.material_transfers().len() != 1
                || !proposal.constituent_balances().is_empty()
                || proposal.extent() != proposal.material_transfers()[0].quantity()
            {
                return Err(TransformationEvaluationReason::IdentityTransferMismatch);
            }
            if !proposal.atp_effect().is_neutral() {
                return Err(TransformationEvaluationReason::AtpEffectMismatch);
            }
        }
        TransformationAccountingRule::ConstituentBalancedConversion => {
            if proposal.constituent_balances().is_empty() {
                return Err(TransformationEvaluationReason::ConstituentAccountingMissing);
            }
            if proposal.constituent_balances().iter().any(|balance| {
                balance.input_quantity() != balance.output_quantity()
            }) {
                return Err(TransformationEvaluationReason::ConstituentImbalance);
            }
        }
    }
    match definition.atp() {
        TransformationAtpSpecification::Neutral if !proposal.atp_effect().is_neutral() => {
            Err(TransformationEvaluationReason::AtpEffectMismatch)
        }
        TransformationAtpSpecification::Neutral | TransformationAtpSpecification::Unresolved => Ok(()),
    }
}

fn material_quantity_is_positive(quantity: MaterialQuantity) -> bool {
    match quantity {
        MaterialQuantity::Amount(value) => value.value().is_finite() && value.value() > 0.0,
        MaterialQuantity::Mass(value) => value.value().is_finite() && value.value() > 0.0,
        MaterialQuantity::Count(value) => value > 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        identity::{CatalogVersionId, OperationRequestId},
        request::OperationRequestOrigin,
    };

    fn definition() -> TransformationDefinition {
        let profile = ProfileId::new("profile:d1-engine-test").unwrap();
        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap();
        TransformationDefinition::new(
            TransformationDefinitionId::new("mvs.glucose.selective_passive_uptake").unwrap(),
            1,
            profile,
            TransformationFunctionalCategory::AcquisitionAndRelease,
            "Move compatible glucose from a local environmental patch into R6 without conversion.",
            vec![TransformationInputPort::new(
                "environment-glucose",
                TransformationAccountingLocation::EnvironmentalMaterial,
                material.clone(),
                MaterialQuantityBasis::AmountOfSubstance,
                true,
                TransformationInputDisposition::Transferred,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "r6-glucose",
                TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
                material,
                MaterialQuantityBasis::AmountOfSubstance,
                true,
                TransformationOutputKind::TransferredMaterial,
            ).unwrap()],
            vec![],
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::IdentityPreservingTransfer,
            TransformationAtpSpecification::Neutral,
        ).unwrap()
    }

    fn request(definition: &TransformationDefinition) -> OperationRequest {
        OperationRequest::new(
            OperationRequestId::new("request:d1-engine-test").unwrap(),
            definition.id().clone(),
            definition.version_label(),
            OperationRequestOrigin::External { context: "shared engine test".into() },
            vec!["patch:1/glucose".into()],
            vec!["organism:1/R6".into()],
        ).unwrap()
    }

    fn proposal(definition: &TransformationDefinition, snapshot: &SnapshotId) -> TransformationProposal {
        TransformationProposal::new(
            OperationRequestId::new("request:d1-engine-test").unwrap(),
            definition.id().clone(),
            definition.version(),
            snapshot.clone(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap()),
            vec![TransformationMaterialTransfer::new(
                "environment-glucose",
                "r6-glucose",
                "patch:1",
                "organism:1",
                MaterialDefinitionReference::new(
                    MaterialDefinitionId::new("material:glucose").unwrap(), 1,
                ).unwrap(),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap()),
            ).unwrap()],
            vec![],
            TransformationAtpEffect::neutral(),
        ).unwrap()
    }

    #[test]
    fn shared_engine_validates_identity_preserving_transfer_and_neutral_atp() {
        let definition = definition();
        let request = request(&definition);
        let snapshot = SnapshotId::new("snapshot:1").unwrap();
        let evaluation = TransformationEngine::evaluate(
            &definition,
            &request,
            definition.profile_id(),
            &snapshot,
            TransformationRuleResult::proposed(proposal(&definition, &snapshot)),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Valid);
        assert_eq!(evaluation.outcome(), TransformationEvaluationOutcome::Proposed);
        assert!(evaluation.is_proposed());
    }

    #[test]
    fn shared_engine_rejects_proposal_from_another_snapshot() {
        let definition = definition();
        let request = request(&definition);
        let evaluated = SnapshotId::new("snapshot:1").unwrap();
        let current = SnapshotId::new("snapshot:2").unwrap();
        let evaluation = TransformationEngine::evaluate(
            &definition,
            &request,
            definition.profile_id(),
            &current,
            TransformationRuleResult::proposed(proposal(&definition, &evaluated)),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::SnapshotMismatch));
    }

    #[test]
    fn shared_engine_defers_definitions_without_kinetic_extent_rule() {
        let mut definition = definition();
        definition.kinetics = TransformationKineticSpecification::Unresolved;
        let request = request(&definition);
        let snapshot = SnapshotId::new("snapshot:1").unwrap();
        let evaluation = TransformationEngine::evaluate(
            &definition,
            &request,
            definition.profile_id(),
            &snapshot,
            TransformationRuleResult::proposed(proposal(&definition, &snapshot)),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Valid);
        assert_eq!(evaluation.outcome(), TransformationEvaluationOutcome::Deferred);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::KineticsUnresolved));
    }

    #[test]
    fn shared_engine_rejects_non_neutral_atp_for_neutral_transfer_definition() {
        let definition = definition();
        let request = request(&definition);
        let snapshot = SnapshotId::new("snapshot:1").unwrap();
        let mut proposal = proposal(&definition, &snapshot);
        proposal.atp_effect = TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.0).unwrap(),
            AmountOfSubstanceMol::new(0.5).unwrap(),
        );
        let evaluation = TransformationEngine::evaluate(
            &definition,
            &request,
            definition.profile_id(),
            &snapshot,
            TransformationRuleResult::proposed(proposal),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::AtpEffectMismatch));
    }

    #[test]
    fn shared_engine_rejects_unequal_identity_transfer_extent() {
        let definition = definition();
        let request = request(&definition);
        let snapshot = SnapshotId::new("snapshot:1").unwrap();
        let mut proposal = proposal(&definition, &snapshot);
        proposal.extent = MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap());
        let evaluation = TransformationEngine::evaluate(
            &definition,
            &request,
            definition.profile_id(),
            &snapshot,
            TransformationRuleResult::proposed(proposal),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::IdentityTransferMismatch));
    }
}
