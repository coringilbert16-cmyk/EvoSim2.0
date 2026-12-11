//! Single authoritative biological/environmental state root.
//!
//! The world, organism aggregates and spatial occupancy index live together so
//! a candidate operation can stage cross-owner effects as one VersionedState
//! value. Occupancy is an index derived from the organisms' explicit spatial
//! states and is rebuilt/validated as organisms enter this root.

use std::fmt;

use crate::{
    aggregate_chemistry::{AggregateChemicalOperationKind, AggregateOutputDisposition, VerifiedAggregateChemicalEffect},
    aggregate_feasible_set::{AggregateFeasibleSetError, CorrelatedAggregateOutputLedger, CorrelatedAggregateOutputSet},
    d3::{D3ContractError, D3ProtonCoupledExportContract, D3ProtonElectrochemicalGradientState},
    capability::{CapabilityDefinitionError, D1AcquisitionProposal, PatchBoundExternalFreeSubstrate},
    environment::{EnvironmentError, Patch, PatchCoordinate, PatchMaterialPhase, PatchPhaseVolumes, PhaseMaterialInventoryEntry, SpatialOccupancy, World},
    identity::{CatalogVersionId, MaterialDefinitionId, OrganismId, PatchId, ProfileId, SnapshotId},
    material::{MaterialCatalog, MaterialDefinitionError, MaterialInventoryEntry},
    profile::ProfileCatalog,
    organism::{
        AcquiredMaterialContents, AcquiredMaterialInventory, FunctionalMachineryClass,
        FunctionalMachineryContents, FunctionalRealizerCondition, CytosolStateError,
        InternalResourceType, OrganismProductInventory, OrganismProductInventoryContents,
        OrganismCytosolicSoluteInventory,
        OrganismStateAggregate, OrganismStructureContents, OrganismStructureState,
        ResourcePoolContents, ResourcePoolError,
        StructureComposition, StructureKind, StructureState, StructuralFunction, RegionalMaterialChange,
        StructuralIntegrity, OrganismStateAggregateError,
    },
    quantity::{AmountOfSubstanceMol, EnergyJoule, MaterialQuantity, QuantityError, VolumeCubicMetre},
    resolution::{AdaptiveResolutionPolicy, BoundedComposition, BoundedMixedResolutionPool, BoundedPoolPartitionSide, CoarseningProposal, CompositionEvidence, MassRefinementProposal, MixedResolutionPool},
    transformation::{
        TransformationAccountingLocation, TransformationAtpEffect, TransformationDefinition,
        TransformationProposal, TransformationEvaluationReason, validate_runtime_resource_pool_resolution, validate_runtime_resource_pool_output_resolution, TransformationPhaseVolumeCategory, TransformationPhaseVolumeDirection, TransformationPhaseVolumeDisposition,
    },
    operation_execution::OperationExecution,
    request::OperationRequest,
    transaction::{AggregateChemicalEffectRecord, AggregatePartitionRecord, AtomicCommitError, BoundedPoolTransferRecord, BoundedQuantitySnapshot, CommitScopeDomain, StateChangeDomain, Transaction, VersionedState},
};

mod adaptive_resolution;
mod material_transfer;
mod transformation_effects;
mod versioned_state;

#[derive(Debug, Clone, PartialEq)]
pub struct SimulationRuntimeState {
    world: World,
    organisms: Vec<OrganismStateAggregate>,
    spatial_occupancy: SpatialOccupancy,
    correlated_output_groups: Vec<CorrelatedRuntimeOutputGroup>,
}

#[derive(Debug, Clone, PartialEq)]
struct CorrelatedRuntimeOutput {
    owner_ref: String,
    location: TransformationAccountingLocation,
    material_id: MaterialDefinitionId,
    material_version: u32,
}

#[derive(Debug, Clone, PartialEq)]
struct CorrelatedRuntimeOutputGroup {
    ledger: CorrelatedAggregateOutputLedger,
    outputs: Vec<CorrelatedRuntimeOutput>,
}

/// A resolved, authoritative owner for one transformation accounting port.
/// The reference is borrowed from the candidate runtime so callers cannot
/// accidentally stage against a detached or stale copy of an owner.
#[derive(Debug, Clone, Copy)]
pub enum ResolvedTransformationOwner<'a> {
    EnvironmentalPatch(&'a Patch),
    Organism(&'a OrganismStateAggregate),
    Structure {
        organism: &'a OrganismStateAggregate,
        structure: &'a StructureState,
    },
}

/// All independently declared effects resolved to their definition-owned
/// accounting locations. Port IDs are retained so staging can apply each
/// quantity to the exact declared destination/source.
#[derive(Debug, Clone)]
pub struct ResolvedTransformationEffectOwners<'a> {
    pub inputs: Vec<(String, ResolvedTransformationOwner<'a>)>,
    pub outputs: Vec<(String, ResolvedTransformationOwner<'a>)>,
}

/// Authoritative runtime owners resolved for every material port in a
/// proof-bound aggregate chemical effect. Resolution is read-only; it does
/// not stage inventory changes or authorize the operation definition.
#[derive(Debug, Clone)]
pub struct ResolvedAggregateChemicalEffectOwners<'a> {
    pub inputs: Vec<(String, ResolvedTransformationOwner<'a>)>,
    pub outputs: Vec<(String, ResolvedTransformationOwner<'a>)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregateChemicalEffectResolutionError {
    MissingAccountingLocation,
    Owner(TransformationOwnerResolutionError),
}

impl From<TransformationOwnerResolutionError> for AggregateChemicalEffectResolutionError {
    fn from(error: TransformationOwnerResolutionError) -> Self {
        Self::Owner(error)
    }
}

/// Fail-closed reasons why a proof-bound aggregate chemical effect cannot be
/// staged into an isolated candidate runtime.
#[derive(Debug, Clone, PartialEq)]
pub enum AggregateChemicalEffectStageError {
    UnauthorizedDefinition,
    ProfileCatalogNotRetained,
    ProfileVersionNotPinned,
    MaterialCatalogNotRetained,
    RunProfileMismatch,
    MaterialCatalogVersionMismatch,
    UnsupportedOperationKind,
    UnsupportedSideEffects,
    UnsupportedPartialComposition,
    UnsupportedInputTopology,
    NonPointMaterialQuantity,
    UnsupportedOutputTopology,
    UnsupportedOutputLocation,
    CofactorMaterialNotInCatalog,
    NotExactlyRepresentable,
    OwnerResolution(AggregateChemicalEffectResolutionError),
    Runtime(RuntimeStateError),
}

impl From<AggregateChemicalEffectResolutionError> for AggregateChemicalEffectStageError {
    fn from(error: AggregateChemicalEffectResolutionError) -> Self {
        Self::OwnerResolution(error)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum AggregateChemicalEffectCommitError {
    MissingPhysicalEnergyOwner,
    PhysicalEnergyOwnerMismatch,
    PhysicalEnergyProtonCouplingMismatch,
    PhysicalEnergyAmountMismatch,
    StaleSnapshot,
    Stage(AggregateChemicalEffectStageError),
    Runtime(RuntimeStateError),
    Transaction(crate::transaction::TransactionError),
    Commit(AtomicCommitError),
}


impl From<RuntimeStateError> for AggregateChemicalEffectStageError {
    fn from(error: RuntimeStateError) -> Self { Self::Runtime(error) }
}

impl From<AggregateFeasibleSetError> for AggregateChemicalEffectStageError {
    fn from(error: AggregateFeasibleSetError) -> Self {
        match error {
            AggregateFeasibleSetError::NotExactlyRepresentable =>
                Self::NotExactlyRepresentable,
            _ => Self::NotExactlyRepresentable,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformationEffectResolutionError {
    DefinitionMismatch,
    InputPortNotFound,
    OutputPortNotFound,
    PortEffectMismatch,
    Owner(TransformationOwnerResolutionError),
}

impl From<TransformationOwnerResolutionError> for TransformationEffectResolutionError {
    fn from(error: TransformationOwnerResolutionError) -> Self { Self::Owner(error) }
}

impl fmt::Display for TransformationEffectResolutionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DefinitionMismatch => f.write_str("transformation proposal does not match the supplied definition identity and version"),
            Self::InputPortNotFound => f.write_str("transformation input effect references no declared input port"),
            Self::OutputPortNotFound => f.write_str("transformation output effect references no declared output port"),
            Self::PortEffectMismatch => f.write_str("transformation effect material identity or quantity basis differs from its declared port"),
            Self::Owner(error) => write!(f, "transformation effect owner resolution failed: {error}"),
        }
    }
}

impl std::error::Error for TransformationEffectResolutionError {}

/// A transformation owner reference must resolve unambiguously to the owner
/// class declared by its accounting location.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformationOwnerResolutionError {
    EmptyOwnerReference,
    OwnerNotFound,
    OwnerLocationMismatch,
    AmbiguousStructureOwner,
}

impl fmt::Display for TransformationOwnerResolutionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyOwnerReference => f.write_str("transformation effect owner reference is empty"),
            Self::OwnerNotFound => f.write_str("transformation effect owner does not exist in the candidate runtime"),
            Self::OwnerLocationMismatch => f.write_str("transformation effect owner does not match its declared accounting location"),
            Self::AmbiguousStructureOwner => f.write_str("structure reference resolves to more than one organism owner"),
        }
    }
}

impl std::error::Error for TransformationOwnerResolutionError {}

impl SimulationRuntimeState {
    pub fn new(world: World) -> Self {
        Self {
            world,
            organisms: Vec::new(),
            spatial_occupancy: SpatialOccupancy::new(),
            correlated_output_groups: Vec::new(),
        }
    }

    pub fn world(&self) -> &World { &self.world }
    pub fn organisms(&self) -> &[OrganismStateAggregate] { &self.organisms }
    pub fn spatial_occupancy(&self) -> &SpatialOccupancy { &self.spatial_occupancy }

    /// Add a complete organism aggregate and register its explicit footprint.
    /// The caller normally invokes this on a cloned candidate state which is
    /// later published through the SimulationState transaction coordinator.
    pub fn register_organism(
        &mut self,
        organism: OrganismStateAggregate,
    ) -> Result<(), RuntimeStateError> {
        self.spatial_occupancy.register(
            &self.world,
            organism.organism_id().clone(),
            organism.spatial_state().clone(),
        ).map_err(RuntimeStateError::Environment)?;
        self.organisms.push(organism);
        Ok(())
    }

    /// Resolve the proposal's opaque owner reference against the authoritative
    /// candidate state and enforce the owner class declared by the port. This
    /// is intentionally read-only: effect staging must first resolve every
    /// effect, then build all replacements before mutating the candidate.
    fn owner_reference_exists(&self, owner_ref: &str) -> bool {
        let (owner_id, _) = owner_ref.split_once('/').unwrap_or((owner_ref, ""));
        self.world.patches().iter().any(|patch| patch.id().as_str() == owner_id)
            || self.organisms.iter().any(|organism| {
                organism.organism_id().as_str() == owner_id
                    || matches!(organism.structures().structures(),
                        OrganismStructureContents::Present(structures)
                            if structures.iter().any(|structure| structure.id().as_str() == owner_ref
                                || structure.id().as_str() == owner_id))
            })
    }

    pub fn resolve_transformation_owner<'a>(
        &'a self,
        location: TransformationAccountingLocation,
        owner_ref: &str,
    ) -> Result<ResolvedTransformationOwner<'a>, TransformationOwnerResolutionError> {
        if owner_ref.trim().is_empty() {
            return Err(TransformationOwnerResolutionError::EmptyOwnerReference);
        }

        let (owner_id, sublocation) = owner_ref.split_once('/').unwrap_or((owner_ref, ""));
        match location {
            TransformationAccountingLocation::EnvironmentalMaterial
            | TransformationAccountingLocation::EnvironmentalOutput
            | TransformationAccountingLocation::EnvironmentalMaterialInPhase(_) => {
                if !sublocation.is_empty() {
                    return Err(TransformationOwnerResolutionError::OwnerLocationMismatch);
                }
                let patch = self.world.patches().iter()
                    .find(|patch| patch.id().as_str() == owner_id)
                    .ok_or_else(|| if self.owner_reference_exists(owner_ref) {
                        TransformationOwnerResolutionError::OwnerLocationMismatch
                    } else { TransformationOwnerResolutionError::OwnerNotFound })?;
                Ok(ResolvedTransformationOwner::EnvironmentalPatch(patch))
            }
            TransformationAccountingLocation::OrganismAcquiredMaterial
            | TransformationAccountingLocation::OrganismResourcePool(_)
            | TransformationAccountingLocation::OrganismProductInventory
            | TransformationAccountingLocation::OrganismCytosolicSolutes
            | TransformationAccountingLocation::OrganismAtpReserve => {
                let expected_sublocation = match location {
                    TransformationAccountingLocation::OrganismAcquiredMaterial => "acquired".to_owned(),
                    TransformationAccountingLocation::OrganismResourcePool(resource_type) => format!("R{}", resource_type.ordinal()),
                    TransformationAccountingLocation::OrganismProductInventory => "products".to_owned(),
                    TransformationAccountingLocation::OrganismCytosolicSolutes => "cytosol".to_owned(),
                    TransformationAccountingLocation::OrganismAtpReserve => "atp".to_owned(),
                    _ => unreachable!("matched organism-owned accounting location"),
                };
                if sublocation != expected_sublocation {
                    return Err(TransformationOwnerResolutionError::OwnerLocationMismatch);
                }
                let organism = self.organisms.iter()
                    .find(|organism| organism.organism_id().as_str() == owner_id)
                    .ok_or_else(|| if self.owner_reference_exists(owner_ref) {
                        TransformationOwnerResolutionError::OwnerLocationMismatch
                    } else { TransformationOwnerResolutionError::OwnerNotFound })?;
                Ok(ResolvedTransformationOwner::Organism(organism))
            }
            TransformationAccountingLocation::AssembledStructure => {
                let mut matches = self.organisms.iter().filter_map(|organism| {
                    let OrganismStructureContents::Present(structures) =
                        organism.structures().structures() else { return None; };
                    structures.iter().find(|structure| {
                        if structure.id().as_str() != owner_id { return false; }
                        if sublocation.is_empty() { return true; }
                        structure.surface_regions().is_some_and(|regions|
                            regions.iter().any(|region| region.region_id() == sublocation))
                    }).map(|structure| (organism, structure))
                });
                let (organism, structure) = matches.next()
                    .ok_or_else(|| if self.owner_reference_exists(owner_ref) {
                        TransformationOwnerResolutionError::OwnerLocationMismatch
                    } else { TransformationOwnerResolutionError::OwnerNotFound })?;
                if matches.next().is_some() {
                    return Err(TransformationOwnerResolutionError::AmbiguousStructureOwner);
                }
                Ok(ResolvedTransformationOwner::Structure { organism, structure })
            }
        }
    }

}


/// Whether an organism currently has the exact D1 host as an intact,
/// functional cytoplasmic membrane. This is a runtime prerequisite, not a
/// substitute for the profile-pinned transport evidence evaluator.
fn has_functional_d1_membrane_host(
    organism: &OrganismStateAggregate,
    host_structure_id: &crate::identity::StructureId,
) -> bool {
    match organism.structures().structures() {
        crate::organism::OrganismStructureContents::Present(structures) => structures
            .iter()
            .find(|structure| structure.id() == host_structure_id)
            .is_some_and(|structure| {
                structure.kind() == StructureKind::CytoplasmicMembrane
                    && structure.integrity() == StructuralIntegrity::Intact
                    && structure.function() == StructuralFunction::Functional
            }),
        crate::organism::OrganismStructureContents::Unresolved => false,
    }
}

/// Domain-specific failure while validating and committing one bounded-pool transfer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoundedPoolTransferCommitError {
    Candidate(RuntimeStateError),
    MissingTypedTransferRecord,
    TypedRecordMismatch,
    CommitScopeMismatch,
    StateChangeReferenceMismatch,
    ConservationReferenceMismatch,
    AtomicCommit(AtomicCommitError),
}

/// Failure while validating and publishing a two-destination bounded partition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoundedPoolPartitionCommitError {
    Candidate(RuntimeStateError),
    MissingTypedPartitionRecord,
    TypedRecordMismatch,
    ProfileMismatch,
    DefinitionMismatch,
    ProfileCatalogNotRetained,
    ProfileVersionNotPinned,
    ProfileDefinitionNotRetained,
    TransformationDefinitionNotInRunProfile,
    CommitScopeMismatch,
    StateChangeReferenceMismatch,
    ConservationReferenceMismatch,
    AtomicCommit(AtomicCommitError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransformationCommitError {
    RequestDefinitionMismatch,
    RegionalStructureTransactionRecordMismatch,
    D3ContractNotExecutionReady,
    D3DefinitionMismatch,
    Candidate(RuntimeStateError),
    Commit(AtomicCommitError),
}

impl fmt::Display for TransformationCommitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RequestDefinitionMismatch => f.write_str("operation request, proposal and transformation definition identities do not match"),
            Self::RegionalStructureTransactionRecordMismatch => f.write_str("AUD-089 transaction regional structure effect record does not exactly match the transformation proposal"),
            Self::D3ContractNotExecutionReady => f.write_str("D3 commit requires an execution-ready evidence contract scoped to the transformation profile"),
            Self::D3DefinitionMismatch => f.write_str("D3 commit requires paired profile-pinned lactate/proton transfers to one local aqueous phase and a declared energy/organism commit scope"),
            Self::Candidate(error) => write!(f, "transformation candidate staging failed: {error}"),
            Self::Commit(error) => write!(f, "transformation atomic commit failed: {error}"),
        }
    }
}
impl std::error::Error for TransformationCommitError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum D1ProposalApplicationError {
    StaleSnapshot,
    SourcePatchMismatch,
    MissingProposalAmount,
    UptakeExceedsObservedFreeSubstrate,
    InternalSourceMismatch,
    CapabilityRealizerMismatch,
    CytosolUpdate(CytosolStateError),
    OrganismRevalidation(OrganismStateAggregateError),
    ExternalSource(CapabilityDefinitionError),
    Runtime(RuntimeStateError),
}

impl From<RuntimeStateError> for D1ProposalApplicationError {
    fn from(error: RuntimeStateError) -> Self { Self::Runtime(error) }
}

impl fmt::Display for D1ProposalApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StaleSnapshot => f.write_str("D1 proposal snapshot does not match the current authoritative state"),
            Self::SourcePatchMismatch => f.write_str("D1 proposal source patch does not match the requested patch coordinate"),
            Self::MissingProposalAmount => f.write_str("D1 proposal does not carry a resolved uptake amount"),
            Self::UptakeExceedsObservedFreeSubstrate => f.write_str("D1 uptake amount exceeds the observed external free-substrate amount"),
            Self::InternalSourceMismatch => f.write_str("D1 internal source no longer matches the organism-owned cytosol state"),
            Self::CapabilityRealizerMismatch => f.write_str("D1 proposal capability is not realized by the organism's current functional machinery"),
            Self::CytosolUpdate(error) => write!(f, "D1 cytosolic free-substrate update failed: {error}"),
            Self::OrganismRevalidation(error) => write!(f, "D1 organism aggregate revalidation failed: {error}"),
            Self::ExternalSource(error) => write!(f, "D1 external source evidence failed revalidation: {error}"),
            Self::Runtime(error) => write!(f, "D1 candidate staging failed: {error}"),
        }
    }
}
impl std::error::Error for D1ProposalApplicationError {}

#[derive(Debug, Clone, PartialEq)]
pub struct MaterialConversionReceipt {
    organism_id: OrganismId,
    input_material_id: MaterialDefinitionId,
    input_material_version: u32,
    input_quantity: AmountOfSubstanceMol,
    input_quantity_before: MaterialQuantity,
    input_quantity_after: AmountOfSubstanceMol,
    output_material_id: MaterialDefinitionId,
    output_material_version: u32,
    output_quantity: AmountOfSubstanceMol,
    output_quantity_before: Option<MaterialQuantity>,
    output_quantity_after: MaterialQuantity,
    atp_reserve_before: AmountOfSubstanceMol,
    atp_reserve_after: AmountOfSubstanceMol,
}

impl MaterialConversionReceipt {
    pub fn organism_id(&self) -> &OrganismId { &self.organism_id }
    pub fn input_material_id(&self) -> &MaterialDefinitionId { &self.input_material_id }
    pub const fn input_material_version(&self) -> u32 { self.input_material_version }
    pub const fn input_quantity(&self) -> AmountOfSubstanceMol { self.input_quantity }
    pub const fn input_quantity_before(&self) -> MaterialQuantity { self.input_quantity_before }
    pub const fn input_quantity_after(&self) -> AmountOfSubstanceMol { self.input_quantity_after }
    pub fn output_material_id(&self) -> &MaterialDefinitionId { &self.output_material_id }
    pub const fn output_material_version(&self) -> u32 { self.output_material_version }
    pub const fn output_quantity(&self) -> AmountOfSubstanceMol { self.output_quantity }
    pub const fn output_quantity_before(&self) -> Option<MaterialQuantity> { self.output_quantity_before }
    pub const fn output_quantity_after(&self) -> MaterialQuantity { self.output_quantity_after }
    pub const fn atp_reserve_before(&self) -> AmountOfSubstanceMol { self.atp_reserve_before }
    pub const fn atp_reserve_after(&self) -> AmountOfSubstanceMol { self.atp_reserve_after }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaterialTransferReceipt {
    source_patch_id: PatchId,
    organism_id: OrganismId,
    material_id: MaterialDefinitionId,
    material_version: u32,
    quantity: MaterialQuantity,
    source_quantity_before: MaterialQuantity,
    source_quantity_after: Option<MaterialQuantity>,
    destination_quantity_before: Option<MaterialQuantity>,
    destination_quantity_after: MaterialQuantity,
    atp_reserve_before: crate::quantity::AmountOfSubstanceMol,
    atp_reserve_after: crate::quantity::AmountOfSubstanceMol,
}

impl MaterialTransferReceipt {
    pub fn source_patch_id(&self) -> &PatchId { &self.source_patch_id }
    pub fn organism_id(&self) -> &OrganismId { &self.organism_id }
    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn quantity(&self) -> MaterialQuantity { self.quantity }
    pub const fn source_quantity_before(&self) -> MaterialQuantity { self.source_quantity_before }
    pub const fn source_quantity_after(&self) -> Option<MaterialQuantity> { self.source_quantity_after }
    pub const fn destination_quantity_before(&self) -> Option<MaterialQuantity> { self.destination_quantity_before }
    pub const fn destination_quantity_after(&self) -> MaterialQuantity { self.destination_quantity_after }
    pub const fn atp_reserve_before(&self) -> crate::quantity::AmountOfSubstanceMol { self.atp_reserve_before }
    pub const fn atp_reserve_after(&self) -> crate::quantity::AmountOfSubstanceMol { self.atp_reserve_after }
}

fn adjust_material_inventory(
    entries: &mut Vec<MaterialInventoryEntry>,
    material_id: &MaterialDefinitionId,
    material_version: u32,
    quantity: MaterialQuantity,
    credit: bool,
) -> Result<(), RuntimeStateError> {
    if let Some(index) = entries.iter().position(|entry| entry.material_id() == material_id) {
        if entries[index].material_version() != material_version {
            return Err(RuntimeStateError::MaterialVersionMismatch);
        }
        let updated = if credit {
            entries[index].quantity().checked_add(quantity)?
        } else {
            entries[index].quantity().checked_sub(quantity)?
        };
        if updated.is_zero() {
            entries.remove(index);
        } else {
            entries[index] = MaterialInventoryEntry::new(
                material_id.clone(), material_version, updated,
            )?;
        }
    } else if credit {
        entries.push(MaterialInventoryEntry::new(
            material_id.clone(), material_version, quantity,
        )?);
    } else {
        return Err(RuntimeStateError::SourceMaterialNotFound);
    }
    Ok(())
}


#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeStateError {
    StaleSnapshot,
    Environment(EnvironmentError),
    OrganismNotFound,
    SourceMaterialNotFound,
    MaterialVersionMismatch,
    UnresolvedR6,
    NonPositiveTransfer,
    D1RequiresMolarAmount,
    ConversionRequiresMolarAmount,
    CytosolUnavailable,
    Cytosol(CytosolStateError),
    ProductInventoryUnresolved,
    ProductInventoryCapacityUnresolved,
    ProductInventoryCapacityMaterialMismatch,
    ProductInventoryCapacityExceeded,
    InsufficientAtp,
    D3GradientReserveMissing,
    D3GradientReserve(D3ContractError),
    PhasePartitionUnresolved,
    AqueousSourceUnavailable,
    SourceNotAqueous,
    OrganismDoesNotOccupySourcePatch,
    Quantity(QuantityError),
    MaterialDefinition(MaterialDefinitionError),
    ResourcePool(ResourcePoolError),
    OrganismState(OrganismStateAggregateError),
    TransformationEffectResolution(TransformationEffectResolutionError),
    TransformationResolutionRequirement(TransformationEvaluationReason),
    InvalidOwnerReference,
    InvalidAtpOwner,
    AtpOwnerRequired,
    OwnerInventoryUnresolved,
    EnvironmentalPhaseAllocationAmbiguous,
    EnvironmentalPhaseAllocationUnresolved,
    EnvironmentalOutputPhaseUnresolved,
    PhaseVolumeLedgerUnresolved,
    PhaseVolumeEffectUnresolved,
    PhaseVolumeUnderflow,
    AmbiguousStructureOwner,
    EmptyStructureComposition,
    AdaptivePoolNotPresent,
    MixedPoolNotPresent,
    IdentifiedPoolNotPresent,
    AdaptivePoolRequiresRefinement,
    AdaptiveRefinementRequiresCompleteComposition,
    AdaptiveRefinement(String),
    CorrelatedOutputRequiresLedger,
    CorrelatedOutputGroupNotFound,
    CorrelatedOutputIndexNotFound,
    CorrelatedOutputQuantityInvalid,
    RegionalStructureEffectPortMismatch,
    DuplicateRegionalStructureEffect,
}

impl From<EnvironmentError> for RuntimeStateError {
    fn from(error: EnvironmentError) -> Self { Self::Environment(error) }
}
impl From<QuantityError> for RuntimeStateError {
    fn from(error: QuantityError) -> Self { Self::Quantity(error) }
}
impl From<MaterialDefinitionError> for RuntimeStateError {
    fn from(error: MaterialDefinitionError) -> Self { Self::MaterialDefinition(error) }
}
impl From<ResourcePoolError> for RuntimeStateError {
    fn from(error: ResourcePoolError) -> Self { Self::ResourcePool(error) }
}
impl From<OrganismStateAggregateError> for RuntimeStateError {
    fn from(error: OrganismStateAggregateError) -> Self { Self::OrganismState(error) }
}

impl fmt::Display for RuntimeStateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StaleSnapshot => f.write_str("transformation candidate snapshot does not match the authoritative runtime revision"),
            Self::Environment(error) => write!(f, "runtime environment validation failed: {error}"),
            Self::OrganismNotFound => f.write_str("transfer destination organism is not present in runtime state"),
            Self::SourceMaterialNotFound => f.write_str("source patch does not contain the requested material"),
            Self::MaterialVersionMismatch => f.write_str("source and destination material definition versions must match exactly"),
            Self::UnresolvedR6 => f.write_str("R6 contents are unresolved; transfer cannot safely credit them"),
            Self::NonPositiveTransfer => f.write_str("material transfer quantity must be positive"),
            Self::D1RequiresMolarAmount => f.write_str("D1 glucose acquisition requires an explicitly molar quantity basis"),
            Self::ConversionRequiresMolarAmount => f.write_str("R6-to-product conversion requires molar source and destination quantities"),
            Self::CytosolUnavailable => f.write_str("R6-to-product conversion requires authoritative cytosolic free-substrate state"),
            Self::Cytosol(error) => write!(f, "cytosolic substrate consumption failed: {error}"),
            Self::ProductInventoryUnresolved => f.write_str("organism product inventory is unresolved"),
            Self::ProductInventoryCapacityUnresolved => f.write_str("the exact product material has no execution-ready capacity limit"),
            Self::ProductInventoryCapacityMaterialMismatch => f.write_str("product capacity limit is pinned to a different material version"),
            Self::ProductInventoryCapacityExceeded => f.write_str("proposed product accumulation exceeds the explicit organism product capacity"),
            Self::InsufficientAtp => f.write_str("organism ATP reserve cannot fund the configured transformation debit"),
            Self::D3GradientReserveMissing => f.write_str("D3 requires an explicitly initialized organism-owned electrochemical-gradient energy reserve"),
            Self::D3GradientReserve(error) => write!(f, "D3 gradient-energy reserve validation failed: {error}"),
            Self::PhasePartitionUnresolved => f.write_str("D1 acquisition requires a complete, reconciled patch phase partition"),
            Self::AqueousSourceUnavailable => f.write_str("the exact material version has no phase allocation in the source patch"),
            Self::SourceNotAqueous => f.write_str("D1 acquisition can debit only an explicitly aqueous material allocation"),
            Self::OrganismDoesNotOccupySourcePatch => f.write_str("organism footprint does not include the source patch"),
            Self::Quantity(error) => write!(f, "material transfer quantity validation failed: {error}"),
            Self::MaterialDefinition(error) => write!(f, "material inventory entry validation failed: {error}"),
            Self::ResourcePool(error) => write!(f, "organism resource pool validation failed: {error}"),
            Self::OrganismState(error) => write!(f, "organism aggregate validation failed: {error}"),
            Self::TransformationEffectResolution(error) => write!(f, "transformation effect owner resolution failed: {error}"),
            Self::TransformationResolutionRequirement(reason) => write!(f, "transformation input resolution requirement not met: {reason:?}"),
            Self::InvalidOwnerReference => f.write_str("transformation effect owner reference is not canonical for its declared location"),
            Self::InvalidAtpOwner => f.write_str("ATP owner reference must use the canonical organism:<id>/atp path"),
            Self::AtpOwnerRequired => f.write_str("a non-neutral ATP effect requires an explicit organism ATP owner reference"),
            Self::OwnerInventoryUnresolved => f.write_str("the selected material owner inventory is unresolved"),
            Self::EnvironmentalPhaseAllocationAmbiguous => f.write_str("environmental material effect cannot select one explicit phase allocation for this material"),
            Self::EnvironmentalPhaseAllocationUnresolved => f.write_str("phase-qualified environmental effect requires a complete reconciled patch phase partition"),
            Self::EnvironmentalOutputPhaseUnresolved => f.write_str("environmental output cannot be assigned to a phase because no phase destination is declared"),
            Self::PhaseVolumeLedgerUnresolved => f.write_str("a supported phase-volume effect requires an explicitly resolved patch phase-volume ledger and category"),
            Self::PhaseVolumeEffectUnresolved => f.write_str("an unresolved required phase-volume effect blocks quantitative occupancy evaluation"),
            Self::PhaseVolumeUnderflow => f.write_str("phase-volume effect would make a represented occupancy category negative"),
            Self::AmbiguousStructureOwner => f.write_str("structure effect resolves to more than one organism owner"),
            Self::EmptyStructureComposition => f.write_str("a structure composition cannot become empty without an explicit absent-composition state"),
            Self::AdaptivePoolNotPresent => f.write_str("the selected R-pool does not contain an adaptive aggregate pool"),
            Self::MixedPoolNotPresent => f.write_str("the selected R-pool does not contain a mixed-resolution pool"),
            Self::IdentifiedPoolNotPresent => f.write_str("the selected R-pool does not contain a detailed identified inventory"),
            Self::AdaptivePoolRequiresRefinement => f.write_str("the selected R-pool is represented adaptively and must be refined before material-specific effects"),
            Self::AdaptiveRefinementRequiresCompleteComposition => f.write_str("runtime replacement requires complete composition; a partial aggregate must retain its unresolved remainder"),
            Self::AdaptiveRefinement(error) => write!(f, "adaptive resource-pool refinement failed: {error}"),
            Self::CorrelatedOutputRequiresLedger => f.write_str("correlated output inventory must be withdrawn through its shared output ledger"),
            Self::CorrelatedOutputGroupNotFound => f.write_str("correlated output group does not exist in runtime state"),
            Self::CorrelatedOutputIndexNotFound => f.write_str("correlated output index does not exist in its shared group"),
            Self::CorrelatedOutputQuantityInvalid => f.write_str("correlated output withdrawal must be a positive finite mass quantity"),
            Self::RegionalStructureEffectPortMismatch => f.write_str("regional structure effect must match one exact assembled-structure material port effect"),
            Self::DuplicateRegionalStructureEffect => f.write_str("a proposal cannot apply multiple condition transitions to the same structure region"),
        }
    }
}
impl std::error::Error for RuntimeStateError {}


#[cfg(test)]
#[path = "runtime_tests.rs"]
pub(crate) mod tests;
