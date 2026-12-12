//! Versioned, genome/profile-configured functional capability definitions.
//!
//! Immutable capability definitions are kept separate from mutable expression
//! state and from environment configuration. This module establishes the
//! ownership boundary; it does not select a transporter, transport law,
//! substrate set, or numeric kinetic parameter for M1.

use crate::{
    configuration::{ParameterEvidence, ParameterProvenance, ParameterStatus},
    environment::Patch,
    identity::{CapabilityId, MaterialDefinitionId, OrganismId, PatchId, ProfileId, SnapshotId, StructureId, TransformationDefinitionId},
    organism::{FunctionalMachineryClass, FunctionalRealizerCondition, FunctionalRealizerState, OrganismCytosolState},
    quantity::{
        AmountOfSubstanceMol, AreaSquareMetre, ConcentrationInterval,
        ConcentrationMolPerCubicMetre, MassKg, MaterialQuantity,
        MaterialQuantityInterval, MolarRatePerKilogramSecond, TimeSeconds,
        VolumeCubicMetre, VolumeInterval,
    },
};

/// A profile-scoped evidence value. Unresolved values carry provenance but no
/// numeric or categorical default; resolved values must carry an explicit
/// value. This mirrors the project's configuration provenance semantics
/// without making organism capability state part of EnvironmentConfiguration.
#[derive(Debug, Clone, PartialEq)]
pub struct EvidenceValue<T> {
    status: ParameterStatus,
    value: Option<T>,
    provenance: ParameterProvenance,
}

impl<T> EvidenceValue<T> {
    pub fn new(
        status: ParameterStatus,
        value: Option<T>,
        provenance: ParameterProvenance,
        profile_id: &ProfileId,
    ) -> Result<Self, CapabilityDefinitionError> {
        if provenance.profile_scope() != profile_id {
            return Err(CapabilityDefinitionError::ProfileScopeMismatch);
        }
        match (status, value.is_some()) {
            (ParameterStatus::Unresolved, true) => {
                return Err(CapabilityDefinitionError::UnresolvedValueHasPayload);
            }
            (ParameterStatus::Unresolved, false) => {}
            (_, false) => return Err(CapabilityDefinitionError::ResolvedValueMissing),
            (_, true) => {}
        }
        Ok(Self { status, value, provenance })
    }

    pub const fn status(&self) -> ParameterStatus {
        self.status
    }

    pub fn value(&self) -> Option<&T> {
        self.value.as_ref()
    }

    pub fn provenance(&self) -> &ParameterProvenance {
        &self.provenance
    }

    pub const fn is_resolved(&self) -> bool {
        !matches!(self.status, ParameterStatus::Unresolved)
    }

    /// Only approved or derived evidence can authorize an executable route.
    pub const fn is_execution_ready(&self) -> bool {
        matches!(self.status, ParameterStatus::Approved | ParameterStatus::Derived)
    }
}

/// Exact material identity/version accepted by a configured capability.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CapabilitySubstrateReference {
    material_id: MaterialDefinitionId,
    material_version: u32,
}

impl CapabilitySubstrateReference {
    pub fn new(
        material_id: MaterialDefinitionId,
        material_version: u32,
    ) -> Result<Self, CapabilityDefinitionError> {
        if material_version == 0 {
            return Err(CapabilityDefinitionError::InvalidVersion);
        }
        Ok(Self { material_id, material_version })
    }

    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
}

/// Exact, profile-scoped reference to a chemical transformation catalyzed by
/// one machinery capability. This identifies the reaction contract; it does
/// not claim enzyme abundance, kinetics, substrate availability, or flux.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CatalyticTransformationReference {
    transformation_id: TransformationDefinitionId,
    transformation_version: u32,
}

impl CatalyticTransformationReference {
    pub fn new(
        transformation_id: TransformationDefinitionId,
        transformation_version: u32,
    ) -> Result<Self, CapabilityDefinitionError> {
        if transformation_version == 0 {
            return Err(CapabilityDefinitionError::InvalidVersion);
        }
        Ok(Self { transformation_id, transformation_version })
    }

    pub fn transformation_id(&self) -> &TransformationDefinitionId {
        &self.transformation_id
    }

    pub const fn transformation_version(&self) -> u32 {
        self.transformation_version
    }
}

/// A catalytic machinery definition is deliberately separate from transport:
/// it names exact reactions that this machinery can catalyze and carries
/// profile-scoped evidence provenance. Runtime abundance and physical host
/// structure remain organism-owned state.
#[derive(Debug, Clone, PartialEq)]
pub struct CatalyticCapabilityDefinition {
    capability_id: CapabilityId,
    definition_version: u32,
    profile_id: ProfileId,
    machinery_class: FunctionalMachineryClass,
    catalyzed_transformations: EvidenceValue<Vec<CatalyticTransformationReference>>,
}

impl CatalyticCapabilityDefinition {
    pub fn new(
        capability_id: CapabilityId,
        definition_version: u32,
        profile_id: ProfileId,
        machinery_class: FunctionalMachineryClass,
        catalyzed_transformations: EvidenceValue<Vec<CatalyticTransformationReference>>,
    ) -> Result<Self, CapabilityDefinitionError> {
        if definition_version == 0 {
            return Err(CapabilityDefinitionError::InvalidVersion);
        }
        if catalyzed_transformations.provenance().profile_scope() != &profile_id {
            return Err(CapabilityDefinitionError::ProfileScopeMismatch);
        }
        if let Some(transformations) = catalyzed_transformations.value() {
            if transformations.is_empty() {
                return Err(CapabilityDefinitionError::EmptyCatalyticTransformationSet);
            }
            for (index, transformation) in transformations.iter().enumerate() {
                if transformations[..index].contains(transformation) {
                    return Err(CapabilityDefinitionError::DuplicateCatalyticTransformation);
                }
            }
        }
        Ok(Self {
            capability_id,
            definition_version,
            profile_id,
            machinery_class,
            catalyzed_transformations,
        })
    }

    pub fn capability_id(&self) -> &CapabilityId { &self.capability_id }
    pub const fn definition_version(&self) -> u32 { self.definition_version }
    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub const fn machinery_class(&self) -> FunctionalMachineryClass { self.machinery_class }
    pub fn catalyzed_transformations(&self) -> &EvidenceValue<Vec<CatalyticTransformationReference>> {
        &self.catalyzed_transformations
    }
    pub const fn is_evidence_complete(&self) -> bool {
        self.catalyzed_transformations.is_resolved()
    }
}

/// A sourced, versioned response-law reference. The law's equations and
/// coefficients live in a separately governed model definition; this
/// reference does not embed or invent them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransportResponseLawReference {
    law_id: String,
    law_version: u32,
    supported_domain: String,
}

impl TransportResponseLawReference {
    pub fn new(
        law_id: impl Into<String>,
        law_version: u32,
        supported_domain: impl Into<String>,
    ) -> Result<Self, CapabilityDefinitionError> {
        let law_id = law_id.into();
        let supported_domain = supported_domain.into();
        if law_id.trim().is_empty() || supported_domain.trim().is_empty() {
            return Err(CapabilityDefinitionError::EmptyLawReference);
        }
        if law_version == 0 {
            return Err(CapabilityDefinitionError::InvalidVersion);
        }
        Ok(Self { law_id, law_version, supported_domain })
    }

    pub fn law_id(&self) -> &str {
        &self.law_id
    }

    pub const fn law_version(&self) -> u32 {
        self.law_version
    }

    pub fn supported_domain(&self) -> &str {
        &self.supported_domain
    }
}

/// Immutable genome/profile-configured capability and physical-realizer
/// definition. It is referenced by an organism instance; it does not own
/// membrane material, expression, or current internal substrate quantity.
#[derive(Debug, Clone, PartialEq)]
pub struct CapabilityRealizerDefinition {
    capability_id: CapabilityId,
    definition_version: u32,
    profile_id: ProfileId,
    machinery_class: FunctionalMachineryClass,
    accepted_substrates: EvidenceValue<Vec<CapabilitySubstrateReference>>,
    response_law: EvidenceValue<TransportResponseLawReference>,
}

impl CapabilityRealizerDefinition {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        capability_id: CapabilityId,
        definition_version: u32,
        profile_id: ProfileId,
        machinery_class: FunctionalMachineryClass,
        accepted_substrates: EvidenceValue<Vec<CapabilitySubstrateReference>>,
        response_law: EvidenceValue<TransportResponseLawReference>,
    ) -> Result<Self, CapabilityDefinitionError> {
        if definition_version == 0 {
            return Err(CapabilityDefinitionError::InvalidVersion);
        }
        if accepted_substrates.provenance().profile_scope() != &profile_id
            || response_law.provenance().profile_scope() != &profile_id
        {
            return Err(CapabilityDefinitionError::ProfileScopeMismatch);
        }
        if let Some(substrates) = accepted_substrates.value() {
            if substrates.is_empty() {
                return Err(CapabilityDefinitionError::EmptySubstrateSet);
            }
            for (index, substrate) in substrates.iter().enumerate() {
                if substrates[..index].contains(substrate) {
                    return Err(CapabilityDefinitionError::DuplicateSubstrate);
                }
            }
        }
        Ok(Self {
            capability_id,
            definition_version,
            profile_id,
            machinery_class,
            accepted_substrates,
            response_law,
        })
    }

    pub fn capability_id(&self) -> &CapabilityId {
        &self.capability_id
    }

    pub const fn definition_version(&self) -> u32 {
        self.definition_version
    }

    pub fn profile_id(&self) -> &ProfileId {
        &self.profile_id
    }

    pub const fn machinery_class(&self) -> FunctionalMachineryClass {
        self.machinery_class
    }

    pub fn accepted_substrates(&self) -> &EvidenceValue<Vec<CapabilitySubstrateReference>> {
        &self.accepted_substrates
    }

    pub fn response_law(&self) -> &EvidenceValue<TransportResponseLawReference> {
        &self.response_law
    }

    pub const fn is_evidence_complete(&self) -> bool {
        self.accepted_substrates.is_resolved() && self.response_law.is_resolved()
    }
}

/// Which free-substrate compartment an evidence snapshot describes.
/// The values are observations/state references, not additional material stock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubstrateCompartment {
    ExternalAqueous,
    InternalCytosol,
}

/// Explicit free-substrate state in one compartment. Amount and represented
/// phase volume are retained separately so concentration is derived only from
/// compatible, resolved quantities. This is not total patch inventory or R6.
#[derive(Debug, Clone, PartialEq)]
pub struct CompartmentFreeSubstrateState {
    compartment: SubstrateCompartment,
    profile_id: ProfileId,
    material_id: Option<MaterialDefinitionId>,
    material_version: Option<u32>,
    amount: Option<AmountOfSubstanceMol>,
    phase_volume: Option<VolumeCubicMetre>,
    amount_provenance: ParameterProvenance,
    volume_provenance: ParameterProvenance,
}

impl CompartmentFreeSubstrateState {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        compartment: SubstrateCompartment,
        profile_id: ProfileId,
        material_id: Option<MaterialDefinitionId>,
        material_version: Option<u32>,
        amount: Option<AmountOfSubstanceMol>,
        phase_volume: Option<VolumeCubicMetre>,
        amount_provenance: ParameterProvenance,
        volume_provenance: ParameterProvenance,
    ) -> Result<Self, CapabilityDefinitionError> {
        if amount_provenance.profile_scope() != &profile_id
            || volume_provenance.profile_scope() != &profile_id
        {
            return Err(CapabilityDefinitionError::ProfileScopeMismatch);
        }
        if amount_provenance.unit_symbol() != "mol"
            || volume_provenance.unit_symbol() != "m^3"
        {
            return Err(CapabilityDefinitionError::FreeSubstrateUnitMismatch);
        }
        match (material_id.is_some(), material_version, amount, phase_volume) {
            (false, None, None, None) => {}
            (true, Some(version), Some(amount), Some(volume)) => {
                if version == 0 {
                    return Err(CapabilityDefinitionError::InvalidVersion);
                }
                if amount.value() < 0.0 || !amount.value().is_finite() {
                    return Err(CapabilityDefinitionError::InvalidFreeSubstrateAmount);
                }
                if volume.value() <= 0.0 || !volume.value().is_finite() {
                    return Err(CapabilityDefinitionError::InvalidFreeSubstrateVolume);
                }
            }
            _ => return Err(CapabilityDefinitionError::IncompleteFreeSubstrateState),
        }
        Ok(Self {
            compartment, profile_id, material_id, material_version, amount,
            phase_volume, amount_provenance, volume_provenance,
        })
    }

    pub const fn compartment(&self) -> SubstrateCompartment { self.compartment }
    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub fn material_id(&self) -> Option<&MaterialDefinitionId> { self.material_id.as_ref() }
    pub const fn material_version(&self) -> Option<u32> { self.material_version }
    pub const fn amount(&self) -> Option<AmountOfSubstanceMol> { self.amount }
    pub const fn phase_volume(&self) -> Option<VolumeCubicMetre> { self.phase_volume }
    pub fn amount_provenance(&self) -> &ParameterProvenance { &self.amount_provenance }
    pub fn volume_provenance(&self) -> &ParameterProvenance { &self.volume_provenance }

    /// Molar concentration is a derived state value, not an assumed parameter.
    pub fn concentration_mol_per_m3(&self) -> Option<f64> {
        let concentration = self.amount?.value() / self.phase_volume?.value();
        concentration.is_finite().then_some(concentration)
    }

    /// Interval form of the derived concentration. Exact state inputs produce
    /// a point interval; callers with uncertain amount/volume observations use
    /// ConcentrationInterval::from_amount_and_volume_bounds directly.
    pub fn concentration_interval_mol_per_m3(&self) -> Option<crate::quantity::ConcentrationInterval> {
        let amount = self.amount?;
        let volume = self.phase_volume?;
        let amount_interval = crate::quantity::MaterialQuantityInterval::new(
            crate::quantity::MaterialQuantity::Amount(amount),
            crate::quantity::MaterialQuantity::Amount(amount),
        ).ok()?;
        crate::quantity::ConcentrationInterval::from_amount_and_volume_bounds(
            amount_interval, volume, volume,
        ).ok()
    }

    pub const fn is_resolved(&self) -> bool {
        self.material_id.is_some() && self.material_version.is_some()
            && self.amount.is_some() && self.phase_volume.is_some()
    }
}

/// Interval-valued free-substrate snapshot. Amount and represented volume
/// remain independent evidence bounds; concentration is derived monotonically
/// and is never treated as activity or inferred from total stock.
#[derive(Debug, Clone, PartialEq)]
pub struct CompartmentFreeSubstrateIntervalState {
    compartment: SubstrateCompartment,
    profile_id: ProfileId,
    material_id: MaterialDefinitionId,
    material_version: u32,
    amount: MaterialQuantityInterval,
    volume: VolumeInterval,
    amount_provenance: ParameterProvenance,
    volume_provenance: ParameterProvenance,
}

impl CompartmentFreeSubstrateIntervalState {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        compartment: SubstrateCompartment,
        profile_id: ProfileId,
        material_id: MaterialDefinitionId,
        material_version: u32,
        amount: MaterialQuantityInterval,
        volume: VolumeInterval,
        amount_provenance: ParameterProvenance,
        volume_provenance: ParameterProvenance,
    ) -> Result<Self, CapabilityDefinitionError> {
        if material_version == 0 {
            return Err(CapabilityDefinitionError::InvalidVersion);
        }
        if amount_provenance.profile_scope() != &profile_id
            || volume_provenance.profile_scope() != &profile_id {
            return Err(CapabilityDefinitionError::ProfileScopeMismatch);
        }
        if amount_provenance.unit_symbol() != "mol"
            || volume_provenance.unit_symbol() != "m^3" {
            return Err(CapabilityDefinitionError::FreeSubstrateUnitMismatch);
        }
        if !matches!(amount.minimum(), MaterialQuantity::Amount(_))
            || !matches!(amount.maximum(), MaterialQuantity::Amount(_)) {
            return Err(CapabilityDefinitionError::FreeSubstrateUnitMismatch);
        }
        Ok(Self { compartment, profile_id, material_id, material_version, amount, volume, amount_provenance, volume_provenance })
    }

    pub const fn compartment(&self) -> SubstrateCompartment { self.compartment }
    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn amount(&self) -> MaterialQuantityInterval { self.amount }
    pub const fn volume(&self) -> VolumeInterval { self.volume }
    pub fn amount_provenance(&self) -> &ParameterProvenance { &self.amount_provenance }
    pub fn volume_provenance(&self) -> &ParameterProvenance { &self.volume_provenance }

    pub fn concentration_interval(&self) -> Option<ConcentrationInterval> {
        ConcentrationInterval::from_amount_and_volume_bounds(
            self.amount, self.volume.minimum(), self.volume.maximum(),
        ).ok()
    }
}

/// Compatibility classification between a free-substrate represented
/// volume interval and its patch's aqueous phase-volume source ledger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AqueousVolumeCompatibility {
    EnclosedByExactPhaseVolume,
    PotentiallyCompatibleWithUncertainPhaseVolume,
}

/// Interval-valued external free-substrate observation bound to an exact
/// patch snapshot. The upper free amount cannot exceed aqueous stock, and the
/// represented volume cannot exceed the patch's aqueous phase volume.
#[derive(Debug, Clone, PartialEq)]
pub struct PatchBoundExternalFreeSubstrateInterval {
    patch_id: PatchId,
    snapshot_revision: SnapshotId,
    state: CompartmentFreeSubstrateIntervalState,
    volume_compatibility: AqueousVolumeCompatibility,
}

impl PatchBoundExternalFreeSubstrateInterval {
    pub fn new(
        patch: &Patch,
        snapshot_revision: SnapshotId,
        state: CompartmentFreeSubstrateIntervalState,
    ) -> Result<Self, CapabilityDefinitionError> {
        if state.compartment() != SubstrateCompartment::ExternalAqueous {
            return Err(CapabilityDefinitionError::FreeSubstrateCompartmentMismatch);
        }
        let volume_compatibility = if let Some(phase_volumes) = patch.phase_volumes() {
            let actual = phase_volumes.aqueous().value();
            if state.volume().minimum().value() <= actual
                && actual <= state.volume().maximum().value() {
                AqueousVolumeCompatibility::EnclosedByExactPhaseVolume
            } else {
                return Err(CapabilityDefinitionError::ExternalAqueousVolumeMismatch);
            }
        } else if patch.phase_volume_bounds().is_some() {
            let aqueous = patch.phase_volume_bounds().unwrap().aqueous();
            let source_min = aqueous.minimum().value();
            let source_max = aqueous.maximum().value();
            let observed_min = state.volume().minimum().value();
            let observed_max = state.volume().maximum().value();
            if observed_max < source_min || source_max < observed_min {
                return Err(CapabilityDefinitionError::ExternalAqueousVolumeMismatch);
            }
            AqueousVolumeCompatibility::PotentiallyCompatibleWithUncertainPhaseVolume
        } else {
            return Err(CapabilityDefinitionError::ExternalPatchPhaseVolumesUnresolved);
        };
        let mut allocations = patch.aqueous_material_inventory()
            .ok_or(CapabilityDefinitionError::ExternalPatchPhaseInventoryUnresolved)?;
        let allocation = allocations.find(|entry| {
            entry.material_id() == state.material_id()
                && entry.material_version() == state.material_version()
        }).ok_or(CapabilityDefinitionError::ExternalSubstrateNotInAqueousPhase)?;
        let MaterialQuantity::Amount(stock) = allocation.quantity() else {
            return Err(CapabilityDefinitionError::ExternalInventoryAmountBasisMismatch);
        };
        let MaterialQuantity::Amount(maximum_free) = state.amount().maximum() else {
            return Err(CapabilityDefinitionError::FreeSubstrateUnitMismatch);
        };
        if maximum_free.value() > stock.value() {
            return Err(CapabilityDefinitionError::FreeSubstrateExceedsAqueousInventory);
        }
        Ok(Self { patch_id: patch.id().clone(), snapshot_revision, state, volume_compatibility })
    }

    pub fn patch_id(&self) -> &PatchId { &self.patch_id }
    pub fn snapshot_revision(&self) -> &SnapshotId { &self.snapshot_revision }
    pub fn state(&self) -> &CompartmentFreeSubstrateIntervalState { &self.state }
    pub const fn volume_compatibility(&self) -> AqueousVolumeCompatibility { self.volume_compatibility }
}

/// External free-substrate evidence bound to one authoritative patch.
///
/// The free amount remains an independently sourced observation: an aqueous
/// phase allocation establishes where the material is represented, not what
/// fraction is free or biologically available. The binding therefore checks
/// identity/version, aqueous phase membership, compatible amount basis, an
/// upper bound against aqueous stock, and the exact represented aqueous volume.
/// It never converts mass or count into moles.
#[derive(Debug, Clone, PartialEq)]
pub struct PatchBoundExternalFreeSubstrate {
    patch_id: PatchId,
    snapshot_revision: SnapshotId,
    state: CompartmentFreeSubstrateState,
}

impl PatchBoundExternalFreeSubstrate {
    pub fn new(
        patch: &Patch,
        snapshot_revision: SnapshotId,
        state: CompartmentFreeSubstrateState,
    ) -> Result<Self, CapabilityDefinitionError> {
        if state.compartment() != SubstrateCompartment::ExternalAqueous {
            return Err(CapabilityDefinitionError::FreeSubstrateCompartmentMismatch);
        }
        let material_id = state.material_id()
            .ok_or(CapabilityDefinitionError::IncompleteFreeSubstrateState)?;
        let material_version = state.material_version()
            .ok_or(CapabilityDefinitionError::IncompleteFreeSubstrateState)?;
        let free_amount = state.amount()
            .ok_or(CapabilityDefinitionError::IncompleteFreeSubstrateState)?;
        let represented_volume = state.phase_volume()
            .ok_or(CapabilityDefinitionError::IncompleteFreeSubstrateState)?;

        let phase_volumes = patch.phase_volumes()
            .ok_or(CapabilityDefinitionError::ExternalPatchPhaseVolumesUnresolved)?;
        if represented_volume != phase_volumes.aqueous() {
            return Err(CapabilityDefinitionError::ExternalAqueousVolumeMismatch);
        }

        let mut allocations = patch.aqueous_material_inventory()
            .ok_or(CapabilityDefinitionError::ExternalPatchPhaseInventoryUnresolved)?;
        let allocation = allocations
            .find(|entry| entry.material_id() == material_id
                && entry.material_version() == material_version)
            .ok_or(CapabilityDefinitionError::ExternalSubstrateNotInAqueousPhase)?;

        match allocation.quantity() {
            MaterialQuantity::Amount(total_aqueous_amount) => {
                if free_amount.value() > total_aqueous_amount.value() {
                    return Err(CapabilityDefinitionError::FreeSubstrateExceedsAqueousInventory);
                }
            }
            MaterialQuantity::Mass(_) | MaterialQuantity::Count(_) => {
                return Err(CapabilityDefinitionError::ExternalInventoryAmountBasisMismatch);
            }
        }

        Ok(Self { patch_id: patch.id().clone(), snapshot_revision, state })
    }

    pub fn patch_id(&self) -> &PatchId { &self.patch_id }
    pub fn snapshot_revision(&self) -> &SnapshotId { &self.snapshot_revision }
    pub fn state(&self) -> &CompartmentFreeSubstrateState { &self.state }
}

/// Internal free-substrate evidence pinned to one runtime snapshot and
/// derived from the organism-owned cytosol state supplied by that snapshot.
#[derive(Debug, Clone, PartialEq)]
pub struct SnapshotBoundInternalFreeSubstrate {
    organism_id: OrganismId,
    snapshot_revision: SnapshotId,
    state: CompartmentFreeSubstrateState,
}

impl SnapshotBoundInternalFreeSubstrate {
    pub fn new(
        organism_id: OrganismId,
        cytosol: &OrganismCytosolState,
        snapshot_revision: SnapshotId,
        material_id: &MaterialDefinitionId,
        material_version: u32,
    ) -> Result<Self, CapabilityDefinitionError> {
        let state = cytosol.free_substrate_state(material_id, material_version)
            .ok_or(CapabilityDefinitionError::InternalSubstrateUnresolved)?;
        Ok(Self { organism_id, snapshot_revision, state })
    }

    pub fn organism_id(&self) -> &OrganismId { &self.organism_id }
    pub fn snapshot_revision(&self) -> &SnapshotId { &self.snapshot_revision }
    pub fn state(&self) -> &CompartmentFreeSubstrateState { &self.state }
}

/// Internal interval-valued free-substrate evidence pinned to one runtime
/// snapshot and derived from the organism-owned cytosol interval state.
#[derive(Debug, Clone, PartialEq)]
pub struct SnapshotBoundInternalFreeSubstrateInterval {
    organism_id: OrganismId,
    snapshot_revision: SnapshotId,
    state: CompartmentFreeSubstrateIntervalState,
}

impl SnapshotBoundInternalFreeSubstrateInterval {
    pub fn new(
        organism_id: OrganismId,
        cytosol: &OrganismCytosolState,
        snapshot_revision: SnapshotId,
        material_id: &MaterialDefinitionId,
        material_version: u32,
    ) -> Result<Self, CapabilityDefinitionError> {
        let state = cytosol.free_substrate_interval_state(material_id, material_version)
            .ok_or(CapabilityDefinitionError::InternalSubstrateUnresolved)?;
        Ok(Self { organism_id, snapshot_revision, state })
    }

    pub fn organism_id(&self) -> &OrganismId { &self.organism_id }
    pub fn snapshot_revision(&self) -> &SnapshotId { &self.snapshot_revision }
    pub fn state(&self) -> &CompartmentFreeSubstrateIntervalState { &self.state }
}

/// Paired external/internal free-substrate observations for one material
/// identity/version and profile. A concentration difference is not by itself
/// a complete chemical-activity or transporter response law.
#[derive(Debug, Clone, PartialEq)]
pub struct FreeSubstrateGradientState {
    external: CompartmentFreeSubstrateState,
    internal: CompartmentFreeSubstrateState,
}

impl FreeSubstrateGradientState {
    pub fn new(
        external: CompartmentFreeSubstrateState,
        internal: CompartmentFreeSubstrateState,
    ) -> Result<Self, CapabilityDefinitionError> {
        if external.compartment() != SubstrateCompartment::ExternalAqueous
            || internal.compartment() != SubstrateCompartment::InternalCytosol
        {
            return Err(CapabilityDefinitionError::FreeSubstrateCompartmentMismatch);
        }
        if external.profile_id() != internal.profile_id() {
            return Err(CapabilityDefinitionError::ProfileScopeMismatch);
        }
        if external.is_resolved() && internal.is_resolved()
            && (external.material_id() != internal.material_id()
                || external.material_version() != internal.material_version())
        {
            return Err(CapabilityDefinitionError::FreeSubstrateIdentityMismatch);
        }
        Ok(Self { external, internal })
    }

    pub fn external(&self) -> &CompartmentFreeSubstrateState { &self.external }
    pub fn internal(&self) -> &CompartmentFreeSubstrateState { &self.internal }

    pub fn concentration_difference_mol_per_m3(&self) -> Option<f64> {
        let difference = self.external.concentration_mol_per_m3()?
            - self.internal.concentration_mol_per_m3()?;
        difference.is_finite().then_some(difference)
    }

    pub const fn is_resolved(&self) -> bool {
        self.external.is_resolved() && self.internal.is_resolved()
    }
}

/// Direction of an interval-valued concentration gradient. Concentration
/// is descriptive evidence only; this classification does not authorize D1
/// transport, which still requires profile-owned activity and response laws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConcentrationGradientDirection {
    DefinitelyInward,
    DefinitelyOutward,
    ExactNoGradient,
    Indeterminate,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FreeSubstrateConcentrationIntervalGradient {
    external: CompartmentFreeSubstrateIntervalState,
    internal: CompartmentFreeSubstrateIntervalState,
}

impl FreeSubstrateConcentrationIntervalGradient {
    pub fn new(
        external: CompartmentFreeSubstrateIntervalState,
        internal: CompartmentFreeSubstrateIntervalState,
    ) -> Result<Self, CapabilityDefinitionError> {
        if external.compartment() != SubstrateCompartment::ExternalAqueous
            || internal.compartment() != SubstrateCompartment::InternalCytosol {
            return Err(CapabilityDefinitionError::FreeSubstrateCompartmentMismatch);
        }
        if external.profile_id() != internal.profile_id() {
            return Err(CapabilityDefinitionError::ProfileScopeMismatch);
        }
        if external.material_id() != internal.material_id()
            || external.material_version() != internal.material_version() {
            return Err(CapabilityDefinitionError::FreeSubstrateIdentityMismatch);
        }
        Ok(Self { external, internal })
    }

    pub fn external(&self) -> &CompartmentFreeSubstrateIntervalState { &self.external }
    pub fn internal(&self) -> &CompartmentFreeSubstrateIntervalState { &self.internal }

    pub fn direction(&self) -> Option<ConcentrationGradientDirection> {
        let external = self.external.concentration_interval()?;
        let internal = self.internal.concentration_interval()?;
        let external_min = external.minimum().value();
        let external_max = external.maximum().value();
        let internal_min = internal.minimum().value();
        let internal_max = internal.maximum().value();
        Some(if external_min > internal_max {
            ConcentrationGradientDirection::DefinitelyInward
        } else if external_max < internal_min {
            ConcentrationGradientDirection::DefinitelyOutward
        } else if external_min == external_max && internal_min == internal_max
            && external_min == internal_min {
            ConcentrationGradientDirection::ExactNoGradient
        } else {
            ConcentrationGradientDirection::Indeterminate
        })
    }
}

/// Profile-pinned chemical-activity evidence for one substrate in the
/// external aqueous and internal cytosol compartments. Activities are
/// dimensionless relative to the source-defined standard state.
#[derive(Debug, Clone, PartialEq)]
pub struct ChemicalActivityGradientState {
    profile_id: ProfileId,
    material_id: MaterialDefinitionId,
    material_version: u32,
    external_activity: EvidenceValue<f64>,
    internal_activity: EvidenceValue<f64>,
}

impl ChemicalActivityGradientState {
    pub fn new(
        profile_id: ProfileId,
        material_id: MaterialDefinitionId,
        material_version: u32,
        external_activity: EvidenceValue<f64>,
        internal_activity: EvidenceValue<f64>,
    ) -> Result<Self, CapabilityDefinitionError> {
        if material_version == 0 {
            return Err(CapabilityDefinitionError::InvalidVersion);
        }
        for evidence in [&external_activity, &internal_activity] {
            if evidence.provenance().profile_scope() != &profile_id {
                return Err(CapabilityDefinitionError::ProfileScopeMismatch);
            }
            if evidence.provenance().unit_symbol() != "1" {
                return Err(CapabilityDefinitionError::ActivityUnitMismatch);
            }
            if let Some(value) = evidence.value() {
                if !value.is_finite() || *value < 0.0 {
                    return Err(CapabilityDefinitionError::InvalidChemicalActivity);
                }
            }
        }
        Ok(Self { profile_id, material_id, material_version, external_activity, internal_activity })
    }

    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub fn external_activity(&self) -> &EvidenceValue<f64> { &self.external_activity }
    pub fn internal_activity(&self) -> &EvidenceValue<f64> { &self.internal_activity }

    pub fn external_minus_internal(&self) -> Option<f64> {
        Some(*self.external_activity.value()? - *self.internal_activity.value()?)
    }

    pub const fn is_resolved(&self) -> bool {
        self.external_activity.is_resolved() && self.internal_activity.is_resolved()
    }
}

/// Profile- and material-pinned interval evidence for a chemical-activity
/// gradient. Activity bounds remain dimensionless and are not derived from
/// concentration without a profile-owned thermodynamic/activity model.
#[derive(Debug, Clone, PartialEq)]
pub struct ChemicalActivityGradientIntervalState {
    profile_id: ProfileId,
    material_id: MaterialDefinitionId,
    material_version: u32,
    external_activity: EvidenceValue<crate::quantity::ChemicalActivityInterval>,
    internal_activity: EvidenceValue<crate::quantity::ChemicalActivityInterval>,
}

impl ChemicalActivityGradientIntervalState {
    pub fn new(
        profile_id: ProfileId,
        material_id: MaterialDefinitionId,
        material_version: u32,
        external_activity: EvidenceValue<crate::quantity::ChemicalActivityInterval>,
        internal_activity: EvidenceValue<crate::quantity::ChemicalActivityInterval>,
    ) -> Result<Self, CapabilityDefinitionError> {
        if material_version == 0 { return Err(CapabilityDefinitionError::InvalidVersion); }
        for evidence in [&external_activity, &internal_activity] {
            if evidence.provenance().profile_scope() != &profile_id {
                return Err(CapabilityDefinitionError::ProfileScopeMismatch);
            }
            if evidence.provenance().unit_symbol() != "1" {
                return Err(CapabilityDefinitionError::ActivityUnitMismatch);
            }
        }
        Ok(Self { profile_id, material_id, material_version, external_activity, internal_activity })
    }

    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub fn external_activity(&self) -> &EvidenceValue<crate::quantity::ChemicalActivityInterval> { &self.external_activity }
    pub fn internal_activity(&self) -> &EvidenceValue<crate::quantity::ChemicalActivityInterval> { &self.internal_activity }
    pub const fn is_resolved(&self) -> bool {
        self.external_activity.is_resolved() && self.internal_activity.is_resolved()
    }
    pub fn direction(&self) -> Option<crate::quantity::ActivityGradientDirection> {
        Some(crate::quantity::ChemicalActivityGradientInterval::new(
            *self.external_activity.value()?, *self.internal_activity.value()?,
        ).direction())
    }
}

/// Read-only D1 evaluation input pinned to one authoritative runtime snapshot.
/// The evaluator never mutates state, invents missing evidence, or computes a
/// transport rate. Eligible means prerequisites for rate evaluation are met.
#[derive(Debug, Clone, Copy)]
pub struct D1EvaluationContext<'a> {
    pub state_revision: &'a SnapshotId,
    pub organism_id: &'a OrganismId,
    pub definition: &'a CapabilityRealizerDefinition,
    pub instance: &'a CapabilityInstanceState,
    pub free_substrate: &'a FreeSubstrateGradientState,
    pub external_source: Option<&'a PatchBoundExternalFreeSubstrate>,
    pub internal_source: Option<&'a SnapshotBoundInternalFreeSubstrate>,
    pub chemical_activity: Option<&'a ChemicalActivityGradientState>,
    pub chemical_activity_interval: Option<&'a ChemicalActivityGradientIntervalState>,
    pub membrane_area: Option<&'a EvidenceValue<AreaSquareMetre>>,
    pub realizer: &'a FunctionalRealizerState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum D1EvaluationStatus {
    Eligible,
    Blocked,
    Unresolved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum D1EvaluationReason {
    DefinitionInstanceMismatch,
    WrongMachineryClass,
    RealizerNonfunctional,
    ExpressionUnresolved,
    ExpressionAbsent,
    FreeSubstrateUnresolved,
    ExternalSourceUnresolved,
    ExternalSourceMismatch,
    InternalSourceUnresolved,
    InternalSourceMismatch,
    SubstrateNotAccepted,
    ActivityEvidenceUnresolved,
    ActivityGradientNotInward,
    ActivityGradientIndeterminate,
    MembraneAreaUnresolved,
    MembraneAreaInvalid,
    ResponseLawUnresolved,
}

/// Exact evidence context against which a D1 result was evaluated. Keeping
/// this immutable binding prevents an Eligible result from being reused with
/// different evidence that happens to carry the same snapshot revision.
#[derive(Debug, Clone, PartialEq)]
struct D1EvaluationBinding {
    organism_id: OrganismId,
    definition: CapabilityRealizerDefinition,
    instance: CapabilityInstanceState,
    free_substrate: FreeSubstrateGradientState,
    external_source: Option<PatchBoundExternalFreeSubstrate>,
    internal_source: Option<SnapshotBoundInternalFreeSubstrate>,
    chemical_activity: Option<ChemicalActivityGradientState>,
    chemical_activity_interval: Option<ChemicalActivityGradientIntervalState>,
    membrane_area: Option<EvidenceValue<AreaSquareMetre>>,
    realizer: FunctionalRealizerState,
}

impl D1EvaluationBinding {
    fn from_context(context: &D1EvaluationContext<'_>) -> Self {
        Self {
            organism_id: context.organism_id.clone(),
            definition: context.definition.clone(),
            instance: context.instance.clone(),
            free_substrate: context.free_substrate.clone(),
            external_source: context.external_source.cloned(),
            internal_source: context.internal_source.cloned(),
            chemical_activity: context.chemical_activity.cloned(),
            chemical_activity_interval: context.chemical_activity_interval.cloned(),
            membrane_area: context.membrane_area.cloned(),
            realizer: context.realizer.clone(),
        }
    }

    fn matches(&self, context: &D1EvaluationContext<'_>) -> bool {
        self.organism_id == *context.organism_id
            && self.definition == *context.definition
            && self.instance == *context.instance
            && self.free_substrate == *context.free_substrate
            && self.external_source.as_ref() == context.external_source
            && self.internal_source.as_ref() == context.internal_source
            && self.chemical_activity.as_ref() == context.chemical_activity
            && self.chemical_activity_interval.as_ref() == context.chemical_activity_interval
            && self.membrane_area.as_ref() == context.membrane_area
            && self.realizer == *context.realizer
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct D1EvaluationResult {
    state_revision: SnapshotId,
    binding: D1EvaluationBinding,
    status: D1EvaluationStatus,
    reason: Option<D1EvaluationReason>,
}

impl D1EvaluationResult {
    pub fn state_revision(&self) -> &SnapshotId { &self.state_revision }
    pub const fn status(&self) -> D1EvaluationStatus { self.status }
    pub const fn reason(&self) -> Option<D1EvaluationReason> { self.reason }
}


/// Canonical M1 D1 capability declaration: ATP-neutral passive/facilitated
/// glucose uptake across the cytoplasmic membrane. The response-law identity
/// is pinned to the executable D1 rate-law primitive below; this does not
/// select a named transporter protein or imply active transport.
pub fn m1_d1_passive_glucose_capability(
    profile: &ProfileId,
) -> CapabilityRealizerDefinition {
    let glucose = MaterialDefinitionId::new("material:glucose")
        .expect("canonical M1 glucose material identity");
    let accepted_substrates = EvidenceValue::new(
        ParameterStatus::Approved,
        Some(vec![
            CapabilitySubstrateReference::new(glucose, 1)
                .expect("canonical M1 glucose material version"),
        ]),
        ParameterProvenance::new(
            "material identity/version",
            "M1 approved D1 passive glucose substrate",
            "D1 accepts free glucose by passive/facilitated transport; no PTS, proton symport or ATP-driven uptake is selected.",
            profile.clone(),
        ).expect("canonical M1 D1 substrate provenance"),
        profile,
    ).expect("canonical M1 D1 substrate evidence");
    let response_law = EvidenceValue::new(
        ParameterStatus::Approved,
        Some(TransportResponseLawReference::new(
            "law:passive-facilitated-glucose",
            1,
            "profile-configured ATP-neutral passive glucose transport",
        ).expect("canonical M1 D1 response-law reference")),
        ParameterProvenance::new(
            "response-law identity/version",
            "M1 approved D1 passive-facilitated transport contract",
            "The pinned law calculates uptake from the inward free-glucose gradient and evidence-backed facilitated-diffusion kinetics; it has exactly zero direct ATP effect.",
            profile.clone(),
        ).expect("canonical M1 D1 response-law provenance"),
        profile,
    ).expect("canonical M1 D1 response-law evidence");
    CapabilityRealizerDefinition::new(
        CapabilityId::new("capability:d1-passive-glucose")
            .expect("canonical M1 D1 capability identity"),
        1,
        profile.clone(),
        FunctionalMachineryClass::Fm02GlucoseAcquisition,
        accepted_substrates,
        response_law,
    ).expect("canonical M1 D1 capability definition")
}

/// Provisional, profile-scoped reversible facilitated-diffusion kinetics.
/// The rate law uses the difference in fractional transporter occupancy:
/// Vmax_specific × dry_mass × expression ×
/// (Cout/(Km+Cout) - Cin/(Km+Cin)). This is a symmetric reversible
/// Michaelis-Menten-style model assumption, not a fitted equation from the
/// comparator studies. Its parameters retain separate evidence records.
#[derive(Debug, Clone, PartialEq)]
pub struct D1PassiveFacilitatedRateLaw {
    law_id: String,
    law_version: u32,
    profile_id: ProfileId,
    km: EvidenceValue<ConcentrationMolPerCubicMetre>,
    vmax_per_dry_mass: EvidenceValue<MolarRatePerKilogramSecond>,
    km_evidence: ParameterEvidence,
    vmax_evidence: ParameterEvidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum D1KineticError {
    InvalidLawReference,
    ProfileScopeMismatch,
    ParameterNotExecutionReady,
    ParameterUnitMismatch,
    ParameterValueInvalid,
    ParameterEvidenceIncomplete,
    ResponseLawMismatch,
    DryMassNotExecutionReady,
    DryMassUnitMismatch,
    DurationNotPositive,
    ConcentrationUnresolved,
    ConcentrationGradientNotInward,
    ExpressionNotExecutionReady,
    RateNotFinite,
    ExternalFreeAmountUnresolved,
    AmountEvidenceInvalid,
}

impl std::fmt::Display for D1KineticError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidLawReference => "D1 kinetic law identity/version is invalid",
            Self::ProfileScopeMismatch => "D1 kinetic parameters do not match the selected profile",
            Self::ParameterNotExecutionReady => "D1 kinetic parameters are not execution-ready",
            Self::ParameterUnitMismatch => "D1 kinetic parameter unit does not match its physical quantity",
            Self::ParameterValueInvalid => "D1 kinetic parameter must be finite and positive",
            Self::ParameterEvidenceIncomplete => "D1 kinetic parameter evidence is incomplete",
            Self::ResponseLawMismatch => "D1 kinetic law does not match the capability's pinned response-law reference",
            Self::DryMassNotExecutionReady => "D1 dry-mass evidence is not execution-ready",
            Self::DryMassUnitMismatch => "D1 dry-mass evidence must use kg",
            Self::DurationNotPositive => "D1 operation duration must be finite and positive",
            Self::ConcentrationUnresolved => "D1 external or internal glucose concentration is unresolved",
            Self::ConcentrationGradientNotInward => "D1 passive uptake requires a positive inward concentration gradient",
            Self::ExpressionNotExecutionReady => "D1 transporter expression/abundance is unresolved or absent",
            Self::RateNotFinite => "D1 facilitated transport amount is non-finite or non-positive",
            Self::ExternalFreeAmountUnresolved => "D1 free external glucose amount is unresolved",
            Self::AmountEvidenceInvalid => "D1 calculated uptake amount evidence could not be constructed",
        })
    }
}
impl std::error::Error for D1KineticError {}

impl D1PassiveFacilitatedRateLaw {
    pub fn new(
        law_id: impl Into<String>,
        law_version: u32,
        profile_id: ProfileId,
        km: EvidenceValue<ConcentrationMolPerCubicMetre>,
        vmax_per_dry_mass: EvidenceValue<MolarRatePerKilogramSecond>,
        km_evidence: ParameterEvidence,
        vmax_evidence: ParameterEvidence,
    ) -> Result<Self, D1KineticError> {
        let law_id = law_id.into();
        if law_id.trim().is_empty() || law_version == 0 {
            return Err(D1KineticError::InvalidLawReference);
        }
        if km.provenance().profile_scope() != &profile_id
            || vmax_per_dry_mass.provenance().profile_scope() != &profile_id
        {
            return Err(D1KineticError::ProfileScopeMismatch);
        }
        if km.provenance().unit_symbol() != ConcentrationMolPerCubicMetre::unit()
            || vmax_per_dry_mass.provenance().unit_symbol() != MolarRatePerKilogramSecond::unit()
        {
            return Err(D1KineticError::ParameterUnitMismatch);
        }
        if !km.is_execution_ready() || !vmax_per_dry_mass.is_execution_ready() {
            return Err(D1KineticError::ParameterNotExecutionReady);
        }
        if km.value().is_none_or(|value| !value.value().is_finite() || value.value() <= 0.0)
            || vmax_per_dry_mass.value().is_none_or(|value| !value.value().is_finite() || value.value() <= 0.0)
        {
            return Err(D1KineticError::ParameterValueInvalid);
        }
        if km_evidence.validate().is_err() || vmax_evidence.validate().is_err() {
            return Err(D1KineticError::ParameterEvidenceIncomplete);
        }
        Ok(Self {
            law_id,
            law_version,
            profile_id,
            km,
            vmax_per_dry_mass,
            km_evidence,
            vmax_evidence,
        })
    }

    pub fn law_id(&self) -> &str { &self.law_id }
    pub const fn law_version(&self) -> u32 { self.law_version }
    pub fn km(&self) -> &EvidenceValue<ConcentrationMolPerCubicMetre> { &self.km }
    pub fn vmax_per_dry_mass(&self) -> &EvidenceValue<MolarRatePerKilogramSecond> {
        &self.vmax_per_dry_mass
    }
    pub fn km_evidence(&self) -> &ParameterEvidence { &self.km_evidence }
    pub fn vmax_evidence(&self) -> &ParameterEvidence { &self.vmax_evidence }

    pub fn calculate_amount(
        &self,
        context: &D1EvaluationContext<'_>,
        dry_mass: &EvidenceValue<MassKg>,
        duration: TimeSeconds,
    ) -> Result<EvidenceValue<AmountOfSubstanceMol>, D1KineticError> {
        if context.definition.profile_id() != &self.profile_id {
            return Err(D1KineticError::ProfileScopeMismatch);
        }
        let response_law = context.definition.response_law().value()
            .ok_or(D1KineticError::ResponseLawMismatch)?;
        if response_law.law_id() != self.law_id
            || response_law.law_version() != self.law_version
        {
            return Err(D1KineticError::ResponseLawMismatch);
        }
        let external_concentration = context.free_substrate.external()
            .concentration_mol_per_m3().ok_or(D1KineticError::ConcentrationUnresolved)?;
        let internal_concentration = context.free_substrate.internal()
            .concentration_mol_per_m3().ok_or(D1KineticError::ConcentrationUnresolved)?;
        let expression = context.instance.expression().relative_abundance()
            .ok_or(D1KineticError::ExpressionNotExecutionReady)?;
        let external_free_amount = context.free_substrate.external().amount()
            .ok_or(D1KineticError::ExternalFreeAmountUnresolved)?;
        self.calculate_amount_for_conditions(
            ConcentrationMolPerCubicMetre::new(external_concentration)
                .map_err(|_| D1KineticError::ConcentrationUnresolved)?,
            ConcentrationMolPerCubicMetre::new(internal_concentration)
                .map_err(|_| D1KineticError::ConcentrationUnresolved)?,
            dry_mass,
            expression,
            duration,
            external_free_amount,
        )
    }

    /// Evaluate the reversible occupancy-difference law for a bounded
    /// external/internal free-concentration pair. Focused kinetic tests use
    /// this method; production D1 proposals should call calculate_amount,
    /// which binds concentrations and law reference to a snapshot-pinned
    /// D1 evaluation.
    pub fn calculate_amount_for_conditions(
        &self,
        external_concentration: ConcentrationMolPerCubicMetre,
        internal_concentration: ConcentrationMolPerCubicMetre,
        dry_mass: &EvidenceValue<MassKg>,
        expression_scale: f64,
        duration: TimeSeconds,
        external_free_amount: AmountOfSubstanceMol,
    ) -> Result<EvidenceValue<AmountOfSubstanceMol>, D1KineticError> {
        if !dry_mass.is_execution_ready() {
            return Err(D1KineticError::DryMassNotExecutionReady);
        }
        if dry_mass.provenance().profile_scope() != &self.profile_id {
            return Err(D1KineticError::ProfileScopeMismatch);
        }
        if dry_mass.provenance().unit_symbol() != MassKg::unit() {
            return Err(D1KineticError::DryMassUnitMismatch);
        }
        let dry_mass_value = dry_mass.value()
            .ok_or(D1KineticError::DryMassNotExecutionReady)?.value();
        if !dry_mass_value.is_finite() || dry_mass_value <= 0.0
            || !duration.value().is_finite() || duration.value() <= 0.0
        {
            return Err(D1KineticError::DurationNotPositive);
        }
        let external_concentration = external_concentration.value();
        let internal_concentration = internal_concentration.value();
        if !external_concentration.is_finite() || external_concentration < 0.0
            || !internal_concentration.is_finite() || internal_concentration < 0.0
        {
            return Err(D1KineticError::ConcentrationUnresolved);
        }
        if external_concentration <= internal_concentration {
            return Err(D1KineticError::ConcentrationGradientNotInward);
        }
        if !expression_scale.is_finite() || expression_scale <= 0.0 {
            return Err(D1KineticError::ExpressionNotExecutionReady);
        }
        let km = self.km.value().ok_or(D1KineticError::ParameterNotExecutionReady)?.value();
        let occupancy_difference =
            external_concentration / (km + external_concentration)
                - internal_concentration / (km + internal_concentration);
        let vmax = self.vmax_per_dry_mass.value()
            .ok_or(D1KineticError::ParameterNotExecutionReady)?.value();
        let rate = vmax * dry_mass_value * expression_scale * occupancy_difference;
        let amount_value = (rate * duration.value()).min(external_free_amount.value());
        if !amount_value.is_finite() || amount_value <= 0.0 {
            return Err(D1KineticError::RateNotFinite);
        }
        let amount = AmountOfSubstanceMol::new(amount_value)
            .map_err(|_| D1KineticError::RateNotFinite)?;
        let rationale = format!(
            "Reversible facilitated-diffusion occupancy-difference model; Km={} mol/m^3; Vmax_specific={} mol/(s*kg); dry_mass={} kg; expression_scale={}; duration={} s; free concentration gradient {}→{} mol/m^3. Model equation is an explicit assumption, not a measured kinetic equation.",
            km, vmax, dry_mass_value, expression_scale, duration.value(),
            external_concentration, internal_concentration,
        );
        let provenance = ParameterProvenance::new(
            "mol",
            format!("derived:{}@{}", self.law_id, self.law_version),
            rationale,
            self.profile_id.clone(),
        ).map_err(|_| D1KineticError::AmountEvidenceInvalid)?;
        EvidenceValue::new(
            ParameterStatus::Derived,
            Some(amount),
            provenance,
            &self.profile_id,
        ).map_err(|_| D1KineticError::AmountEvidenceInvalid)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum D1RateProposalError {
    Kinetics(D1KineticError),
    Proposal(D1ProposalError),
}
impl std::fmt::Display for D1RateProposalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Kinetics(error) => write!(f, "D1 passive-facilitated rate calculation failed: {error}"),
            Self::Proposal(error) => write!(f, "D1 acquisition proposal validation failed: {error}"),
        }
    }
}
impl std::error::Error for D1RateProposalError {}

/// A revision-pinned D1 proposal created only from an Eligible evaluation
/// and either an independently evidenced amount or the explicit passive-rate
/// calculation below. The response-law label alone never supplies kinetics.
#[derive(Debug, Clone, PartialEq)]
pub struct D1AcquisitionProposal {
    snapshot_id: SnapshotId,
    organism_id: OrganismId,
    source_patch_id: PatchId,
    capability_id: CapabilityId,
    capability_definition_version: u32,
    profile_id: ProfileId,
    host_structure_id: StructureId,
    external_state: CompartmentFreeSubstrateState,
    internal_state: CompartmentFreeSubstrateState,
    response_law_id: String,
    response_law_version: u32,
    material_id: MaterialDefinitionId,
    material_version: u32,
    amount: EvidenceValue<AmountOfSubstanceMol>,
    elapsed_time_seconds: Option<TimeSeconds>,
    rate_law: Option<D1PassiveFacilitatedRateLaw>,
}

impl D1AcquisitionProposal {
    pub fn from_evaluation(
        context: &D1EvaluationContext<'_>,
        evaluation: &D1EvaluationResult,
        amount: EvidenceValue<AmountOfSubstanceMol>,
    ) -> Result<Self, D1ProposalError> {
        if evaluation.state_revision() != context.state_revision {
            return Err(D1ProposalError::EvaluationSnapshotMismatch);
        }
        if evaluation.status() != D1EvaluationStatus::Eligible {
            return Err(D1ProposalError::EvaluationNotEligible);
        }
        if !evaluation.binding.matches(context) {
            return Err(D1ProposalError::EvaluationContextMismatch);
        }
        let external = context.external_source.ok_or(D1ProposalError::MissingExternalSource)?;
        let internal = context.internal_source.ok_or(D1ProposalError::MissingInternalSource)?;
        let response_law = context.definition.response_law().value()
            .ok_or(D1ProposalError::MissingResponseLaw)?;
        if external.snapshot_revision() != context.state_revision
            || internal.snapshot_revision() != context.state_revision
            || internal.organism_id() != context.organism_id
        {
            return Err(D1ProposalError::EvaluationSnapshotMismatch);
        }
        if amount.provenance().profile_scope() != context.definition.profile_id() {
            return Err(D1ProposalError::QuantityProfileMismatch);
        }
        if amount.provenance().unit_symbol() != "mol" {
            return Err(D1ProposalError::QuantityUnitMismatch);
        }
        if !amount.is_execution_ready() {
            return Err(D1ProposalError::QuantityNotExecutionReady);
        }
        let amount_value = amount.value().ok_or(D1ProposalError::QuantityNotExecutionReady)?;
        if !amount_value.value().is_finite() || amount_value.value() <= 0.0 {
            return Err(D1ProposalError::QuantityNotPositive);
        }
        let externally_free_amount = context.free_substrate.external().amount()
            .ok_or(D1ProposalError::EvaluationNotEligible)?;
        if amount_value.value() > externally_free_amount.value() {
            return Err(D1ProposalError::QuantityExceedsFreeExternalSubstrate);
        }
        let material_id = context.free_substrate.external().material_id()
            .ok_or(D1ProposalError::EvaluationNotEligible)?.clone();
        let material_version = context.free_substrate.external().material_version()
            .ok_or(D1ProposalError::EvaluationNotEligible)?;
        Ok(Self {
            snapshot_id: context.state_revision.clone(),
            organism_id: context.organism_id.clone(),
            source_patch_id: external.patch_id().clone(),
            capability_id: context.definition.capability_id().clone(),
            capability_definition_version: context.definition.definition_version(),
            profile_id: context.definition.profile_id().clone(),
            host_structure_id: context.instance.host_structure().clone(),
            external_state: external.state().clone(),
            internal_state: internal.state().clone(),
            response_law_id: response_law.law_id().to_owned(),
            response_law_version: response_law.law_version(),
            material_id,
            material_version,
            amount,
            elapsed_time_seconds: None,
            rate_law: None,
        })
    }

    /// Build a D1 proposal from the pinned passive-facilitated rate law and
    /// an explicit physical operation duration. The duration is retained on
    /// the proposal; it is not inferred from the engine's discrete tick.
    pub fn from_passive_facilitated_rate(
        context: &D1EvaluationContext<'_>,
        evaluation: &D1EvaluationResult,
        kinetics: &D1PassiveFacilitatedRateLaw,
        dry_mass: &EvidenceValue<MassKg>,
        duration: TimeSeconds,
    ) -> Result<Self, D1RateProposalError> {
        let amount = kinetics.calculate_amount(context, dry_mass, duration)
            .map_err(D1RateProposalError::Kinetics)?;
        let mut proposal = Self::from_evaluation(context, evaluation, amount)
            .map_err(D1RateProposalError::Proposal)?;
        proposal.elapsed_time_seconds = Some(duration);
        proposal.rate_law = Some(kinetics.clone());
        Ok(proposal)
    }

    pub fn snapshot_id(&self) -> &SnapshotId { &self.snapshot_id }
    pub fn organism_id(&self) -> &OrganismId { &self.organism_id }
    pub fn source_patch_id(&self) -> &PatchId { &self.source_patch_id }
    pub fn capability_id(&self) -> &CapabilityId { &self.capability_id }
    pub const fn capability_definition_version(&self) -> u32 { self.capability_definition_version }
    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub fn host_structure_id(&self) -> &StructureId { &self.host_structure_id }
    pub fn external_state(&self) -> &CompartmentFreeSubstrateState { &self.external_state }
    pub fn internal_state(&self) -> &CompartmentFreeSubstrateState { &self.internal_state }
    pub fn response_law_id(&self) -> &str { &self.response_law_id }
    pub const fn response_law_version(&self) -> u32 { self.response_law_version }
    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub fn amount(&self) -> &EvidenceValue<AmountOfSubstanceMol> { &self.amount }
    pub const fn elapsed_time_seconds(&self) -> Option<TimeSeconds> {
        self.elapsed_time_seconds
    }
    pub fn rate_law(&self) -> Option<&D1PassiveFacilitatedRateLaw> {
        self.rate_law.as_ref()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum D1ProposalError {
    EvaluationNotEligible,
    EvaluationSnapshotMismatch,
    EvaluationContextMismatch,
    MissingExternalSource,
    MissingInternalSource,
    MissingResponseLaw,
    QuantityNotExecutionReady,
    QuantityProfileMismatch,
    QuantityUnitMismatch,
    QuantityNotPositive,
    QuantityExceedsFreeExternalSubstrate,
}

impl std::fmt::Display for D1ProposalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EvaluationNotEligible => f.write_str("D1 acquisition proposal requires an Eligible evaluation"),
            Self::EvaluationSnapshotMismatch => f.write_str("D1 proposal evidence must share one authoritative snapshot and organism"),
            Self::EvaluationContextMismatch => f.write_str("D1 evaluation cannot be reused with different capability or physical evidence"),
            Self::MissingExternalSource => f.write_str("D1 proposal requires a patch-bound external substrate source"),
            Self::MissingInternalSource => f.write_str("D1 proposal requires organism-owned internal substrate evidence"),
            Self::MissingResponseLaw => f.write_str("D1 proposal requires an explicit response-law reference"),
            Self::QuantityNotExecutionReady => f.write_str("D1 uptake amount must be approved or derived evidence"),
            Self::QuantityProfileMismatch => f.write_str("D1 uptake amount provenance must match the configured profile"),
            Self::QuantityUnitMismatch => f.write_str("D1 uptake amount must use mol units"),
            Self::QuantityNotPositive => f.write_str("D1 uptake amount must be finite and positive"),
            Self::QuantityExceedsFreeExternalSubstrate => f.write_str("D1 uptake amount cannot exceed the independently evidenced free external substrate amount"),
        }
    }
}
impl std::error::Error for D1ProposalError {}

pub fn evaluate_d1(context: D1EvaluationContext<'_>) -> D1EvaluationResult {
    let binding = D1EvaluationBinding::from_context(&context);
    let result = |status, reason| D1EvaluationResult {
        state_revision: context.state_revision.clone(),
        binding: binding.clone(),
        status,
        reason,
    };
    let blocked = |reason| result(D1EvaluationStatus::Blocked, Some(reason));
    let unresolved = |reason| result(D1EvaluationStatus::Unresolved, Some(reason));

    let definition = context.definition;
    let instance = context.instance;
    if definition.capability_id() != instance.capability_id()
        || definition.definition_version() != instance.definition_version()
        || definition.profile_id() != instance.profile_id()
        || definition.machinery_class() != instance.machinery_class()
        || context.realizer.capability_id() != instance.capability_id()
        || context.realizer.class() != instance.machinery_class()
        || context.realizer.host_structure() != instance.host_structure()
    {
        return blocked(D1EvaluationReason::DefinitionInstanceMismatch);
    }
    if definition.machinery_class() != FunctionalMachineryClass::Fm02GlucoseAcquisition {
        return blocked(D1EvaluationReason::WrongMachineryClass);
    }
    if context.realizer.condition() != FunctionalRealizerCondition::Functional {
        return blocked(D1EvaluationReason::RealizerNonfunctional);
    }
    if !instance.expression().is_execution_ready() {
        return unresolved(D1EvaluationReason::ExpressionUnresolved);
    }
    if instance.expression().relative_abundance() == Some(0.0) {
        return blocked(D1EvaluationReason::ExpressionAbsent);
    }
    if !definition.accepted_substrates().is_execution_ready() {
        return unresolved(D1EvaluationReason::SubstrateNotAccepted);
    }
    if !context.free_substrate.is_resolved()
        || context.free_substrate.external().profile_id() != definition.profile_id()
        || context.free_substrate.internal().profile_id() != definition.profile_id()
    {
        return unresolved(D1EvaluationReason::FreeSubstrateUnresolved);
    }
    let Some(material_id) = context.free_substrate.external().material_id() else {
        return unresolved(D1EvaluationReason::FreeSubstrateUnresolved);
    };
    if !definition.accepted_substrates().value().is_some_and(|ids| ids.iter().any(|item| item.material_id() == material_id && Some(item.material_version()) == context.free_substrate.external().material_version())) {
        return blocked(D1EvaluationReason::SubstrateNotAccepted);
    }
    let Some(external_source) = context.external_source else {
        return unresolved(D1EvaluationReason::ExternalSourceUnresolved);
    };
    if external_source.snapshot_revision() != context.state_revision
        || external_source.state() != context.free_substrate.external()
    {
        return blocked(D1EvaluationReason::ExternalSourceMismatch);
    }
    let Some(internal_source) = context.internal_source else {
        return unresolved(D1EvaluationReason::InternalSourceUnresolved);
    };
    if internal_source.organism_id() != context.organism_id
        || external_source.snapshot_revision() != internal_source.snapshot_revision()
        || internal_source.snapshot_revision() != context.state_revision
        || internal_source.state() != context.free_substrate.internal()
        || internal_source.state().profile_id() != definition.profile_id()
        || internal_source.state().material_id() != Some(material_id)
        || internal_source.state().material_version() != context.free_substrate.external().material_version()
    {
        return blocked(D1EvaluationReason::InternalSourceMismatch);
    }
    if let Some(activity_bounds) = context.chemical_activity_interval {
        if context.chemical_activity.is_some() {
            return unresolved(D1EvaluationReason::ActivityEvidenceUnresolved);
        }
        if !activity_bounds.is_resolved()
            || !activity_bounds.external_activity().is_execution_ready()
            || !activity_bounds.internal_activity().is_execution_ready()
            || activity_bounds.profile_id() != definition.profile_id()
            || activity_bounds.material_id() != material_id
            || Some(activity_bounds.material_version()) != context.free_substrate.external().material_version()
            || context.free_substrate.internal().material_id() != Some(activity_bounds.material_id())
            || Some(activity_bounds.material_version()) != context.free_substrate.internal().material_version()
        {
            return unresolved(D1EvaluationReason::ActivityEvidenceUnresolved);
        }
        match activity_bounds.direction() {
            Some(crate::quantity::ActivityGradientDirection::DefinitelyInward) => {}
            Some(crate::quantity::ActivityGradientDirection::DefinitelyOutward)
            | Some(crate::quantity::ActivityGradientDirection::NoGradient) => {
                return blocked(D1EvaluationReason::ActivityGradientNotInward);
            }
            Some(crate::quantity::ActivityGradientDirection::Indeterminate) => {
                return unresolved(D1EvaluationReason::ActivityGradientIndeterminate);
            }
            None => return unresolved(D1EvaluationReason::ActivityEvidenceUnresolved),
        }
    } else {
        let Some(activity) = context.chemical_activity else {
            return unresolved(D1EvaluationReason::ActivityEvidenceUnresolved);
        };
        if !activity.is_resolved()
            || !activity.external_activity().is_execution_ready()
            || !activity.internal_activity().is_execution_ready()
            || activity.profile_id() != definition.profile_id()
            || activity.material_id() != material_id
            || Some(activity.material_version()) != context.free_substrate.external().material_version()
            || context.free_substrate.internal().material_id() != Some(activity.material_id())
            || Some(activity.material_version()) != context.free_substrate.internal().material_version()
        {
            return unresolved(D1EvaluationReason::ActivityEvidenceUnresolved);
        }
        let Some(activity_difference) = activity.external_minus_internal() else {
            return unresolved(D1EvaluationReason::ActivityEvidenceUnresolved);
        };
        if activity_difference <= 0.0 {
            return blocked(D1EvaluationReason::ActivityGradientNotInward);
        }
    }
    let Some(area) = context.membrane_area else {
        return unresolved(D1EvaluationReason::MembraneAreaUnresolved);
    };
    if !area.is_execution_ready()
        || area.provenance().profile_scope() != definition.profile_id()
        || area.provenance().unit_symbol() != "m^2"
    {
        return unresolved(D1EvaluationReason::MembraneAreaUnresolved);
    }
    if area.value().is_none_or(|value| value.value() <= 0.0 || !value.value().is_finite()) {
        return blocked(D1EvaluationReason::MembraneAreaInvalid);
    }
    if !definition.response_law().is_execution_ready() {
        return unresolved(D1EvaluationReason::ResponseLawUnresolved);
    }

    result(D1EvaluationStatus::Eligible, None)
}

/// Mutable organism-owned expression/abundance state for one configured
/// capability instance. A value is meaningful only with its explicit unit,
/// source, rationale and profile provenance. No default expression is inferred.
#[derive(Debug, Clone, PartialEq)]
pub struct CapabilityExpressionState {
    status: ParameterStatus,
    relative_abundance: Option<f64>,
    provenance: ParameterProvenance,
}

impl CapabilityExpressionState {
    pub fn new(
        status: ParameterStatus,
        relative_abundance: Option<f64>,
        provenance: ParameterProvenance,
        profile_id: &ProfileId,
    ) -> Result<Self, CapabilityDefinitionError> {
        if provenance.profile_scope() != profile_id {
            return Err(CapabilityDefinitionError::ProfileScopeMismatch);
        }
        match (status, relative_abundance) {
            (ParameterStatus::Unresolved, Some(_)) => {
                return Err(CapabilityDefinitionError::UnresolvedValueHasPayload);
            }
            (ParameterStatus::Unresolved, None) => {}
            (_, None) => return Err(CapabilityDefinitionError::ResolvedValueMissing),
            (_, Some(value)) if !value.is_finite() || value < 0.0 => {
                return Err(CapabilityDefinitionError::InvalidExpressionAbundance);
            }
            (_, Some(_)) => {}
        }
        if provenance.unit_symbol() != "1" {
            return Err(CapabilityDefinitionError::ExpressionUnitMustBeDimensionless);
        }
        Ok(Self { status, relative_abundance, provenance })
    }

    pub const fn status(&self) -> ParameterStatus {
        self.status
    }

    pub const fn relative_abundance(&self) -> Option<f64> {
        self.relative_abundance
    }

    pub fn provenance(&self) -> &ParameterProvenance {
        &self.provenance
    }

    pub const fn is_resolved(&self) -> bool {
        !matches!(self.status, ParameterStatus::Unresolved)
    }

    pub const fn is_execution_ready(&self) -> bool {
        matches!(self.status, ParameterStatus::Approved | ParameterStatus::Derived)
    }
}

/// Organism-owned instance binding immutable capability definition version to
/// an existing host structure and its mutable expression state. Structural
/// material remains owned only by the structure aggregate.
#[derive(Debug, Clone, PartialEq)]
pub struct CapabilityInstanceState {
    capability_id: CapabilityId,
    definition_version: u32,
    host_structure: StructureId,
    profile_id: ProfileId,
    machinery_class: FunctionalMachineryClass,
    expression: CapabilityExpressionState,
}

impl CapabilityInstanceState {
    pub fn new(
        definition: &CapabilityRealizerDefinition,
        host_structure: StructureId,
        expression: CapabilityExpressionState,
    ) -> Result<Self, CapabilityDefinitionError> {
        if expression.provenance().profile_scope() != definition.profile_id() {
            return Err(CapabilityDefinitionError::ProfileScopeMismatch);
        }
        Ok(Self {
            capability_id: definition.capability_id().clone(),
            definition_version: definition.definition_version(),
            host_structure,
            profile_id: definition.profile_id().clone(),
            machinery_class: definition.machinery_class(),
            expression,
        })
    }

    /// Construct an organism-owned instance for a catalytic capability.
    /// Expression and host structure are instance state; the profile definition
    /// supplies only the exact capability identity and machinery class.
    pub fn new_catalytic(
        definition: &CatalyticCapabilityDefinition,
        host_structure: StructureId,
        expression: CapabilityExpressionState,
    ) -> Result<Self, CapabilityDefinitionError> {
        if expression.provenance().profile_scope() != definition.profile_id() {
            return Err(CapabilityDefinitionError::ProfileScopeMismatch);
        }
        Ok(Self {
            capability_id: definition.capability_id().clone(),
            definition_version: definition.definition_version(),
            host_structure,
            profile_id: definition.profile_id().clone(),
            machinery_class: definition.machinery_class(),
            expression,
        })
    }

    pub fn capability_id(&self) -> &CapabilityId {
        &self.capability_id
    }

    pub const fn definition_version(&self) -> u32 {
        self.definition_version
    }

    pub fn host_structure(&self) -> &StructureId {
        &self.host_structure
    }

    pub fn profile_id(&self) -> &ProfileId {
        &self.profile_id
    }

    pub const fn machinery_class(&self) -> FunctionalMachineryClass {
        self.machinery_class
    }

    pub fn expression(&self) -> &CapabilityExpressionState {
        &self.expression
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityDefinitionError {
    InvalidVersion,
    ProfileScopeMismatch,
    UnresolvedValueHasPayload,
    ResolvedValueMissing,
    EmptyLawReference,
    EmptySubstrateSet,
    DuplicateSubstrate,
    EmptyCatalyticTransformationSet,
    DuplicateCatalyticTransformation,
    InvalidExpressionAbundance,
    ExpressionUnitMustBeDimensionless,
    FreeSubstrateUnitMismatch,
    IncompleteFreeSubstrateState,
    InvalidFreeSubstrateAmount,
    InvalidFreeSubstrateVolume,
    FreeSubstrateCompartmentMismatch,
    FreeSubstrateIdentityMismatch,
    ExternalPatchPhaseVolumesUnresolved,
    ExternalAqueousVolumeMismatch,
    ExternalPatchPhaseInventoryUnresolved,
    ExternalSubstrateNotInAqueousPhase,
    FreeSubstrateExceedsAqueousInventory,
    ExternalInventoryAmountBasisMismatch,
    InternalSubstrateUnresolved,
    ActivityUnitMismatch,
    InvalidChemicalActivity,
}

impl std::fmt::Display for CapabilityDefinitionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidVersion => f.write_str("capability and response-law versions must be nonzero"),
            Self::ProfileScopeMismatch => f.write_str("capability evidence provenance must match its profile scope"),
            Self::UnresolvedValueHasPayload => f.write_str("unresolved capability evidence cannot carry a value"),
            Self::ResolvedValueMissing => f.write_str("resolved capability evidence must carry a value"),
            Self::EmptyLawReference => f.write_str("transport response-law reference must identify a law and supported domain"),
            Self::EmptySubstrateSet => f.write_str("a resolved substrate-acceptance set cannot be empty"),
            Self::EmptyCatalyticTransformationSet => f.write_str("a resolved catalytic capability must identify at least one exact transformation"),
            Self::DuplicateCatalyticTransformation => f.write_str("a catalytic capability cannot repeat an exact transformation reference"),
            Self::DuplicateSubstrate => f.write_str("substrate-acceptance set cannot contain duplicate material identities"),
            Self::InvalidExpressionAbundance => f.write_str("relative expression abundance must be finite and nonnegative"),
            Self::ExpressionUnitMustBeDimensionless => f.write_str("relative expression abundance provenance must use unit symbol 1"),
            Self::FreeSubstrateUnitMismatch => f.write_str("free-substrate amount and volume provenance must use mol and m^3"),
            Self::IncompleteFreeSubstrateState => f.write_str("free-substrate state must be wholly unresolved or fully specified"),
            Self::InvalidFreeSubstrateAmount => f.write_str("free-substrate amount must be finite and nonnegative"),
            Self::InvalidFreeSubstrateVolume => f.write_str("free-substrate phase volume must be finite and positive"),
            Self::FreeSubstrateCompartmentMismatch => f.write_str("free-substrate gradient requires external aqueous and internal cytosol states"),
            Self::FreeSubstrateIdentityMismatch => f.write_str("external and internal free-substrate states must reference the same material version"),
            Self::ExternalPatchPhaseVolumesUnresolved => f.write_str("external substrate binding requires an authoritative patch phase-volume ledger"),
            Self::ExternalAqueousVolumeMismatch => f.write_str("external substrate volume must equal the bound patch's aqueous phase volume"),
            Self::ExternalPatchPhaseInventoryUnresolved => f.write_str("external substrate binding requires a complete authoritative patch phase-material partition"),
            Self::ExternalSubstrateNotInAqueousPhase => f.write_str("external substrate material/version has no aqueous-phase allocation in the bound patch"),
            Self::FreeSubstrateExceedsAqueousInventory => f.write_str("free external substrate amount cannot exceed the patch's aqueous-phase amount"),
            Self::ExternalInventoryAmountBasisMismatch => f.write_str("external substrate cannot be compared with aqueous stock unless both use amount-of-substance units"),
            Self::InternalSubstrateUnresolved => f.write_str("internal substrate requires execution-ready organism-owned cytosol amount and volume evidence"),
            Self::ActivityUnitMismatch => f.write_str("chemical activity evidence must be dimensionless"),
            Self::InvalidChemicalActivity => f.write_str("chemical activity must be finite and nonnegative"),
        }
    }
}

impl std::error::Error for CapabilityDefinitionError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{MaterialDefinitionId, ProfileId};

    fn provenance(profile: &ProfileId, unit: &str) -> ParameterProvenance {
        ParameterProvenance::new(unit, "test evidence", "test-only provenance", profile.clone()).unwrap()
    }

    #[test]
    fn unresolved_definition_traits_remain_explicit_and_do_not_gain_defaults() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let accepted = EvidenceValue::new(
            ParameterStatus::Unresolved, None, provenance(&profile, "material identity"), &profile,
        ).unwrap();
        let law = EvidenceValue::new(
            ParameterStatus::Unresolved, None, provenance(&profile, "law reference"), &profile,
        ).unwrap();
        let definition = CapabilityRealizerDefinition::new(
            CapabilityId::new("capability:d1-passive-glucose").unwrap(),
            1,
            profile,
            FunctionalMachineryClass::Fm02GlucoseAcquisition,
            accepted,
            law,
        ).unwrap();
        assert!(!definition.is_evidence_complete());
        assert!(definition.accepted_substrates().value().is_none());
        assert!(definition.response_law().value().is_none());
    }

    #[test]
    fn catalytic_capability_requires_exact_versioned_reaction_references() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let reference = CatalyticTransformationReference::new(
            TransformationDefinitionId::new("mvs.pg.glms_udp_glcnac_precursor").unwrap(),
            1,
        ).unwrap();
        let evidence = EvidenceValue::new(
            ParameterStatus::Derived,
            Some(vec![reference.clone()]),
            provenance(&profile, "transformation identity"),
            &profile,
        ).unwrap();
        let definition = CatalyticCapabilityDefinition::new(
            CapabilityId::new("capability:m1.glms-catalysis").unwrap(),
            1,
            profile,
            FunctionalMachineryClass::Fm06ConstituentProcessing,
            evidence,
        ).unwrap();
        assert!(definition.is_evidence_complete());
        assert_eq!(definition.catalyzed_transformations().value().unwrap()[0], reference);
    }

    #[test]
    fn catalytic_capability_can_create_a_profile_scoped_organism_instance() {
        let profile = ProfileId::new("profile:m1-catalytic-instance").unwrap();
        let reaction = CatalyticTransformationReference::new(
            TransformationDefinitionId::new("mvs.pg.glms_udp_glcnac_precursor").unwrap(),
            1,
        ).unwrap();
        let evidence = EvidenceValue::new(
            ParameterStatus::Derived,
            Some(vec![reaction]),
            provenance(&profile, "transformation identity"),
            &profile,
        ).unwrap();
        let definition = CatalyticCapabilityDefinition::new(
            CapabilityId::new("capability:m1.glms-catalysis").unwrap(),
            1,
            profile.clone(),
            FunctionalMachineryClass::Fm06ConstituentProcessing,
            evidence,
        ).unwrap();
        let expression = CapabilityExpressionState::new(
            ParameterStatus::Approved,
            Some(1.0),
            provenance(&profile, "1"),
            &profile,
        ).unwrap();
        let instance = CapabilityInstanceState::new_catalytic(
            &definition,
            StructureId::new("structure:m1-enzyme-host").unwrap(),
            expression,
        ).unwrap();
        assert_eq!(instance.capability_id(), definition.capability_id());
        assert_eq!(instance.machinery_class(), FunctionalMachineryClass::Fm06ConstituentProcessing);
        assert_eq!(instance.profile_id(), &profile);
    }

    #[test]
    fn catalytic_capability_rejects_empty_resolved_reaction_set() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let evidence = EvidenceValue::new(
            ParameterStatus::Derived,
            Some(Vec::new()),
            provenance(&profile, "transformation identity"),
            &profile,
        ).unwrap();
        assert_eq!(
            CatalyticCapabilityDefinition::new(
                CapabilityId::new("capability:m1.empty-catalyst").unwrap(),
                1,
                profile,
                FunctionalMachineryClass::Fm06ConstituentProcessing,
                evidence,
            ),
            Err(CapabilityDefinitionError::EmptyCatalyticTransformationSet),
        );
    }

    #[test]
    fn expression_state_rejects_unresolved_payload_and_invalid_abundance() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        assert_eq!(
            CapabilityExpressionState::new(
                ParameterStatus::Unresolved, Some(0.0), provenance(&profile, "1"), &profile,
            ),
            Err(CapabilityDefinitionError::UnresolvedValueHasPayload)
        );
        assert_eq!(
            CapabilityExpressionState::new(
                ParameterStatus::Provisional, Some(f64::NAN), provenance(&profile, "1"), &profile,
            ),
            Err(CapabilityDefinitionError::InvalidExpressionAbundance)
        );
    }

    #[test]
    fn definition_rejects_cross_profile_evidence() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let other = ProfileId::new("profile:other").unwrap();
        let accepted = EvidenceValue::new(
            ParameterStatus::Unresolved, None, provenance(&other, "material identity"), &other,
        ).unwrap();
        let law = EvidenceValue::new(
            ParameterStatus::Unresolved, None, provenance(&profile, "law reference"), &profile,
        ).unwrap();
        assert_eq!(
            CapabilityRealizerDefinition::new(
                CapabilityId::new("capability:d1-passive-glucose").unwrap(),
                1, profile, FunctionalMachineryClass::Fm02GlucoseAcquisition, accepted, law,
            ),
            Err(CapabilityDefinitionError::ProfileScopeMismatch)
        );
    }

    #[test]
    fn expression_abundance_requires_dimensionless_provenance() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        assert_eq!(
            CapabilityExpressionState::new(
                ParameterStatus::Provisional, Some(0.0), provenance(&profile, "mol"), &profile,
            ),
            Err(CapabilityDefinitionError::ExpressionUnitMustBeDimensionless)
        );
    }

    fn patch_with_aqueous_glucose(quantity: MaterialQuantity) -> Patch {
        patch_with_aqueous_glucose_and_volume(quantity, 2.0)
    }

    fn patch_with_aqueous_glucose_and_volume(
        quantity: MaterialQuantity,
        aqueous_volume_m3: f64,
    ) -> Patch {
        use crate::environment::{EnvironmentalConditions, PatchCoordinate, PatchPhaseVolumes, PatchMaterialPhase};
        use crate::identity::PatchId;
        use crate::material::MaterialInventoryEntry;
        use crate::quantity::{PhValue, TemperatureKelvin, VolumeCubicMetre};

        let glucose = MaterialDefinitionId::new("material:glucose").unwrap();
        let inventory = MaterialInventoryEntry::new(glucose.clone(), 1, quantity).unwrap();
        let aqueous_volume = VolumeCubicMetre::new(aqueous_volume_m3).unwrap();
        let phase_volumes = PatchPhaseVolumes::new(
            aqueous_volume,
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            None,
        ).unwrap();
        let conditions = EnvironmentalConditions::new(
            TemperatureKelvin::new(298.15).unwrap(),
            PhValue::new(7.0).unwrap(),
            None,
        );
        Patch::new(
            PatchId::new("patch:external-source").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![inventory],
            conditions,
        ).unwrap()
            .with_phase_volumes(phase_volumes)
            .with_phase_material_inventories(vec![
                crate::environment::PhaseMaterialInventoryEntry::new(
                    glucose, 1, PatchMaterialPhase::Aqueous, quantity,
                ).unwrap(),
            ]).unwrap()
    }

    fn internal_free_state(
        profile: &ProfileId,
        amount_mol: f64,
        volume_m3: f64,
    ) -> CompartmentFreeSubstrateState {
        use crate::quantity::{AmountOfSubstanceMol, VolumeCubicMetre};
        CompartmentFreeSubstrateState::new(
            SubstrateCompartment::InternalCytosol,
            profile.clone(),
            Some(MaterialDefinitionId::new("material:glucose").unwrap()),
            Some(1),
            Some(AmountOfSubstanceMol::new(amount_mol).unwrap()),
            Some(VolumeCubicMetre::new(volume_m3).unwrap()),
            provenance(profile, "mol"),
            provenance(profile, "m^3"),
        ).unwrap()
    }

    fn external_free_state(
        profile: &ProfileId,
        amount_mol: f64,
        volume_m3: f64,
    ) -> CompartmentFreeSubstrateState {
        use crate::quantity::{AmountOfSubstanceMol, VolumeCubicMetre};
        CompartmentFreeSubstrateState::new(
            SubstrateCompartment::ExternalAqueous,
            profile.clone(),
            Some(MaterialDefinitionId::new("material:glucose").unwrap()),
            Some(1),
            Some(AmountOfSubstanceMol::new(amount_mol).unwrap()),
            Some(VolumeCubicMetre::new(volume_m3).unwrap()),
            provenance(profile, "mol"),
            provenance(profile, "m^3"),
        ).unwrap()
    }

    #[test]
    fn interval_external_free_substrate_is_patch_bound_and_cannot_exceed_stock_or_phase_volume() {
        use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity, MaterialQuantityInterval, VolumeCubicMetre, VolumeInterval};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let patch = patch_with_aqueous_glucose(MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap()));
        let amount = MaterialQuantityInterval::new(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap()),
        ).unwrap();
        let volume = VolumeInterval::new(
            VolumeCubicMetre::new(1.0).unwrap(), VolumeCubicMetre::new(2.0).unwrap(),
        ).unwrap();
        let state = CompartmentFreeSubstrateIntervalState::new(
            SubstrateCompartment::ExternalAqueous, profile.clone(),
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
            amount, volume, provenance(&profile, "mol"), provenance(&profile, "m^3"),
        ).unwrap();
        let binding = PatchBoundExternalFreeSubstrateInterval::new(
            &patch, SnapshotId::new("state:external-interval").unwrap(), state,
        ).unwrap();
        let concentration = binding.state().concentration_interval().unwrap();
        assert_eq!(concentration.minimum().value(), 0.5);
        assert_eq!(concentration.maximum().value(), 4.0);

        let excessive = MaterialQuantityInterval::new(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.01).unwrap()),
        ).unwrap();
        let excessive_state = CompartmentFreeSubstrateIntervalState::new(
            SubstrateCompartment::ExternalAqueous, profile.clone(),
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
            excessive, volume, provenance(&profile, "mol"), provenance(&profile, "m^3"),
        ).unwrap();
        assert_eq!(
            PatchBoundExternalFreeSubstrateInterval::new(
                &patch, SnapshotId::new("state:external-interval").unwrap(), excessive_state,
            ),
            Err(CapabilityDefinitionError::FreeSubstrateExceedsAqueousInventory),
        );

        let excessive_volume = VolumeInterval::new(
            VolumeCubicMetre::new(2.01).unwrap(), VolumeCubicMetre::new(2.5).unwrap(),
        ).unwrap();
        let excessive_volume_state = CompartmentFreeSubstrateIntervalState::new(
            SubstrateCompartment::ExternalAqueous, profile.clone(),
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
            amount, excessive_volume, provenance(&profile, "mol"), provenance(&profile, "m^3"),
        ).unwrap();
        assert_eq!(
            PatchBoundExternalFreeSubstrateInterval::new(
                &patch, SnapshotId::new("state:external-interval").unwrap(), excessive_volume_state,
            ),
            Err(CapabilityDefinitionError::ExternalAqueousVolumeMismatch),
        );
    }

    #[test]
    fn external_free_substrate_interval_uses_uncertain_aqueous_phase_volume_ledger() {
        use crate::environment::PatchPhaseVolumeBounds;
        use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity, MaterialQuantityInterval, NonNegativeVolumeInterval, VolumeCubicMetre, VolumeInterval};
        let profile = ProfileId::new("profile:uncertain-aqueous-volume").unwrap();
        let patch = patch_with_aqueous_glucose(MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap()))
            .with_phase_volume_bounds(PatchPhaseVolumeBounds::new(
                NonNegativeVolumeInterval::new(VolumeCubicMetre::new(1.5).unwrap(), VolumeCubicMetre::new(2.5).unwrap()).unwrap(),
                NonNegativeVolumeInterval::new(VolumeCubicMetre::new(0.0).unwrap(), VolumeCubicMetre::new(0.0).unwrap()).unwrap(),
                NonNegativeVolumeInterval::new(VolumeCubicMetre::new(0.0).unwrap(), VolumeCubicMetre::new(0.0).unwrap()).unwrap(),
                NonNegativeVolumeInterval::new(VolumeCubicMetre::new(0.0).unwrap(), VolumeCubicMetre::new(0.0).unwrap()).unwrap(),
                None,
                crate::environment::PatchPhaseVolumeEvidence::new("evidence:aqueous-volume-bounds", "uncertain aqueous phase volume observation").unwrap(),
            ).unwrap());
        let amount = MaterialQuantityInterval::new(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap()),
        ).unwrap();
        let overlapping_volume = VolumeInterval::new(
            VolumeCubicMetre::new(1.0).unwrap(), VolumeCubicMetre::new(2.0).unwrap(),
        ).unwrap();
        let state = CompartmentFreeSubstrateIntervalState::new(
            SubstrateCompartment::ExternalAqueous, profile.clone(),
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
            amount, overlapping_volume, provenance(&profile, "mol"), provenance(&profile, "m^3"),
        ).unwrap();
        let binding = PatchBoundExternalFreeSubstrateInterval::new(
            &patch, SnapshotId::new("state:uncertain-phase-volume").unwrap(), state,
        ).unwrap();
        assert_eq!(binding.volume_compatibility(), AqueousVolumeCompatibility::PotentiallyCompatibleWithUncertainPhaseVolume);

        let disjoint_volume = VolumeInterval::new(
            VolumeCubicMetre::new(0.5).unwrap(), VolumeCubicMetre::new(1.0).unwrap(),
        ).unwrap();
        let disjoint_state = CompartmentFreeSubstrateIntervalState::new(
            SubstrateCompartment::ExternalAqueous, profile.clone(),
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
            amount, disjoint_volume, provenance(&profile, "mol"), provenance(&profile, "m^3"),
        ).unwrap();
        assert_eq!(
            PatchBoundExternalFreeSubstrateInterval::new(
                &patch, SnapshotId::new("state:uncertain-phase-volume").unwrap(), disjoint_state,
            ),
            Err(CapabilityDefinitionError::ExternalAqueousVolumeMismatch),
        );
    }

    #[test]
    fn concentration_interval_gradient_distinguishes_definite_and_overlapping_bounds() {
        use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity, MaterialQuantityInterval, VolumeCubicMetre, VolumeInterval};
        let profile = ProfileId::new("profile:interval-gradient").unwrap();
        let glucose = MaterialDefinitionId::new("material:glucose").unwrap();
        let state = |compartment, amount_min, amount_max, volume_min, volume_max| {
            CompartmentFreeSubstrateIntervalState::new(
                compartment, profile.clone(), glucose.clone(), 1,
                MaterialQuantityInterval::new(
                    MaterialQuantity::Amount(AmountOfSubstanceMol::new(amount_min).unwrap()),
                    MaterialQuantity::Amount(AmountOfSubstanceMol::new(amount_max).unwrap()),
                ).unwrap(),
                VolumeInterval::new(
                    VolumeCubicMetre::new(volume_min).unwrap(),
                    VolumeCubicMetre::new(volume_max).unwrap(),
                ).unwrap(),
                provenance(&profile, "mol"), provenance(&profile, "m^3"),
            ).unwrap()
        };
        let external = state(SubstrateCompartment::ExternalAqueous, 4.0, 6.0, 1.0, 2.0);
        let internal = state(SubstrateCompartment::InternalCytosol, 0.5, 1.0, 1.0, 2.0);
        let gradient = FreeSubstrateConcentrationIntervalGradient::new(external, internal).unwrap();
        assert_eq!(gradient.direction(), Some(ConcentrationGradientDirection::DefinitelyInward));

        let external = state(SubstrateCompartment::ExternalAqueous, 2.0, 4.0, 1.0, 2.0);
        let internal = state(SubstrateCompartment::InternalCytosol, 1.0, 2.0, 1.0, 2.0);
        let overlapping = FreeSubstrateConcentrationIntervalGradient::new(external, internal).unwrap();
        assert_eq!(overlapping.direction(), Some(ConcentrationGradientDirection::Indeterminate));
    }

    #[test]
    fn uncertain_internal_free_substrate_is_bound_to_organism_snapshot_revision() {
        use crate::organism::{CytosolicFreeSubstrateBoundsEntry, CytosolicFreeSubstrateContents, OrganismCytosolState};
        use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity, MaterialQuantityInterval, VolumeCubicMetre, VolumeInterval};
        let profile = ProfileId::new("profile:internal-interval").unwrap();
        let glucose = MaterialDefinitionId::new("material:glucose").unwrap();
        let amount = MaterialQuantityInterval::new(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.2).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.4).unwrap()),
        ).unwrap();
        let entry = CytosolicFreeSubstrateBoundsEntry::new(
            glucose.clone(), 1, amount, provenance(&profile, "mol"), &profile,
        ).unwrap();
        let cytosol = OrganismCytosolState::new_with_interval_bounds(
            profile.clone(),
            VolumeInterval::new(VolumeCubicMetre::new(1.0).unwrap(), VolumeCubicMetre::new(2.0).unwrap()).unwrap(),
            provenance(&profile, "m^3"), vec![entry],
        ).unwrap();
        let revision = SnapshotId::new("snapshot:internal-interval").unwrap();
        let binding = SnapshotBoundInternalFreeSubstrateInterval::new(
            OrganismId::new("organism:interval").unwrap(), &cytosol, revision.clone(), &glucose, 1,
        ).unwrap();
        assert_eq!(binding.snapshot_revision(), &revision);
        assert_eq!(binding.state().amount(), amount);
        assert_eq!(binding.state().concentration_interval().unwrap().minimum().value(), 0.1);
        assert!(matches!(cytosol.free_substrates(), CytosolicFreeSubstrateContents::Unresolved));
    }

    #[test]
    fn external_free_substrate_binds_to_exact_aqueous_patch_inventory_and_volume() {
        use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let patch = patch_with_aqueous_glucose(MaterialQuantity::Amount(
            AmountOfSubstanceMol::new(5.0).unwrap(),
        ));
        let binding = PatchBoundExternalFreeSubstrate::new(
            &patch, SnapshotId::new("state:external-test").unwrap(), external_free_state(&profile, 2.0, 2.0),
        ).unwrap();

        assert_eq!(binding.patch_id(), patch.id());
        assert_eq!(binding.state().amount().unwrap().value(), 2.0);
        // The free amount is an explicit observation; it is not replaced by
        // the full aqueous inventory amount (5 mol).
    }

    #[test]
    fn external_free_substrate_binding_rejects_unresolved_phase_ledgers() {
        use crate::environment::{EnvironmentalConditions, PatchCoordinate};
        use crate::identity::PatchId;
        use crate::material::MaterialInventoryEntry;
        use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity, PhValue, TemperatureKelvin};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let glucose = MaterialDefinitionId::new("material:glucose").unwrap();
        let patch = Patch::new(
            PatchId::new("patch:no-phase-ledger").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![MaterialInventoryEntry::new(
                glucose, 1, MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap()),
            ).unwrap()],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(298.15).unwrap(), PhValue::new(7.0).unwrap(), None,
            ),
        ).unwrap();
        // Missing phase volumes are rejected before any environmental amount
        // is treated as an aqueous concentration denominator.
        let state = external_free_state(&profile, 1.0, 2.0);
        assert_eq!(
            PatchBoundExternalFreeSubstrate::new(&patch, SnapshotId::new("state:external-test").unwrap(), state),
            Err(CapabilityDefinitionError::ExternalPatchPhaseVolumesUnresolved)
        );
    }


    #[test]
    fn external_free_substrate_binding_rejects_missing_phase_partition() {
        use crate::environment::{EnvironmentalConditions, PatchCoordinate, PatchPhaseVolumes};
        use crate::identity::PatchId;
        use crate::material::MaterialInventoryEntry;
        use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity, PhValue, TemperatureKelvin, VolumeCubicMetre};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let glucose = MaterialDefinitionId::new("material:glucose").unwrap();
        let patch = Patch::new(
            PatchId::new("patch:unpartitioned").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![MaterialInventoryEntry::new(
                glucose, 1, MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap()),
            ).unwrap()],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(298.15).unwrap(), PhValue::new(7.0).unwrap(), None,
            ),
        ).unwrap().with_phase_volumes(PatchPhaseVolumes::new(
            VolumeCubicMetre::new(2.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            None,
        ).unwrap());
        assert_eq!(
            PatchBoundExternalFreeSubstrate::new(
                &patch, SnapshotId::new("state:external-test").unwrap(), external_free_state(&profile, 1.0, 2.0),
            ),
            Err(CapabilityDefinitionError::ExternalPatchPhaseInventoryUnresolved)
        );
    }

    #[test]
    fn external_free_substrate_binding_rejects_material_allocated_only_to_solids() {
        use crate::environment::{EnvironmentalConditions, PatchCoordinate, PatchPhaseVolumes, PatchMaterialPhase, PhaseMaterialInventoryEntry};
        use crate::identity::PatchId;
        use crate::material::MaterialInventoryEntry;
        use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity, PhValue, TemperatureKelvin, VolumeCubicMetre};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let glucose = MaterialDefinitionId::new("material:glucose").unwrap();
        let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap());
        let patch = Patch::new(
            PatchId::new("patch:solid-glucose").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![MaterialInventoryEntry::new(glucose.clone(), 1, quantity).unwrap()],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(298.15).unwrap(), PhValue::new(7.0).unwrap(), None,
            ),
        ).unwrap().with_phase_volumes(PatchPhaseVolumes::new(
            VolumeCubicMetre::new(2.0).unwrap(),
            VolumeCubicMetre::new(0.5).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            None,
        ).unwrap()).with_phase_material_inventories(vec![
            PhaseMaterialInventoryEntry::new(
                glucose, 1, PatchMaterialPhase::MineralSolid, quantity,
            ).unwrap(),
        ]).unwrap();
        assert_eq!(
            PatchBoundExternalFreeSubstrate::new(
                &patch, SnapshotId::new("state:external-test").unwrap(), external_free_state(&profile, 1.0, 2.0),
            ),
            Err(CapabilityDefinitionError::ExternalSubstrateNotInAqueousPhase)
        );
    }

    #[test]
    fn external_free_substrate_binding_rejects_amount_above_aqueous_stock() {
        use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let patch = patch_with_aqueous_glucose(MaterialQuantity::Amount(
            AmountOfSubstanceMol::new(1.0).unwrap(),
        ));
        assert_eq!(
            PatchBoundExternalFreeSubstrate::new(
                &patch, SnapshotId::new("state:external-test").unwrap(), external_free_state(&profile, 1.01, 2.0),
            ),
            Err(CapabilityDefinitionError::FreeSubstrateExceedsAqueousInventory)
        );
    }

    #[test]
    fn external_free_substrate_binding_rejects_incompatible_quantity_basis() {
        use crate::quantity::{MassKg, MaterialQuantity};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let patch = patch_with_aqueous_glucose(MaterialQuantity::Mass(MassKg::new(0.5).unwrap()));
        assert_eq!(
            PatchBoundExternalFreeSubstrate::new(
                &patch, SnapshotId::new("state:external-test").unwrap(), external_free_state(&profile, 0.25, 2.0),
            ),
            Err(CapabilityDefinitionError::ExternalInventoryAmountBasisMismatch)
        );
    }

    #[test]
    fn external_free_substrate_binding_rejects_mismatched_aqueous_volume() {
        use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let patch = patch_with_aqueous_glucose(MaterialQuantity::Amount(
            AmountOfSubstanceMol::new(5.0).unwrap(),
        ));
        assert_eq!(
            PatchBoundExternalFreeSubstrate::new(
                &patch, SnapshotId::new("state:external-test").unwrap(), external_free_state(&profile, 1.0, 1.0),
            ),
            Err(CapabilityDefinitionError::ExternalAqueousVolumeMismatch)
        );
    }

    #[test]
    fn free_substrate_states_keep_external_and_internal_compartments_distinct() {
        use crate::quantity::{AmountOfSubstanceMol, VolumeCubicMetre};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let glucose = MaterialDefinitionId::new("material:glucose").unwrap();
        let external = CompartmentFreeSubstrateState::new(
            SubstrateCompartment::ExternalAqueous,
            profile.clone(),
            Some(glucose.clone()),
            Some(1),
            Some(AmountOfSubstanceMol::new(2.0).unwrap()),
            Some(VolumeCubicMetre::new(2.0).unwrap()),
            provenance(&profile, "mol"),
            provenance(&profile, "m^3"),
        ).unwrap();
        let internal = CompartmentFreeSubstrateState::new(
            SubstrateCompartment::InternalCytosol,
            profile.clone(),
            Some(glucose),
            Some(1),
            Some(AmountOfSubstanceMol::new(0.5).unwrap()),
            Some(VolumeCubicMetre::new(1.0).unwrap()),
            provenance(&profile, "mol"),
            provenance(&profile, "m^3"),
        ).unwrap();
        let gradient = FreeSubstrateGradientState::new(external, internal).unwrap();
        assert!(gradient.is_resolved());
        assert_eq!(gradient.concentration_difference_mol_per_m3(), Some(0.5));
        let external_interval = gradient.external().concentration_interval_mol_per_m3().unwrap();
        assert_eq!(external_interval.minimum().value(), 1.0);
        assert_eq!(external_interval.maximum().value(), 1.0);
    }

    #[test]
    fn derived_free_substrate_concentration_rejects_non_finite_overflow() {
        use crate::quantity::{AmountOfSubstanceMol, VolumeCubicMetre};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let state = CompartmentFreeSubstrateState::new(
            SubstrateCompartment::ExternalAqueous,
            profile.clone(),
            Some(MaterialDefinitionId::new("material:glucose").unwrap()),
            Some(1),
            Some(AmountOfSubstanceMol::new(1.0e308).unwrap()),
            Some(VolumeCubicMetre::new(1.0e-308).unwrap()),
            provenance(&profile, "mol"),
            provenance(&profile, "m^3"),
        ).unwrap();

        assert_eq!(state.concentration_mol_per_m3(), None);
        assert_eq!(state.concentration_interval_mol_per_m3(), None);
    }

    #[test]
    fn concentration_gradient_remains_finite_for_extreme_valid_inputs() {
        use crate::quantity::{AmountOfSubstanceMol, VolumeCubicMetre};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let make = |compartment, amount| CompartmentFreeSubstrateState::new(
            compartment,
            profile.clone(),
            Some(MaterialDefinitionId::new("material:glucose").unwrap()),
            Some(1),
            Some(AmountOfSubstanceMol::new(amount).unwrap()),
            Some(VolumeCubicMetre::new(1.0).unwrap()),
            provenance(&profile, "mol"),
            provenance(&profile, "m^3"),
        ).unwrap();
        let gradient = FreeSubstrateGradientState::new(
            make(SubstrateCompartment::ExternalAqueous, 1.0e308),
            make(SubstrateCompartment::InternalCytosol, -0.0),
        ).unwrap();

        assert_eq!(gradient.concentration_difference_mol_per_m3(), Some(1.0e308));
    }

    #[test]
    fn free_substrate_gradient_rejects_different_material_versions() {
        use crate::quantity::{AmountOfSubstanceMol, VolumeCubicMetre};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let make = |compartment, version| CompartmentFreeSubstrateState::new(
            compartment, profile.clone(),
            Some(MaterialDefinitionId::new("material:glucose").unwrap()),
            Some(version),
            Some(AmountOfSubstanceMol::new(1.0).unwrap()),
            Some(VolumeCubicMetre::new(1.0).unwrap()),
            provenance(&profile, "mol"), provenance(&profile, "m^3"),
        ).unwrap();
        assert_eq!(
            FreeSubstrateGradientState::new(
                make(SubstrateCompartment::ExternalAqueous, 1),
                make(SubstrateCompartment::InternalCytosol, 2),
            ),
            Err(CapabilityDefinitionError::FreeSubstrateIdentityMismatch)
        );
    }



    fn d1_ready_definition_and_instance(
        profile: &ProfileId,
    ) -> (CapabilityRealizerDefinition, CapabilityInstanceState) {
        let glucose = MaterialDefinitionId::new("material:glucose").unwrap();
        let accepted = EvidenceValue::new(
            ParameterStatus::Approved,
            Some(vec![CapabilitySubstrateReference::new(glucose, 1).unwrap()]),
            provenance(profile, "material identity/version"),
            profile,
        ).unwrap();
        let definition = CapabilityRealizerDefinition::new(
            CapabilityId::new("capability:d1-passive-glucose").unwrap(),
            1,
            profile.clone(),
            FunctionalMachineryClass::Fm02GlucoseAcquisition,
            accepted,
            EvidenceValue::new(
                ParameterStatus::Approved,
                Some(TransportResponseLawReference::new(
                    "law:passive-facilitated-glucose", 1, "profile-configured passive glucose transport",
                ).unwrap()),
                provenance(profile, "law reference"), profile,
            ).unwrap(),
        ).unwrap();
        let instance = CapabilityInstanceState::new(
            &definition,
            StructureId::new("structure:membrane").unwrap(),
            CapabilityExpressionState::new(
                ParameterStatus::Approved, Some(1.0), provenance(profile, "1"), profile,
            ).unwrap(),
        ).unwrap();
        (definition, instance)
    }

    fn d1_test_gradient(profile: &ProfileId) -> FreeSubstrateGradientState {
        use crate::quantity::{AmountOfSubstanceMol, VolumeCubicMetre};
        let glucose = MaterialDefinitionId::new("material:glucose").unwrap();
        let external = CompartmentFreeSubstrateState::new(
            SubstrateCompartment::ExternalAqueous, profile.clone(),
            Some(glucose.clone()), Some(1),
            Some(AmountOfSubstanceMol::new(1.0).unwrap()),
            Some(VolumeCubicMetre::new(2.0).unwrap()),
            provenance(profile, "mol"), provenance(profile, "m^3"),
        ).unwrap();
        let internal = CompartmentFreeSubstrateState::new(
            SubstrateCompartment::InternalCytosol, profile.clone(),
            Some(glucose), Some(1),
            Some(AmountOfSubstanceMol::new(0.5).unwrap()),
            Some(VolumeCubicMetre::new(1.0).unwrap()),
            provenance(profile, "mol"), provenance(profile, "m^3"),
        ).unwrap();
        FreeSubstrateGradientState::new(external, internal).unwrap()
    }


    #[test]
    fn d1_eligible_evaluation_produces_snapshot_pinned_proposal_only_with_supported_molar_amount() {
        use crate::organism::{CytosolicFreeSubstrateContents, CytosolicFreeSubstrateEntry};
        use crate::quantity::{AmountOfSubstanceMol, AreaSquareMetre, MaterialQuantity, VolumeCubicMetre};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let (definition, instance) = d1_ready_definition_and_instance(&profile);
        let gradient = d1_test_gradient(&profile);
        let patch = patch_with_aqueous_glucose(MaterialQuantity::Amount(
            AmountOfSubstanceMol::new(5.0).unwrap(),
        ));
        let snapshot = SnapshotId::new("snapshot:d1-eligible").unwrap();
        let organism_id = OrganismId::new("organism:1").unwrap();
        let external_source = PatchBoundExternalFreeSubstrate::new(
            &patch, snapshot.clone(), gradient.external().clone(),
        ).unwrap();
        let cytosol = OrganismCytosolState::new(
            profile.clone(),
            EvidenceValue::new(
                ParameterStatus::Approved,
                Some(VolumeCubicMetre::new(1.0).unwrap()),
                provenance(&profile, "m^3"), &profile,
            ).unwrap(),
            CytosolicFreeSubstrateContents::Present(vec![
                CytosolicFreeSubstrateEntry::new(
                    MaterialDefinitionId::new("material:glucose").unwrap(), 1,
                    EvidenceValue::new(
                        ParameterStatus::Derived,
                        Some(AmountOfSubstanceMol::new(0.5).unwrap()),
                        provenance(&profile, "mol"), &profile,
                    ).unwrap(),
                    &profile,
                ).unwrap(),
            ]),
        ).unwrap();
        let internal_source = SnapshotBoundInternalFreeSubstrate::new(
            organism_id.clone(), &cytosol, snapshot.clone(),
            &MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap();
        let activity = ChemicalActivityGradientState::new(
            profile.clone(),
            MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            EvidenceValue::new(ParameterStatus::Approved, Some(0.9), provenance(&profile, "1"), &profile).unwrap(),
            EvidenceValue::new(ParameterStatus::Approved, Some(0.3), provenance(&profile, "1"), &profile).unwrap(),
        ).unwrap();
        let membrane_area = EvidenceValue::new(
            ParameterStatus::Approved,
            Some(AreaSquareMetre::new(1.0e-12).unwrap()),
            provenance(&profile, "m^2"), &profile,
        ).unwrap();
        let realizer = FunctionalRealizerState::new(
            definition.capability_id().clone(), definition.machinery_class(),
            instance.host_structure().clone(), FunctionalRealizerCondition::Functional, Vec::new(),
        );
        let context = D1EvaluationContext {
            state_revision: &snapshot,
            organism_id: &organism_id,
            definition: &definition,
            instance: &instance,
            free_substrate: &gradient,
            external_source: Some(&external_source),
            internal_source: Some(&internal_source),
            chemical_activity: Some(&activity),
            chemical_activity_interval: None,
            membrane_area: Some(&membrane_area),
            realizer: &realizer,
        };
        let evaluation = evaluate_d1(context);
        assert_eq!(evaluation.status(), D1EvaluationStatus::Eligible);

        use crate::quantity::{ChemicalActivity, ChemicalActivityInterval};
        let activity_interval = ChemicalActivityGradientIntervalState::new(
            profile.clone(), MaterialDefinitionId::new("material:glucose").unwrap(), 1,
            EvidenceValue::new(
                ParameterStatus::Approved,
                Some(ChemicalActivityInterval::new(
                    ChemicalActivity::new(0.8).unwrap(), ChemicalActivity::new(0.9).unwrap(),
                ).unwrap()),
                provenance(&profile, "1"), &profile,
            ).unwrap(),
            EvidenceValue::new(
                ParameterStatus::Approved,
                Some(ChemicalActivityInterval::new(
                    ChemicalActivity::new(0.2).unwrap(), ChemicalActivity::new(0.4).unwrap(),
                ).unwrap()),
                provenance(&profile, "1"), &profile,
            ).unwrap(),
        ).unwrap();
        let interval_context = D1EvaluationContext {
            chemical_activity: None,
            chemical_activity_interval: Some(&activity_interval),
            ..context
        };
        assert_eq!(evaluate_d1(interval_context).status(), D1EvaluationStatus::Eligible);

        let uncertain_activity_interval = ChemicalActivityGradientIntervalState::new(
            profile.clone(), MaterialDefinitionId::new("material:glucose").unwrap(), 1,
            EvidenceValue::new(
                ParameterStatus::Approved,
                Some(ChemicalActivityInterval::new(
                    ChemicalActivity::new(0.3).unwrap(), ChemicalActivity::new(0.7).unwrap(),
                ).unwrap()),
                provenance(&profile, "1"), &profile,
            ).unwrap(),
            EvidenceValue::new(
                ParameterStatus::Approved,
                Some(ChemicalActivityInterval::new(
                    ChemicalActivity::new(0.5).unwrap(), ChemicalActivity::new(0.8).unwrap(),
                ).unwrap()),
                provenance(&profile, "1"), &profile,
            ).unwrap(),
        ).unwrap();
        let uncertain_context = D1EvaluationContext {
            chemical_activity: None,
            chemical_activity_interval: Some(&uncertain_activity_interval),
            ..context
        };
        let uncertain_result = evaluate_d1(uncertain_context);
        assert_eq!(uncertain_result.status(), D1EvaluationStatus::Unresolved);
        assert_eq!(uncertain_result.reason(), Some(D1EvaluationReason::ActivityGradientIndeterminate));
        let amount = EvidenceValue::new(
            ParameterStatus::Derived,
            Some(AmountOfSubstanceMol::new(0.125).unwrap()),
            provenance(&profile, "mol"), &profile,
        ).unwrap();
        let proposal = D1AcquisitionProposal::from_evaluation(&context, &evaluation, amount.clone()).unwrap();
        assert_eq!(proposal.snapshot_id(), &snapshot);
        assert_eq!(proposal.organism_id(), &organism_id);
        assert_eq!(proposal.source_patch_id(), patch.id());
        assert_eq!(proposal.material_id().as_str(), "material:glucose");
        assert_eq!(proposal.material_version(), 1);
        assert_eq!(proposal.amount().value().unwrap().value(), 0.125);
        assert_eq!(proposal.response_law_id(), "law:passive-facilitated-glucose");

        // Candidate staging must reject a proposal whose immutable runtime
        // basis has advanced, before inspecting or mutating any owner state.
        let geometry = crate::environment::WorldGeometry::new(
            crate::quantity::LengthMetre::new(10.0).unwrap(),
            crate::quantity::LengthMetre::new(10.0).unwrap(),
            crate::environment::WorldOrigin::new(0.0, 0.0).unwrap(),
        ).unwrap();
        let world = crate::environment::World::new(
            crate::identity::WorldId::new("world:d1-stale").unwrap(),
            geometry,
            crate::environment::BoundaryCondition::Closed,
            vec![patch.clone()],
        ).unwrap();
        let runtime = crate::runtime::SimulationRuntimeState::new(world);
        let current = crate::transaction::VersionedState::new(
            SnapshotId::new("snapshot:advanced").unwrap(),
            runtime,
        );
        assert_eq!(
            current.stage_d1_acquisition_candidate(
                &proposal,
                crate::environment::PatchCoordinate::new(0, 0),
            ),
            Err(crate::runtime::D1ProposalApplicationError::StaleSnapshot),
        );
        assert_eq!(current.revision().as_str(), "snapshot:advanced");

        // The patch contains 5 mol in its aqueous phase, but only 1 mol is
        // independently evidenced as free. A proposal cannot debit the
        // larger aqueous total by treating it all as freely transportable.
        let oversized_amount = EvidenceValue::new(
            ParameterStatus::Derived,
            Some(AmountOfSubstanceMol::new(1.01).unwrap()),
            provenance(&profile, "mol"), &profile,
        ).unwrap();
        assert_eq!(
            D1AcquisitionProposal::from_evaluation(&context, &evaluation, oversized_amount),
            Err(D1ProposalError::QuantityExceedsFreeExternalSubstrate)
        );

        // Same snapshot and organism are not enough: an Eligible result is
        // bound to the exact free-substrate and source evidence it evaluated.
        let alternate_external = CompartmentFreeSubstrateState::new(
            SubstrateCompartment::ExternalAqueous,
            profile.clone(),
            Some(MaterialDefinitionId::new("material:glucose").unwrap()),
            Some(1),
            Some(AmountOfSubstanceMol::new(0.75).unwrap()),
            Some(VolumeCubicMetre::new(2.0).unwrap()),
            provenance(&profile, "mol"),
            provenance(&profile, "m^3"),
        ).unwrap();
        let alternate_gradient = FreeSubstrateGradientState::new(
            alternate_external.clone(),
            gradient.internal().clone(),
        ).unwrap();
        let alternate_external_source = PatchBoundExternalFreeSubstrate::new(
            &patch, snapshot.clone(), alternate_external,
        ).unwrap();
        let alternate_context = D1EvaluationContext {
            state_revision: &snapshot,
            organism_id: &organism_id,
            definition: &definition,
            instance: &instance,
            free_substrate: &alternate_gradient,
            external_source: Some(&alternate_external_source),
            internal_source: Some(&internal_source),
            chemical_activity: Some(&activity),
            chemical_activity_interval: None,
            membrane_area: Some(&membrane_area),
            realizer: &realizer,
        };
        assert_eq!(evaluate_d1(alternate_context).status(), D1EvaluationStatus::Eligible);
        assert_eq!(
            D1AcquisitionProposal::from_evaluation(&alternate_context, &evaluation, amount),
            Err(D1ProposalError::EvaluationContextMismatch)
        );
    }

    #[test]
    fn d1_evaluator_requires_patch_bound_external_source_evidence() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let (definition, instance) = d1_ready_definition_and_instance(&profile);
        let gradient = d1_test_gradient(&profile);
        let realizer = FunctionalRealizerState::new(
            definition.capability_id().clone(), definition.machinery_class(),
            instance.host_structure().clone(), FunctionalRealizerCondition::Functional,
            Vec::new(),
        );
        let result = evaluate_d1(D1EvaluationContext {
            organism_id: &OrganismId::new("organism:1").unwrap(),
            state_revision: &SnapshotId::new("state:d1-test").unwrap(),
            definition: &definition,
            instance: &instance,
            free_substrate: &gradient,
            external_source: None,
            internal_source: None,
            chemical_activity: None,
            chemical_activity_interval: None,
            membrane_area: None,
            realizer: &realizer,
        });
        assert_eq!(result.status(), D1EvaluationStatus::Unresolved);
        assert_eq!(result.reason(), Some(D1EvaluationReason::ExternalSourceUnresolved));
    }

    #[test]
    fn d1_evaluator_rejects_external_source_from_another_snapshot_revision() {
        use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let (definition, instance) = d1_ready_definition_and_instance(&profile);
        let gradient = d1_test_gradient(&profile);
        let patch = patch_with_aqueous_glucose(MaterialQuantity::Amount(
            AmountOfSubstanceMol::new(5.0).unwrap(),
        ));
        let source = PatchBoundExternalFreeSubstrate::new(
            &patch, SnapshotId::new("state:older").unwrap(), gradient.external().clone(),
        ).unwrap();
        let realizer = FunctionalRealizerState::new(
            definition.capability_id().clone(), definition.machinery_class(),
            instance.host_structure().clone(), FunctionalRealizerCondition::Functional,
            Vec::new(),
        );
        let result = evaluate_d1(D1EvaluationContext {
            organism_id: &OrganismId::new("organism:1").unwrap(),
            state_revision: &SnapshotId::new("state:d1-test").unwrap(),
            definition: &definition,
            instance: &instance,
            free_substrate: &gradient,
            external_source: Some(&source),
            internal_source: None,
            chemical_activity: None,
            chemical_activity_interval: None,
            membrane_area: None,
            realizer: &realizer,
        });
        assert_eq!(result.status(), D1EvaluationStatus::Blocked);
        assert_eq!(result.reason(), Some(D1EvaluationReason::ExternalSourceMismatch));
    }


    fn d1_test_cytosol_source(
        profile: &ProfileId,
        amount_mol: f64,
    ) -> SnapshotBoundInternalFreeSubstrate {
        use crate::organism::{CytosolicFreeSubstrateContents, CytosolicFreeSubstrateEntry};
        use crate::quantity::VolumeCubicMetre;
        let volume = EvidenceValue::new(
            ParameterStatus::Approved,
            Some(VolumeCubicMetre::new(1.0).unwrap()),
            provenance(profile, "m^3"),
            profile,
        ).unwrap();
        let amount = EvidenceValue::new(
            ParameterStatus::Derived,
            Some(AmountOfSubstanceMol::new(amount_mol).unwrap()),
            provenance(profile, "mol"),
            profile,
        ).unwrap();
        let entry = CytosolicFreeSubstrateEntry::new(
            MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            amount,
            profile,
        ).unwrap();
        let cytosol = OrganismCytosolState::new(
            profile.clone(),
            volume,
            CytosolicFreeSubstrateContents::Present(vec![entry]),
        ).unwrap();
        SnapshotBoundInternalFreeSubstrate::new(
            OrganismId::new("organism:1").unwrap(),
            &cytosol, SnapshotId::new("state:d1-test").unwrap(), &MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap()
    }

    #[test]
    fn d1_evaluator_requires_internal_substrate_from_organism_cytosol_state() {
        use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let (definition, instance) = d1_ready_definition_and_instance(&profile);
        let gradient = d1_test_gradient(&profile);
        let patch = patch_with_aqueous_glucose(MaterialQuantity::Amount(
            AmountOfSubstanceMol::new(5.0).unwrap(),
        ));
        let external_source = PatchBoundExternalFreeSubstrate::new(
            &patch, SnapshotId::new("state:d1-test").unwrap(), gradient.external().clone(),
        ).unwrap();
        let internal_source = d1_test_cytosol_source(&profile, 0.5);
        let realizer = FunctionalRealizerState::new(
            definition.capability_id().clone(), definition.machinery_class(),
            instance.host_structure().clone(), FunctionalRealizerCondition::Functional,
            Vec::new(),
        );
        let result = evaluate_d1(D1EvaluationContext {
            organism_id: &OrganismId::new("organism:1").unwrap(),
            state_revision: &SnapshotId::new("state:d1-test").unwrap(),
            definition: &definition,
            instance: &instance,
            free_substrate: &gradient,
            external_source: Some(&external_source),
            internal_source: Some(&internal_source),
            chemical_activity: None,
            chemical_activity_interval: None,
            membrane_area: None,
            realizer: &realizer,
        });
        assert_eq!(result.status(), D1EvaluationStatus::Unresolved);
        assert_eq!(result.reason(), Some(D1EvaluationReason::ActivityEvidenceUnresolved));
    }

    #[test]
    fn d1_evaluator_rejects_internal_gradient_not_matching_organism_cytosol() {
        use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let (definition, instance) = d1_ready_definition_and_instance(&profile);
        let gradient = d1_test_gradient(&profile);
        let patch = patch_with_aqueous_glucose(MaterialQuantity::Amount(
            AmountOfSubstanceMol::new(5.0).unwrap(),
        ));
        let external_source = PatchBoundExternalFreeSubstrate::new(
            &patch, SnapshotId::new("state:d1-test").unwrap(), gradient.external().clone(),
        ).unwrap();
        let internal_source = d1_test_cytosol_source(&profile, 0.4);
        let realizer = FunctionalRealizerState::new(
            definition.capability_id().clone(), definition.machinery_class(),
            instance.host_structure().clone(), FunctionalRealizerCondition::Functional,
            Vec::new(),
        );
        let result = evaluate_d1(D1EvaluationContext {
            organism_id: &OrganismId::new("organism:1").unwrap(),
            state_revision: &SnapshotId::new("state:d1-test").unwrap(),
            definition: &definition,
            instance: &instance,
            free_substrate: &gradient,
            external_source: Some(&external_source),
            internal_source: Some(&internal_source),
            chemical_activity: None,
            chemical_activity_interval: None,
            membrane_area: None,
            realizer: &realizer,
        });
        assert_eq!(result.status(), D1EvaluationStatus::Blocked);
        assert_eq!(result.reason(), Some(D1EvaluationReason::InternalSourceMismatch));
    }


    #[test]
    fn d1_evaluator_rejects_internal_substrate_owned_by_another_organism() {
        use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let (definition, instance) = d1_ready_definition_and_instance(&profile);
        let gradient = d1_test_gradient(&profile);
        let patch = patch_with_aqueous_glucose(MaterialQuantity::Amount(
            AmountOfSubstanceMol::new(5.0).unwrap(),
        ));
        let external_source = PatchBoundExternalFreeSubstrate::new(
            &patch, SnapshotId::new("state:d1-test").unwrap(), gradient.external().clone(),
        ).unwrap();
        let internal_source = d1_test_cytosol_source(&profile, 0.5);
        let realizer = FunctionalRealizerState::new(
            definition.capability_id().clone(), definition.machinery_class(),
            instance.host_structure().clone(), FunctionalRealizerCondition::Functional,
            Vec::new(),
        );
        let result = evaluate_d1(D1EvaluationContext {
            state_revision: &SnapshotId::new("state:d1-test").unwrap(),
            organism_id: &OrganismId::new("organism:2").unwrap(),
            definition: &definition,
            instance: &instance,
            free_substrate: &gradient,
            external_source: Some(&external_source),
            internal_source: Some(&internal_source),
            chemical_activity: None,
            chemical_activity_interval: None,
            membrane_area: None,
            realizer: &realizer,
        });
        assert_eq!(result.status(), D1EvaluationStatus::Blocked);
        assert_eq!(result.reason(), Some(D1EvaluationReason::InternalSourceMismatch));
    }

    #[test]
    fn d1_evaluator_is_read_only_and_returns_a_revision_pinned_unresolved_result() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let definition = CapabilityRealizerDefinition::new(
            CapabilityId::new("capability:d1-passive-glucose").unwrap(),
            1,
            profile.clone(),
            FunctionalMachineryClass::Fm02GlucoseAcquisition,
            EvidenceValue::new(
                ParameterStatus::Unresolved, None,
                provenance(&profile, "material identity"), &profile,
            ).unwrap(),
            EvidenceValue::new(
                ParameterStatus::Unresolved, None,
                provenance(&profile, "law reference"), &profile,
            ).unwrap(),
        ).unwrap();
        let instance = CapabilityInstanceState::new(
            &definition,
            StructureId::new("structure:membrane").unwrap(),
            CapabilityExpressionState::new(
                ParameterStatus::Unresolved, None, provenance(&profile, "1"), &profile,
            ).unwrap(),
        ).unwrap();
        let external = CompartmentFreeSubstrateState::new(
            SubstrateCompartment::ExternalAqueous, profile.clone(),
            None, None, None, None,
            provenance(&profile, "mol"), provenance(&profile, "m^3"),
        ).unwrap();
        let internal = CompartmentFreeSubstrateState::new(
            SubstrateCompartment::InternalCytosol, profile.clone(),
            None, None, None, None,
            provenance(&profile, "mol"), provenance(&profile, "m^3"),
        ).unwrap();
        let gradient = FreeSubstrateGradientState::new(external, internal).unwrap();
        let realizer = FunctionalRealizerState::new(
            definition.capability_id().clone(), definition.machinery_class(),
            instance.host_structure().clone(), FunctionalRealizerCondition::Functional, Vec::new(),
        );
        let result = evaluate_d1(D1EvaluationContext {
            organism_id: &OrganismId::new("organism:1").unwrap(),
            state_revision: &SnapshotId::new("state:d1-test").unwrap(),
            definition: &definition,
            instance: &instance,
            free_substrate: &gradient,
            external_source: None,
            internal_source: None,
            chemical_activity: None,
            chemical_activity_interval: None,
            membrane_area: None,
            realizer: &realizer,
        });
        assert_eq!(result.state_revision(), &SnapshotId::new("state:d1-test").unwrap());
        assert_eq!(result.status(), D1EvaluationStatus::Unresolved);
        assert_eq!(result.reason(), Some(D1EvaluationReason::ExpressionUnresolved));
        assert!(!gradient.is_resolved());
    }

    #[test]
    fn d1_evaluator_blocks_a_non_glucose_machinery_class() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let definition = CapabilityRealizerDefinition::new(
            CapabilityId::new("capability:wrong-class").unwrap(),
            1,
            profile.clone(),
            FunctionalMachineryClass::Fm03HomolacticCarbonAtp,
            EvidenceValue::new(
                ParameterStatus::Unresolved, None,
                provenance(&profile, "material identity"), &profile,
            ).unwrap(),
            EvidenceValue::new(
                ParameterStatus::Unresolved, None,
                provenance(&profile, "law reference"), &profile,
            ).unwrap(),
        ).unwrap();
        let instance = CapabilityInstanceState::new(
            &definition,
            StructureId::new("structure:membrane").unwrap(),
            CapabilityExpressionState::new(
                ParameterStatus::Unresolved, None, provenance(&profile, "1"), &profile,
            ).unwrap(),
        ).unwrap();
        let external = CompartmentFreeSubstrateState::new(
            SubstrateCompartment::ExternalAqueous, profile.clone(),
            None, None, None, None,
            provenance(&profile, "mol"), provenance(&profile, "m^3"),
        ).unwrap();
        let internal = CompartmentFreeSubstrateState::new(
            SubstrateCompartment::InternalCytosol, profile.clone(),
            None, None, None, None,
            provenance(&profile, "mol"), provenance(&profile, "m^3"),
        ).unwrap();
        let gradient = FreeSubstrateGradientState::new(external, internal).unwrap();
        let realizer = FunctionalRealizerState::new(
            definition.capability_id().clone(), definition.machinery_class(),
            instance.host_structure().clone(), FunctionalRealizerCondition::Functional, Vec::new(),
        );
        let result = evaluate_d1(D1EvaluationContext {
            organism_id: &OrganismId::new("organism:1").unwrap(),
            state_revision: &SnapshotId::new("state:d1-test-7").unwrap(),
            definition: &definition,
            instance: &instance,
            free_substrate: &gradient,
            external_source: None,
            internal_source: None,
            chemical_activity: None,
            chemical_activity_interval: None,
            membrane_area: None,
            realizer: &realizer,
        });
        assert_eq!(result.status(), D1EvaluationStatus::Blocked);
        assert_eq!(result.reason(), Some(D1EvaluationReason::WrongMachineryClass));
    }


    #[test]
    fn d1_evaluator_blocks_a_different_substrate_material_version() {
        use crate::quantity::{AmountOfSubstanceMol, VolumeCubicMetre};
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let glucose = MaterialDefinitionId::new("material:glucose").unwrap();
        let accepted = EvidenceValue::new(
            ParameterStatus::Approved,
            Some(vec![CapabilitySubstrateReference::new(glucose.clone(), 1).unwrap()]),
            provenance(&profile, "material identity/version"),
            &profile,
        ).unwrap();
        let definition = CapabilityRealizerDefinition::new(
            CapabilityId::new("capability:d1-passive-glucose").unwrap(),
            1,
            profile.clone(),
            FunctionalMachineryClass::Fm02GlucoseAcquisition,
            accepted,
            EvidenceValue::new(
                ParameterStatus::Unresolved, None,
                provenance(&profile, "law reference"), &profile,
            ).unwrap(),
        ).unwrap();
        let instance = CapabilityInstanceState::new(
            &definition,
            StructureId::new("structure:membrane").unwrap(),
            CapabilityExpressionState::new(
                ParameterStatus::Approved, Some(1.0), provenance(&profile, "1"), &profile,
            ).unwrap(),
        ).unwrap();
        let external = CompartmentFreeSubstrateState::new(
            SubstrateCompartment::ExternalAqueous, profile.clone(),
            Some(glucose.clone()), Some(2),
            Some(AmountOfSubstanceMol::new(2.0).unwrap()),
            Some(VolumeCubicMetre::new(1.0).unwrap()),
            provenance(&profile, "mol"), provenance(&profile, "m^3"),
        ).unwrap();
        let internal = CompartmentFreeSubstrateState::new(
            SubstrateCompartment::InternalCytosol, profile.clone(),
            Some(glucose), Some(2),
            Some(AmountOfSubstanceMol::new(1.0).unwrap()),
            Some(VolumeCubicMetre::new(1.0).unwrap()),
            provenance(&profile, "mol"), provenance(&profile, "m^3"),
        ).unwrap();
        let free_substrate = FreeSubstrateGradientState::new(external, internal).unwrap();
        let realizer = FunctionalRealizerState::new(
            definition.capability_id().clone(), definition.machinery_class(),
            instance.host_structure().clone(), FunctionalRealizerCondition::Functional,
            Vec::new(),
        );
        let result = evaluate_d1(D1EvaluationContext {
            organism_id: &OrganismId::new("organism:1").unwrap(),
            state_revision: &SnapshotId::new("state:d1-test-9").unwrap(),
            definition: &definition,
            instance: &instance,
            free_substrate: &free_substrate,
            external_source: None,
            internal_source: None,
            chemical_activity: None,
            chemical_activity_interval: None,
            membrane_area: None,
            realizer: &realizer,
        });
        assert_eq!(result.status(), D1EvaluationStatus::Blocked);
        assert_eq!(result.reason(), Some(D1EvaluationReason::SubstrateNotAccepted));
    }

    #[test]
    fn duplicate_substrate_identity_is_rejected() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let glucose = CapabilitySubstrateReference::new(MaterialDefinitionId::new("material:glucose").unwrap(), 1).unwrap();
        let accepted = EvidenceValue::new(
            ParameterStatus::Derived, Some(vec![glucose.clone(), glucose]),
            provenance(&profile, "material identity"), &profile,
        ).unwrap();
        let law = EvidenceValue::new(
            ParameterStatus::Unresolved, None, provenance(&profile, "law reference"), &profile,
        ).unwrap();
        assert_eq!(
            CapabilityRealizerDefinition::new(
                CapabilityId::new("capability:d1-passive-glucose").unwrap(),
                1, profile, FunctionalMachineryClass::Fm02GlucoseAcquisition, accepted, law,
            ),
            Err(CapabilityDefinitionError::DuplicateSubstrate)
        );
    }
    #[test]
    fn d1_activity_gradient_accepts_zero_internal_activity_at_founder_startup() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let gradient = ChemicalActivityGradientState::new(
            profile.clone(),
            MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            EvidenceValue::new(
                ParameterStatus::Derived,
                Some(1.0e-8),
                provenance(&profile, "1"),
                &profile,
            ).unwrap(),
            EvidenceValue::new(
                ParameterStatus::Derived,
                Some(0.0),
                provenance(&profile, "1"),
                &profile,
            ).unwrap(),
        ).unwrap();

        assert_eq!(gradient.external_minus_internal(), Some(1.0e-8));
        assert!(gradient.is_resolved());
    }

    #[test]
    fn d1_activity_gradient_still_rejects_negative_activity() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        assert_eq!(
            ChemicalActivityGradientState::new(
                profile.clone(),
                MaterialDefinitionId::new("material:glucose").unwrap(),
                1,
                EvidenceValue::new(
                    ParameterStatus::Derived,
                    Some(1.0e-8),
                    provenance(&profile, "1"),
                    &profile,
                ).unwrap(),
                EvidenceValue::new(
                    ParameterStatus::Derived,
                    Some(-1.0e-8),
                    provenance(&profile, "1"),
                    &profile,
                ).unwrap(),
            ).unwrap_err(),
            CapabilityDefinitionError::InvalidChemicalActivity
        );
    }

    fn provisional_glf_comparator_rate_law(profile: &ProfileId) -> D1PassiveFacilitatedRateLaw {
        let km = EvidenceValue::new(
            ParameterStatus::Derived,
            Some(ConcentrationMolPerCubicMetre::new(4.1).unwrap()),
            provenance(profile, "mol/m^3"),
            profile,
        ).unwrap();
        let vmax = EvidenceValue::new(
            ParameterStatus::Derived,
            Some(MolarRatePerKilogramSecond::new(1.25e-3).unwrap()),
            provenance(profile, "mol/(s*kg)"),
            profile,
        ).unwrap();
        let km_evidence = ParameterEvidence::LiteratureComparator {
            organism_or_source_scope: "Zymomonas mobilis Glf expressed in Escherichia coli K-12.".into(),
            conditions: "Facilitated-diffusion glucose uptake; apparent Km 4.1 mM.".into(),
            transfer_limitations: "Heterologous transporter/host conditions; not a measured M1 parameter. A separate monoderm Bifidobacterium facilitator comparator has still lower affinity.".into(),
        };
        let vmax_evidence = ParameterEvidence::LiteratureComparator {
            organism_or_source_scope: "Zymomonas mobilis Glf expressed in Escherichia coli K-12.".into(),
            conditions: "Glucose Vmax 75 nmol/min/mg dry cell mass at 15 C; converted to 1.25e-3 mol/(s*kg dry mass).".into(),
            transfer_limitations: "Effective whole-cell comparator capacity includes expression and host context; no M1-specific transporter abundance or 20 C correction is assumed.".into(),
        };
        D1PassiveFacilitatedRateLaw::new(
            "law:passive-facilitated-glucose",
            1,
            profile.clone(),
            km,
            vmax,
            km_evidence,
            vmax_evidence,
        ).unwrap()
    }

    #[test]
    fn passive_facilitated_glucose_law_computes_a_finite_10_nanomolar_flux() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let law = provisional_glf_comparator_rate_law(&profile);
        let dry_mass = EvidenceValue::new(
            ParameterStatus::Derived,
            Some(MassKg::new(2.0e-16).unwrap()),
            provenance(&profile, "kg"),
            &profile,
        ).unwrap();
        let amount = law.calculate_amount_for_conditions(
            ConcentrationMolPerCubicMetre::new(1.0e-5).unwrap(),
            ConcentrationMolPerCubicMetre::new(0.0).unwrap(),
            &dry_mass,
            1.0,
            TimeSeconds::new(1.0).unwrap(),
            AmountOfSubstanceMol::new(1.0e-17).unwrap(),
        ).unwrap();

        let amount_mol = amount.value().unwrap().value();
        let expected = 1.25e-3 * 2.0e-16 * (1.0e-5 / (4.1 + 1.0e-5));
        assert!((amount_mol - expected).abs() <= expected * 1.0e-12);
        assert!(amount_mol > 0.0 && amount_mol < 1.0e-17);
        assert!(amount.is_execution_ready());
    }

    #[test]
    fn passive_facilitated_glucose_law_never_overdraws_finite_patch_stock() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let law = provisional_glf_comparator_rate_law(&profile);
        let dry_mass = EvidenceValue::new(
            ParameterStatus::Derived,
            Some(MassKg::new(2.0e-16).unwrap()),
            provenance(&profile, "kg"),
            &profile,
        ).unwrap();
        let amount = law.calculate_amount_for_conditions(
            ConcentrationMolPerCubicMetre::new(1.0e-5).unwrap(),
            ConcentrationMolPerCubicMetre::new(0.0).unwrap(),
            &dry_mass,
            1.0,
            TimeSeconds::new(1.0e12).unwrap(),
            AmountOfSubstanceMol::new(1.0e-17).unwrap(),
        ).unwrap();

        assert_eq!(amount.value().unwrap().value(), 1.0e-17);
    }

    #[test]
    fn passive_facilitated_glucose_law_rejects_a_reversed_concentration_gradient() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let law = provisional_glf_comparator_rate_law(&profile);
        let dry_mass = EvidenceValue::new(
            ParameterStatus::Derived,
            Some(MassKg::new(2.0e-16).unwrap()),
            provenance(&profile, "kg"),
            &profile,
        ).unwrap();
        assert_eq!(
            law.calculate_amount_for_conditions(
                ConcentrationMolPerCubicMetre::new(0.0).unwrap(),
                ConcentrationMolPerCubicMetre::new(1.0e-5).unwrap(),
                &dry_mass,
                1.0,
                TimeSeconds::new(1.0).unwrap(),
                AmountOfSubstanceMol::new(1.0e-17).unwrap(),
            ),
            Err(D1KineticError::ConcentrationGradientNotInward)
        );
    }

    #[test]
    fn d1_rate_law_produces_snapshot_pinned_proposal_for_actual_10_nanomolar_environment() {
        use crate::organism::{CytosolicFreeSubstrateContents, CytosolicFreeSubstrateEntry};
        use crate::quantity::{AmountOfSubstanceMol, AreaSquareMetre, MaterialQuantity, VolumeCubicMetre};

        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let (definition, instance) = d1_ready_definition_and_instance(&profile);
        let patch = patch_with_aqueous_glucose_and_volume(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0e-17).unwrap()),
            1.0e-12,
        );
        let snapshot = SnapshotId::new("snapshot:d1-10nm-rate").unwrap();
        let organism_id = OrganismId::new("organism:m1-provisional").unwrap();
        let external_state = external_free_state(&profile, 1.0e-17, 1.0e-12);
        let external_source = PatchBoundExternalFreeSubstrate::new(
            &patch,
            snapshot.clone(),
            external_state,
        ).unwrap();

        let cytosol_volume = VolumeCubicMetre::new(6.0e-19).unwrap();
        let cytosol = OrganismCytosolState::new(
            profile.clone(),
            EvidenceValue::new(
                ParameterStatus::Derived,
                Some(cytosol_volume),
                provenance(&profile, "m^3"),
                &profile,
            ).unwrap(),
            CytosolicFreeSubstrateContents::Present(vec![
                CytosolicFreeSubstrateEntry::new(
                    MaterialDefinitionId::new("material:glucose").unwrap(),
                    1,
                    EvidenceValue::new(
                        ParameterStatus::Derived,
                        Some(AmountOfSubstanceMol::new(0.0).unwrap()),
                        provenance(&profile, "mol"),
                        &profile,
                    ).unwrap(),
                    &profile,
                ).unwrap(),
            ]),
        ).unwrap();
        let internal_source = SnapshotBoundInternalFreeSubstrate::new(
            organism_id.clone(),
            &cytosol,
            snapshot.clone(),
            &MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
        ).unwrap();
        let external = external_free_state(&profile, 1.0e-17, 1.0e-12);
        let internal = internal_free_state(&profile, 0.0, 6.0e-19);
        let free_substrate = FreeSubstrateGradientState::new(external, internal).unwrap();
        let activity = ChemicalActivityGradientState::new(
            profile.clone(),
            MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            EvidenceValue::new(
                ParameterStatus::Derived,
                Some(1.0e-8),
                provenance(&profile, "1"),
                &profile,
            ).unwrap(),
            EvidenceValue::new(
                ParameterStatus::Derived,
                Some(0.0),
                provenance(&profile, "1"),
                &profile,
            ).unwrap(),
        ).unwrap();
        let membrane_area = EvidenceValue::new(
            ParameterStatus::Derived,
            Some(AreaSquareMetre::new(5.0e-12).unwrap()),
            provenance(&profile, "m^2"),
            &profile,
        ).unwrap();
        let realizer = FunctionalRealizerState::new(
            definition.capability_id().clone(),
            definition.machinery_class(),
            instance.host_structure().clone(),
            FunctionalRealizerCondition::Functional,
            Vec::new(),
        );
        let context = D1EvaluationContext {
            state_revision: &snapshot,
            organism_id: &organism_id,
            definition: &definition,
            instance: &instance,
            free_substrate: &free_substrate,
            external_source: Some(&external_source),
            internal_source: Some(&internal_source),
            chemical_activity: Some(&activity),
            chemical_activity_interval: None,
            membrane_area: Some(&membrane_area),
            realizer: &realizer,
        };
        let evaluation = evaluate_d1(context);
        assert_eq!(evaluation.status(), D1EvaluationStatus::Eligible);

        let kinetics = provisional_glf_comparator_rate_law(&profile);
        let dry_mass = EvidenceValue::new(
            ParameterStatus::Derived,
            Some(MassKg::new(2.0e-16).unwrap()),
            provenance(&profile, "kg"),
            &profile,
        ).unwrap();
        let proposal = D1AcquisitionProposal::from_passive_facilitated_rate(
            &context,
            &evaluation,
            &kinetics,
            &dry_mass,
            TimeSeconds::new(1.0).unwrap(),
        ).unwrap();

        let expected = 1.25e-3 * 2.0e-16 * (1.0e-5 / (4.1 + 1.0e-5));
        assert!((proposal.amount().value().unwrap().value() - expected).abs() <= expected * 1.0e-12);
        assert_eq!(proposal.elapsed_time_seconds(), Some(TimeSeconds::new(1.0).unwrap()));
        assert_eq!(proposal.rate_law().unwrap().law_id(), "law:passive-facilitated-glucose");
        assert_eq!(proposal.snapshot_id(), &snapshot);
        assert_eq!(proposal.source_patch_id(), patch.id());
    }

    #[test]
    fn canonical_m1_d1_capability_is_passive_glucose_and_pins_the_rate_law() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let definition = m1_d1_passive_glucose_capability(&profile);

        assert_eq!(
            definition.capability_id().as_str(),
            "capability:d1-passive-glucose"
        );
        assert_eq!(
            definition.machinery_class(),
            FunctionalMachineryClass::Fm02GlucoseAcquisition
        );
        let law = definition.response_law().value().unwrap();
        assert_eq!(law.law_id(), "law:passive-facilitated-glucose");
        assert_eq!(law.law_version(), 1);
        let accepted = definition.accepted_substrates().value().unwrap();
        assert_eq!(accepted.len(), 1);
        assert_eq!(accepted[0].material_id().as_str(), "material:glucose");
        assert_eq!(accepted[0].material_version(), 1);
    }

}
