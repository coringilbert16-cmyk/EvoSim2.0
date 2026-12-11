//! One shared, profile-scoped transformation contract and proposal validator.
//!
//! This module owns no biological state and performs no commits. Definition-
//! specific evaluators determine whether an operation can proceed and propose
//! an extent; the shared engine validates that proposal against the same typed
//! ports, ownership locations, material accounting and ATP rules for every
//! functional category. AUD-089 publication remains owned by the simulation
//! state/transaction coordinator.

use std::collections::HashSet;

mod validation;
use validation::{
    validate_input_resolution_requirements, validate_output_resolution_requirements,
    validate_proposal, validate_required_capabilities, CapabilityValidationFailure,
    ResolutionValidationFailure,
};

#[cfg(test)]
use validation::{
    validate_mass_fraction_constituent_ledger, validate_resource_pool_output_resolution,
    validate_resource_pool_resolution,
};

pub(crate) use validation::{
    validate_runtime_resource_pool_output_resolution,
    validate_runtime_resource_pool_resolution,
};

use crate::{
    configuration::ParameterStatus,
    environment::PatchMaterialPhase,
    identity::{
        CapabilityId, MaterialDefinitionId, OperationRequestId, ProfileId, SnapshotId,
        TransformationDefinitionId,
    },
    material::{CompositionCharacterization, MaterialCatalog, MaterialComposition},
    organism::{
        FunctionalMachineryContents, FunctionalRealizerCondition, InternalResourceType,
        MaterialDefinitionReference, OrganismStateAggregate, OrganismStructureContents, ResourcePoolContents,
        StructuralFunction, StructuralIntegrity,
    },
    profile::ProfileDefinition,
    resolution::ResolutionLevel,
    quantity::{AmountOfSubstanceMol, MassKg, MaterialQuantity, MaterialQuantityBasis, VolumeCubicMetre},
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
    /// Organism-owned dissolved solutes in the cytosol, separate from R1-R10.
    OrganismCytosolicSolutes,
    /// The single organism-owned molar ATP reserve. ATP ports at this location
    /// are stoichiometric material participants backed by the ATP reserve, not
    /// a second cytosolic ATP inventory.
    OrganismAtpReserve,
    AssembledStructure,
    EnvironmentalOutput,
    /// Environmental inventory with an explicitly declared physical phase.
    /// Unlike EnvironmentalMaterial, this never infers a phase from stock.
    EnvironmentalMaterialInPhase(PatchMaterialPhase),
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
    stoichiometric_coefficient: RationalCoefficient,
    resolution_requirement: TransformationResolutionRequirement,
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
            stoichiometric_coefficient: RationalCoefficient { numerator: 1, denominator: 1 },
            resolution_requirement: TransformationResolutionRequirement::identified_material(),
        })
    }

    pub fn with_resolution_requirement(
        mut self,
        requirement: TransformationResolutionRequirement,
    ) -> Result<Self, TransformationDefinitionError> {
        if requirement.minimum_level() < ResolutionLevel::IdentifiedMaterial {
            return Err(TransformationDefinitionError::InvalidResolutionRequirement);
        }
        self.resolution_requirement = requirement;
        Ok(self)
    }

    pub fn with_stoichiometric_coefficient(
        mut self,
        coefficient: RationalCoefficient,
    ) -> Result<Self, TransformationDefinitionError> {
        if coefficient.numerator() == 0 {
            return Err(TransformationDefinitionError::InvalidStoichiometricCoefficient);
        }
        self.stoichiometric_coefficient = coefficient;
        Ok(self)
    }

    pub fn id(&self) -> &str { &self.id }
    pub const fn location(&self) -> TransformationAccountingLocation { self.location }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub const fn quantity_basis(&self) -> MaterialQuantityBasis { self.quantity_basis }
    pub const fn required(&self) -> bool { self.required }
    pub const fn disposition(&self) -> TransformationInputDisposition { self.disposition }
    pub const fn stoichiometric_coefficient(&self) -> RationalCoefficient { self.stoichiometric_coefficient }
    pub const fn resolution_requirement(&self) -> TransformationResolutionRequirement { self.resolution_requirement }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsufficientResolutionAction {
    RequireRefinement,
    Defer,
    Reject,
}

/// Minimum input detail required by a transformation. The default is exact
/// identified material; aggregate composition alone never authorizes a
/// material-specific effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransformationResolutionRequirement {
    minimum_level: ResolutionLevel,
    insufficient_action: InsufficientResolutionAction,
}

impl TransformationResolutionRequirement {
    pub const fn identified_material() -> Self {
        Self { minimum_level: ResolutionLevel::IdentifiedMaterial, insufficient_action: InsufficientResolutionAction::RequireRefinement }
    }
    pub const fn new(minimum_level: ResolutionLevel, insufficient_action: InsufficientResolutionAction) -> Self {
        Self { minimum_level, insufficient_action }
    }
    pub const fn minimum_level(self) -> ResolutionLevel { self.minimum_level }
    pub const fn insufficient_action(self) -> InsufficientResolutionAction { self.insufficient_action }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformationOutputPort {
    id: String,
    location: TransformationAccountingLocation,
    material: MaterialDefinitionReference,
    quantity_basis: MaterialQuantityBasis,
    required: bool,
    kind: TransformationOutputKind,
    stoichiometric_coefficient: RationalCoefficient,
    resolution_requirement: TransformationResolutionRequirement,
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
            stoichiometric_coefficient: RationalCoefficient { numerator: 1, denominator: 1 },
            resolution_requirement: TransformationResolutionRequirement::identified_material(),
        })
    }

    pub fn with_resolution_requirement(
        mut self,
        requirement: TransformationResolutionRequirement,
    ) -> Result<Self, TransformationDefinitionError> {
        if requirement.minimum_level() < ResolutionLevel::IdentifiedMaterial {
            return Err(TransformationDefinitionError::InvalidResolutionRequirement);
        }
        self.resolution_requirement = requirement;
        Ok(self)
    }

    pub fn with_stoichiometric_coefficient(
        mut self,
        coefficient: RationalCoefficient,
    ) -> Result<Self, TransformationDefinitionError> {
        if coefficient.numerator() == 0 {
            return Err(TransformationDefinitionError::InvalidStoichiometricCoefficient);
        }
        self.stoichiometric_coefficient = coefficient;
        Ok(self)
    }

    pub fn id(&self) -> &str { &self.id }
    pub const fn location(&self) -> TransformationAccountingLocation { self.location }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub const fn quantity_basis(&self) -> MaterialQuantityBasis { self.quantity_basis }
    pub const fn required(&self) -> bool { self.required }
    pub const fn kind(&self) -> TransformationOutputKind { self.kind }
    pub const fn stoichiometric_coefficient(&self) -> RationalCoefficient { self.stoichiometric_coefficient }
    pub const fn resolution_requirement(&self) -> TransformationResolutionRequirement { self.resolution_requirement }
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
    /// Two or more independent material identities move unchanged in one atomic operation.
    /// This is used for coupled co-transport without classifying it as chemical conversion.
    MultiMaterialIdentityPreservingTransfer,
    /// Material conversion requires a balanced ledger for every represented
    /// constituent selected by the configured rule.
    ConstituentBalancedConversion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformationAtpSpecification {
    Neutral,
    PerExtent { consumed: RationalCoefficient, produced: RationalCoefficient },
    Unresolved,
}

/// Exact non-negative stoichiometric coefficient. Rational form avoids
/// inventing a floating tolerance for material/ATP balance checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RationalCoefficient {
    numerator: u32,
    denominator: u32,
}

impl RationalCoefficient {
    pub fn new(numerator: u32, denominator: u32) -> Result<Self, TransformationDefinitionError> {
        if denominator == 0 { return Err(TransformationDefinitionError::InvalidStoichiometricCoefficient); }
        Ok(Self { numerator, denominator })
    }
    pub const fn numerator(self) -> u32 { self.numerator }
    pub const fn denominator(self) -> u32 { self.denominator }
    pub fn apply(self, extent: AmountOfSubstanceMol) -> Result<AmountOfSubstanceMol, TransformationProposalError> {
        AmountOfSubstanceMol::new(
            extent.value() * f64::from(self.numerator) / f64::from(self.denominator),
        ).map_err(|_| TransformationProposalError::InvalidStoichiometricResult)
    }

    pub fn apply_quantity(self, extent: MaterialQuantity) -> Result<MaterialQuantity, TransformationProposalError> {
        let numerator = u64::from(self.numerator);
        let denominator = u64::from(self.denominator);
        match extent {
            MaterialQuantity::Amount(amount) => AmountOfSubstanceMol::new(
                amount.value() * numerator as f64 / denominator as f64,
            ).map(MaterialQuantity::Amount).map_err(|_| TransformationProposalError::InvalidStoichiometricResult),
            MaterialQuantity::Mass(mass) => MassKg::new(
                mass.value() * numerator as f64 / denominator as f64,
            ).map(MaterialQuantity::Mass).map_err(|_| TransformationProposalError::InvalidStoichiometricResult),
            MaterialQuantity::Count(count) => {
                let scaled = count.checked_mul(numerator)
                    .ok_or(TransformationProposalError::InvalidStoichiometricResult)?;
                if scaled % denominator != 0 {
                    return Err(TransformationProposalError::InvalidStoichiometricResult);
                }
                Ok(MaterialQuantity::Count(scaled / denominator))
            }
        }
    }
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
            let valid_identity_port_pair = matches!(
                (input.disposition(), output.kind()),
                (TransformationInputDisposition::Transferred, TransformationOutputKind::TransferredMaterial)
                    | (TransformationInputDisposition::Consumed, TransformationOutputKind::Waste)
            );
            if input.material() != output.material() || input.quantity_basis() != output.quantity_basis()
                || !valid_identity_port_pair
                || input.location() == output.location() {
                return Err(TransformationDefinitionError::InvalidIdentityTransferPorts);
            }
        }
        if accounting == TransformationAccountingRule::MultiMaterialIdentityPreservingTransfer {
            if inputs.len() < 2 || inputs.len() != outputs.len() { return Err(TransformationDefinitionError::InvalidIdentityTransferPorts); }
            for input in &inputs {
                let matches: Vec<_> = outputs.iter().filter(|output| output.material() == input.material()).collect();
                if matches.len() != 1 || input.disposition() != TransformationInputDisposition::Transferred
                    || matches[0].kind() != TransformationOutputKind::TransferredMaterial
                    || input.quantity_basis() != matches[0].quantity_basis()
                    || input.location() == matches[0].location() {
                    return Err(TransformationDefinitionError::InvalidIdentityTransferPorts);
                }
            }
            if outputs.iter().any(|output| !inputs.iter().any(|input| input.material() == output.material())) {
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
    InvalidStoichiometricCoefficient,
    InvalidResolutionRequirement,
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
            Self::InvalidStoichiometricCoefficient => f.write_str("stoichiometric coefficient denominator must be greater than zero"),
            Self::InvalidResolutionRequirement => f.write_str("material-specific input ports cannot require less than identified-material resolution"),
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
    input_material: MaterialDefinitionReference,
    output_material: MaterialDefinitionReference,
    input_quantity: MaterialQuantity,
    output_quantity: MaterialQuantity,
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
        Self::new_conversion(
            input_port_id, output_port_id, source_owner_ref, destination_owner_ref,
            material.clone(), quantity, material, quantity,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_conversion(
        input_port_id: impl Into<String>,
        output_port_id: impl Into<String>,
        source_owner_ref: impl Into<String>,
        destination_owner_ref: impl Into<String>,
        input_material: MaterialDefinitionReference,
        input_quantity: MaterialQuantity,
        output_material: MaterialDefinitionReference,
        output_quantity: MaterialQuantity,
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
        if !input_quantity.is_positive()
            || !output_quantity.is_positive()
        {
            return Err(TransformationProposalError::NonPositiveQuantity);
        }
        Ok(Self {
            input_port_id, output_port_id, source_owner_ref, destination_owner_ref,
            input_material, output_material, input_quantity, output_quantity,
        })
    }

    pub fn input_port_id(&self) -> &str { &self.input_port_id }
    pub fn output_port_id(&self) -> &str { &self.output_port_id }
    pub fn source_owner_ref(&self) -> &str { &self.source_owner_ref }
    pub fn destination_owner_ref(&self) -> &str { &self.destination_owner_ref }
    pub fn input_material(&self) -> &MaterialDefinitionReference { &self.input_material }
    pub fn output_material(&self) -> &MaterialDefinitionReference { &self.output_material }
    pub const fn input_quantity(&self) -> MaterialQuantity { self.input_quantity }
    pub const fn output_quantity(&self) -> MaterialQuantity { self.output_quantity }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.input_material }
    pub const fn quantity(&self) -> MaterialQuantity { self.input_quantity }
}

/// One independently accounted input port effect. Unlike a paired material
/// transfer, input effects do not require an output port to be paired with them.
/// This permits conversions with multiple inputs and independently declared
/// products, coproducts, residuals and waste outputs.
#[derive(Debug, Clone, PartialEq)]
pub struct TransformationInputEffect {
    port_id: String,
    owner_ref: String,
    material: MaterialDefinitionReference,
    quantity: MaterialQuantity,
}

impl TransformationInputEffect {
    pub fn new(
        port_id: impl Into<String>,
        owner_ref: impl Into<String>,
        material: MaterialDefinitionReference,
        quantity: MaterialQuantity,
    ) -> Result<Self, TransformationProposalError> {
        let port_id = port_id.into();
        let owner_ref = owner_ref.into();
        if port_id.trim().is_empty() || owner_ref.trim().is_empty() {
            return Err(TransformationProposalError::EmptyReference);
        }
        if !quantity.is_positive() {
            return Err(TransformationProposalError::NonPositiveQuantity);
        }
        Ok(Self { port_id, owner_ref, material, quantity })
    }
    pub fn port_id(&self) -> &str { &self.port_id }
    pub fn owner_ref(&self) -> &str { &self.owner_ref }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub const fn quantity(&self) -> MaterialQuantity { self.quantity }
}

/// One independently accounted output port effect. Output ownership and
/// quantity are explicit and need not be paired one-to-one with an input.
#[derive(Debug, Clone, PartialEq)]
pub struct TransformationOutputEffect {
    port_id: String,
    owner_ref: String,
    material: MaterialDefinitionReference,
    quantity: MaterialQuantity,
}

impl TransformationOutputEffect {
    pub fn new(
        port_id: impl Into<String>,
        owner_ref: impl Into<String>,
        material: MaterialDefinitionReference,
        quantity: MaterialQuantity,
    ) -> Result<Self, TransformationProposalError> {
        let port_id = port_id.into();
        let owner_ref = owner_ref.into();
        if port_id.trim().is_empty() || owner_ref.trim().is_empty() {
            return Err(TransformationProposalError::EmptyReference);
        }
        if !quantity.is_positive() {
            return Err(TransformationProposalError::NonPositiveQuantity);
        }
        Ok(Self { port_id, owner_ref, material, quantity })
    }
    pub fn port_id(&self) -> &str { &self.port_id }
    pub fn owner_ref(&self) -> &str { &self.owner_ref }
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
    pub fn neutral() -> Self {
        Self {
            consumed: AmountOfSubstanceMol::new(0.0).expect("zero is a valid amount"),
            produced: AmountOfSubstanceMol::new(0.0).expect("zero is a valid amount"),
        }
    }
    pub const fn consumed(self) -> AmountOfSubstanceMol { self.consumed }
    pub const fn produced(self) -> AmountOfSubstanceMol { self.produced }
    pub fn is_neutral(self) -> bool { self.consumed.value() == 0.0 && self.produced.value() == 0.0 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformationPhaseVolumeCategory { Aqueous, MineralSolid, OrganicParticles, OtherOccupied, UnoccupiedNonLiquid }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformationPhaseVolumeDirection { Increase, Decrease }

#[derive(Debug, Clone, PartialEq)]
pub enum TransformationPhaseVolumeDisposition {
    Supported { direction: TransformationPhaseVolumeDirection, magnitude: VolumeCubicMetre, state_change_reference: String, physical_basis: String, provenance: String },
    ExplicitNoEffect { evidence: String },
    Unresolved { reason: String },
}

/// Patch-owned physical occupancy effect staged with related state in AUD-089.
#[derive(Debug, Clone, PartialEq)]
pub struct TransformationPhaseVolumeEffect {
    patch_owner_ref: String,
    category: TransformationPhaseVolumeCategory,
    disposition: TransformationPhaseVolumeDisposition,
}

impl TransformationPhaseVolumeEffect {
    pub fn supported(patch_owner_ref: impl Into<String>, category: TransformationPhaseVolumeCategory, direction: TransformationPhaseVolumeDirection, magnitude: VolumeCubicMetre, state_change_reference: impl Into<String>, physical_basis: impl Into<String>, provenance: impl Into<String>) -> Result<Self, TransformationProposalError> {
        let patch_owner_ref = patch_owner_ref.into();
        let state_change_reference = state_change_reference.into();
        let physical_basis = physical_basis.into();
        let provenance = provenance.into();
        if patch_owner_ref.trim().is_empty() || state_change_reference.trim().is_empty() || physical_basis.trim().is_empty() || provenance.trim().is_empty() || magnitude.value() <= 0.0 {
            return Err(TransformationProposalError::InvalidPhaseVolumeEffect);
        }
        Ok(Self { patch_owner_ref, category, disposition: TransformationPhaseVolumeDisposition::Supported { direction, magnitude, state_change_reference, physical_basis, provenance } })
    }
    pub fn explicit_no_effect(patch_owner_ref: impl Into<String>, category: TransformationPhaseVolumeCategory, evidence: impl Into<String>) -> Result<Self, TransformationProposalError> {
        let patch_owner_ref = patch_owner_ref.into();
        let evidence = evidence.into();
        if patch_owner_ref.trim().is_empty() || evidence.trim().is_empty() { return Err(TransformationProposalError::InvalidPhaseVolumeEffect); }
        Ok(Self { patch_owner_ref, category, disposition: TransformationPhaseVolumeDisposition::ExplicitNoEffect { evidence } })
    }
    pub fn unresolved(patch_owner_ref: impl Into<String>, category: TransformationPhaseVolumeCategory, reason: impl Into<String>) -> Result<Self, TransformationProposalError> {
        let patch_owner_ref = patch_owner_ref.into();
        let reason = reason.into();
        if patch_owner_ref.trim().is_empty() || reason.trim().is_empty() { return Err(TransformationProposalError::InvalidPhaseVolumeEffect); }
        Ok(Self { patch_owner_ref, category, disposition: TransformationPhaseVolumeDisposition::Unresolved { reason } })
    }
    pub fn patch_owner_ref(&self) -> &str { &self.patch_owner_ref }
    pub const fn category(&self) -> TransformationPhaseVolumeCategory { self.category }
    pub fn disposition(&self) -> &TransformationPhaseVolumeDisposition { &self.disposition }
}


/// Direction of a material delta within one localized assembled-structure region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionalStructureMaterialChange { Insert, Remove }

/// Exact region-scoped structure effect carried by a transformation proposal.
/// The material delta is explicit; condition transitions are never inferred
/// from material quantity or from a generic assembled-structure port.
#[derive(Debug, Clone, PartialEq)]
pub struct TransformationRegionalStructureEffect {
    structure_id: String,
    region_id: String,
    material_id: MaterialDefinitionId,
    material_version: u32,
    quantity: MaterialQuantity,
    material_change: RegionalStructureMaterialChange,
    expected_integrity: StructuralIntegrity,
    expected_function: StructuralFunction,
    next_integrity: StructuralIntegrity,
    next_function: StructuralFunction,
}

impl TransformationRegionalStructureEffect {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        structure_id: impl Into<String>,
        region_id: impl Into<String>,
        material_id: MaterialDefinitionId,
        material_version: u32,
        quantity: MaterialQuantity,
        material_change: RegionalStructureMaterialChange,
        expected_integrity: StructuralIntegrity,
        expected_function: StructuralFunction,
        next_integrity: StructuralIntegrity,
        next_function: StructuralFunction,
    ) -> Result<Self, TransformationProposalError> {
        let structure_id = structure_id.into();
        let region_id = region_id.into();
        if structure_id.trim().is_empty() || region_id.trim().is_empty()
            || material_version == 0 || !quantity.is_positive() {
            return Err(TransformationProposalError::InvalidRegionalStructureEffect);
        }
        Ok(Self { structure_id, region_id, material_id, material_version, quantity,
            material_change, expected_integrity, expected_function, next_integrity, next_function })
    }
    pub fn structure_id(&self) -> &str { &self.structure_id }
    pub fn region_id(&self) -> &str { &self.region_id }
    pub fn owner_reference(&self) -> String { format!("{}/{}", self.structure_id, self.region_id) }
    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn quantity(&self) -> MaterialQuantity { self.quantity }
    pub const fn material_change(&self) -> RegionalStructureMaterialChange { self.material_change }
    pub const fn expected_integrity(&self) -> StructuralIntegrity { self.expected_integrity }
    pub const fn expected_function(&self) -> StructuralFunction { self.expected_function }
    pub const fn next_integrity(&self) -> StructuralIntegrity { self.next_integrity }
    pub const fn next_function(&self) -> StructuralFunction { self.next_function }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TransformationProposal {
    request_id: OperationRequestId,
    definition_id: TransformationDefinitionId,
    definition_version: u32,
    snapshot_id: SnapshotId,
    extent: MaterialQuantity,
    material_transfers: Vec<TransformationMaterialTransfer>,
    input_effects: Vec<TransformationInputEffect>,
    output_effects: Vec<TransformationOutputEffect>,
    constituent_balances: Vec<TransformationConstituentBalance>,
    atp_effect: TransformationAtpEffect,
    phase_volume_effects: Vec<TransformationPhaseVolumeEffect>,
    regional_structure_effects: Vec<TransformationRegionalStructureEffect>,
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
        if !extent.is_positive() {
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
            input_effects: Vec::new(),
            output_effects: Vec::new(),
            constituent_balances,
            atp_effect,
            phase_volume_effects: Vec::new(),
            regional_structure_effects: Vec::new(),
        })
    }

    /// Construct a proposal with independently owned input and output effects.
    /// This is the general representation for conversions whose input/output
    /// port cardinalities differ; the legacy paired-transfer constructor
    /// remains available for identity transfers and existing callers.
    #[allow(clippy::too_many_arguments)]
    pub fn new_with_port_effects(
        request_id: OperationRequestId,
        definition_id: TransformationDefinitionId,
        definition_version: u32,
        snapshot_id: SnapshotId,
        extent: MaterialQuantity,
        input_effects: Vec<TransformationInputEffect>,
        output_effects: Vec<TransformationOutputEffect>,
        constituent_balances: Vec<TransformationConstituentBalance>,
        atp_effect: TransformationAtpEffect,
    ) -> Result<Self, TransformationProposalError> {
        if definition_version == 0 {
            return Err(TransformationProposalError::ZeroDefinitionVersion);
        }
        if !extent.is_positive() {
            return Err(TransformationProposalError::NonPositiveQuantity);
        }
        if input_effects.is_empty() || output_effects.is_empty() {
            return Err(TransformationProposalError::MissingMaterialTransfers);
        }
        Ok(Self {
            request_id,
            definition_id,
            definition_version,
            snapshot_id,
            extent,
            material_transfers: Vec::new(),
            input_effects,
            output_effects,
            constituent_balances,
            atp_effect,
            phase_volume_effects: Vec::new(),
            regional_structure_effects: Vec::new(),
        })
    }

    pub fn with_regional_structure_effects(mut self, effects: Vec<TransformationRegionalStructureEffect>) -> Self {
        self.regional_structure_effects = effects;
        self
    }
    pub fn regional_structure_effects(&self) -> &[TransformationRegionalStructureEffect] {
        &self.regional_structure_effects
    }

    pub fn request_id(&self) -> &OperationRequestId { &self.request_id }
    pub fn definition_id(&self) -> &TransformationDefinitionId { &self.definition_id }
    pub const fn definition_version(&self) -> u32 { self.definition_version }
    pub fn snapshot_id(&self) -> &SnapshotId { &self.snapshot_id }
    pub const fn extent(&self) -> MaterialQuantity { self.extent }
    pub fn material_transfers(&self) -> &[TransformationMaterialTransfer] { &self.material_transfers }
    pub fn input_effects(&self) -> &[TransformationInputEffect] { &self.input_effects }
    pub fn output_effects(&self) -> &[TransformationOutputEffect] { &self.output_effects }
    pub fn constituent_balances(&self) -> &[TransformationConstituentBalance] { &self.constituent_balances }
    pub const fn atp_effect(&self) -> TransformationAtpEffect { self.atp_effect }
    pub fn phase_volume_effects(&self) -> &[TransformationPhaseVolumeEffect] { &self.phase_volume_effects }
    pub fn with_phase_volume_effects(mut self, effects: Vec<TransformationPhaseVolumeEffect>) -> Self { self.phase_volume_effects = effects; self }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformationProposalError {
    ZeroDefinitionVersion,
    EmptyReference,
    NonPositiveQuantity,
    QuantityBasisMismatch,
    MissingMaterialTransfers,
    InvalidStoichiometricResult,
    InvalidPhaseVolumeEffect,
    InvalidRegionalStructureEffect,
}
impl std::fmt::Display for TransformationProposalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroDefinitionVersion => f.write_str("transformation proposal requires a positive definition version"),
            Self::EmptyReference => f.write_str("transformation proposal references must not be blank"),
            Self::NonPositiveQuantity => f.write_str("transformation proposal quantities must be positive"),
            Self::QuantityBasisMismatch => f.write_str("transformation proposal quantities must use the same basis"),
            Self::MissingMaterialTransfers => f.write_str("transformation proposal requires at least one material transfer"),
            Self::InvalidStoichiometricResult => f.write_str("stoichiometric result is outside the valid amount domain"),
            Self::InvalidPhaseVolumeEffect => f.write_str("phase-volume effects require exact patch ownership and nonblank physical basis/provenance"),
            Self::InvalidRegionalStructureEffect => f.write_str("regional structure effects require exact structure/region/material references and a positive typed quantity"),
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
    StoichiometricExtentMismatch,
    MissingRequiredPortTransfer,
    DuplicatePortEffect,
    IdentityTransferMismatch,
    ConstituentAccountingMissing,
    ConstituentImbalance,
    AtpEffectMismatch,
    MaterialCatalogNotRetained,
    MaterialDefinitionNotInCatalog,
    CapabilityProfileNotRetained,
    CapabilityProfileVersionNotPinned,
    RequiredCapabilityDefinitionNotInProfile,
    RequiredCapabilityDefinitionUnresolved,
    RequiredCapabilityDoesNotCatalyzeTransformation,
    OrganismStateNotRetained,
    MachineryStateUnresolved,
    RequiredCapabilityNotInstantiated,
    RequiredCapabilityNotRealized,
    CapabilityMachineryClassMismatch,
    CapabilityExpressionUnresolved,
    CapabilityNotExpressed,
    CapabilityNotFunctional,
    StructureStateUnresolved,
    CapabilityHostStructureMismatch,
    CapabilityHostNotFunctional,
    MaterialCompositionUnresolved,
    InputResolutionBelowMinimum,
    InputRefinementRequired,
    InputMaterialUnidentified,
    InputMaterialUnavailable,
    OutputRefinementRequired,
    OutputResolutionBelowMinimum,
    DetailedChemicalResolutionUnavailable,
    ConstituentLedgerMismatch,
    InvalidRuleResult,
}

pub struct TransformationEvaluationContext<'a> {
    active_profile: &'a ProfileId,
    snapshot: &'a SnapshotId,
    material_catalog: Option<&'a MaterialCatalog>,
    profile_definition: Option<&'a ProfileDefinition>,
    profile_version: Option<u32>,
    organism: Option<&'a OrganismStateAggregate>,
}

impl<'a> TransformationEvaluationContext<'a> {
    pub const fn new(
        active_profile: &'a ProfileId,
        snapshot: &'a SnapshotId,
        material_catalog: Option<&'a MaterialCatalog>,
    ) -> Self {
        Self { active_profile, snapshot, material_catalog, profile_definition: None, profile_version: None, organism: None }
    }
    pub fn with_profile_definition(mut self, profile_definition: &'a ProfileDefinition) -> Self {
        self.profile_definition = Some(profile_definition);
        self
    }
    pub fn with_profile_version(mut self, profile_version: u32) -> Self {
        self.profile_version = Some(profile_version);
        self
    }
    pub fn with_organism(mut self, organism: &'a OrganismStateAggregate) -> Self {
        self.organism = Some(organism);
        self
    }
    pub fn active_profile(&self) -> &ProfileId { self.active_profile }
    pub fn snapshot(&self) -> &SnapshotId { self.snapshot }
    pub fn material_catalog(&self) -> Option<&MaterialCatalog> { self.material_catalog }
    pub fn profile_definition(&self) -> Option<&ProfileDefinition> { self.profile_definition }
    pub const fn profile_version(&self) -> Option<u32> { self.profile_version }
    pub fn organism(&self) -> Option<&OrganismStateAggregate> { self.organism }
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
        context: &TransformationEvaluationContext<'_>,
        rule_result: TransformationRuleResult,
    ) -> TransformationEvaluation {
        let snapshot = context.snapshot();
        if request.definition_id() != definition.id()
            || request.definition_version() != definition.version_label()
        {
            return TransformationEvaluation::invalid(
                request, definition, snapshot,
                TransformationEvaluationReason::RequestDefinitionMismatch,
            );
        }
        if definition.profile_id() != context.active_profile() {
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
        if let Err(failure) = validate_required_capabilities(definition, context) {
            return match failure {
                CapabilityValidationFailure::Invalid(reason) =>
                    TransformationEvaluation::invalid(request, definition, snapshot, reason),
                CapabilityValidationFailure::Infeasible(reason) =>
                    TransformationEvaluation::valid(request, definition, snapshot,
                        TransformationEvaluationOutcome::Infeasible, Some(reason), None),
                CapabilityValidationFailure::Deferred(reason) =>
                    TransformationEvaluation::valid(request, definition, snapshot,
                        TransformationEvaluationOutcome::Deferred, Some(reason), None),
            };
        }
        match validate_input_resolution_requirements(definition, &proposal, context.organism()) {
            Ok(()) => {}
            Err(ResolutionValidationFailure::Deferred(reason)) => {
                return TransformationEvaluation::valid(
                    request, definition, snapshot,
                    TransformationEvaluationOutcome::Deferred, Some(reason), None,
                );
            }
            Err(ResolutionValidationFailure::Infeasible(reason)) => {
                return TransformationEvaluation::valid(
                    request, definition, snapshot,
                    TransformationEvaluationOutcome::Infeasible, Some(reason), None,
                );
            }
            Err(ResolutionValidationFailure::Invalid(reason)) => {
                return TransformationEvaluation::invalid(request, definition, snapshot, reason);
            }
        }
        match validate_output_resolution_requirements(definition, &proposal, context.organism()) {
            Ok(()) => {}
            Err(ResolutionValidationFailure::Deferred(reason)) => {
                return TransformationEvaluation::valid(
                    request, definition, snapshot,
                    TransformationEvaluationOutcome::Deferred, Some(reason), None,
                );
            }
            Err(ResolutionValidationFailure::Infeasible(reason)) => {
                return TransformationEvaluation::valid(
                    request, definition, snapshot,
                    TransformationEvaluationOutcome::Infeasible, Some(reason), None,
                );
            }
            Err(ResolutionValidationFailure::Invalid(reason)) => {
                return TransformationEvaluation::invalid(request, definition, snapshot, reason);
            }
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
        if definition.accounting() == TransformationAccountingRule::ConstituentBalancedConversion
            && context.material_catalog().is_none()
        {
            return TransformationEvaluation::valid(
                request, definition, snapshot,
                TransformationEvaluationOutcome::Deferred,
                Some(TransformationEvaluationReason::MaterialCatalogNotRetained),
                None,
            );
        }
        if let Err(reason) = validate_proposal(definition, &proposal, context.material_catalog()) {
            return TransformationEvaluation::invalid(request, definition, snapshot, reason);
        }
        TransformationEvaluation::valid(
            request, definition, snapshot,
            TransformationEvaluationOutcome::Proposed, None, Some(proposal),
        )
    }
}

#[cfg(test)]
#[path = "transformation_tests.rs"]
mod tests;
