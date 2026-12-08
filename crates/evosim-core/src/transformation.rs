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
    configuration::ParameterStatus,
    environment::PatchMaterialPhase,
    identity::{
        CapabilityId, MaterialDefinitionId, OperationRequestId, ProfileId, SnapshotId,
        TransformationDefinitionId,
    },
    material::{CompositionCharacterization, MaterialCatalog, MaterialComposition},
    organism::{
        FunctionalMachineryContents, FunctionalRealizerCondition, InternalResourceType,
        AcquiredMaterialContents, MaterialDefinitionReference, OrganismStateAggregate, OrganismStructureContents, ResourcePoolContents,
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
            if input.material() != output.material() || input.quantity_basis() != output.quantity_basis()
                || input.disposition() != TransformationInputDisposition::Transferred
                || output.kind() != TransformationOutputKind::TransferredMaterial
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
        if !material_quantity_is_positive(input_quantity)
            || !material_quantity_is_positive(output_quantity)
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
        if !material_quantity_is_positive(quantity) {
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
        if !material_quantity_is_positive(quantity) {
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
            input_effects: Vec::new(),
            output_effects: Vec::new(),
            constituent_balances,
            atp_effect,
            phase_volume_effects: Vec::new(),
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
        if !material_quantity_is_positive(extent) {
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
        })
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

enum ResolutionValidationFailure {
    Deferred(TransformationEvaluationReason),
    Infeasible(TransformationEvaluationReason),
    Invalid(TransformationEvaluationReason),
}

fn validate_input_resolution_requirements(
    definition: &TransformationDefinition,
    proposal: &TransformationProposal,
    organism: Option<&OrganismStateAggregate>,
) -> Result<(), ResolutionValidationFailure> {
    // Static evaluation contexts may intentionally omit the live organism.
    // In that case the runtime staging guard remains authoritative and must
    // validate the contract before any state mutation.
    let Some(organism) = organism else { return Ok(()); };
    for port in definition.inputs() {
        let is_used = proposal.input_effects().iter().any(|effect| effect.port_id() == port.id())
            || proposal.material_transfers().iter().any(|transfer| transfer.input_port_id() == port.id());
        if !is_used { continue; }
        match port.location() {
            TransformationAccountingLocation::OrganismResourcePool(resource_type) => {
                let contents = organism.materials().resources().pool(resource_type).contents();
                validate_resource_pool_resolution(contents, port.material(), port.resolution_requirement())?;
            }
            TransformationAccountingLocation::OrganismAcquiredMaterial => {
                validate_acquired_material_resolution(
                    organism.materials().acquired_material().contents(),
                    port.material(),
                    port.resolution_requirement(),
                )?;
            }
            _ => {}
        }
    }
    Ok(())
}

fn validate_output_resolution_requirements(
    definition: &TransformationDefinition,
    proposal: &TransformationProposal,
    organism: Option<&OrganismStateAggregate>,
) -> Result<(), ResolutionValidationFailure> {
    let Some(organism) = organism else { return Ok(()); };
    for port in definition.outputs() {
        let is_used = proposal.output_effects().iter().any(|effect| effect.port_id() == port.id())
            || proposal.material_transfers().iter().any(|transfer| transfer.output_port_id() == port.id());
        if !is_used { continue; }
        match port.location() {
            TransformationAccountingLocation::OrganismResourcePool(resource_type) =>
                validate_resource_pool_output_resolution(
                    organism.materials().resources().pool(resource_type).contents(),
                    port.resolution_requirement(),
                )?,
            TransformationAccountingLocation::OrganismAcquiredMaterial =>
                validate_acquired_material_output_resolution(
                    organism.materials().acquired_material().contents(),
                    port.resolution_requirement(),
                )?,
            _ => {}
        }
    }
    Ok(())
}

fn validate_resource_pool_output_resolution(
    contents: &ResourcePoolContents,
    requirement: TransformationResolutionRequirement,
) -> Result<(), ResolutionValidationFailure> {
    if requirement.minimum_level() == ResolutionLevel::DetailedChemicalSpecies {
        return Err(ResolutionValidationFailure::Deferred(
            TransformationEvaluationReason::DetailedChemicalResolutionUnavailable,
        ));
    }
    match contents {
        ResourcePoolContents::Present(_) | ResourcePoolContents::Mixed(_)
        | ResourcePoolContents::ExplicitlyAbsent => Ok(()),
        ResourcePoolContents::Adaptive(_) => match requirement.insufficient_action() {
            InsufficientResolutionAction::RequireRefinement =>
                Err(ResolutionValidationFailure::Deferred(
                    TransformationEvaluationReason::OutputRefinementRequired,
                )),
            InsufficientResolutionAction::Defer =>
                Err(ResolutionValidationFailure::Deferred(
                    TransformationEvaluationReason::OutputResolutionBelowMinimum,
                )),
            InsufficientResolutionAction::Reject =>
                Err(ResolutionValidationFailure::Invalid(
                    TransformationEvaluationReason::OutputResolutionBelowMinimum,
                )),
        },
        ResourcePoolContents::Unresolved => Err(ResolutionValidationFailure::Deferred(
            TransformationEvaluationReason::OutputResolutionBelowMinimum,
        )),
    }
}

fn validate_acquired_material_resolution(
    contents: &AcquiredMaterialContents,
    material: &MaterialDefinitionReference,
    requirement: TransformationResolutionRequirement,
) -> Result<(), ResolutionValidationFailure> {
    if requirement.minimum_level() == ResolutionLevel::DetailedChemicalSpecies {
        return Err(ResolutionValidationFailure::Deferred(
            TransformationEvaluationReason::DetailedChemicalResolutionUnavailable,
        ));
    }
    let identified = |entries: &[crate::material::MaterialInventoryEntry]| entries.iter().any(|entry| {
        entry.material_id() == material.material_id()
            && entry.material_version() == material.material_version()
    });
    match contents {
        AcquiredMaterialContents::Present(entries) => if identified(entries) { Ok(()) } else {
            Err(ResolutionValidationFailure::Infeasible(TransformationEvaluationReason::InputMaterialUnavailable))
        },
        AcquiredMaterialContents::Mixed(mixed) => if identified(mixed.identified()) { Ok(()) }
            else if mixed.unresolved_remainder().value() > 0.0 {
                Err(ResolutionValidationFailure::Deferred(TransformationEvaluationReason::InputMaterialUnidentified))
            } else {
                Err(ResolutionValidationFailure::Infeasible(TransformationEvaluationReason::InputMaterialUnavailable))
            },
        AcquiredMaterialContents::Adaptive(adaptive) => {
            let known = adaptive.composition().is_some_and(|composition| {
                composition.composition().constituents().iter().any(|constituent| {
                    constituent.material_id() == material.material_id()
                        && constituent.material_version() == material.material_version()
                })
            });
            if !known {
                return Err(ResolutionValidationFailure::Deferred(TransformationEvaluationReason::InputMaterialUnidentified));
            }
            match requirement.insufficient_action() {
                InsufficientResolutionAction::RequireRefinement => Err(ResolutionValidationFailure::Deferred(TransformationEvaluationReason::InputRefinementRequired)),
                InsufficientResolutionAction::Defer => Err(ResolutionValidationFailure::Deferred(TransformationEvaluationReason::InputResolutionBelowMinimum)),
                InsufficientResolutionAction::Reject => Err(ResolutionValidationFailure::Invalid(TransformationEvaluationReason::InputResolutionBelowMinimum)),
            }
        }
        AcquiredMaterialContents::ExplicitlyAbsent => Err(ResolutionValidationFailure::Infeasible(TransformationEvaluationReason::InputMaterialUnavailable)),
        AcquiredMaterialContents::Unresolved => Err(ResolutionValidationFailure::Deferred(TransformationEvaluationReason::InputResolutionBelowMinimum)),
    }
}

fn validate_acquired_material_output_resolution(
    contents: &AcquiredMaterialContents,
    requirement: TransformationResolutionRequirement,
) -> Result<(), ResolutionValidationFailure> {
    if requirement.minimum_level() == ResolutionLevel::DetailedChemicalSpecies {
        return Err(ResolutionValidationFailure::Deferred(TransformationEvaluationReason::DetailedChemicalResolutionUnavailable));
    }
    match contents {
        AcquiredMaterialContents::Present(_) | AcquiredMaterialContents::Mixed(_)
        | AcquiredMaterialContents::ExplicitlyAbsent => Ok(()),
        AcquiredMaterialContents::Adaptive(_) => match requirement.insufficient_action() {
            InsufficientResolutionAction::RequireRefinement => Err(ResolutionValidationFailure::Deferred(TransformationEvaluationReason::OutputRefinementRequired)),
            InsufficientResolutionAction::Defer => Err(ResolutionValidationFailure::Deferred(TransformationEvaluationReason::OutputResolutionBelowMinimum)),
            InsufficientResolutionAction::Reject => Err(ResolutionValidationFailure::Invalid(TransformationEvaluationReason::OutputResolutionBelowMinimum)),
        },
        AcquiredMaterialContents::Unresolved => Err(ResolutionValidationFailure::Deferred(TransformationEvaluationReason::OutputResolutionBelowMinimum)),
    }
}

pub(crate) fn validate_runtime_acquired_material_resolution(
    contents: &AcquiredMaterialContents,
    material: &MaterialDefinitionReference,
    requirement: TransformationResolutionRequirement,
) -> Result<(), TransformationEvaluationReason> {
    validate_acquired_material_resolution(contents, material, requirement).map_err(|failure| match failure {
        ResolutionValidationFailure::Deferred(reason) | ResolutionValidationFailure::Infeasible(reason)
        | ResolutionValidationFailure::Invalid(reason) => reason,
    })
}

pub(crate) fn validate_runtime_acquired_material_output_resolution(
    contents: &AcquiredMaterialContents,
    requirement: TransformationResolutionRequirement,
) -> Result<(), TransformationEvaluationReason> {
    validate_acquired_material_output_resolution(contents, requirement).map_err(|failure| match failure {
        ResolutionValidationFailure::Deferred(reason) | ResolutionValidationFailure::Infeasible(reason)
        | ResolutionValidationFailure::Invalid(reason) => reason,
    })
}

pub(crate) fn validate_runtime_resource_pool_output_resolution(
    contents: &ResourcePoolContents,
    requirement: TransformationResolutionRequirement,
) -> Result<(), TransformationEvaluationReason> {
    validate_resource_pool_output_resolution(contents, requirement).map_err(|failure| match failure {
        ResolutionValidationFailure::Deferred(reason)
        | ResolutionValidationFailure::Infeasible(reason)
        | ResolutionValidationFailure::Invalid(reason) => reason,
    })
}

pub(crate) fn validate_runtime_resource_pool_resolution(
    contents: &ResourcePoolContents,
    material: &MaterialDefinitionReference,
    requirement: TransformationResolutionRequirement,
) -> Result<(), TransformationEvaluationReason> {
    validate_resource_pool_resolution(contents, material, requirement).map_err(|failure| match failure {
        ResolutionValidationFailure::Deferred(reason)
        | ResolutionValidationFailure::Infeasible(reason)
        | ResolutionValidationFailure::Invalid(reason) => reason,
    })
}

fn validate_resource_pool_resolution(
    contents: &ResourcePoolContents,
    material: &MaterialDefinitionReference,
    requirement: TransformationResolutionRequirement,
) -> Result<(), ResolutionValidationFailure> {
    if requirement.minimum_level() == ResolutionLevel::DetailedChemicalSpecies {
        return Err(ResolutionValidationFailure::Deferred(
            TransformationEvaluationReason::DetailedChemicalResolutionUnavailable,
        ));
    }
    let identified = |entries: &[crate::material::MaterialInventoryEntry]| {
        entries.iter().any(|entry| {
            entry.material_id() == material.material_id()
                && entry.material_version() == material.material_version()
        })
    };
    match contents {
        ResourcePoolContents::Present(entries) => {
            if identified(entries) { Ok(()) } else {
                Err(ResolutionValidationFailure::Infeasible(
                    TransformationEvaluationReason::InputMaterialUnavailable,
                ))
            }
        }
        ResourcePoolContents::Mixed(mixed) => {
            if identified(mixed.identified()) { Ok(()) }
            else if mixed.unresolved_remainder().value() > 0.0 {
                Err(ResolutionValidationFailure::Deferred(
                    TransformationEvaluationReason::InputMaterialUnidentified,
                ))
            } else {
                Err(ResolutionValidationFailure::Infeasible(
                    TransformationEvaluationReason::InputMaterialUnavailable,
                ))
            }
        }
        ResourcePoolContents::Adaptive(adaptive) => {
            let known = adaptive.composition().is_some_and(|composition| {
                composition.composition().constituents().iter().any(|constituent| {
                    constituent.material_id() == material.material_id()
                        && constituent.material_version() == material.material_version()
                })
            });
            if known {
                match requirement.insufficient_action() {
                    InsufficientResolutionAction::RequireRefinement =>
                        Err(ResolutionValidationFailure::Deferred(
                            TransformationEvaluationReason::InputRefinementRequired,
                        )),
                    InsufficientResolutionAction::Defer =>
                        Err(ResolutionValidationFailure::Deferred(
                            TransformationEvaluationReason::InputResolutionBelowMinimum,
                        )),
                    InsufficientResolutionAction::Reject =>
                        Err(ResolutionValidationFailure::Invalid(
                            TransformationEvaluationReason::InputResolutionBelowMinimum,
                        )),
                }
            } else {
                Err(ResolutionValidationFailure::Deferred(
                    TransformationEvaluationReason::InputMaterialUnidentified,
                ))
            }
        }
        ResourcePoolContents::ExplicitlyAbsent => Err(ResolutionValidationFailure::Infeasible(
            TransformationEvaluationReason::InputMaterialUnavailable,
        )),
        ResourcePoolContents::Unresolved => Err(ResolutionValidationFailure::Deferred(
            TransformationEvaluationReason::InputResolutionBelowMinimum,
        )),
    }
}

enum CapabilityValidationFailure {
    Invalid(TransformationEvaluationReason),
    Infeasible(TransformationEvaluationReason),
    Deferred(TransformationEvaluationReason),
}

fn validate_required_capabilities(
    definition: &TransformationDefinition,
    context: &TransformationEvaluationContext<'_>,
) -> Result<(), CapabilityValidationFailure> {
    if definition.required_capabilities().is_empty() {
        return Ok(());
    }
    let profile = context.profile_definition().ok_or(
        CapabilityValidationFailure::Invalid(TransformationEvaluationReason::CapabilityProfileNotRetained),
    )?;
    if profile.id() != context.active_profile() {
        return Err(CapabilityValidationFailure::Invalid(
            TransformationEvaluationReason::ProfileMismatch,
        ));
    }
    let expected_profile_version = context.profile_version().ok_or(
        CapabilityValidationFailure::Invalid(TransformationEvaluationReason::CapabilityProfileVersionNotPinned),
    )?;
    if profile.version() != expected_profile_version {
        return Err(CapabilityValidationFailure::Invalid(TransformationEvaluationReason::ProfileMismatch));
    }
    let organism = context.organism().ok_or(
        CapabilityValidationFailure::Deferred(TransformationEvaluationReason::OrganismStateNotRetained),
    )?;
    let profile_binding = organism.information().profile_binding().ok_or(
        CapabilityValidationFailure::Invalid(TransformationEvaluationReason::ProfileMismatch),
    )?;
    if profile_binding.profile_id() != context.active_profile() {
        return Err(CapabilityValidationFailure::Invalid(
            TransformationEvaluationReason::ProfileMismatch,
        ));
    }
    let realizers = match organism.machinery().contents() {
        FunctionalMachineryContents::Present(realizers) => realizers,
        FunctionalMachineryContents::Unresolved => {
            return Err(CapabilityValidationFailure::Deferred(
                TransformationEvaluationReason::MachineryStateUnresolved,
            ));
        }
    };
    for (capability_id, version) in definition.required_capabilities() {
        let capability_definition = profile.resolve_capability(capability_id, *version).ok_or(
            CapabilityValidationFailure::Invalid(
                TransformationEvaluationReason::RequiredCapabilityDefinitionNotInProfile,
            ),
        )?;
        if !capability_definition.accepted_substrates().is_execution_ready()
            || !capability_definition.response_law().is_execution_ready()
        {
            return Err(CapabilityValidationFailure::Deferred(
                TransformationEvaluationReason::RequiredCapabilityDefinitionUnresolved,
            ));
        }
        let instance = organism.machinery().capability_instances().iter().find(|instance| {
            instance.capability_id() == capability_id && instance.definition_version() == *version
        }).ok_or(CapabilityValidationFailure::Infeasible(
            TransformationEvaluationReason::RequiredCapabilityNotInstantiated,
        ))?;
        let realizer = realizers.iter().find(|realizer| realizer.capability_id() == capability_id)
            .ok_or(CapabilityValidationFailure::Infeasible(
                TransformationEvaluationReason::RequiredCapabilityNotRealized,
            ))?;
        if instance.profile_id() != context.active_profile()
            || instance.machinery_class() != capability_definition.machinery_class()
            || realizer.class() != capability_definition.machinery_class()
            || instance.host_structure() != realizer.host_structure()
        {
            return Err(CapabilityValidationFailure::Invalid(
                TransformationEvaluationReason::CapabilityMachineryClassMismatch,
            ));
        }
        if !matches!(instance.expression().status(), ParameterStatus::Approved | ParameterStatus::Derived) {
            return Err(CapabilityValidationFailure::Deferred(
                TransformationEvaluationReason::CapabilityExpressionUnresolved,
            ));
        }
        let abundance = instance.expression().relative_abundance().ok_or(
            CapabilityValidationFailure::Deferred(
                TransformationEvaluationReason::CapabilityExpressionUnresolved,
            ),
        )?;
        if abundance <= 0.0 {
            return Err(CapabilityValidationFailure::Infeasible(
                TransformationEvaluationReason::CapabilityNotExpressed,
            ));
        }
        if realizer.condition() != FunctionalRealizerCondition::Functional {
            return Err(CapabilityValidationFailure::Infeasible(
                TransformationEvaluationReason::CapabilityNotFunctional,
            ));
        }
        let structures = match organism.structures().structures() {
            OrganismStructureContents::Present(structures) => structures,
            OrganismStructureContents::Unresolved => {
                return Err(CapabilityValidationFailure::Deferred(
                    TransformationEvaluationReason::StructureStateUnresolved,
                ));
            }
        };
        let host = structures.iter().find(|structure| structure.id() == instance.host_structure())
            .ok_or(CapabilityValidationFailure::Invalid(
                TransformationEvaluationReason::CapabilityHostStructureMismatch,
            ))?;
        if host.integrity() != StructuralIntegrity::Intact
            || host.function() != StructuralFunction::Functional
        {
            return Err(CapabilityValidationFailure::Infeasible(
                TransformationEvaluationReason::CapabilityHostNotFunctional,
            ));
        }
    }
    Ok(())
}

fn validate_paired_port_effects(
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
        if input.material() != transfer.input_material()
            || output.material() != transfer.output_material()
        {
            return Err(TransformationEvaluationReason::PortMaterialMismatch);
        }
        if input.quantity_basis() != transfer.input_quantity().basis()
            || output.quantity_basis() != transfer.output_quantity().basis()
        {
            return Err(TransformationEvaluationReason::PortQuantityBasisMismatch);
        }
        let expected_input = input.stoichiometric_coefficient().apply_quantity(proposal.extent())
            .map_err(|_| TransformationEvaluationReason::StoichiometricExtentMismatch)?;
        let expected_output = output.stoichiometric_coefficient().apply_quantity(proposal.extent())
            .map_err(|_| TransformationEvaluationReason::StoichiometricExtentMismatch)?;
        if expected_input != transfer.input_quantity() || expected_output != transfer.output_quantity() {
            return Err(TransformationEvaluationReason::StoichiometricExtentMismatch);
        }
        if !used_inputs.insert(input.id()) || !used_outputs.insert(output.id()) {
            return Err(TransformationEvaluationReason::DuplicatePortEffect);
        }
    }
    if definition.inputs().iter().any(|port| port.required() && !used_inputs.contains(port.id()))
        || definition.outputs().iter().any(|port| port.required() && !used_outputs.contains(port.id()))
    {
        return Err(TransformationEvaluationReason::MissingRequiredPortTransfer);
    }
    Ok(())
}

fn validate_independent_port_effects(
    definition: &TransformationDefinition,
    proposal: &TransformationProposal,
) -> Result<(), TransformationEvaluationReason> {
    let mut used_inputs = HashSet::new();
    let mut used_outputs = HashSet::new();
    for effect in proposal.input_effects() {
        let port = definition.inputs().iter()
            .find(|port| port.id() == effect.port_id())
            .ok_or(TransformationEvaluationReason::UnknownInputPort)?;
        if port.material() != effect.material() {
            return Err(TransformationEvaluationReason::PortMaterialMismatch);
        }
        if port.quantity_basis() != effect.quantity().basis() {
            return Err(TransformationEvaluationReason::PortQuantityBasisMismatch);
        }
        let expected = port.stoichiometric_coefficient().apply_quantity(proposal.extent())
            .map_err(|_| TransformationEvaluationReason::StoichiometricExtentMismatch)?;
        if expected != effect.quantity() {
            return Err(TransformationEvaluationReason::StoichiometricExtentMismatch);
        }
        if !used_inputs.insert(port.id()) {
            return Err(TransformationEvaluationReason::DuplicatePortEffect);
        }
    }
    for effect in proposal.output_effects() {
        let port = definition.outputs().iter()
            .find(|port| port.id() == effect.port_id())
            .ok_or(TransformationEvaluationReason::UnknownOutputPort)?;
        if port.material() != effect.material() {
            return Err(TransformationEvaluationReason::PortMaterialMismatch);
        }
        if port.quantity_basis() != effect.quantity().basis() {
            return Err(TransformationEvaluationReason::PortQuantityBasisMismatch);
        }
        let expected = port.stoichiometric_coefficient().apply_quantity(proposal.extent())
            .map_err(|_| TransformationEvaluationReason::StoichiometricExtentMismatch)?;
        if expected != effect.quantity() {
            return Err(TransformationEvaluationReason::StoichiometricExtentMismatch);
        }
        if !used_outputs.insert(port.id()) {
            return Err(TransformationEvaluationReason::DuplicatePortEffect);
        }
    }
    if definition.inputs().iter().any(|port| port.required() && !used_inputs.contains(port.id()))
        || definition.outputs().iter().any(|port| port.required() && !used_outputs.contains(port.id()))
    {
        return Err(TransformationEvaluationReason::MissingRequiredPortTransfer);
    }
    Ok(())
}

fn validate_proposal(
    definition: &TransformationDefinition,
    proposal: &TransformationProposal,
    material_catalog: Option<&MaterialCatalog>,
) -> Result<(), TransformationEvaluationReason> { 
    if !proposal.input_effects().is_empty() || !proposal.output_effects().is_empty() {
        if !proposal.material_transfers().is_empty() {
            return Err(TransformationEvaluationReason::InvalidRuleResult);
        }
        validate_independent_port_effects(definition, proposal)?;
    } else {
        validate_paired_port_effects(definition, proposal)?;
    }
    match definition.accounting() {
        TransformationAccountingRule::IdentityPreservingTransfer => {
            let identity_is_valid = if proposal.input_effects().is_empty() && proposal.output_effects().is_empty() {
                proposal.material_transfers().len() == 1
                    && proposal.material_transfers()[0].input_material() == proposal.material_transfers()[0].output_material()
                    && proposal.material_transfers()[0].input_quantity() == proposal.material_transfers()[0].output_quantity()
                    && proposal.extent() == proposal.material_transfers()[0].input_quantity()
            } else {
                proposal.input_effects().len() == 1
                    && proposal.output_effects().len() == 1
                    && proposal.input_effects()[0].material() == proposal.output_effects()[0].material()
                    && proposal.input_effects()[0].quantity() == proposal.output_effects()[0].quantity()
                    && proposal.extent() == proposal.input_effects()[0].quantity()
            };
            if !identity_is_valid || !proposal.constituent_balances().is_empty() {
                return Err(TransformationEvaluationReason::IdentityTransferMismatch);
            }
        }
        TransformationAccountingRule::MultiMaterialIdentityPreservingTransfer => {
            if !proposal.constituent_balances().is_empty() {
                return Err(TransformationEvaluationReason::AtpEffectMismatch);
            }
            if proposal.input_effects().len() < 2 || proposal.input_effects().len() != proposal.output_effects().len() {
                return Err(TransformationEvaluationReason::IdentityTransferMismatch);
            }
            for input in proposal.input_effects() {
                let outputs: Vec<_> = proposal.output_effects().iter().filter(|output| output.material() == input.material()).collect();
                if outputs.len() != 1 || outputs[0].quantity() != input.quantity() {
                    return Err(TransformationEvaluationReason::IdentityTransferMismatch);
                }
            }
        }
        TransformationAccountingRule::ConstituentBalancedConversion => {
            if proposal.constituent_balances().is_empty() {
                return Err(TransformationEvaluationReason::ConstituentAccountingMissing);
            }
            let catalog = material_catalog.ok_or(TransformationEvaluationReason::MaterialCatalogNotRetained)?;
            if proposal.input_effects().is_empty() && proposal.output_effects().is_empty() {
                validate_elemental_constituent_ledger(catalog, proposal)?;
            } else {
                validate_elemental_constituent_ledger_from_ports(catalog, proposal)?;
            }
        }
    }
    match definition.atp() {
        TransformationAtpSpecification::Neutral if !proposal.atp_effect().is_neutral() => {
            Err(TransformationEvaluationReason::AtpEffectMismatch)
        }
        TransformationAtpSpecification::Neutral => Ok(()),
        TransformationAtpSpecification::PerExtent { consumed, produced } => {
            let MaterialQuantity::Amount(extent) = proposal.extent() else {
                return Err(TransformationEvaluationReason::AtpEffectMismatch);
            };
            let expected_consumed = consumed.apply(extent)
                .map_err(|_| TransformationEvaluationReason::AtpEffectMismatch)?;
            let expected_produced = produced.apply(extent)
                .map_err(|_| TransformationEvaluationReason::AtpEffectMismatch)?;
            if proposal.atp_effect().consumed() == expected_consumed
                && proposal.atp_effect().produced() == expected_produced
            {
                Ok(())
            } else {
                Err(TransformationEvaluationReason::AtpEffectMismatch)
            }
        }
        TransformationAtpSpecification::Unresolved => Ok(()),
    }
}

fn validate_mass_fraction_constituent_ledger(
    catalog: &MaterialCatalog,
    inputs: Vec<(&MaterialDefinitionReference, MaterialQuantity)>,
    outputs: Vec<(&MaterialDefinitionReference, MaterialQuantity)>,
    declared: &[TransformationConstituentBalance],
) -> Result<(), TransformationEvaluationReason> {
    fn has_elemental_mass_composition(
        catalog: &MaterialCatalog,
        material_id: &MaterialDefinitionId,
        material_version: u32,
    ) -> Result<bool, TransformationEvaluationReason> {
        let definition = catalog.resolve_definition(material_id, material_version)
            .ok_or(TransformationEvaluationReason::MaterialDefinitionNotInCatalog)?;
        match definition.composition() {
            Some(MaterialComposition::ChemicallyDefined(composition)) =>
                Ok(composition.elemental_mass_composition().is_some()),
            Some(MaterialComposition::Heterogeneous(composition))
                if composition.characterization() == CompositionCharacterization::Complete => {
                    for constituent in composition.constituents() {
                        if !has_elemental_mass_composition(catalog, constituent.material_id(), constituent.material_version())? {
                            return Ok(false);
                        }
                    }
                    Ok(true)
                }
            Some(MaterialComposition::Heterogeneous(_)) | None => Ok(false),
        }
    }

    let mut all_have_elemental_mass_composition = true;
    for (material, quantity) in inputs.iter().chain(outputs.iter()) {
        if !matches!(quantity, MaterialQuantity::Mass(_)) {
            return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
        }
        all_have_elemental_mass_composition &= has_elemental_mass_composition(
            catalog, material.material_id(), material.material_version(),
        )?;
    }
    if all_have_elemental_mass_composition {
        return validate_elemental_mass_fraction_ledger(catalog, inputs, outputs, declared);
    }

    fn accumulate_identity_constituents(
        catalog: &MaterialCatalog,
        material_id: &MaterialDefinitionId,
        material_version: u32,
        mass: f64,
        totals: &mut std::collections::BTreeMap<String, f64>,
    ) -> Result<(), TransformationEvaluationReason> {
        let definition = catalog.resolve_definition(material_id, material_version)
            .ok_or(TransformationEvaluationReason::MaterialDefinitionNotInCatalog)?;
        match definition.composition() {
            Some(MaterialComposition::Heterogeneous(composition))
                if composition.characterization() == CompositionCharacterization::Complete => {
                    for constituent in composition.constituents() {
                        accumulate_identity_constituents(
                            catalog, constituent.material_id(), constituent.material_version(),
                            mass * constituent.mass_fraction().value(), totals,
                        )?;
                    }
                }
            // Without explicit elemental mass fractions, a chemical leaf is conserved
            // only by exact material identity and mass. No chemistry is inferred.
            Some(MaterialComposition::ChemicallyDefined(_)) => {
                let key = format!("{}@v{}", material_id, material_version);
                *totals.entry(key).or_default() += mass;
            }
            Some(MaterialComposition::Heterogeneous(_)) | None => {
                return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
            }
        }
        Ok(())
    }

    fn identity_totals(
        catalog: &MaterialCatalog,
        effects: Vec<(&MaterialDefinitionReference, MaterialQuantity)>,
    ) -> Result<std::collections::BTreeMap<String, f64>, TransformationEvaluationReason> {
        let mut totals = std::collections::BTreeMap::<String, f64>::new();
        for (material, quantity) in effects {
            let MaterialQuantity::Mass(mass) = quantity else {
                return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
            };
            accumulate_identity_constituents(catalog, material.material_id(), material.material_version(), mass.value(), &mut totals)?;
        }
        Ok(totals)
    }

    let input_totals = identity_totals(catalog, inputs)?;
    let output_totals = identity_totals(catalog, outputs)?;
    if input_totals != output_totals {
        return Err(TransformationEvaluationReason::ConstituentImbalance);
    }
    validate_declared_mass_constituent_totals(&input_totals, &output_totals, declared)
}

fn validate_elemental_mass_fraction_ledger(
    catalog: &MaterialCatalog,
    inputs: Vec<(&MaterialDefinitionReference, MaterialQuantity)>,
    outputs: Vec<(&MaterialDefinitionReference, MaterialQuantity)>,
    declared: &[TransformationConstituentBalance],
) -> Result<(), TransformationEvaluationReason> {
    fn accumulate(
        catalog: &MaterialCatalog,
        material_id: &MaterialDefinitionId,
        material_version: u32,
        mass: f64,
        totals: &mut std::collections::BTreeMap<String, f64>,
    ) -> Result<(), TransformationEvaluationReason> {
        let definition = catalog.resolve_definition(material_id, material_version)
            .ok_or(TransformationEvaluationReason::MaterialDefinitionNotInCatalog)?;
        match definition.composition() {
            Some(MaterialComposition::ChemicallyDefined(composition)) => {
                let elemental = composition.elemental_mass_composition()
                    .ok_or(TransformationEvaluationReason::MaterialCompositionUnresolved)?;
                for fraction in elemental.fractions() {
                    *totals.entry(fraction.element_symbol().to_owned()).or_default()
                        += mass * fraction.mass_fraction().value();
                }
            }
            Some(MaterialComposition::Heterogeneous(composition))
                if composition.characterization() == CompositionCharacterization::Complete => {
                    for constituent in composition.constituents() {
                        accumulate(catalog, constituent.material_id(), constituent.material_version(),
                            mass * constituent.mass_fraction().value(), totals)?;
                    }
                }
            Some(MaterialComposition::Heterogeneous(_)) | None => {
                return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
            }
        }
        Ok(())
    }
    fn totals(
        catalog: &MaterialCatalog,
        effects: Vec<(&MaterialDefinitionReference, MaterialQuantity)>,
    ) -> Result<std::collections::BTreeMap<String, f64>, TransformationEvaluationReason> {
        let mut totals = std::collections::BTreeMap::<String, f64>::new();
        for (material, quantity) in effects {
            let MaterialQuantity::Mass(mass) = quantity else {
                return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
            };
            accumulate(catalog, material.material_id(), material.material_version(), mass.value(), &mut totals)?;
        }
        Ok(totals)
    }
    let input_totals = totals(catalog, inputs)?;
    let output_totals = totals(catalog, outputs)?;
    if input_totals != output_totals {
        return Err(TransformationEvaluationReason::ConstituentImbalance);
    }
    validate_declared_mass_constituent_totals(&input_totals, &output_totals, declared)
}

fn validate_declared_mass_constituent_totals(
    input_totals: &std::collections::BTreeMap<String, f64>,
    output_totals: &std::collections::BTreeMap<String, f64>,
    declared: &[TransformationConstituentBalance],
) -> Result<(), TransformationEvaluationReason> {
    if declared.len() != input_totals.len() {
        return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
    }
    for (constituent, input_total) in input_totals {
        let balance = declared.iter().find(|balance| balance.constituent_id() == constituent)
            .ok_or(TransformationEvaluationReason::ConstituentLedgerMismatch)?;
        let (MaterialQuantity::Mass(input), MaterialQuantity::Mass(output)) =
            (balance.input_quantity(), balance.output_quantity())
        else { return Err(TransformationEvaluationReason::ConstituentLedgerMismatch); };
        if input.value() != *input_total || output.value() != output_totals[constituent] || input != output {
            return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
        }
    }
    Ok(())
}

fn validate_elemental_constituent_ledger(
    catalog: &MaterialCatalog,
    proposal: &TransformationProposal,
) -> Result<(), TransformationEvaluationReason> {
    if proposal.material_transfers().iter().any(|transfer| {
        matches!(transfer.input_quantity(), MaterialQuantity::Mass(_))
            || matches!(transfer.output_quantity(), MaterialQuantity::Mass(_))
    }) {
        return validate_mass_fraction_constituent_ledger(
            catalog,
            proposal.material_transfers().iter()
                .map(|transfer| (transfer.input_material(), transfer.input_quantity()))
                .collect(),
            proposal.material_transfers().iter()
                .map(|transfer| (transfer.output_material(), transfer.output_quantity()))
                .collect(),
            proposal.constituent_balances(),
        );
    }
    let mut input_elements = std::collections::BTreeMap::<String, f64>::new();
    let mut output_elements = std::collections::BTreeMap::<String, f64>::new();
    for transfer in proposal.material_transfers() {
        let MaterialQuantity::Amount(input_amount) = transfer.input_quantity() else {
            return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
        };
        let MaterialQuantity::Amount(output_amount) = transfer.output_quantity() else {
            return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
        };
        let input_definition = catalog.resolve_definition(
            transfer.input_material().material_id(),
            transfer.input_material().material_version(),
        ).ok_or(TransformationEvaluationReason::MaterialDefinitionNotInCatalog)?;
        let output_definition = catalog.resolve_definition(
            transfer.output_material().material_id(),
            transfer.output_material().material_version(),
        ).ok_or(TransformationEvaluationReason::MaterialDefinitionNotInCatalog)?;
        let input_stoichiometry = match input_definition.composition() {
            Some(MaterialComposition::ChemicallyDefined(composition)) =>
                composition.elemental_stoichiometry().ok_or(
                    TransformationEvaluationReason::MaterialCompositionUnresolved,
                )?,
            _ => return Err(TransformationEvaluationReason::MaterialCompositionUnresolved),
        };
        let output_stoichiometry = match output_definition.composition() {
            Some(MaterialComposition::ChemicallyDefined(composition)) =>
                composition.elemental_stoichiometry().ok_or(
                    TransformationEvaluationReason::MaterialCompositionUnresolved,
                )?,
            _ => return Err(TransformationEvaluationReason::MaterialCompositionUnresolved),
        };
        for element in input_stoichiometry {
            *input_elements.entry(element.element_symbol().to_owned()).or_default()
                += input_amount.value() * element.amount();
        }
        for element in output_stoichiometry {
            *output_elements.entry(element.element_symbol().to_owned()).or_default()
                += output_amount.value() * element.amount();
        }
    }
    if input_elements != output_elements {
        return Err(TransformationEvaluationReason::ConstituentImbalance);
    }
    let declared = proposal.constituent_balances();
    if declared.len() != input_elements.len() {
        return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
    }
    for (element, input_total) in &input_elements {
        let balance = declared.iter().find(|balance| balance.constituent_id() == element)
            .ok_or(TransformationEvaluationReason::ConstituentLedgerMismatch)?;
        let (MaterialQuantity::Amount(input), MaterialQuantity::Amount(output)) =
            (balance.input_quantity(), balance.output_quantity())
        else {
            return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
        };
        if input.value() != *input_total
            || output.value() != output_elements[element]
            || input != output
        {
            return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
        }
    }
    Ok(())
}

fn validate_elemental_constituent_ledger_from_ports(
    catalog: &MaterialCatalog,
    proposal: &TransformationProposal,
) -> Result<(), TransformationEvaluationReason> {
    if proposal.input_effects().iter().any(|effect| matches!(effect.quantity(), MaterialQuantity::Mass(_)))
        || proposal.output_effects().iter().any(|effect| matches!(effect.quantity(), MaterialQuantity::Mass(_)))
    {
        return validate_mass_fraction_constituent_ledger(
            catalog,
            proposal.input_effects().iter()
                .map(|effect| (effect.material(), effect.quantity()))
                .collect(),
            proposal.output_effects().iter()
                .map(|effect| (effect.material(), effect.quantity()))
                .collect(),
            proposal.constituent_balances(),
        );
    }
    let mut input_elements = std::collections::BTreeMap::<String, f64>::new();
    let mut output_elements = std::collections::BTreeMap::<String, f64>::new();
    for (material, quantity) in proposal.input_effects().iter()
        .map(|effect| (effect.material(), effect.quantity()))
    {
        let MaterialQuantity::Amount(amount) = quantity else {
            return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
        };
        let definition = catalog.resolve_definition(material.material_id(), material.material_version())
            .ok_or(TransformationEvaluationReason::MaterialDefinitionNotInCatalog)?;
        let stoichiometry = match definition.composition() {
            Some(MaterialComposition::ChemicallyDefined(composition)) =>
                composition.elemental_stoichiometry().ok_or(TransformationEvaluationReason::MaterialCompositionUnresolved)?,
            _ => return Err(TransformationEvaluationReason::MaterialCompositionUnresolved),
        };
        for element in stoichiometry {
            *input_elements.entry(element.element_symbol().to_owned()).or_default()
                += amount.value() * element.amount();
        }
    }
    for (material, quantity) in proposal.output_effects().iter()
        .map(|effect| (effect.material(), effect.quantity()))
    {
        let MaterialQuantity::Amount(amount) = quantity else {
            return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
        };
        let definition = catalog.resolve_definition(material.material_id(), material.material_version())
            .ok_or(TransformationEvaluationReason::MaterialDefinitionNotInCatalog)?;
        let stoichiometry = match definition.composition() {
            Some(MaterialComposition::ChemicallyDefined(composition)) =>
                composition.elemental_stoichiometry().ok_or(TransformationEvaluationReason::MaterialCompositionUnresolved)?,
            _ => return Err(TransformationEvaluationReason::MaterialCompositionUnresolved),
        };
        for element in stoichiometry {
            *output_elements.entry(element.element_symbol().to_owned()).or_default()
                += amount.value() * element.amount();
        }
    }
    if input_elements != output_elements {
        return Err(TransformationEvaluationReason::ConstituentImbalance);
    }
    let declared = proposal.constituent_balances();
    if declared.len() != input_elements.len() {
        return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
    }
    for (element, input_total) in &input_elements {
        let balance = declared.iter().find(|balance| balance.constituent_id() == element)
            .ok_or(TransformationEvaluationReason::ConstituentLedgerMismatch)?;
        let (MaterialQuantity::Amount(input), MaterialQuantity::Amount(output)) =
            (balance.input_quantity(), balance.output_quantity())
        else {
            return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
        };
        if input.value() != *input_total || output.value() != output_elements[element] || input != output {
            return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
        }
    }
    Ok(())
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
        identity::{CatalogVersionId, MaterialDefinitionId, OperationRequestId},
        material::{ChemicalComposition, CompositionCharacterization, ElementalMassComposition, ElementalMassFraction, ElementalStoichiometricAmount, HeterogeneousComposition, MaterialCatalog, MaterialComposition, MaterialConstituentFraction, MaterialDefinition, MaterialInventoryEntry, MaterialMassFraction},
        resolution::{AdaptiveMaterialPool, CompositionEvidence, MixedResolutionPool},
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
    fn resolution_contract_accepts_identified_material_in_a_mixed_pool() {
        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap();
        let entry = MaterialInventoryEntry::new(
            material.material_id().clone(), material.material_version(),
            MaterialQuantity::Mass(MassKg::new(0.5).unwrap()),
        ).unwrap();
        let mixed = MixedResolutionPool::new(
            vec![entry], MassKg::new(0.5).unwrap(),
            CompositionEvidence::new("evidence:mixed-resolution-test", "identified substrate remains exact").unwrap(),
        ).unwrap();
        let requirement = TransformationResolutionRequirement::identified_material();
        assert!(validate_resource_pool_resolution(
            &ResourcePoolContents::Mixed(mixed.clone()), &material, requirement,
        ).is_ok());
        let unknown = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:unknown").unwrap(), 1,
        ).unwrap();
        assert!(matches!(
            validate_resource_pool_resolution(&ResourcePoolContents::Mixed(mixed), &unknown, requirement),
            Err(ResolutionValidationFailure::Deferred(
                TransformationEvaluationReason::InputMaterialUnidentified,
            )),
        ));
    }

    #[test]
    fn output_resolution_contract_allows_empty_and_mixed_identified_destinations() {
        let requirement = TransformationResolutionRequirement::identified_material();
        assert!(validate_resource_pool_output_resolution(
            &ResourcePoolContents::ExplicitlyAbsent, requirement,
        ).is_ok());
        let material = MaterialDefinitionId::new("material:output-identified").unwrap();
        let entry = MaterialInventoryEntry::new(
            material, 1, MaterialQuantity::Mass(MassKg::new(0.5).unwrap()),
        ).unwrap();
        let mixed = MixedResolutionPool::new(
            vec![entry], MassKg::new(0.5).unwrap(),
            CompositionEvidence::new("evidence:output-resolution-test", "known destination plus unknown remainder").unwrap(),
        ).unwrap();
        assert!(validate_resource_pool_output_resolution(
            &ResourcePoolContents::Mixed(mixed), requirement,
        ).is_ok());
    }

    #[test]
    fn output_resolution_contract_requests_refinement_for_aggregate_destination() {
        let requirement = TransformationResolutionRequirement::identified_material();
        let adaptive = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
            None,
        ).unwrap();
        assert!(matches!(
            validate_resource_pool_output_resolution(&ResourcePoolContents::Adaptive(adaptive), requirement),
            Err(ResolutionValidationFailure::Deferred(
                TransformationEvaluationReason::OutputRefinementRequired,
            )),
        ));
    }

    #[test]
    fn resolution_contract_defers_when_detailed_chemical_species_are_required() {
        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap();
        let entry = MaterialInventoryEntry::new(
            material.material_id().clone(), material.material_version(),
            MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
        ).unwrap();
        let requirement = TransformationResolutionRequirement::new(
            ResolutionLevel::DetailedChemicalSpecies,
            InsufficientResolutionAction::RequireRefinement,
        );
        assert!(matches!(
            validate_resource_pool_resolution(
                &ResourcePoolContents::Present(vec![entry]), &material, requirement,
            ),
            Err(ResolutionValidationFailure::Deferred(
                TransformationEvaluationReason::DetailedChemicalResolutionUnavailable,
            )),
        ));
    }

    #[test]
    fn material_input_ports_cannot_declare_a_requirement_below_identified_resolution() {
        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap();
        let port = TransformationInputPort::new(
            "substrate", TransformationAccountingLocation::OrganismResourcePool(
                InternalResourceType::UsableCarbohydrates,
            ), material, MaterialQuantityBasis::Mass, true,
            TransformationInputDisposition::Consumed,
        ).unwrap();
        assert_eq!(
            port.with_resolution_requirement(TransformationResolutionRequirement::new(
                ResolutionLevel::AggregatePool, InsufficientResolutionAction::RequireRefinement,
            )),
            Err(TransformationDefinitionError::InvalidResolutionRequirement),
        );
    }

    #[test]
    fn shared_engine_validates_independent_multi_input_and_multi_output_ports() {
        let profile = ProfileId::new("profile:multi-port-test").unwrap();
        let input_a_id = MaterialDefinitionId::new("material:input-a").unwrap();
        let input_b_id = MaterialDefinitionId::new("material:input-b").unwrap();
        let product_id = MaterialDefinitionId::new("material:product").unwrap();
        let coproduct_id = MaterialDefinitionId::new("material:coproduct").unwrap();
        let input_a = MaterialDefinitionReference::new(input_a_id.clone(), 1).unwrap();
        let input_b = MaterialDefinitionReference::new(input_b_id.clone(), 1).unwrap();
        let product = MaterialDefinitionReference::new(product_id.clone(), 1).unwrap();
        let coproduct = MaterialDefinitionReference::new(coproduct_id.clone(), 1).unwrap();
        let chemically_defined = |id: &str, symbol: &str| {
            MaterialDefinition::new(MaterialDefinitionId::new(id).unwrap(), 1, id)
                .unwrap()
                .with_composition(MaterialComposition::ChemicallyDefined(
                    ChemicalComposition::new(
                        id,
                        Some(vec![ElementalStoichiometricAmount::new(symbol, 2.0).unwrap()]),
                    ).unwrap(),
                ))
        };
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:multi-port-test").unwrap(),
            vec![
                chemically_defined("material:input-a", "C"),
                chemically_defined("material:input-b", "H"),
                chemically_defined("material:product", "C"),
                chemically_defined("material:coproduct", "H"),
            ],
            vec![],
        ).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.multi-port-conversion").unwrap(),
            1, profile.clone(), TransformationFunctionalCategory::BreakdownAndConversion,
            "Test independently represented inputs and outputs.",
            vec![
                TransformationInputPort::new("a", TransformationAccountingLocation::OrganismAcquiredMaterial, input_a.clone(), MaterialQuantityBasis::AmountOfSubstance, true, TransformationInputDisposition::Consumed).unwrap(),
                TransformationInputPort::new("b", TransformationAccountingLocation::OrganismAcquiredMaterial, input_b.clone(), MaterialQuantityBasis::AmountOfSubstance, true, TransformationInputDisposition::Consumed).unwrap(),
            ],
            vec![
                TransformationOutputPort::new("product", TransformationAccountingLocation::OrganismProductInventory, product.clone(), MaterialQuantityBasis::AmountOfSubstance, true, TransformationOutputKind::Product).unwrap(),
                TransformationOutputPort::new("coproduct", TransformationAccountingLocation::OrganismProductInventory, coproduct.clone(), MaterialQuantityBasis::AmountOfSubstance, true, TransformationOutputKind::Coproduct).unwrap(),
            ],
            vec![], TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let request = OperationRequest::new(
            OperationRequestId::new("request:multi-port-test").unwrap(),
            definition.id().clone(), definition.version_label(),
            OperationRequestOrigin::External { context: "multi-port validator regression".into() },
            vec!["organism:1/acquired".into()],
            vec!["organism:1/products".into()],
        ).unwrap();
        let snapshot = SnapshotId::new("snapshot:multi-port-test").unwrap();
        let extent = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
        let two = MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap());
        let proposal = TransformationProposal::new_with_port_effects(
            request.id().clone(), definition.id().clone(), 1, snapshot.clone(), extent,
            vec![
                TransformationInputEffect::new("a", "organism:1/acquired", input_a, extent).unwrap(),
                TransformationInputEffect::new("b", "organism:1/acquired", input_b, extent).unwrap(),
            ],
            vec![
                TransformationOutputEffect::new("product", "organism:1/products", product, extent).unwrap(),
                TransformationOutputEffect::new("coproduct", "organism:1/products", coproduct, extent).unwrap(),
            ],
            vec![
                TransformationConstituentBalance::new("C", two, two).unwrap(),
                TransformationConstituentBalance::new("H", two, two).unwrap(),
            ],
            TransformationAtpEffect::neutral(),
        ).unwrap();
        let context = TransformationEvaluationContext::new(&profile, &snapshot, Some(&catalog));
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context, TransformationRuleResult::proposed(proposal.clone()),
        );
        assert!(evaluation.is_proposed(), "{:?}", evaluation.reason());

        let mut wrong_extent = proposal.clone();
        wrong_extent.output_effects[1].quantity = two;
        let rejected = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(wrong_extent),
        );
        assert_eq!(
            rejected.reason(),
            Some(TransformationEvaluationReason::StoichiometricExtentMismatch),
        );

        let mut duplicate_output = proposal.clone();
        duplicate_output.output_effects[1].port_id = "product".to_owned();
        duplicate_output.output_effects[1].material =
            duplicate_output.output_effects[0].material.clone();
        let rejected = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(duplicate_output),
        );
        assert_eq!(
            rejected.reason(),
            Some(TransformationEvaluationReason::DuplicatePortEffect),
        );

        let mut missing_coproduct = proposal;
        missing_coproduct.output_effects.pop();
        let rejected = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(missing_coproduct),
        );
        assert_eq!(
            rejected.reason(),
            Some(TransformationEvaluationReason::MissingRequiredPortTransfer),
        );
    }

    #[test]
    fn shared_engine_balances_complete_heterogeneous_mass_fraction_compositions() {
        let profile = ProfileId::new("profile:mass-fraction-test").unwrap();
        let source_id = MaterialDefinitionId::new("material:composite-source").unwrap();
        let a_id = MaterialDefinitionId::new("material:constituent-a").unwrap();
        let b_id = MaterialDefinitionId::new("material:constituent-b").unwrap();
        let nested_id = MaterialDefinitionId::new("material:nested-composite").unwrap();
        let constituent = |id: MaterialDefinitionId, fraction: f64| {
            MaterialConstituentFraction::new(
                id, 1, MaterialMassFraction::new(fraction).unwrap(),
            ).unwrap()
        };
        let heterogeneous = |constituents| {
            MaterialComposition::Heterogeneous(
                HeterogeneousComposition::new(CompositionCharacterization::Complete, constituents).unwrap(),
            )
        };
        let source = MaterialDefinition::new(source_id.clone(), 1, "composite source").unwrap()
            .with_composition(heterogeneous(vec![
                constituent(nested_id.clone(), 0.5), constituent(a_id.clone(), 0.5),
            ]));
        let nested = MaterialDefinition::new(nested_id, 1, "nested composite").unwrap()
            .with_composition(heterogeneous(vec![
                constituent(a_id.clone(), 0.5), constituent(b_id.clone(), 0.5),
            ]));
        let chemical_leaf = |id: MaterialDefinitionId, name: &str| {
            MaterialDefinition::new(id, 1, name).unwrap()
                .with_composition(MaterialComposition::ChemicallyDefined(
                    ChemicalComposition::new(name, None).unwrap(),
                ))
        };
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:mass-fraction-test").unwrap(),
            vec![
                source, nested,
                chemical_leaf(a_id.clone(), "constituent-a"),
                chemical_leaf(b_id.clone(), "constituent-b"),
            ],
            vec![],
        ).unwrap();
        let source_ref = MaterialDefinitionReference::new(source_id, 1).unwrap();
        let product_a_ref = MaterialDefinitionReference::new(a_id.clone(), 1).unwrap();
        let product_b_ref = MaterialDefinitionReference::new(b_id.clone(), 1).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.mass-fraction-conversion").unwrap(),
            1, profile.clone(), TransformationFunctionalCategory::BreakdownAndConversion,
            "Partition a completely characterized composite by its declared mass fractions.",
            vec![TransformationInputPort::new(
                "source", TransformationAccountingLocation::OrganismAcquiredMaterial,
                source_ref.clone(), MaterialQuantityBasis::Mass, true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![
                TransformationOutputPort::new(
                    "product-a", TransformationAccountingLocation::OrganismProductInventory,
                    product_a_ref.clone(), MaterialQuantityBasis::Mass, true,
                    TransformationOutputKind::Product,
                ).unwrap().with_stoichiometric_coefficient(RationalCoefficient::new(3, 4).unwrap()).unwrap(),
                TransformationOutputPort::new(
                    "product-b", TransformationAccountingLocation::OrganismProductInventory,
                    product_b_ref.clone(), MaterialQuantityBasis::Mass, true,
                    TransformationOutputKind::Coproduct,
                ).unwrap().with_stoichiometric_coefficient(RationalCoefficient::new(1, 4).unwrap()).unwrap(),
            ],
            vec![], TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let request = OperationRequest::new(
            OperationRequestId::new("request:mass-fraction-test").unwrap(),
            definition.id().clone(), definition.version_label(),
            OperationRequestOrigin::External { context: "mass-fraction accounting regression".into() },
            vec!["organism:1/acquired".into()], vec!["organism:1/products".into()],
        ).unwrap();
        let snapshot = SnapshotId::new("snapshot:mass-fraction-test").unwrap();
        let mass = |value| MaterialQuantity::Mass(MassKg::new(value).unwrap());
        let proposal = TransformationProposal::new_with_port_effects(
            request.id().clone(), definition.id().clone(), 1, snapshot.clone(), mass(1.0),
            vec![TransformationInputEffect::new("source", "organism:1/acquired", source_ref, mass(1.0)).unwrap()],
            vec![
                TransformationOutputEffect::new("product-a", "organism:1/products", product_a_ref, mass(0.75)).unwrap(),
                TransformationOutputEffect::new("product-b", "organism:1/products", product_b_ref, mass(0.25)).unwrap(),
            ],
            vec![
                TransformationConstituentBalance::new("material:constituent-a@v1", mass(0.75), mass(0.75)).unwrap(),
                TransformationConstituentBalance::new("material:constituent-b@v1", mass(0.25), mass(0.25)).unwrap(),
            ],
            TransformationAtpEffect::neutral(),
        ).unwrap();
        let context = TransformationEvaluationContext::new(&profile, &snapshot, Some(&catalog));
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context, TransformationRuleResult::proposed(proposal.clone()),
        );
        assert!(evaluation.is_proposed(), "{:?}", evaluation.reason());

        let mut incorrect_ledger = proposal.clone();
        incorrect_ledger.constituent_balances[0].output_quantity = mass(0.70);
        let rejected = TransformationEngine::evaluate(
            &definition, &request, &context, TransformationRuleResult::proposed(incorrect_ledger),
        );
        assert_eq!(rejected.reason(), Some(TransformationEvaluationReason::ConstituentLedgerMismatch));

        let partial_source = MaterialDefinition::new(
            MaterialDefinitionId::new("material:composite-source").unwrap(), 1, "partial composite source",
        ).unwrap().with_composition(MaterialComposition::Heterogeneous(
            HeterogeneousComposition::new(CompositionCharacterization::Partial, vec![
                constituent(a_id.clone(), 0.5), constituent(b_id.clone(), 0.25),
            ]).unwrap(),
        ));
        let partial_catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:partial-mass-fraction-test").unwrap(),
            vec![
                partial_source,
                MaterialDefinition::new(a_id.clone(), 1, "constituent A").unwrap()
                    .with_composition(MaterialComposition::ChemicallyDefined(
                        ChemicalComposition::new("constituent-a", None).unwrap(),
                    )),
                MaterialDefinition::new(b_id, 1, "constituent B").unwrap()
                    .with_composition(MaterialComposition::ChemicallyDefined(
                        ChemicalComposition::new("constituent-b", None).unwrap(),
                    )),
            ],
            vec![],
        ).unwrap();
        let partial_context = TransformationEvaluationContext::new(&profile, &snapshot, Some(&partial_catalog));
        let partial_rejected = TransformationEngine::evaluate(
            &definition, &request, &partial_context, TransformationRuleResult::proposed(proposal),
        );
        assert_eq!(
            partial_rejected.reason(),
            Some(TransformationEvaluationReason::MaterialCompositionUnresolved),
        );
    }

    #[test]
    fn mass_basis_elemental_composition_balances_chemical_conversion_without_molecular_weights() {
        let fractions = |carbon: f64, hydrogen: f64, oxygen: f64| {
            ElementalMassComposition::new(vec![
                ElementalMassFraction::new("C", MaterialMassFraction::new(carbon).unwrap()).unwrap(),
                ElementalMassFraction::new("H", MaterialMassFraction::new(hydrogen).unwrap()).unwrap(),
                ElementalMassFraction::new("O", MaterialMassFraction::new(oxygen).unwrap()).unwrap(),
            ], "source:elemental-mass-regression", "directly declared synthetic regression composition").unwrap()
        };
        let chemical = |id: &str, name: &str, composition: ElementalMassComposition| {
            MaterialDefinition::new(MaterialDefinitionId::new(id).unwrap(), 1, name).unwrap()
                .with_composition(MaterialComposition::ChemicallyDefined(
                    ChemicalComposition::new(name, None).unwrap().with_elemental_mass_composition(composition),
                ))
        };
        let source_id = MaterialDefinitionId::new("material:mass-element-source").unwrap();
        let product_id = MaterialDefinitionId::new("material:mass-element-product").unwrap();
        let unbalanced_id = MaterialDefinitionId::new("material:mass-element-unbalanced").unwrap();
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:elemental-mass-balance").unwrap(),
            vec![
                chemical("material:mass-element-source", "source", fractions(0.4, 0.1, 0.5)),
                chemical("material:mass-element-product", "balanced product", fractions(0.4, 0.1, 0.5)),
                chemical("material:mass-element-unbalanced", "unbalanced product", fractions(0.4, 0.09, 0.51)),
            ],
            vec![],
        ).unwrap();
        let source_ref = MaterialDefinitionReference::new(source_id, 1).unwrap();
        let product_ref = MaterialDefinitionReference::new(product_id, 1).unwrap();
        let unbalanced_ref = MaterialDefinitionReference::new(unbalanced_id, 1).unwrap();
        let mass = |value| MaterialQuantity::Mass(MassKg::new(value).unwrap());
        let declared = vec![
            TransformationConstituentBalance::new("C", mass(0.4), mass(0.4)).unwrap(),
            TransformationConstituentBalance::new("H", mass(0.1), mass(0.1)).unwrap(),
            TransformationConstituentBalance::new("O", mass(0.5), mass(0.5)).unwrap(),
        ];
        assert_eq!(
            validate_mass_fraction_constituent_ledger(
                &catalog, vec![(&source_ref, mass(1.0))], vec![(&product_ref, mass(1.0))], &declared,
            ),
            Ok(()),
        );
        assert_eq!(
            validate_mass_fraction_constituent_ledger(
                &catalog, vec![(&source_ref, mass(1.0))], vec![(&unbalanced_ref, mass(1.0))], &declared,
            ),
            Err(TransformationEvaluationReason::ConstituentImbalance),
        );

        // Exercise the same mass-basis conservation through the public shared engine path.
        let profile = ProfileId::new("profile:elemental-mass-engine").unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.elemental-mass-conversion").unwrap(),
            1, profile.clone(), TransformationFunctionalCategory::BreakdownAndConversion,
            "Convert a mass-basis source while conserving its directly characterized elemental masses.",
            vec![TransformationInputPort::new(
                "source", TransformationAccountingLocation::OrganismAcquiredMaterial,
                source_ref.clone(), MaterialQuantityBasis::Mass, true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "product", TransformationAccountingLocation::OrganismProductInventory,
                product_ref.clone(), MaterialQuantityBasis::Mass, true,
                TransformationOutputKind::Product,
            ).unwrap()],
            vec![], TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let request = OperationRequest::new(
            OperationRequestId::new("request:elemental-mass-engine").unwrap(),
            definition.id().clone(), definition.version_label(),
            OperationRequestOrigin::External { context: "elemental mass-basis regression".into() },
            vec!["organism:1/acquired".into()], vec!["organism:1/products".into()],
        ).unwrap();
        let snapshot = SnapshotId::new("snapshot:elemental-mass-engine").unwrap();
        let proposal = TransformationProposal::new_with_port_effects(
            request.id().clone(), definition.id().clone(), 1, snapshot.clone(), mass(1.0),
            vec![TransformationInputEffect::new("source", "organism:1/acquired", source_ref, mass(1.0)).unwrap()],
            vec![TransformationOutputEffect::new("product", "organism:1/products", product_ref, mass(1.0)).unwrap()],
            declared.clone(), TransformationAtpEffect::neutral(),
        ).unwrap();
        let context = TransformationEvaluationContext::new(&profile, &snapshot, Some(&catalog));
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context, TransformationRuleResult::proposed(proposal),
        );
        assert!(evaluation.is_proposed(), "{:?}", evaluation.reason());

        let unbalanced_definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.elemental-mass-conversion-unbalanced").unwrap(),
            1, profile.clone(), TransformationFunctionalCategory::BreakdownAndConversion,
            "Reject a mass-basis product whose elemental mass composition is not conserved.",
            vec![TransformationInputPort::new(
                "source", TransformationAccountingLocation::OrganismAcquiredMaterial,
                MaterialDefinitionReference::new(MaterialDefinitionId::new("material:mass-element-source").unwrap(), 1).unwrap(),
                MaterialQuantityBasis::Mass, true, TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "unbalanced-product", TransformationAccountingLocation::OrganismProductInventory,
                unbalanced_ref.clone(), MaterialQuantityBasis::Mass, true,
                TransformationOutputKind::Product,
            ).unwrap()],
            vec![], TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let unbalanced_request = OperationRequest::new(
            OperationRequestId::new("request:elemental-mass-engine-unbalanced").unwrap(),
            unbalanced_definition.id().clone(), unbalanced_definition.version_label(),
            OperationRequestOrigin::External { context: "elemental mass-basis imbalance regression".into() },
            vec!["organism:1/acquired".into()], vec!["organism:1/products".into()],
        ).unwrap();
        let unbalanced_proposal = TransformationProposal::new_with_port_effects(
            unbalanced_request.id().clone(), unbalanced_definition.id().clone(), 1,
            snapshot.clone(), mass(1.0),
            vec![TransformationInputEffect::new(
                "source", "organism:1/acquired",
                MaterialDefinitionReference::new(MaterialDefinitionId::new("material:mass-element-source").unwrap(), 1).unwrap(),
                mass(1.0),
            ).unwrap()],
            vec![TransformationOutputEffect::new(
                "unbalanced-product", "organism:1/products", unbalanced_ref, mass(1.0),
            ).unwrap()],
            declared, TransformationAtpEffect::neutral(),
        ).unwrap();
        let rejected = TransformationEngine::evaluate(
            &unbalanced_definition, &unbalanced_request, &context,
            TransformationRuleResult::proposed(unbalanced_proposal),
        );
        assert_eq!(rejected.reason(), Some(TransformationEvaluationReason::ConstituentImbalance));
    }

    #[test]
    fn shared_engine_balances_multiple_mass_basis_inputs_and_products() {
        let profile = ProfileId::new("profile:multiport-elemental-mass").unwrap();
        let mass_fraction = |value| MaterialMassFraction::new(value).unwrap();
        let elemental = |pairs: &[(&str, f64)]| ElementalMassComposition::new(
            pairs.iter().map(|(symbol, value)| ElementalMassFraction::new(*symbol, mass_fraction(*value)).unwrap()).collect(),
            "source:multiport-elemental-mass-regression",
            "synthetic directly declared elemental mass composition",
        ).unwrap();
        let chemical = |id: &str, name: &str, pairs: &[(&str, f64)]| MaterialDefinition::new(
            MaterialDefinitionId::new(id).unwrap(), 1, name,
        ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
            ChemicalComposition::new(name, None).unwrap().with_elemental_mass_composition(elemental(pairs)),
        ));
        let a = chemical("material:multiport-input-a", "input A", &[("C", 0.5), ("H", 0.5)]);
        let b = chemical("material:multiport-input-b", "input B", &[("O", 0.5), ("N", 0.5)]);
        let c_product = chemical("material:multiport-product-c", "product C", &[("C", 0.5), ("O", 0.5)]);
        let d_product = chemical("material:multiport-product-d", "product D", &[("H", 0.5), ("N", 0.5)]);
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:multiport-elemental-mass").unwrap(),
            vec![a, b, c_product, d_product], vec![],
        ).unwrap();
        let a_ref = MaterialDefinitionReference::new(MaterialDefinitionId::new("material:multiport-input-a").unwrap(), 1).unwrap();
        let b_ref = MaterialDefinitionReference::new(MaterialDefinitionId::new("material:multiport-input-b").unwrap(), 1).unwrap();
        let c_ref = MaterialDefinitionReference::new(MaterialDefinitionId::new("material:multiport-product-c").unwrap(), 1).unwrap();
        let d_ref = MaterialDefinitionReference::new(MaterialDefinitionId::new("material:multiport-product-d").unwrap(), 1).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.multiport-elemental-mass-conversion").unwrap(),
            1, profile.clone(), TransformationFunctionalCategory::BreakdownAndConversion,
            "Recombine two material inputs into two products while conserving each elemental mass.",
            vec![
                TransformationInputPort::new("source-a", TransformationAccountingLocation::OrganismAcquiredMaterial, a_ref.clone(), MaterialQuantityBasis::Mass, true, TransformationInputDisposition::Consumed).unwrap(),
                TransformationInputPort::new("source-b", TransformationAccountingLocation::OrganismAcquiredMaterial, b_ref.clone(), MaterialQuantityBasis::Mass, true, TransformationInputDisposition::Consumed).unwrap(),
            ],
            vec![
                TransformationOutputPort::new("product-c", TransformationAccountingLocation::OrganismProductInventory, c_ref.clone(), MaterialQuantityBasis::Mass, true, TransformationOutputKind::Product).unwrap(),
                TransformationOutputPort::new("product-d", TransformationAccountingLocation::OrganismProductInventory, d_ref.clone(), MaterialQuantityBasis::Mass, true, TransformationOutputKind::Coproduct).unwrap(),
            ],
            vec![], TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let request = OperationRequest::new(
            OperationRequestId::new("request:multiport-elemental-mass").unwrap(),
            definition.id().clone(), definition.version_label(),
            OperationRequestOrigin::External { context: "multiport elemental mass regression".into() },
            vec!["organism:1/acquired".into()], vec!["organism:1/products".into()],
        ).unwrap();
        let snapshot = SnapshotId::new("snapshot:multiport-elemental-mass").unwrap();
        let mass = |value| MaterialQuantity::Mass(MassKg::new(value).unwrap());
        let proposal = TransformationProposal::new_with_port_effects(
            request.id().clone(), definition.id().clone(), 1, snapshot.clone(), mass(1.0),
            vec![
                TransformationInputEffect::new("source-a", "organism:1/acquired", a_ref, mass(1.0)).unwrap(),
                TransformationInputEffect::new("source-b", "organism:1/acquired", b_ref, mass(1.0)).unwrap(),
            ],
            vec![
                TransformationOutputEffect::new("product-c", "organism:1/products", c_ref, mass(1.0)).unwrap(),
                TransformationOutputEffect::new("product-d", "organism:1/products", d_ref, mass(1.0)).unwrap(),
            ],
            vec![
                TransformationConstituentBalance::new("C", mass(0.5), mass(0.5)).unwrap(),
                TransformationConstituentBalance::new("H", mass(0.5), mass(0.5)).unwrap(),
                TransformationConstituentBalance::new("O", mass(0.5), mass(0.5)).unwrap(),
                TransformationConstituentBalance::new("N", mass(0.5), mass(0.5)).unwrap(),
            ],
            TransformationAtpEffect::neutral(),
        ).unwrap();
        let context = TransformationEvaluationContext::new(&profile, &snapshot, Some(&catalog));
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context, TransformationRuleResult::proposed(proposal),
        );
        assert!(evaluation.is_proposed(), "{:?}", evaluation.reason());
    }

    #[test]
    fn mass_fraction_accounting_rejects_chemical_identity_changes_and_mixed_quantity_bases() {
        let chemical_id = MaterialDefinitionId::new("material:candidate-cysteine").unwrap();
        let chemical_ref = MaterialDefinitionReference::new(chemical_id.clone(), 1).unwrap();
        let mass = MaterialQuantity::Mass(MassKg::new(1.0).unwrap());
        let product_id = MaterialDefinitionId::new("material:cysteine-derived-product").unwrap();
        let product = MaterialDefinition::new(
            product_id.clone(), 1, "uncharacterized cysteine-derived product",
        ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
            ChemicalComposition::new("derived-product", None).unwrap(),
        ));
        let chemical_catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:chemical-mass-rejection").unwrap(),
            vec![
                MaterialDefinition::new(
                    MaterialDefinitionId::new("material:candidate-cysteine").unwrap(),
                    1, "candidate cysteine",
                ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
                    ChemicalComposition::new("cysteine", None).unwrap(),
                )),
                product,
            ],
            vec![],
        ).unwrap();
        let product_ref = MaterialDefinitionReference::new(product_id, 1).unwrap();
        assert_eq!(
            validate_mass_fraction_constituent_ledger(
                &chemical_catalog,
                vec![(&chemical_ref, mass)],
                vec![(&product_ref, mass)],
                &[],
            ),
            Err(TransformationEvaluationReason::ConstituentImbalance),
            "chemical identity changes must not be inferred from mass-fraction accounting",
        );

        let constituent_id = MaterialDefinitionId::new("material:mass-basis-constituent").unwrap();
        let mixture_id = MaterialDefinitionId::new("material:mass-basis-mixture").unwrap();
        let constituent = MaterialDefinition::new(
            constituent_id.clone(), 1, "mass-basis constituent",
        ).unwrap();
        let mixture = MaterialDefinition::new(
            mixture_id.clone(), 1, "mass-basis mixture",
        ).unwrap().with_composition(MaterialComposition::Heterogeneous(
            HeterogeneousComposition::new(
                CompositionCharacterization::Complete,
                vec![MaterialConstituentFraction::new(
                    constituent_id, 1, MaterialMassFraction::new(1.0).unwrap(),
                ).unwrap()],
            ).unwrap(),
        ));
        let mixture_catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:mixed-basis-rejection").unwrap(),
            vec![mixture, constituent],
            vec![],
        ).unwrap();
        let mixture_ref = MaterialDefinitionReference::new(mixture_id, 1).unwrap();
        assert_eq!(
            validate_mass_fraction_constituent_ledger(
                &mixture_catalog,
                vec![(&mixture_ref, mass)],
                vec![(&mixture_ref, MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()))],
                &[],
            ),
            Err(TransformationEvaluationReason::MaterialCompositionUnresolved),
            "one constituent ledger cannot silently combine mass and molar quantities",
        );

        let constituent_ref = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:mass-basis-constituent").unwrap(), 1,
        ).unwrap();
        assert_eq!(
            validate_mass_fraction_constituent_ledger(
                &mixture_catalog,
                vec![(&mixture_ref, mass)],
                vec![(&constituent_ref, mass)],
                &[],
            ),
            Err(TransformationEvaluationReason::MaterialCompositionUnresolved),
            "a material with no declared composition cannot be assumed to be a fully characterized leaf",
        );
    }

    #[test]
    fn shared_engine_validates_identity_preserving_transfer_and_neutral_atp() {
        let definition = definition();
        let request = request(&definition);
        let snapshot = SnapshotId::new("snapshot:1").unwrap();
        let context = TransformationEvaluationContext::new(definition.profile_id(), &snapshot, None);
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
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
        let context = TransformationEvaluationContext::new(definition.profile_id(), &current, None);
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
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
        let context = TransformationEvaluationContext::new(definition.profile_id(), &snapshot, None);
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(proposal(&definition, &snapshot)),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Valid);
        assert_eq!(evaluation.outcome(), TransformationEvaluationOutcome::Deferred);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::KineticsUnresolved));
    }

    #[test]
    fn shared_engine_allows_explicit_atp_debit_for_identity_preserving_acquisition() {
        let mut definition = definition();
        definition.atp = TransformationAtpSpecification::PerExtent {
            consumed: RationalCoefficient::new(1, 10).unwrap(),
            produced: RationalCoefficient::new(0, 1).unwrap(),
        };
        let request = request(&definition);
        let snapshot = SnapshotId::new("snapshot:atp-coupled-uptake").unwrap();
        let mut proposal = proposal(&definition, &snapshot);
        proposal.atp_effect = TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.025).unwrap(),
            AmountOfSubstanceMol::new(0.0).unwrap(),
        );
        let context = TransformationEvaluationContext::new(definition.profile_id(), &snapshot, None);
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(proposal),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Valid);
        assert_eq!(evaluation.outcome(), TransformationEvaluationOutcome::Proposed);
        assert!(evaluation.is_proposed());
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
        let context = TransformationEvaluationContext::new(definition.profile_id(), &snapshot, None);
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(proposal),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::AtpEffectMismatch));
    }

    #[test]
    fn shared_engine_rejects_reusing_one_port_for_multiple_material_effects() {
        let definition = d2_definition();
        let request = d2_request(&definition);
        let snapshot = SnapshotId::new("snapshot:d2").unwrap();
        let mut proposal = d2_proposal(&definition, &snapshot, 0.5, true, 0.5);
        let effect = proposal.material_transfers()[0].clone();
        proposal.material_transfers = vec![effect.clone(), effect];
        let catalog = d2_material_catalog();
        let context = TransformationEvaluationContext::new(
            definition.profile_id(), &snapshot, Some(&catalog),
        );
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(proposal),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::DuplicatePortEffect));
    }

    #[test]
    fn shared_engine_rejects_unequal_identity_transfer_extent() {
        let definition = definition();
        let request = request(&definition);
        let snapshot = SnapshotId::new("snapshot:1").unwrap();
        let mut proposal = proposal(&definition, &snapshot);
        proposal.extent = MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap());
        let context = TransformationEvaluationContext::new(definition.profile_id(), &snapshot, None);
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(proposal),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::StoichiometricExtentMismatch));
    }
    fn d2_definition() -> TransformationDefinition {
        let profile = ProfileId::new("profile:d2-engine-test").unwrap();
        let glucose = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap();
        let lactate = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:lactate-equivalent").unwrap(), 1,
        ).unwrap();
        TransformationDefinition::new(
            TransformationDefinitionId::new("mvs.carbon.homolactic_fermentation").unwrap(),
            1,
            profile,
            TransformationFunctionalCategory::BreakdownAndConversion,
            "Convert one glucose-equivalent into two lactate-equivalents and two ATP.",
            vec![TransformationInputPort::new(
                "r6-glucose",
                TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
                glucose,
                MaterialQuantityBasis::AmountOfSubstance,
                true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "lactate-product",
                TransformationAccountingLocation::OrganismProductInventory,
                lactate,
                MaterialQuantityBasis::AmountOfSubstance,
                true,
                TransformationOutputKind::Product,
            ).unwrap().with_stoichiometric_coefficient(
                RationalCoefficient::new(2, 1).unwrap(),
            ).unwrap()],
            vec![],
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::PerExtent {
                consumed: RationalCoefficient::new(0, 1).unwrap(),
                produced: RationalCoefficient::new(2, 1).unwrap(),
            },
        ).unwrap()
    }

    fn d2_material_catalog() -> MaterialCatalog {
        let glucose = MaterialDefinition::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1, "glucose-equivalent",
        ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
            ChemicalComposition::new("C6H12O6", Some(vec![
                ElementalStoichiometricAmount::new("C", 6.0).unwrap(),
                ElementalStoichiometricAmount::new("H", 12.0).unwrap(),
                ElementalStoichiometricAmount::new("O", 6.0).unwrap(),
            ])).unwrap(),
        ));
        let lactate = MaterialDefinition::new(
            MaterialDefinitionId::new("material:lactate-equivalent").unwrap(), 1, "lactate-equivalent",
        ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
            ChemicalComposition::new("C3H6O3", Some(vec![
                ElementalStoichiometricAmount::new("C", 3.0).unwrap(),
                ElementalStoichiometricAmount::new("H", 6.0).unwrap(),
                ElementalStoichiometricAmount::new("O", 3.0).unwrap(),
            ])).unwrap(),
        ));
        MaterialCatalog::new(
            CatalogVersionId::new("catalog:d2-engine-test:v1").unwrap(),
            vec![glucose, lactate],
            Vec::new(),
        ).unwrap()
    }

    fn d2_request(definition: &TransformationDefinition) -> OperationRequest {
        OperationRequest::new(
            OperationRequestId::new("request:d2-engine-test").unwrap(),
            definition.id().clone(),
            definition.version_label(),
            OperationRequestOrigin::External { context: "shared D2 engine test".into() },
            vec!["organism:1/R6/glucose".into()],
            vec!["organism:1/product-inventory/lactate".into()],
        ).unwrap()
    }

    fn d2_proposal(
        definition: &TransformationDefinition,
        snapshot: &SnapshotId,
        lactate_amount: f64,
        include_oxygen: bool,
        atp_produced: f64,
    ) -> TransformationProposal {
        let extent = MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap());
        let input_material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap();
        let output_material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:lactate-equivalent").unwrap(), 1,
        ).unwrap();
        let input = |value| MaterialQuantity::Amount(AmountOfSubstanceMol::new(value).unwrap());
        let mut balances = vec![
            TransformationConstituentBalance::new("C", input(1.5), input(1.5)).unwrap(),
            TransformationConstituentBalance::new("H", input(3.0), input(3.0)).unwrap(),
        ];
        if include_oxygen {
            balances.push(TransformationConstituentBalance::new(
                "O", input(1.5), input(1.5),
            ).unwrap());
        }
        TransformationProposal::new(
            OperationRequestId::new("request:d2-engine-test").unwrap(),
            definition.id().clone(),
            definition.version(),
            snapshot.clone(),
            extent,
            vec![TransformationMaterialTransfer::new_conversion(
                "r6-glucose",
                "lactate-product",
                "organism:1",
                "organism:1",
                input_material,
                input(0.25),
                output_material,
                input(lactate_amount),
            ).unwrap()],
            balances,
            TransformationAtpEffect::new(
                AmountOfSubstanceMol::new(0.0).unwrap(),
                AmountOfSubstanceMol::new(atp_produced).unwrap(),
            ),
        ).unwrap()
    }

    #[test]
    fn shared_engine_balances_glucose_to_lactate_constituents_and_two_atp_per_extent() {
        let definition = d2_definition();
        let request = d2_request(&definition);
        let snapshot = SnapshotId::new("snapshot:d2").unwrap();
        let catalog = d2_material_catalog();
        let context = TransformationEvaluationContext::new(
            definition.profile_id(), &snapshot, Some(&catalog),
        );
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(d2_proposal(
                &definition, &snapshot, 0.5, true, 0.5,
            )),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Valid);
        assert_eq!(evaluation.outcome(), TransformationEvaluationOutcome::Proposed);
    }

    #[test]
    fn shared_engine_rejects_d2_conversion_with_wrong_product_extent() {
        let definition = d2_definition();
        let request = d2_request(&definition);
        let snapshot = SnapshotId::new("snapshot:d2").unwrap();
        let catalog = d2_material_catalog();
        let context = TransformationEvaluationContext::new(
            definition.profile_id(), &snapshot, Some(&catalog),
        );
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(d2_proposal(
                &definition, &snapshot, 0.49, true, 0.5,
            )),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::StoichiometricExtentMismatch));
    }

    #[test]
    fn shared_engine_rejects_d2_conversion_with_unbalanced_material_composition() {
        let definition = d2_definition();
        let request = d2_request(&definition);
        let snapshot = SnapshotId::new("snapshot:d2").unwrap();
        let glucose = MaterialDefinition::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1, "glucose-equivalent",
        ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
            ChemicalComposition::new("C6H12O6", Some(vec![
                ElementalStoichiometricAmount::new("C", 6.0).unwrap(),
                ElementalStoichiometricAmount::new("H", 12.0).unwrap(),
                ElementalStoichiometricAmount::new("O", 6.0).unwrap(),
            ])).unwrap(),
        ));
        let lactate = MaterialDefinition::new(
            MaterialDefinitionId::new("material:lactate-equivalent").unwrap(), 1, "lactate-equivalent",
        ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
            ChemicalComposition::new("C3H6O2", Some(vec![
                ElementalStoichiometricAmount::new("C", 3.0).unwrap(),
                ElementalStoichiometricAmount::new("H", 6.0).unwrap(),
                ElementalStoichiometricAmount::new("O", 2.0).unwrap(),
            ])).unwrap(),
        ));
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:d2-unbalanced:v1").unwrap(),
            vec![glucose, lactate],
            Vec::new(),
        ).unwrap();
        let context = TransformationEvaluationContext::new(
            definition.profile_id(), &snapshot, Some(&catalog),
        );
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(d2_proposal(
                &definition, &snapshot, 0.5, true, 0.5,
            )),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::ConstituentImbalance));
    }

    #[test]
    fn shared_engine_rejects_d2_conversion_with_an_incomplete_constituent_ledger() {
        let definition = d2_definition();
        let request = d2_request(&definition);
        let snapshot = SnapshotId::new("snapshot:d2").unwrap();
        let catalog = d2_material_catalog();
        let context = TransformationEvaluationContext::new(
            definition.profile_id(), &snapshot, Some(&catalog),
        );
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(d2_proposal(
                &definition, &snapshot, 0.5, false, 0.5,
            )),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::ConstituentLedgerMismatch));
    }

    #[test]
    fn shared_engine_rejects_d2_atp_yield_that_does_not_match_extent() {
        let definition = d2_definition();
        let request = d2_request(&definition);
        let snapshot = SnapshotId::new("snapshot:d2").unwrap();
        let catalog = d2_material_catalog();
        let context = TransformationEvaluationContext::new(
            definition.profile_id(), &snapshot, Some(&catalog),
        );
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(d2_proposal(
                &definition, &snapshot, 0.5, true, 0.4,
            )),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::AtpEffectMismatch));
    }

    #[test]
    fn shared_engine_defers_conversion_without_material_catalog() {
        let definition = d2_definition();
        let request = d2_request(&definition);
        let snapshot = SnapshotId::new("snapshot:d2").unwrap();
        let context = TransformationEvaluationContext::new(
            definition.profile_id(), &snapshot, None,
        );
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(d2_proposal(
                &definition, &snapshot, 0.5, true, 0.5,
            )),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Valid);
        assert_eq!(evaluation.outcome(), TransformationEvaluationOutcome::Deferred);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::MaterialCatalogNotRetained));
    }


    fn multi_material_transfer_fixture(proton_output: f64) -> (TransformationDefinition, TransformationProposal) {
        let profile = ProfileId::new("profile:multi-transfer-test").unwrap();
        let lactate = MaterialDefinitionReference::new(MaterialDefinitionId::new("material:test-lactate").unwrap(), 1).unwrap();
        let proton = MaterialDefinitionReference::new(MaterialDefinitionId::new("material:test-proton").unwrap(), 1).unwrap();
        let amount = |value| MaterialQuantity::Amount(AmountOfSubstanceMol::new(value).unwrap());
        let input_lactate = TransformationInputPort::new(
            "lactate-in", TransformationAccountingLocation::OrganismProductInventory,
            lactate.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationInputDisposition::Transferred,
        ).unwrap();
        let input_proton = TransformationInputPort::new(
            "proton-in", TransformationAccountingLocation::OrganismCytosolicSolutes,
            proton.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationInputDisposition::Transferred,
        ).unwrap().with_stoichiometric_coefficient(RationalCoefficient::new(2, 1).unwrap()).unwrap();
        let output_lactate = TransformationOutputPort::new(
            "lactate-out", TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
            lactate.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationOutputKind::TransferredMaterial,
        ).unwrap();
        let output_proton = TransformationOutputPort::new(
            "proton-out", TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
            proton.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationOutputKind::TransferredMaterial,
        ).unwrap().with_stoichiometric_coefficient(RationalCoefficient::new(2, 1).unwrap()).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.multi-material-symport").unwrap(), 1,
            profile, TransformationFunctionalCategory::AcquisitionAndRelease,
            "Move two distinct material identities together without conversion.",
            vec![input_lactate, input_proton], vec![output_lactate, output_proton], vec![],
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::MultiMaterialIdentityPreservingTransfer,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let request_id = OperationRequestId::new("request:multi-material-symport").unwrap();
        let snapshot = SnapshotId::new("snapshot:multi-material-symport").unwrap();
        let proposal = TransformationProposal::new_with_port_effects(
            request_id, definition.id().clone(), 1, snapshot, amount(0.25),
            vec![
                TransformationInputEffect::new("lactate-in", "organism:test/products", lactate.clone(), amount(0.25)).unwrap(),
                TransformationInputEffect::new("proton-in", "organism:test/cytosol", proton.clone(), amount(0.5)).unwrap(),
            ],
            vec![
                TransformationOutputEffect::new("lactate-out", "patch:test", lactate, amount(0.25)).unwrap(),
                TransformationOutputEffect::new("proton-out", "patch:test", proton, amount(proton_output)).unwrap(),
            ],
            vec![], TransformationAtpEffect::neutral(),
        ).unwrap();
        (definition, proposal)
    }

    #[test]
    fn multi_material_identity_transfer_accepts_balanced_co_transport() {
        let (definition, proposal) = multi_material_transfer_fixture(0.5);
        assert_eq!(validate_proposal(&definition, &proposal, None), Ok(()));
    }

    #[test]
    fn multi_material_identity_transfer_rejects_unbalanced_species_quantity() {
        let (definition, proposal) = multi_material_transfer_fixture(0.4);
        assert_eq!(
            validate_proposal(&definition, &proposal, None),
            Err(TransformationEvaluationReason::StoichiometricExtentMismatch),
        );
    }

}
