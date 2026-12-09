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
        StructureComposition, StructureKind, StructureState, StructuralFunction,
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
    transaction::{AggregatePartitionRecord, AtomicCommitError, BoundedPoolTransferRecord, BoundedQuantitySnapshot, CommitScopeDomain, StateChangeDomain, Transaction, VersionedState},
};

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
    NotExactlyRepresentable,
    OwnerResolution(AggregateChemicalEffectResolutionError),
    Runtime(RuntimeStateError),
}

impl From<AggregateChemicalEffectResolutionError> for AggregateChemicalEffectStageError {
    fn from(error: AggregateChemicalEffectResolutionError) -> Self {
        Self::OwnerResolution(error)
    }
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
            | TransformationAccountingLocation::OrganismCytosolicSolutes => {
                let expected_sublocation = match location {
                    TransformationAccountingLocation::OrganismAcquiredMaterial => "acquired".to_owned(),
                    TransformationAccountingLocation::OrganismResourcePool(resource_type) => format!("R{}", resource_type.ordinal()),
                    TransformationAccountingLocation::OrganismProductInventory => "products".to_owned(),
                    TransformationAccountingLocation::OrganismCytosolicSolutes => "cytosol".to_owned(),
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
                    structures.iter().find(|structure| structure.id().as_str() == owner_ref
                        || (sublocation.is_empty() && structure.id().as_str() == owner_id))
                        .map(|structure| (organism, structure))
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

    /// Stage a proof-bound aggregate chemical conversion into an isolated
    /// candidate runtime. This first executable slice is deliberately narrow:
    /// exact profile/definition and material-catalog versions, point-valued
    /// mass allocations, neutral energy, no cofactor or phase-volume effects,
    /// and one organism R-pool destination. Multiple sibling products can be
    /// materialized together; the transaction retains their shared proof and
    /// source-to-output mapping. Non-point output sets still fail closed.
    pub fn stage_verified_aggregate_chemical_effect(
        &mut self,
        effect: &VerifiedAggregateChemicalEffect,
        profile_catalog: &ProfileCatalog,
        profile_version: u32,
        material_catalog: &MaterialCatalog,
    ) -> Result<(), AggregateChemicalEffectStageError> {
        let proposal = effect.proposal();
        let definition = proposal.definition();

        let authorized = profile_catalog.resolve_aggregate_chemical_effect(
            definition.profile_id(),
            profile_version,
            definition.definition_id(),
            definition.definition_version(),
        ).is_some_and(|registered| registered == definition);
        if !authorized {
            return Err(AggregateChemicalEffectStageError::UnauthorizedDefinition);
        }
        if material_catalog.version_id() != effect.proof().catalog_version() {
            return Err(AggregateChemicalEffectStageError::MaterialCatalogVersionMismatch);
        }
        if definition.operation_kind() != AggregateChemicalOperationKind::ChemicalConversion {
            return Err(AggregateChemicalEffectStageError::UnsupportedOperationKind);
        }
        if proposal.energy().consumed_joules().value() != 0.0
            || proposal.energy().produced_joules().value() != 0.0
            || !proposal.cofactors().is_empty()
            || !proposal.phase_volume_effects().is_empty()
        {
            return Err(AggregateChemicalEffectStageError::UnsupportedSideEffects);
        }

        self.resolve_aggregate_chemical_effect_owners(effect)?;
        if effect.proof().source_composition().characterization()
            != crate::material::CompositionCharacterization::Complete
        {
            return Err(AggregateChemicalEffectStageError::UnsupportedPartialComposition);
        }
        let first_input = proposal.inputs().first()
            .ok_or(AggregateChemicalEffectStageError::UnsupportedInputTopology)?;
        if proposal.inputs().iter().any(|input| {
            input.owner_ref() != first_input.owner_ref()
                || input.accounting_location() != first_input.accounting_location()
        }) {
            return Err(AggregateChemicalEffectStageError::UnsupportedInputTopology);
        }
        let source_total = effect.proof().source_total();
        if source_total.minimum() != source_total.maximum()
            || source_total.minimum().basis() != crate::quantity::MaterialQuantityBasis::Mass
            || effect.proof().source_composition().constituents().iter().any(|constituent| {
                constituent.fraction().minimum() != constituent.fraction().maximum()
            })
        {
            return Err(AggregateChemicalEffectStageError::NonPointMaterialQuantity);
        }

        // With point-valued source total and composition, compute every
        // sibling product from the common source allocation and its yield.
        // Do not use independent marginal maxima as actual output amounts.
        let mut output_edges: Vec<(MaterialDefinitionId, u32, crate::aggregate_chemistry::AggregateOutputDisposition, MaterialQuantity)> = Vec::new();
        for rule in effect.proof().transformations() {
            let source = effect.proof().source_composition().constituents().iter()
                .find(|constituent| {
                    constituent.material_id() == rule.source().material_id()
                        && constituent.material_version() == rule.source().material_version()
                }).ok_or(AggregateChemicalEffectStageError::NotExactlyRepresentable)?;
            let source_quantity = source_total.minimum().checked_scale_fraction(source.fraction().minimum())
                .map_err(|_| AggregateChemicalEffectStageError::NotExactlyRepresentable)?;
            for output in rule.outputs() {
                let quantity = source_quantity.checked_scale_fraction(output.mass_yield_per_unit_source())
                    .map_err(|_| AggregateChemicalEffectStageError::NotExactlyRepresentable)?;
                if let Some(existing) = output_edges.iter_mut().find(|(id, version, disposition, _)| {
                    id == output.material().material_id()
                        && *version == output.material().material_version()
                        && *disposition == output.disposition()
                }) {
                    existing.3 = existing.3.checked_add(quantity)
                        .map_err(|_| AggregateChemicalEffectStageError::NotExactlyRepresentable)?;
                } else {
                    output_edges.push((
                        output.material().material_id().clone(),
                        output.material().material_version(),
                        output.disposition(),
                        quantity,
                    ));
                }
            }
        }
        if output_edges.len() != effect.proof().output_bounds().len() {
            return Err(AggregateChemicalEffectStageError::NotExactlyRepresentable);
        }
        for bound in effect.proof().output_bounds() {
            let actual = output_edges.iter().find(|(id, version, disposition, _)| {
                id == bound.material().material_id()
                    && *version == bound.material().material_version()
                    && *disposition == bound.disposition()
            }).map(|entry| entry.3)
                .ok_or(AggregateChemicalEffectStageError::NotExactlyRepresentable)?;
            let (actual, minimum, maximum) = match (
                actual,
                bound.quantity().minimum(),
                bound.quantity().maximum(),
            ) {
                (MaterialQuantity::Mass(actual), MaterialQuantity::Mass(minimum), MaterialQuantity::Mass(maximum)) =>
                    (actual.value(), minimum.value(), maximum.value()),
                _ => return Err(AggregateChemicalEffectStageError::NotExactlyRepresentable),
            };
            if actual < minimum - 1.0e-9 || actual > maximum + 1.0e-9 {
                return Err(AggregateChemicalEffectStageError::NotExactlyRepresentable);
            }
        }
        if proposal.outputs().len() != output_edges.len() {
            return Err(AggregateChemicalEffectStageError::UnsupportedOutputTopology);
        }
        for (index, output) in proposal.outputs().iter().enumerate() {
            let location = output.accounting_location()
                .ok_or(AggregateChemicalEffectStageError::UnsupportedOutputLocation)?;
            if !matches!(location, TransformationAccountingLocation::OrganismResourcePool(_))
                || !matches!(
                    output.disposition(),
                    AggregateOutputDisposition::Product
                        | AggregateOutputDisposition::Intermediate
                        | AggregateOutputDisposition::Coproduct
                )
            {
                return Err(AggregateChemicalEffectStageError::UnsupportedOutputTopology);
            }
            if proposal.outputs()[..index].iter().any(|prior| {
                prior.material().material_id() == output.material().material_id()
                    && prior.material().material_version() == output.material().material_version()
                    && prior.disposition() == output.disposition()
            }) {
                // The proof exposes one aggregate bound per material/disposition.
                // Splitting that bound across owners requires an explicit joint
                // allocation and is not inferred from marginal intervals.
                return Err(AggregateChemicalEffectStageError::UnsupportedOutputTopology);
            }
        }

        let mut candidate = self.clone();
        for input in proposal.inputs() {
            let location = input.accounting_location()
                .ok_or(AggregateChemicalEffectStageError::UnsupportedOutputLocation)?;
            let source_constituent = effect.proof().source_composition().constituents()
                .iter().find(|constituent| {
                    constituent.material_id() == input.material().material_id()
                        && constituent.material_version() == input.material().material_version()
                }).ok_or(AggregateChemicalEffectStageError::NotExactlyRepresentable)?;
            let fraction = source_constituent.fraction().minimum();
            let exact_input_quantity = source_total.checked_scale_fraction_interval(
                fraction, fraction,
            ).map_err(RuntimeStateError::from)?;
            candidate.apply_transformation_material_effect(
                location,
                input.owner_ref(),
                input.material().material_id(),
                input.material().material_version(),
                exact_input_quantity.minimum(),
                false,
            )?;
        }

        // Publish each identified sibling output to its own declared R-pool
        // owner. Every credit is applied to the same isolated candidate, so a
        // failure at any destination discards all prior debits and credits.
        for output in proposal.outputs() {
            let location = output.accounting_location()
                .ok_or(AggregateChemicalEffectStageError::UnsupportedOutputLocation)?;
            let actual = output_edges.iter().find(|(id, version, disposition, _)| {
                id == output.material().material_id()
                    && *version == output.material().material_version()
                    && *disposition == output.disposition()
            }).map(|edge| edge.3)
                .ok_or(AggregateChemicalEffectStageError::NotExactlyRepresentable)?;
            candidate.apply_transformation_material_effect(
                location,
                output.owner_ref(),
                output.material().material_id(),
                output.material().material_version(),
                actual,
                true,
            )?;
        }

        let shared_outputs = CorrelatedAggregateOutputSet::from_verified_proof(
            effect.proof().clone(),
        ).map_err(AggregateChemicalEffectStageError::from)?;
        let mut realized_mass_kg = Vec::with_capacity(shared_outputs.output_count());
        let mut runtime_outputs = Vec::with_capacity(shared_outputs.output_count());
        for projection in shared_outputs.outputs() {
            let actual = output_edges.iter().find(|(id, version, disposition, _)| {
                id == projection.material().material_id()
                    && *version == projection.material().material_version()
                    && *disposition == projection.disposition()
            }).map(|edge| edge.3)
                .ok_or(AggregateChemicalEffectStageError::NotExactlyRepresentable)?;
            let kg = match actual {
                MaterialQuantity::Mass(value) => value.value(),
                _ => return Err(AggregateChemicalEffectStageError::NotExactlyRepresentable),
            };
            let proposal_output = proposal.outputs().iter().find(|output| {
                output.material() == projection.material()
                    && output.disposition() == projection.disposition()
            }).ok_or(AggregateChemicalEffectStageError::NotExactlyRepresentable)?;
            let location = proposal_output.accounting_location()
                .ok_or(AggregateChemicalEffectStageError::UnsupportedOutputLocation)?;
            runtime_outputs.push(CorrelatedRuntimeOutput {
                owner_ref: proposal_output.owner_ref().to_owned(),
                location,
                material_id: projection.material().material_id().clone(),
                material_version: projection.material().material_version(),
            });
            realized_mass_kg.push(kg);
        }
        let ledger = CorrelatedAggregateOutputLedger::from_realized_outputs(
            shared_outputs, realized_mass_kg,
        ).map_err(AggregateChemicalEffectStageError::from)?;
        candidate.correlated_output_groups.push(CorrelatedRuntimeOutputGroup {
            ledger,
            outputs: runtime_outputs,
        });

        *self = candidate;
        Ok(())
    }

    /// Atomically withdraw from one realized sibling output. Ordinary
    /// material-effect debits are blocked for registered correlated outputs;
    /// this path updates the shared ledger and the exact owner inventory on
    /// one cloned runtime, publishing neither change unless both succeed.
    pub fn stage_correlated_output_withdrawal(
        &mut self,
        group_index: usize,
        output_index: usize,
        mass_kg: f64,
    ) -> Result<(), RuntimeStateError> {
        if !mass_kg.is_finite() || mass_kg <= 0.0 {
            return Err(RuntimeStateError::CorrelatedOutputQuantityInvalid);
        }
        let group = self.correlated_output_groups.get(group_index)
            .ok_or(RuntimeStateError::CorrelatedOutputGroupNotFound)?;
        let output = group.outputs.get(output_index)
            .ok_or(RuntimeStateError::CorrelatedOutputIndexNotFound)?;
        let mut delta = vec![0.0; group.outputs.len()];
        delta[output_index] = mass_kg;
        let ledger = group.ledger.stage_joint_withdrawal(&delta)
            .map_err(|_| RuntimeStateError::CorrelatedOutputQuantityInvalid)?;

        let mut candidate = self.clone();
        let quantity = MaterialQuantity::Mass(crate::quantity::MassKg::new(mass_kg)?);
        candidate.apply_transformation_material_effect_inner(
            output.location,
            &output.owner_ref,
            &output.material_id,
            output.material_version,
            quantity,
            false,
            Some(group_index),
        )?;
        candidate.correlated_output_groups[group_index].ledger = ledger;
        *self = candidate;
        Ok(())
    }

    pub fn correlated_output_group_count(&self) -> usize {
        self.correlated_output_groups.len()
    }

    pub fn correlated_output_remaining_mass_kg(
        &self,
        group_index: usize,
        output_index: usize,
    ) -> Result<f64, RuntimeStateError> {
        let group = self.correlated_output_groups.get(group_index)
            .ok_or(RuntimeStateError::CorrelatedOutputGroupNotFound)?;
        group.ledger.remaining_mass_kg().get(output_index).copied()
            .ok_or(RuntimeStateError::CorrelatedOutputIndexNotFound)
    }

    /// Resolve every proof-bound aggregate material port to its declared
    /// owner class in this exact candidate runtime. This is deliberately
    /// read-only: inventory validation and staging remain separate steps.
    pub fn resolve_aggregate_chemical_effect_owners<'a>(
        &'a self,
        effect: &VerifiedAggregateChemicalEffect,
    ) -> Result<ResolvedAggregateChemicalEffectOwners<'a>, AggregateChemicalEffectResolutionError> {
        let proposal = effect.proposal();
        let mut inputs = Vec::with_capacity(proposal.inputs().len());
        for input in proposal.inputs() {
            let location = input.accounting_location()
                .ok_or(AggregateChemicalEffectResolutionError::MissingAccountingLocation)?;
            let owner = self.resolve_transformation_owner(location, input.owner_ref())?;
            inputs.push((input.port_id().to_owned(), owner));
        }

        let mut outputs = Vec::with_capacity(proposal.outputs().len());
        for output in proposal.outputs() {
            let location = output.accounting_location()
                .ok_or(AggregateChemicalEffectResolutionError::MissingAccountingLocation)?;
            let owner = self.resolve_transformation_owner(location, output.owner_ref())?;
            outputs.push((output.port_id().to_owned(), owner));
        }

        Ok(ResolvedAggregateChemicalEffectOwners { inputs, outputs })
    }

    /// Resolve every independent proposal effect through its matching
    /// definition port. This joins the proposal's opaque owner reference to
    /// the definition's typed accounting location before any state is staged.
    pub fn resolve_transformation_effect_owners<'a>(
        &'a self,
        definition: &TransformationDefinition,
        proposal: &TransformationProposal,
    ) -> Result<ResolvedTransformationEffectOwners<'a>, TransformationEffectResolutionError> {
        if definition.id() != proposal.definition_id()
            || definition.version() != proposal.definition_version()
        {
            return Err(TransformationEffectResolutionError::DefinitionMismatch);
        }

        let mut inputs = Vec::with_capacity(proposal.input_effects().len());
        for effect in proposal.input_effects() {
            let port = definition.inputs().iter()
                .find(|port| port.id() == effect.port_id())
                .ok_or(TransformationEffectResolutionError::InputPortNotFound)?;
            if port.material() != effect.material()
                || port.quantity_basis() != effect.quantity().basis()
            {
                return Err(TransformationEffectResolutionError::PortEffectMismatch);
            }
            let owner = self.resolve_transformation_owner(port.location(), effect.owner_ref())?;
            inputs.push((effect.port_id().to_owned(), owner));
        }

        let mut outputs = Vec::with_capacity(proposal.output_effects().len());
        for effect in proposal.output_effects() {
            let port = definition.outputs().iter()
                .find(|port| port.id() == effect.port_id())
                .ok_or(TransformationEffectResolutionError::OutputPortNotFound)?;
            if port.material() != effect.material()
                || port.quantity_basis() != effect.quantity().basis()
            {
                return Err(TransformationEffectResolutionError::PortEffectMismatch);
            }
            let owner = self.resolve_transformation_owner(port.location(), effect.owner_ref())?;
            outputs.push((effect.port_id().to_owned(), owner));
        }

        Ok(ResolvedTransformationEffectOwners { inputs, outputs })
    }

    /// Apply every independent material effect and the explicitly owned ATP
    /// delta to an isolated clone. The receiver is replaced only after all
    /// owners have been rebuilt and all aggregate invariants have passed.
    ///
    /// ATP ownership is explicit (organism:<id>/atp); it is never guessed from
    /// whichever material effect happens to be first.
    pub fn stage_transformation_effects(
        &mut self,
        definition: &TransformationDefinition,
        proposal: &TransformationProposal,
        atp_owner_ref: Option<&str>,
    ) -> Result<(), RuntimeStateError> {
        self.resolve_transformation_effect_owners(definition, proposal)
            .map_err(RuntimeStateError::TransformationEffectResolution)?;
        self.validate_transformation_input_resolution(definition, proposal)?;
        self.validate_transformation_output_resolution(definition, proposal)?;

        let mut staged = self.clone();
        for effect in proposal.input_effects() {
            let port = definition.inputs().iter()
                .find(|port| port.id() == effect.port_id())
                .ok_or(RuntimeStateError::TransformationEffectResolution(
                    TransformationEffectResolutionError::InputPortNotFound,
                ))?;
            if matches!(
                port.disposition(),
                crate::transformation::TransformationInputDisposition::Consumed
                    | crate::transformation::TransformationInputDisposition::Transferred
            ) {
                staged.apply_transformation_material_effect(
                    port.location(), effect.owner_ref(), effect.material().material_id(),
                    effect.material().material_version(), effect.quantity(), false,
                )?;
            }
        }

        for effect in proposal.output_effects() {
            let port = definition.outputs().iter()
                .find(|port| port.id() == effect.port_id())
                .ok_or(RuntimeStateError::TransformationEffectResolution(
                    TransformationEffectResolutionError::OutputPortNotFound,
                ))?;
            staged.apply_transformation_material_effect(
                port.location(), effect.owner_ref(), effect.material().material_id(),
                effect.material().material_version(), effect.quantity(), true,
            )?;
        }

        staged.stage_transformation_phase_volume_effects(proposal.phase_volume_effects())?;

        let atp_effect = proposal.atp_effect();
        if !atp_effect.is_neutral() {
            let owner_ref = atp_owner_ref.ok_or(RuntimeStateError::AtpOwnerRequired)?;
            staged.apply_transformation_atp_effect(owner_ref, atp_effect)?;
        }

        *self = staged;
        Ok(())
    }

    fn validate_transformation_input_resolution(
        &self,
        definition: &TransformationDefinition,
        proposal: &TransformationProposal,
    ) -> Result<(), RuntimeStateError> {
        for effect in proposal.input_effects() {
            let port = definition.inputs().iter().find(|port| port.id() == effect.port_id())
                .ok_or(RuntimeStateError::TransformationEffectResolution(
                    TransformationEffectResolutionError::InputPortNotFound,
                ))?;
            self.validate_one_input_resolution(port, effect.owner_ref(), effect.material())?;
        }
        for transfer in proposal.material_transfers() {
            let port = definition.inputs().iter().find(|port| port.id() == transfer.input_port_id())
                .ok_or(RuntimeStateError::TransformationEffectResolution(
                    TransformationEffectResolutionError::InputPortNotFound,
                ))?;
            self.validate_one_input_resolution(port, transfer.source_owner_ref(), transfer.input_material())?;
        }
        Ok(())
    }

    fn validate_transformation_output_resolution(
        &self,
        definition: &TransformationDefinition,
        proposal: &TransformationProposal,
    ) -> Result<(), RuntimeStateError> {
        for effect in proposal.output_effects() {
            let port = definition.outputs().iter().find(|port| port.id() == effect.port_id())
                .ok_or(RuntimeStateError::TransformationEffectResolution(
                    TransformationEffectResolutionError::OutputPortNotFound,
                ))?;
            self.validate_one_output_resolution(port, effect.owner_ref())?;
        }
        for transfer in proposal.material_transfers() {
            let port = definition.outputs().iter().find(|port| port.id() == transfer.output_port_id())
                .ok_or(RuntimeStateError::TransformationEffectResolution(
                    TransformationEffectResolutionError::OutputPortNotFound,
                ))?;
            self.validate_one_output_resolution(port, transfer.destination_owner_ref())?;
        }
        Ok(())
    }

    fn validate_one_output_resolution(
        &self,
        port: &crate::transformation::TransformationOutputPort,
        owner_ref: &str,
    ) -> Result<(), RuntimeStateError> {
        let crate::transformation::TransformationAccountingLocation::OrganismResourcePool(resource_type) = port.location() else {
            return Ok(());
        };
        let (organism_id, _) = owner_ref.split_once('/').unwrap_or((owner_ref, ""));
        let organism = self.organisms.iter()
            .find(|organism| organism.organism_id().as_str() == organism_id)
            .ok_or(RuntimeStateError::TransformationResolutionRequirement(
                TransformationEvaluationReason::OrganismStateNotRetained,
            ))?;
        validate_runtime_resource_pool_output_resolution(
            organism.materials().resources().pool(resource_type).contents(),
            port.resolution_requirement(),
        ).map_err(RuntimeStateError::TransformationResolutionRequirement)
    }

    fn validate_one_input_resolution(
        &self,
        port: &crate::transformation::TransformationInputPort,
        owner_ref: &str,
        material: &crate::organism::MaterialDefinitionReference,
    ) -> Result<(), RuntimeStateError> {
        let crate::transformation::TransformationAccountingLocation::OrganismResourcePool(resource_type) = port.location() else {
            return Ok(());
        };
        let (organism_id, _) = owner_ref.split_once('/').unwrap_or((owner_ref, ""));
        let organism = self.organisms.iter()
            .find(|organism| organism.organism_id().as_str() == organism_id)
            .ok_or(RuntimeStateError::TransformationResolutionRequirement(
                TransformationEvaluationReason::OrganismStateNotRetained,
            ))?;
        validate_runtime_resource_pool_resolution(
            organism.materials().resources().pool(resource_type).contents(),
            material,
            port.resolution_requirement(),
        ).map_err(RuntimeStateError::TransformationResolutionRequirement)
    }

    fn apply_environmental_material_in_phase(
        &mut self,
        owner_ref: &str,
        material_id: &MaterialDefinitionId,
        material_version: u32,
        quantity: MaterialQuantity,
        credit: bool,
        phase: PatchMaterialPhase,
    ) -> Result<(), RuntimeStateError> {
        let patch_index = self.world.patches().iter()
            .position(|patch| patch.id().as_str() == owner_ref)
            .ok_or(RuntimeStateError::SourceMaterialNotFound)?;
        let patch = &self.world.patches()[patch_index];
        let mut inventories = patch.material_inventories().to_vec();
        adjust_material_inventory(
            &mut inventories, material_id, material_version, quantity, credit,
        )?;
        let mut allocations = patch.phase_material_inventories()
            .ok_or(RuntimeStateError::EnvironmentalPhaseAllocationUnresolved)?
            .to_vec();
        let matching: Vec<_> = allocations.iter().enumerate().filter(|(_, entry)| {
            entry.material_id() == material_id && entry.phase() == phase
        }).map(|(index, _)| index).collect();
        if matching.len() > 1 {
            return Err(RuntimeStateError::EnvironmentalPhaseAllocationAmbiguous);
        }
        if let Some(index) = matching.first().copied() {
            if allocations[index].material_version() != material_version {
                return Err(RuntimeStateError::MaterialVersionMismatch);
            }
            let updated = if credit {
                allocations[index].quantity().checked_add(quantity)?
            } else {
                allocations[index].quantity().checked_sub(quantity)?
            };
            if material_quantity_is_zero(updated) {
                allocations.remove(index);
            } else {
                allocations[index] = PhaseMaterialInventoryEntry::new(
                    material_id.clone(), material_version, phase, updated,
                )?;
            }
        } else if credit {
            allocations.push(PhaseMaterialInventoryEntry::new(
                material_id.clone(), material_version, phase, quantity,
            )?);
        } else {
            return Err(RuntimeStateError::SourceMaterialNotFound);
        }

        let mut replacement = Patch::new(
            patch.id().clone(), patch.coordinate(), inventories, patch.conditions(),
        )?;
        if let Some(volumes) = patch.phase_volumes() {
            replacement = replacement.with_phase_volumes(*volumes);
        }
        replacement = replacement.with_phase_material_inventories(allocations)?;
        self.world = self.world.replace_patch(replacement)?;
        Ok(())
    }

    fn stage_transformation_phase_volume_effects(
        &mut self,
        effects: &[crate::transformation::TransformationPhaseVolumeEffect],
    ) -> Result<(), RuntimeStateError> {
        let mut candidate = self.clone();
        for effect in effects {
            candidate.apply_transformation_phase_volume_effect(effect)?;
        }
        *self = candidate;
        Ok(())
    }

    fn apply_transformation_phase_volume_effect(
        &mut self,
        effect: &crate::transformation::TransformationPhaseVolumeEffect,
    ) -> Result<(), RuntimeStateError> {
        if !self.world.patches().iter().any(|patch| patch.id().as_str() == effect.patch_owner_ref()) {
            return Err(RuntimeStateError::SourceMaterialNotFound);
        }
        match effect.disposition() {
            TransformationPhaseVolumeDisposition::ExplicitNoEffect { .. } => Ok(()),
            TransformationPhaseVolumeDisposition::Unresolved { .. } => {
                Err(RuntimeStateError::PhaseVolumeEffectUnresolved)
            }
            TransformationPhaseVolumeDisposition::Supported { direction, magnitude, .. } => {
                let patch_index = self.world.patches().iter()
                    .position(|patch| patch.id().as_str() == effect.patch_owner_ref())
                    .ok_or(RuntimeStateError::SourceMaterialNotFound)?;
                let patch = &self.world.patches()[patch_index];
                let current = patch.phase_volumes().copied()
                    .ok_or(RuntimeStateError::PhaseVolumeLedgerUnresolved)?;
                let adjust = |value: VolumeCubicMetre| match direction {
                    TransformationPhaseVolumeDirection::Increase => value.checked_add(*magnitude)
                        .map_err(|_| RuntimeStateError::Environment(EnvironmentError::PhaseVolumeArithmeticOverflow)),
                    TransformationPhaseVolumeDirection::Decrease => value.checked_sub(*magnitude)
                        .map_err(|_| RuntimeStateError::PhaseVolumeUnderflow),
                };
                let (aqueous, mineral_solid, organic_particles, other_occupied, unoccupied_non_liquid) =
                    match effect.category() {
                        TransformationPhaseVolumeCategory::Aqueous => (
                            adjust(current.aqueous())?, current.mineral_solid(), current.organic_particles(),
                            current.other_occupied(), current.unoccupied_non_liquid(),
                        ),
                        TransformationPhaseVolumeCategory::MineralSolid => (
                            current.aqueous(), adjust(current.mineral_solid())?, current.organic_particles(),
                            current.other_occupied(), current.unoccupied_non_liquid(),
                        ),
                        TransformationPhaseVolumeCategory::OrganicParticles => (
                            current.aqueous(), current.mineral_solid(), adjust(current.organic_particles())?,
                            current.other_occupied(), current.unoccupied_non_liquid(),
                        ),
                        TransformationPhaseVolumeCategory::OtherOccupied => (
                            current.aqueous(), current.mineral_solid(), current.organic_particles(),
                            adjust(current.other_occupied())?, current.unoccupied_non_liquid(),
                        ),
                        TransformationPhaseVolumeCategory::UnoccupiedNonLiquid => (
                            current.aqueous(), current.mineral_solid(), current.organic_particles(),
                            current.other_occupied(), Some(adjust(current.unoccupied_non_liquid()
                                .ok_or(RuntimeStateError::PhaseVolumeLedgerUnresolved)?)?),
                        ),
                    };
                let volumes = PatchPhaseVolumes::new(
                    aqueous, mineral_solid, organic_particles, other_occupied, unoccupied_non_liquid,
                )?;
                let mut replacement = Patch::new(
                    patch.id().clone(), patch.coordinate(),
                    patch.material_inventories().to_vec(), patch.conditions(),
                )?.with_phase_volumes(volumes);
                if let Some(allocations) = patch.phase_material_inventories() {
                    replacement = replacement.with_phase_material_inventories(allocations.to_vec())?;
                }
                self.world = self.world.replace_patch(replacement)?;
                Ok(())
            }
        }
    }

    /// Stage the D3 gradient-energy debit into an already isolated candidate.
    /// The reserve, profile, proton material and gradient evidence must all
    /// match the pre-commit snapshot; the replacement is pinned to the next revision.
    pub fn stage_d3_gradient_energy_debit(
        &mut self,
        organism_id: &OrganismId,
        contract: &D3ProtonCoupledExportContract,
        gradient: &D3ProtonElectrochemicalGradientState,
        expected_snapshot: &SnapshotId,
        resulting_snapshot: SnapshotId,
        proton_amount: AmountOfSubstanceMol,
    ) -> Result<EnergyJoule, RuntimeStateError> {
        let index = self.organisms.iter().position(|organism| {
            organism.organism_id() == organism_id
        }).ok_or(RuntimeStateError::OrganismNotFound)?;
        let organism = self.organisms[index].clone();
        let reserve = organism.materials().d3_gradient_energy_reserve()
            .ok_or(RuntimeStateError::D3GradientReserveMissing)?;
        if !reserve.supports(organism_id, contract) {
            return Err(RuntimeStateError::D3GradientReserve(D3ContractError::DrivingForceNotExecutionReady));
        }
        let work = gradient.available_work_for_export(contract, expected_snapshot, proton_amount)
            .map_err(RuntimeStateError::D3GradientReserve)?;
        let next_reserve = reserve.debit_for_export(work, resulting_snapshot)
            .map_err(RuntimeStateError::D3GradientReserve)?;
        let next_materials = organism.materials().with_d3_gradient_energy_reserve(next_reserve)?;
        self.organisms[index] = organism.with_materials(next_materials)?;
        Ok(work)
    }

    fn apply_transformation_atp_effect(
        &mut self,
        owner_ref: &str,
        effect: TransformationAtpEffect,
    ) -> Result<(), RuntimeStateError> {
        let (organism_id, sublocation) = owner_ref.split_once('/')
            .ok_or(RuntimeStateError::InvalidAtpOwner)?;
        if sublocation != "atp" {
            return Err(RuntimeStateError::InvalidAtpOwner);
        }
        let index = self.organisms.iter().position(|organism| {
            organism.organism_id().as_str() == organism_id
        }).ok_or(RuntimeStateError::OrganismNotFound)?;
        let organism = &self.organisms[index];
        let resources = organism.materials().resources();
        let after_debit = resources.atp_reserve().checked_sub(effect.consumed())
            .map_err(|_| RuntimeStateError::InsufficientAtp)?;
        let after_credit = after_debit.checked_add(effect.produced())?;
        let next_resources = resources.with_atp_reserve(after_credit)?;
        let next_materials = organism.materials().with_resources(next_resources)?;
        let replacement = organism.with_materials(next_materials)?;
        self.organisms[index] = replacement;
        Ok(())
    }

    fn is_registered_correlated_output(
        &self,
        location: TransformationAccountingLocation,
        owner_ref: &str,
        material_id: &MaterialDefinitionId,
        material_version: u32,
    ) -> bool {
        self.correlated_output_groups.iter().any(|group| {
            group.outputs.iter().any(|output| {
                output.owner_ref == owner_ref
                    && output.location == location
                    && output.material_id == *material_id
                    && output.material_version == material_version
            })
        })
    }

    fn ensure_pool_not_correlated(
        &self,
        organism_id: &OrganismId,
        resource_type: InternalResourceType,
    ) -> Result<(), RuntimeStateError> {
        let owner_ref = format!("{}/R{}", organism_id.as_str(), resource_type.ordinal());
        if self.correlated_output_groups.iter().any(|group| {
            group.outputs.iter().any(|output| {
                output.owner_ref == owner_ref
                    && output.location == TransformationAccountingLocation::OrganismResourcePool(resource_type)
            })
        }) {
            return Err(RuntimeStateError::CorrelatedOutputRequiresLedger);
        }
        Ok(())
    }

    fn apply_transformation_material_effect(
        &mut self,
        location: TransformationAccountingLocation,
        owner_ref: &str,
        material_id: &MaterialDefinitionId,
        material_version: u32,
        quantity: MaterialQuantity,
        credit: bool,
    ) -> Result<(), RuntimeStateError> {
        self.apply_transformation_material_effect_inner(
            location, owner_ref, material_id, material_version, quantity, credit, None,
        )
    }

    // This private adapter carries the existing six accounting inputs plus
    // the optional ledger authorization token; keep the public call surface
    // narrow rather than introducing a one-use request wrapper.
    #[allow(clippy::too_many_arguments)]
    fn apply_transformation_material_effect_inner(
        &mut self,
        location: TransformationAccountingLocation,
        owner_ref: &str,
        material_id: &MaterialDefinitionId,
        material_version: u32,
        quantity: MaterialQuantity,
        credit: bool,
        correlated_group: Option<usize>,
    ) -> Result<(), RuntimeStateError> {
        if let Some(group_index) = correlated_group {
            let authorized = !credit && self.correlated_output_groups.get(group_index)
                .is_some_and(|group| group.outputs.iter().any(|output| {
                    output.owner_ref == owner_ref
                        && output.location == location
                        && output.material_id == *material_id
                        && output.material_version == material_version
                }));
            if !authorized {
                return Err(RuntimeStateError::CorrelatedOutputRequiresLedger);
            }
        } else if self.is_registered_correlated_output(
            location, owner_ref, material_id, material_version,
        ) {
            return Err(RuntimeStateError::CorrelatedOutputRequiresLedger);
        }
        match location {
            TransformationAccountingLocation::EnvironmentalMaterial
            | TransformationAccountingLocation::EnvironmentalOutput => {
                let patch_index = self.world.patches().iter()
                    .position(|patch| patch.id().as_str() == owner_ref)
                    .ok_or(RuntimeStateError::SourceMaterialNotFound)?;
                let patch = &self.world.patches()[patch_index];
                let mut inventories = patch.material_inventories().to_vec();
                adjust_material_inventory(
                    &mut inventories, material_id, material_version, quantity, credit,
                )?;

                let mut phase_allocations = patch.phase_material_inventories().map(|entries| entries.to_vec());
                if credit && phase_allocations.is_some() {
                    return Err(RuntimeStateError::EnvironmentalOutputPhaseUnresolved);
                }
                if let Some(allocations) = phase_allocations.as_mut() {
                    let matching: Vec<_> = allocations.iter().enumerate().filter(|(_, entry)| {
                        entry.material_id() == material_id
                    }).map(|(index, _)| index).collect();
                    if matching.len() != 1 {
                        return Err(RuntimeStateError::EnvironmentalPhaseAllocationAmbiguous);
                    }
                    let phase_index = matching[0];
                    let phase = &allocations[phase_index];
                    if phase.material_version() != material_version {
                        return Err(RuntimeStateError::MaterialVersionMismatch);
                    }
                    let remaining = phase.quantity().checked_sub(quantity)?;
                    if material_quantity_is_zero(remaining) {
                        allocations.remove(phase_index);
                    } else {
                        allocations[phase_index] = PhaseMaterialInventoryEntry::new(
                            material_id.clone(), material_version, phase.phase(), remaining,
                        )?;
                    }
                }

                let mut replacement = Patch::new(
                    patch.id().clone(), patch.coordinate(), inventories, patch.conditions(),
                )?;
                if let Some(volumes) = patch.phase_volumes() {
                    replacement = replacement.with_phase_volumes(*volumes);
                }
                if let Some(allocations) = phase_allocations {
                    replacement = replacement.with_phase_material_inventories(allocations)?;
                }
                self.world = self.world.replace_patch(replacement)?;
                Ok(())
            }
            TransformationAccountingLocation::EnvironmentalMaterialInPhase(phase) => {
                self.apply_environmental_material_in_phase(
                    owner_ref, material_id, material_version, quantity, credit, phase,
                )
            }
            TransformationAccountingLocation::OrganismAcquiredMaterial
            | TransformationAccountingLocation::OrganismResourcePool(_)
            | TransformationAccountingLocation::OrganismProductInventory
            | TransformationAccountingLocation::OrganismCytosolicSolutes => {
                let (organism_id, sublocation) = owner_ref.split_once('/')
                    .ok_or(RuntimeStateError::InvalidOwnerReference)?;
                let index = self.organisms.iter().position(|organism| {
                    organism.organism_id().as_str() == organism_id
                }).ok_or(RuntimeStateError::OrganismNotFound)?;
                let organism = &self.organisms[index];
                let materials = organism.materials();
                let next_materials = match location {
                    TransformationAccountingLocation::OrganismAcquiredMaterial => {
                        if sublocation != "acquired" {
                            return Err(RuntimeStateError::InvalidOwnerReference);
                        }
                        let mut entries = match materials.acquired_material().contents() {
                            AcquiredMaterialContents::Present(entries) => entries.clone(),
                            AcquiredMaterialContents::ExplicitlyAbsent if credit => Vec::new(),
                            AcquiredMaterialContents::ExplicitlyAbsent => return Err(RuntimeStateError::SourceMaterialNotFound),
                            AcquiredMaterialContents::Unresolved => return Err(RuntimeStateError::OwnerInventoryUnresolved),
                        };
                        adjust_material_inventory(&mut entries, material_id, material_version, quantity, credit)?;
                        let contents = if entries.is_empty() {
                            AcquiredMaterialContents::ExplicitlyAbsent
                        } else {
                            AcquiredMaterialContents::Present(entries)
                        };
                        let acquired = AcquiredMaterialInventory::new(contents)
                            .map_err(|_| RuntimeStateError::OwnerInventoryUnresolved)?;
                        materials.with_acquired_material(acquired)?
                    }
                    TransformationAccountingLocation::OrganismResourcePool(resource_type) => {
                        if sublocation != format!("R{}", resource_type.ordinal()) {
                            return Err(RuntimeStateError::InvalidOwnerReference);
                        }
                        let pool = materials.resources().pool(resource_type);
                        let (mut entries, mixed_pool) = match pool.contents() {
                            ResourcePoolContents::Present(entries) => (entries.clone(), None),
                            ResourcePoolContents::Mixed(mixed) => (mixed.identified().to_vec(), Some(mixed.clone())),
                            ResourcePoolContents::ExplicitlyAbsent if credit => (Vec::new(), None),
                            ResourcePoolContents::ExplicitlyAbsent => return Err(RuntimeStateError::SourceMaterialNotFound),
                            ResourcePoolContents::Unresolved => return Err(RuntimeStateError::OwnerInventoryUnresolved),
                            ResourcePoolContents::Adaptive(_) | ResourcePoolContents::Bounded(_) => return Err(RuntimeStateError::AdaptivePoolRequiresRefinement),
                        };
                        adjust_material_inventory(&mut entries, material_id, material_version, quantity, credit)?;
                        let contents = match mixed_pool {
                            Some(mixed) if !entries.is_empty() || mixed.has_unresolved_remainder() =>
                                ResourcePoolContents::Mixed(mixed.with_identified_entries(entries)
                                    .map_err(|error| RuntimeStateError::AdaptiveRefinement(format!("{error:?}")))?),
                            _ if entries.is_empty() => ResourcePoolContents::ExplicitlyAbsent,
                            _ => ResourcePoolContents::Present(entries),
                        };
                        let resources = materials.resources().with_pool_contents(resource_type, contents)?;
                        materials.with_resources(resources)?
                    }
                    TransformationAccountingLocation::OrganismCytosolicSolutes => {
                        if sublocation != "cytosol" { return Err(RuntimeStateError::InvalidOwnerReference); }
                        let mut entries = match materials.cytosolic_solutes().contents() {
                            OrganismProductInventoryContents::Present(entries) => entries.clone(),
                            OrganismProductInventoryContents::ExplicitlyAbsent if credit => Vec::new(),
                            OrganismProductInventoryContents::ExplicitlyAbsent => return Err(RuntimeStateError::SourceMaterialNotFound),
                            OrganismProductInventoryContents::Unresolved => return Err(RuntimeStateError::OwnerInventoryUnresolved),
                        };
                        adjust_material_inventory(&mut entries, material_id, material_version, quantity, credit)?;
                        let contents = if entries.is_empty() { OrganismProductInventoryContents::ExplicitlyAbsent }
                            else { OrganismProductInventoryContents::Present(entries) };
                        let inventory = OrganismCytosolicSoluteInventory::new(contents)?;
                        materials.with_cytosolic_solutes(inventory)?
                    }
                    TransformationAccountingLocation::OrganismProductInventory => {
                        if sublocation != "products" {
                            return Err(RuntimeStateError::InvalidOwnerReference);
                        }
                        let inventory = materials.product_inventory();
                        let mut entries = match inventory.contents() {
                            OrganismProductInventoryContents::Present(entries) => entries.clone(),
                            OrganismProductInventoryContents::ExplicitlyAbsent if credit => Vec::new(),
                            OrganismProductInventoryContents::ExplicitlyAbsent => return Err(RuntimeStateError::SourceMaterialNotFound),
                            OrganismProductInventoryContents::Unresolved => return Err(RuntimeStateError::OwnerInventoryUnresolved),
                        };
                        if credit {
                            let capacity = inventory.capacity_limit(material_id, material_version)
                                .ok_or(RuntimeStateError::ProductInventoryCapacityUnresolved)?;
                            if !capacity.maximum_amount().is_execution_ready() {
                                return Err(RuntimeStateError::ProductInventoryCapacityUnresolved);
                            }
                            let maximum = *capacity.maximum_amount().value()
                                .ok_or(RuntimeStateError::ProductInventoryCapacityUnresolved)?;
                            let current = match entries.iter().find(|entry| entry.material_id() == material_id) {
                                Some(entry) => {
                                    if entry.material_version() != material_version {
                                        return Err(RuntimeStateError::MaterialVersionMismatch);
                                    }
                                    match entry.quantity() {
                                        MaterialQuantity::Amount(amount) => amount,
                                        _ => return Err(RuntimeStateError::ConversionRequiresMolarAmount),
                                    }
                                }
                                None => AmountOfSubstanceMol::new(0.0)?,
                            };
                            let MaterialQuantity::Amount(incoming) = quantity else {
                                return Err(RuntimeStateError::ConversionRequiresMolarAmount);
                            };
                            if current.checked_add(incoming)?.value() > maximum.value() {
                                return Err(RuntimeStateError::ProductInventoryCapacityExceeded);
                            }
                        }
                        adjust_material_inventory(&mut entries, material_id, material_version, quantity, credit)?;
                        let contents = if entries.is_empty() {
                            OrganismProductInventoryContents::ExplicitlyAbsent
                        } else {
                            OrganismProductInventoryContents::Present(entries)
                        };
                        let mut next_inventory = OrganismProductInventory::new(contents)?;
                        if let Some(limits) = inventory.capacity_limits() {
                            next_inventory = next_inventory.with_capacity_limits(limits.to_vec())?;
                        }
                        materials.with_product_inventory(next_inventory)?
                    }
                    _ => unreachable!("matched organism-owned inventory location"),
                };
                self.organisms[index] = organism.with_materials(next_materials)?;
                Ok(())
            }
            TransformationAccountingLocation::AssembledStructure => {
                let mut owner_match = None;
                for (organism_index, organism) in self.organisms.iter().enumerate() {
                    let OrganismStructureContents::Present(structures) = organism.structures().structures() else { continue; };
                    if let Some(structure_index) = structures.iter().position(|structure| structure.id().as_str() == owner_ref) {
                        if owner_match.is_some() {
                            return Err(RuntimeStateError::AmbiguousStructureOwner);
                        }
                        owner_match = Some((organism_index, structure_index));
                    }
                }
                let (organism_index, structure_index) = owner_match.ok_or(RuntimeStateError::OrganismNotFound)?;
                let organism = &self.organisms[organism_index];
                let materials = organism.materials();
                let OrganismStructureContents::Present(structures) = organism.structures().structures() else {
                    return Err(RuntimeStateError::OwnerInventoryUnresolved);
                };
                let mut next_structures = structures.clone();
                let structure = &next_structures[structure_index];
                let StructureComposition::Present(mut entries) = structure.composition().clone() else {
                    return Err(RuntimeStateError::OwnerInventoryUnresolved);
                };
                adjust_material_inventory(&mut entries, material_id, material_version, quantity, credit)?;
                if entries.is_empty() {
                    return Err(RuntimeStateError::EmptyStructureComposition);
                }
                next_structures[structure_index] = StructureState::new(
                    structure.id().clone(), structure.kind(), structure.definition_version(),
                    StructureComposition::Present(entries), structure.integrity(), structure.function(),
                ).map_err(|error| RuntimeStateError::OrganismState(
                    OrganismStateAggregateError::InvalidStructureState(error),
                ))?;
                let next_structure_state = OrganismStructureState::new(
                    OrganismStructureContents::Present(next_structures),
                    organism.structures().pg_carrier().clone(),
                    materials,
                ).map_err(|error| RuntimeStateError::OrganismState(
                    OrganismStateAggregateError::InvalidStructureState(error),
                ))?;
                let mut replacement = OrganismStateAggregate::new(
                    organism.organism_id().clone(), organism.spatial_state().clone(),
                    materials.clone(), next_structure_state, organism.machinery().clone(),
                    organism.information().clone(), organism.condition().clone(),
                )?;
                if let Some(cytosol) = organism.cytosol() {
                    replacement = replacement.with_cytosol_state(cytosol.clone())?;
                }
                self.organisms[organism_index] = replacement;
                Ok(())
            }
        }
    }

    /// Refine an aggregate R-pool into a persistent bounded mixed-resolution
    /// owner. The proposal is derived from this exact candidate pool and is
    /// installed only after the complete organism owner validates.
    pub(crate) fn stage_bounded_resource_pool_refinement(
        &mut self,
        organism_id: &OrganismId,
        resource_type: InternalResourceType,
        policy: AdaptiveResolutionPolicy,
        composition: &BoundedComposition,
        evidence: CompositionEvidence,
        catalog: &crate::material::MaterialCatalog,
    ) -> Result<BoundedMixedResolutionPool, RuntimeStateError> {
        self.ensure_pool_not_correlated(organism_id, resource_type)?;
        let mut staged = self.clone();
        let organism_index = staged.organisms.iter()
            .position(|organism| organism.organism_id() == organism_id)
            .ok_or(RuntimeStateError::OrganismNotFound)?;
        let organism = staged.organisms[organism_index].clone();
        let adaptive = match organism.materials().resources().pool(resource_type).contents() {
            ResourcePoolContents::Adaptive(pool) => pool,
            _ => return Err(RuntimeStateError::AdaptivePoolNotPresent),
        };
        let proposal = adaptive.propose_bounded_mass_refinement(
            policy, composition, evidence, catalog,
        ).map_err(|error| RuntimeStateError::AdaptiveRefinement(format!("{error:?}")))?;
        let bounded = BoundedMixedResolutionPool::from_refinement_proposal(proposal)
            .map_err(|error| RuntimeStateError::AdaptiveRefinement(format!("{error:?}")))?;
        let resources = organism.materials().resources().with_pool_contents(
            resource_type, ResourcePoolContents::Bounded(bounded.clone()),
        )?;
        let materials = organism.materials().with_resources(resources)?;
        staged.organisms[organism_index] = organism.with_materials(materials)?;
        *self = staged;
        Ok(bounded)
    }

    /// Move a complete bounded inventory between two functional R-pool owners
    /// within one organism. This is an ownership transfer, not a material
    /// debit: every interval, identity, evidence item and joint constraint is
    /// preserved exactly. Partial withdrawals are deliberately unsupported.
    pub fn stage_bounded_resource_pool_transfer(
        &mut self,
        organism_id: &OrganismId,
        source: InternalResourceType,
        destination: InternalResourceType,
    ) -> Result<BoundedMixedResolutionPool, RuntimeStateError> {
        if source == destination {
            return Err(RuntimeStateError::InvalidOwnerReference);
        }
        self.ensure_pool_not_correlated(organism_id, source)?;
        let mut staged = self.clone();
        let organism_index = staged.organisms.iter()
            .position(|organism| organism.organism_id() == organism_id)
            .ok_or(RuntimeStateError::OrganismNotFound)?;
        let organism = staged.organisms[organism_index].clone();
        let source_pool = organism.materials().resources().pool(source);
        let bounded = match source_pool.contents() {
            ResourcePoolContents::Bounded(pool) => pool.clone(),
            _ => return Err(RuntimeStateError::AdaptivePoolNotPresent),
        };
        if !matches!(
            organism.materials().resources().pool(destination).contents(),
            ResourcePoolContents::ExplicitlyAbsent
        ) {
            return Err(RuntimeStateError::OwnerInventoryUnresolved);
        }
        let resources = organism.materials().resources()
            .with_pool_contents(source, ResourcePoolContents::ExplicitlyAbsent)?
            .with_pool_contents(destination, ResourcePoolContents::Bounded(bounded.clone()))?;
        let materials = organism.materials().with_resources(resources)?;
        staged.organisms[organism_index] = organism.with_materials(materials)?;
        *self = staged;
        Ok(bounded)
    }

    /// Split one bounded R-pool into two explicitly selected, previously
    /// absent R-pool owners. The source is removed and both complementary
    /// destination pools are installed on one isolated organism replacement.
    pub fn stage_bounded_resource_pool_partition(
        &mut self,
        organism_id: &OrganismId,
        source: InternalResourceType,
        first_destination: InternalResourceType,
        second_destination: InternalResourceType,
        partition_id: &str,
        first_fraction: f64,
    ) -> Result<(BoundedMixedResolutionPool, BoundedMixedResolutionPool), RuntimeStateError> {
        if source == first_destination || source == second_destination
            || first_destination == second_destination
        {
            return Err(RuntimeStateError::InvalidOwnerReference);
        }
        self.ensure_pool_not_correlated(organism_id, source)?;
        let mut staged = self.clone();
        let organism_index = staged.organisms.iter()
            .position(|organism| organism.organism_id() == organism_id)
            .ok_or(RuntimeStateError::OrganismNotFound)?;
        let organism = staged.organisms[organism_index].clone();
        let source_pool = match organism.materials().resources().pool(source).contents() {
            ResourcePoolContents::Bounded(pool) => pool.clone(),
            _ => return Err(RuntimeStateError::AdaptivePoolNotPresent),
        };
        for destination in [first_destination, second_destination] {
            if !matches!(
                organism.materials().resources().pool(destination).contents(),
                ResourcePoolContents::ExplicitlyAbsent
            ) {
                return Err(RuntimeStateError::OwnerInventoryUnresolved);
            }
        }
        let (first, second) = source_pool.partition(partition_id, first_fraction)
            .map_err(|error| RuntimeStateError::AdaptiveRefinement(format!("{error:?}")))?;
        let resources = organism.materials().resources()
            .with_pool_contents(source, ResourcePoolContents::ExplicitlyAbsent)?
            .with_pool_contents(first_destination, ResourcePoolContents::Bounded(first.clone()))?
            .with_pool_contents(second_destination, ResourcePoolContents::Bounded(second.clone()))?;
        let materials = organism.materials().with_resources(resources)?;
        staged.organisms[organism_index] = organism.with_materials(materials)?;
        *self = staged;
        Ok((first, second))
    }

    /// Refine one organism-owned aggregate R-pool against the run's pinned
    /// material catalog. This is a candidate-state operation: it constructs
    /// every replacement first and publishes only after organism ownership
    /// invariants pass. Partial/unknown composition remains aggregate and is
    /// rejected for replacement rather than silently discarded.
    pub(crate) fn stage_adaptive_resource_pool_refinement(
        &mut self,
        organism_id: &OrganismId,
        resource_type: InternalResourceType,
        policy: AdaptiveResolutionPolicy,
        catalog: &crate::material::MaterialCatalog,
    ) -> Result<MassRefinementProposal, RuntimeStateError> {
        self.ensure_pool_not_correlated(organism_id, resource_type)?;
        let mut staged = self.clone();
        let organism_index = staged.organisms.iter()
            .position(|organism| organism.organism_id() == organism_id)
            .ok_or(RuntimeStateError::OrganismNotFound)?;
        let organism = staged.organisms[organism_index].clone();
        let adaptive = match organism.materials().resources().pool(resource_type).contents() {
            ResourcePoolContents::Adaptive(pool) => pool,
            _ => return Err(RuntimeStateError::AdaptivePoolNotPresent),
        };
        let proposal = adaptive.propose_mass_refinement(policy, catalog)
            .map_err(|error| RuntimeStateError::AdaptiveRefinement(format!("{error:?}")))?;
        let replacement_contents = if proposal.unresolved_remainder().value() > 0.0 || proposal.characterization() == crate::material::CompositionCharacterization::Partial {
            ResourcePoolContents::Mixed(MixedResolutionPool::from_refinement_proposal(proposal.clone())
                .map_err(|error| RuntimeStateError::AdaptiveRefinement(format!("{error:?}")))?)
        } else {
            ResourcePoolContents::Present(proposal.allocations().to_vec())
        };
        let resources = organism.materials().resources().with_pool_contents(
            resource_type,
            replacement_contents,
        )?;
        let materials = organism.materials().with_resources(resources)?;
        let replacement = organism.with_materials(materials)?;
        staged.organisms[organism_index] = replacement;

        *self = staged;
        Ok(proposal)
    }

    /// Coarsen a mixed identified-plus-unresolved pool without losing its
    /// known constituents, unknown remainder, or composition evidence.
    pub(crate) fn stage_mixed_resource_pool_coarsening(
        &mut self,
        organism_id: &OrganismId,
        resource_type: InternalResourceType,
        policy: AdaptiveResolutionPolicy,
    ) -> Result<CoarseningProposal, RuntimeStateError> {
        self.ensure_pool_not_correlated(organism_id, resource_type)?;
        let mut staged = self.clone();
        let organism_index = staged.organisms.iter()
            .position(|organism| organism.organism_id() == organism_id)
            .ok_or(RuntimeStateError::OrganismNotFound)?;
        let organism = staged.organisms[organism_index].clone();
        let mixed = match organism.materials().resources().pool(resource_type).contents() {
            ResourcePoolContents::Mixed(pool) => pool,
            _ => return Err(RuntimeStateError::MixedPoolNotPresent),
        };
        let proposal = mixed.propose_mass_coarsening(policy)
            .map_err(|error| RuntimeStateError::AdaptiveRefinement(format!("{error:?}")))?;
        let resources = organism.materials().resources().with_pool_contents(
            resource_type,
            ResourcePoolContents::Adaptive(proposal.aggregate().clone()),
        )?;
        let materials = organism.materials().with_resources(resources)?;
        staged.organisms[organism_index] = organism.with_materials(materials)?;
        *self = staged;
        Ok(proposal)
    }

    /// Coarsen a fully identified mass inventory. The caller must provide
    /// provenance for the composition assertion; the runtime does not invent it.
    pub(crate) fn stage_identified_resource_pool_coarsening(
        &mut self,
        organism_id: &OrganismId,
        resource_type: InternalResourceType,
        policy: AdaptiveResolutionPolicy,
        evidence: crate::resolution::CompositionEvidence,
    ) -> Result<CoarseningProposal, RuntimeStateError> {
        self.ensure_pool_not_correlated(organism_id, resource_type)?;
        let mut staged = self.clone();
        let organism_index = staged.organisms.iter()
            .position(|organism| organism.organism_id() == organism_id)
            .ok_or(RuntimeStateError::OrganismNotFound)?;
        let organism = staged.organisms[organism_index].clone();
        let entries = match organism.materials().resources().pool(resource_type).contents() {
            ResourcePoolContents::Present(entries) => entries.clone(),
            _ => return Err(RuntimeStateError::IdentifiedPoolNotPresent),
        };
        let zero_remainder = crate::quantity::MassKg::new(0.0)?;
        let mixed = MixedResolutionPool::new(entries, zero_remainder, evidence)
            .map_err(|error| RuntimeStateError::AdaptiveRefinement(format!("{error:?}")))?;
        let proposal = mixed.propose_mass_coarsening(policy)
            .map_err(|error| RuntimeStateError::AdaptiveRefinement(format!("{error:?}")))?;
        let resources = organism.materials().resources().with_pool_contents(
            resource_type,
            ResourcePoolContents::Adaptive(proposal.aggregate().clone()),
        )?;
        let materials = organism.materials().with_resources(resources)?;
        staged.organisms[organism_index] = organism.with_materials(materials)?;
        *self = staged;
        Ok(proposal)
    }

    /// Stage an equal-quantity transfer from an explicitly aqueous local patch
    /// allocation into the organism's R6 pool. The organism must occupy the
    /// source patch, the complete phase partition must be present, and the
    /// transfer must use an amount-of-substance basis. Both aggregate and phase
    /// ledgers are debited together.
    ///
    /// This changes only the candidate runtime value; authoritative publication
    /// still requires AUD-089 commit. This remains an accounting primitive, not
    /// proof of D1 physical feasibility: realizer function, gradient, uptake
    /// capacity and operation eligibility must be evaluated by the biological
    /// operation layer. The caller supplies the transfer amount; no rate or
    /// ATP cost is inferred here.
    pub fn stage_material_transfer_to_r6(
        &mut self,
        patch_coordinate: PatchCoordinate,
        organism_id: &OrganismId,
        material_id: &MaterialDefinitionId,
        material_version: u32,
        quantity: MaterialQuantity,
    ) -> Result<MaterialTransferReceipt, RuntimeStateError> {
        if !material_quantity_is_positive(quantity) {
            return Err(RuntimeStateError::NonPositiveTransfer);
        }
        let r6_owner = format!("{}/R{}", organism_id.as_str(), InternalResourceType::UsableCarbohydrates.ordinal());
        if self.is_registered_correlated_output(
            TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
            &r6_owner, material_id, material_version,
        ) {
            return Err(RuntimeStateError::CorrelatedOutputRequiresLedger);
        }

        let organism_index = self.organisms.iter()
            .position(|organism| organism.organism_id() == organism_id)
            .ok_or(RuntimeStateError::OrganismNotFound)?;
        let patch = self.world.patch_at(patch_coordinate)
            .ok_or(RuntimeStateError::Environment(EnvironmentError::CoordinateNotPresent))?;
        let source_patch_id = patch.id().clone();
        let source_index = patch.material_inventories().iter()
            .position(|entry| entry.material_id() == material_id)
            .ok_or(RuntimeStateError::SourceMaterialNotFound)?;
        let organism = &self.organisms[organism_index];
        if !organism.spatial_state().footprint().contains(patch_coordinate) {
            return Err(RuntimeStateError::OrganismDoesNotOccupySourcePatch);
        }
        let source_entry = &patch.material_inventories()[source_index];
        if source_entry.material_version() != material_version {
            return Err(RuntimeStateError::MaterialVersionMismatch);
        }
        let MaterialQuantity::Amount(requested_amount) = quantity else {
            return Err(RuntimeStateError::D1RequiresMolarAmount);
        };
        let phase_allocations = patch.phase_material_inventories()
            .ok_or(RuntimeStateError::PhasePartitionUnresolved)?;
        let phase_index = phase_allocations.iter().position(|entry| {
            entry.material_id() == material_id
                && entry.material_version() == material_version
                && entry.phase() == PatchMaterialPhase::Aqueous
        });
        let Some(phase_index) = phase_index else {
            return Err(if phase_allocations.iter().any(|entry| {
                entry.material_id() == material_id && entry.material_version() == material_version
            }) {
                RuntimeStateError::SourceNotAqueous
            } else {
                RuntimeStateError::AqueousSourceUnavailable
            });
        };
        let phase_entry = &phase_allocations[phase_index];
        let MaterialQuantity::Amount(phase_amount) = phase_entry.quantity() else {
            return Err(RuntimeStateError::D1RequiresMolarAmount);
        };
        if phase_amount.value() < requested_amount.value() {
            return Err(RuntimeStateError::Quantity(QuantityError::Negative));
        }

        let source_quantity_before = source_entry.quantity();
        let source_remainder = source_quantity_before.checked_sub(quantity)?;
        let mut source_entries = patch.material_inventories().to_vec();
        if material_quantity_is_zero(source_remainder) {
            source_entries.remove(source_index);
        } else {
            source_entries[source_index] = MaterialInventoryEntry::new(
                material_id.clone(),
                material_version,
                source_remainder,
            )?;
        }
        let phase_remainder = phase_entry.quantity().checked_sub(quantity)?;
        let mut next_phase_allocations = phase_allocations.to_vec();
        if material_quantity_is_zero(phase_remainder) {
            next_phase_allocations.remove(phase_index);
        } else {
            next_phase_allocations[phase_index] = PhaseMaterialInventoryEntry::new(
                material_id.clone(), material_version, PatchMaterialPhase::Aqueous, phase_remainder,
            )?;
        }
        let mut replacement_patch = Patch::new(
            patch.id().clone(), patch.coordinate(), source_entries, patch.conditions(),
        )?;
        if let Some(volumes) = patch.phase_volumes() {
            replacement_patch = replacement_patch.with_phase_volumes(*volumes);
        }
        let replacement_patch = replacement_patch.with_phase_material_inventories(next_phase_allocations)?;
        let replacement_world = self.world.replace_patch(replacement_patch)?;


        let r6 = organism.materials().resources().pool(InternalResourceType::UsableCarbohydrates);
        let (mut destination_entries, mixed_pool) = match r6.contents() {
            ResourcePoolContents::Present(entries) => (entries.clone(), None),
            ResourcePoolContents::Mixed(mixed) => (mixed.identified().to_vec(), Some(mixed.clone())),
            ResourcePoolContents::ExplicitlyAbsent => (Vec::new(), None),
            ResourcePoolContents::Unresolved => return Err(RuntimeStateError::UnresolvedR6),
            ResourcePoolContents::Adaptive(_) | ResourcePoolContents::Bounded(_) => return Err(RuntimeStateError::AdaptivePoolRequiresRefinement),
        };
        let destination_index = destination_entries.iter()
            .position(|entry| entry.material_id() == material_id);
        let destination_quantity_before = destination_index.map(|index| destination_entries[index].quantity());
        let destination_quantity_after;
        if let Some(destination_index) = destination_index
        {
            let destination_entry = &destination_entries[destination_index];
            if destination_entry.material_version() != material_version {
                return Err(RuntimeStateError::MaterialVersionMismatch);
            }
            let destination_quantity = destination_entry.quantity().checked_add(quantity)?;
            destination_quantity_after = destination_quantity;
            destination_entries[destination_index] = MaterialInventoryEntry::new(
                material_id.clone(),
                material_version,
                destination_quantity,
            )?;
        } else {
            destination_quantity_after = quantity;
            destination_entries.push(MaterialInventoryEntry::new(
                material_id.clone(),
                material_version,
                quantity,
            )?);
        }

        let destination_contents = match mixed_pool {
            Some(mixed) if !destination_entries.is_empty() || mixed.has_unresolved_remainder() =>
                ResourcePoolContents::Mixed(mixed.with_identified_entries(destination_entries)
                    .map_err(|error| RuntimeStateError::AdaptiveRefinement(format!("{error:?}")))?),
            _ if destination_entries.is_empty() => ResourcePoolContents::ExplicitlyAbsent,
            _ => ResourcePoolContents::Present(destination_entries),
        };
        let resources = organism.materials().resources().with_pool_contents(
            InternalResourceType::UsableCarbohydrates,
            destination_contents,
        )?;
        let atp_reserve_before = organism.materials().resources().atp_reserve().amount();
        let atp_reserve_after = resources.atp_reserve().amount();
        let materials = organism.materials().with_resources(resources)?;
        let replacement_organism = organism.with_materials(materials)?;

        // Publish only into this candidate after both owners have been rebuilt
        // and validated. No fallible work remains after the first assignment.
        self.world = replacement_world;
        self.organisms[organism_index] = replacement_organism;

        Ok(MaterialTransferReceipt {
            source_patch_id,
            organism_id: organism_id.clone(),
            material_id: material_id.clone(),
            material_version,
            quantity,
            source_quantity_before,
            source_quantity_after: if material_quantity_is_zero(source_remainder) { None } else { Some(source_remainder) },
            destination_quantity_before,
            destination_quantity_after,
            atp_reserve_before,
            atp_reserve_after,
        })
    }

    /// Stage a configured R6-to-product conversion on this candidate runtime.
    /// The shared Transformation Engine must validate the definition, material
    /// composition, stoichiometry and ATP rule before this accounting primitive
    /// is called. This method then applies the corresponding owner changes:
    /// R6 debit, cytosolic free-substrate decrement, product-inventory credit,
    /// and ATP reserve delta. Nothing is published until AUD-089 commits the
    /// returned candidate as one child-operation transaction.
    #[allow(clippy::too_many_arguments)]
    pub fn stage_r6_to_product_inventory_conversion(
        &mut self,
        organism_id: &OrganismId,
        input_material_id: &MaterialDefinitionId,
        input_material_version: u32,
        input_quantity: AmountOfSubstanceMol,
        output_material_id: &MaterialDefinitionId,
        output_material_version: u32,
        output_quantity: AmountOfSubstanceMol,
        atp_effect: TransformationAtpEffect,
    ) -> Result<MaterialConversionReceipt, RuntimeStateError> {
        if input_material_version == 0 || output_material_version == 0 {
            return Err(RuntimeStateError::MaterialVersionMismatch);
        }
        if !input_quantity.value().is_finite() || input_quantity.value() <= 0.0
            || !output_quantity.value().is_finite() || output_quantity.value() <= 0.0
        {
            return Err(RuntimeStateError::NonPositiveTransfer);
        }
        let r6_owner = format!("{}/R{}", organism_id.as_str(), InternalResourceType::UsableCarbohydrates.ordinal());
        if self.is_registered_correlated_output(
            TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
            &r6_owner, input_material_id, input_material_version,
        ) {
            return Err(RuntimeStateError::CorrelatedOutputRequiresLedger);
        }
        let organism_index = self.organisms.iter()
            .position(|organism| organism.organism_id() == organism_id)
            .ok_or(RuntimeStateError::OrganismNotFound)?;
        let organism = &self.organisms[organism_index];
        let r6 = organism.materials().resources()
            .pool(InternalResourceType::UsableCarbohydrates);
        let (mut r6_entries, mixed_pool) = match r6.contents() {
            ResourcePoolContents::Present(entries) => (entries.clone(), None),
            ResourcePoolContents::Mixed(mixed) => (mixed.identified().to_vec(), Some(mixed.clone())),
            ResourcePoolContents::ExplicitlyAbsent => return Err(RuntimeStateError::SourceMaterialNotFound),
            ResourcePoolContents::Unresolved => return Err(RuntimeStateError::UnresolvedR6),
            ResourcePoolContents::Adaptive(_) | ResourcePoolContents::Bounded(_) => return Err(RuntimeStateError::AdaptivePoolRequiresRefinement),
        };
        let input_index = r6_entries.iter().position(|entry| {
            entry.material_id() == input_material_id
                && entry.material_version() == input_material_version
        }).ok_or(RuntimeStateError::SourceMaterialNotFound)?;
        let input_before = r6_entries[input_index].quantity();
        let input_remainder = input_before.checked_sub(MaterialQuantity::Amount(input_quantity))?;
        let MaterialQuantity::Amount(input_after) = input_remainder else {
            return Err(RuntimeStateError::ConversionRequiresMolarAmount);
        };
        r6_entries[input_index] = MaterialInventoryEntry::new(
            input_material_id.clone(), input_material_version,
            MaterialQuantity::Amount(input_after),
        )?;

        let cytosol = organism.cytosol().ok_or(RuntimeStateError::CytosolUnavailable)?;
        let updated_cytosol = cytosol.with_free_substrate_decrement(
            input_material_id, input_material_version, input_quantity,
        ).map_err(RuntimeStateError::Cytosol)?;

        let r6_contents = match mixed_pool {
            Some(mixed) if !r6_entries.is_empty() || mixed.has_unresolved_remainder() =>
                ResourcePoolContents::Mixed(mixed.with_identified_entries(r6_entries)
                    .map_err(|error| RuntimeStateError::AdaptiveRefinement(format!("{error:?}")))?),
            _ if r6_entries.is_empty() => ResourcePoolContents::ExplicitlyAbsent,
            _ => ResourcePoolContents::Present(r6_entries),
        };
        let resources = organism.materials().resources()
            .with_pool_contents(InternalResourceType::UsableCarbohydrates, r6_contents)?;
        let atp_before = resources.atp_reserve().amount();
        let atp_after_debit = resources.atp_reserve().checked_sub(atp_effect.consumed())
            .map_err(|_| RuntimeStateError::InsufficientAtp)?;
        let atp_after = atp_after_debit.checked_add(atp_effect.produced())?;
        let resources = resources.with_atp_reserve(atp_after)?;

        let product_owner = organism.materials().product_inventory();
        let capacity_limits = product_owner.capacity_limits()
            .ok_or(RuntimeStateError::ProductInventoryCapacityUnresolved)?
            .to_vec();
        let capacity = capacity_limits.iter().find(|limit| {
            limit.material_id() == output_material_id
        }).ok_or(RuntimeStateError::ProductInventoryCapacityUnresolved)?;
        if capacity.material_version() != output_material_version {
            return Err(RuntimeStateError::ProductInventoryCapacityMaterialMismatch);
        }
        if !capacity.maximum_amount().is_execution_ready() {
            return Err(RuntimeStateError::ProductInventoryCapacityUnresolved);
        }
        let maximum_product_amount = *capacity.maximum_amount().value()
            .ok_or(RuntimeStateError::ProductInventoryCapacityUnresolved)?;
        let mut product_entries = match product_owner.contents() {
            OrganismProductInventoryContents::Present(entries) => entries.clone(),
            OrganismProductInventoryContents::ExplicitlyAbsent => Vec::new(),
            OrganismProductInventoryContents::Unresolved => return Err(RuntimeStateError::ProductInventoryUnresolved),
        };
        let product_before = product_entries.iter().find(|entry| {
            entry.material_id() == output_material_id
        }).map(|entry| {
            if entry.material_version() != output_material_version {
                Err(RuntimeStateError::MaterialVersionMismatch)
            } else {
                Ok(entry.quantity())
            }
        }).transpose()?;
        let current_product_amount = match product_before {
            Some(MaterialQuantity::Amount(amount)) => amount,
            Some(_) => return Err(RuntimeStateError::ConversionRequiresMolarAmount),
            None => AmountOfSubstanceMol::new(0.0)?,
        };
        let output_after_amount = current_product_amount.checked_add(output_quantity)?;
        if output_after_amount.value() > maximum_product_amount.value() {
            return Err(RuntimeStateError::ProductInventoryCapacityExceeded);
        }
        if let Some(index) = product_entries.iter().position(|entry| entry.material_id() == output_material_id) {
            product_entries[index] = MaterialInventoryEntry::new(
                output_material_id.clone(), output_material_version,
                MaterialQuantity::Amount(output_after_amount),
            )?;
        } else {
            product_entries.push(MaterialInventoryEntry::new(
                output_material_id.clone(), output_material_version,
                MaterialQuantity::Amount(output_after_amount),
            )?);
        }
        let product_inventory = OrganismProductInventory::new(
            OrganismProductInventoryContents::Present(product_entries),
        ).map_err(RuntimeStateError::ResourcePool)?
            .with_capacity_limits(capacity_limits)
            .map_err(RuntimeStateError::ResourcePool)?;
        let materials = organism.materials().with_resources(resources)?
            .with_product_inventory(product_inventory)?;
        // Validate the decremented cytosol against the old R6 owner first,
        // then rebuild both together. Rebuilding materials first would
        // transiently compare the old free-substrate amount with the debited R6.
        let organism_with_updated_cytosol = organism.clone()
            .with_cytosol_state(updated_cytosol)?;
        let replacement = organism_with_updated_cytosol.with_materials(materials)?;
        let atp_after = replacement.materials().resources().atp_reserve().amount();
        let output_after = MaterialQuantity::Amount(output_after_amount);

        // All owner replacements have been built and validated. Publish to the
        // local candidate only after no fallible operation remains.
        self.organisms[organism_index] = replacement;
        Ok(MaterialConversionReceipt {
            organism_id: organism_id.clone(),
            input_material_id: input_material_id.clone(),
            input_material_version,
            input_quantity,
            input_quantity_before: input_before,
            input_quantity_after: input_after,
            output_material_id: output_material_id.clone(),
            output_material_version,
            output_quantity,
            output_quantity_before: product_before,
            output_quantity_after: output_after,
            atp_reserve_before: atp_before,
            atp_reserve_after: atp_after,
        })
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

/// A bounded transfer is accepted only when its typed transaction payload
/// matches the exact pool moved by the revision-pinned candidate builder.
impl VersionedState<SimulationRuntimeState> {

    /// Validate the exact three-owner partition candidate and publish it
    /// atomically with its typed transaction record.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_bounded_resource_pool_partition_candidate(
        &mut self,
        expected_basis: &SnapshotId,
        resulting_revision: SnapshotId,
        candidate: SimulationRuntimeState,
        organism_id: &OrganismId,
        source: InternalResourceType,
        first_destination: InternalResourceType,
        second_destination: InternalResourceType,
        profile_catalog: &ProfileCatalog,
        expected_catalog_version: &CatalogVersionId,
        profile_version: u32,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<(), BoundedPoolPartitionCommitError> {
        let record = transaction.aggregate_partition()
            .ok_or(BoundedPoolPartitionCommitError::MissingTypedPartitionRecord)?;
        let source_owner = format!("{}/R{}", organism_id.as_str(), source.ordinal());
        let first_owner = format!("{}/R{}", organism_id.as_str(), first_destination.ordinal());
        let second_owner = format!("{}/R{}", organism_id.as_str(), second_destination.ordinal());
        if source == first_destination || source == second_destination
            || first_destination == second_destination
            || record.source_owner_reference() != source_owner
            || record.first_destination_owner_reference() != first_owner
            || record.second_destination_owner_reference() != second_owner
            || record.definition_id() != transaction.definition_id().as_str()
            || record.definition_version() != transaction.definition_version()
            || request.input_references() != [source_owner.clone()]
            || request.target_references() != [first_owner.clone(), second_owner.clone()]
            || !transaction.matches_aggregate_partition(record)
        {
            return Err(BoundedPoolPartitionCommitError::TypedRecordMismatch);
        }
        if profile_catalog.catalog_version() != expected_catalog_version {
            return Err(BoundedPoolPartitionCommitError::ProfileCatalogNotRetained);
        }
        let profile_id = ProfileId::new(record.profile_id())
            .map_err(|_| BoundedPoolPartitionCommitError::ProfileMismatch)?;
        let profile = profile_catalog.resolve_profile(&profile_id, profile_version)
            .ok_or(BoundedPoolPartitionCommitError::ProfileVersionNotPinned)?;
        let definition_id = crate::identity::TransformationDefinitionId::new(record.definition_id())
            .map_err(|_| BoundedPoolPartitionCommitError::DefinitionMismatch)?;
        let definition = profile.resolve_aggregate_partition(&definition_id, record.definition_version())
            .ok_or(BoundedPoolPartitionCommitError::ProfileDefinitionNotRetained)?;
        if definition.definition_id() != transaction.definition_id()
            || definition.definition_version() != transaction.definition_version()
            || definition.profile_id() != &profile_id
        {
            return Err(BoundedPoolPartitionCommitError::TransformationDefinitionNotInRunProfile);
        }
        if transaction.commit_scope().len() != 1
            || !transaction.commit_scope().iter().any(|scope| {
                scope.domain() == CommitScopeDomain::Organism
                    && scope.reference() == organism_id.as_str()
            })
        {
            return Err(BoundedPoolPartitionCommitError::CommitScopeMismatch);
        }
        let expected_state_changes = [
            format!("partition:{}:source-debit", record.partition_id()),
            format!("partition:{}:first-credit", record.partition_id()),
            format!("partition:{}:second-credit", record.partition_id()),
        ];
        if transaction.state_changes().len() != expected_state_changes.len()
            || expected_state_changes.iter().any(|expected| {
                !transaction.state_changes().iter().any(|change| {
                    change.domain() == StateChangeDomain::OwnershipAllocation
                        && change.reference() == expected
                })
            })
        {
            return Err(BoundedPoolPartitionCommitError::StateChangeReferenceMismatch);
        }
        let conservation_reference = format!("conservation:aggregate-partition:{}", record.partition_id());
        if transaction.conservation_accounting_references().len() != 1
            || transaction.conservation_accounting_references().first().map(String::as_str)
                != Some(conservation_reference.as_str())
            || !transaction.phase_volume_effects().is_empty()
            || !record.side_effect_ledger().is_energy_neutral_and_cofactor_free()
        {
            return Err(BoundedPoolPartitionCommitError::ConservationReferenceMismatch);
        }

        if self.revision() != expected_basis {
            return Err(BoundedPoolPartitionCommitError::Candidate(RuntimeStateError::StaleSnapshot));
        }

        // Reconstruct the candidate from authoritative state and the typed
        // partition parameters. Equality proves the submitted candidate did
        // not overwrite a pre-existing destination, debit a different source,
        // or smuggle unrelated owner mutations into this one-scope transaction.
        let mut reconstructed_candidate = self.value().clone();
        reconstructed_candidate.stage_bounded_resource_pool_partition(
            organism_id,
            source,
            first_destination,
            second_destination,
            record.partition_id(),
            record.first_fraction(),
        ).map_err(BoundedPoolPartitionCommitError::Candidate)?;
        if reconstructed_candidate != candidate {
            return Err(BoundedPoolPartitionCommitError::TypedRecordMismatch);
        }

        let organism = candidate.organisms().iter()
            .find(|organism| organism.organism_id() == organism_id)
            .ok_or(BoundedPoolPartitionCommitError::Candidate(RuntimeStateError::OrganismNotFound))?;
        if organism.information().profile_binding()
            .is_some_and(|binding| binding.profile_id() != &profile_id)
        {
            return Err(BoundedPoolPartitionCommitError::ProfileMismatch);
        }
        let resources = organism.materials().resources();
        if !matches!(resources.pool(source).contents(), ResourcePoolContents::ExplicitlyAbsent) {
            return Err(BoundedPoolPartitionCommitError::TypedRecordMismatch);
        }
        let first_pool = match resources.pool(first_destination).contents() {
            ResourcePoolContents::Bounded(pool) => pool,
            _ => return Err(BoundedPoolPartitionCommitError::TypedRecordMismatch),
        };
        let second_pool = match resources.pool(second_destination).contents() {
            ResourcePoolContents::Bounded(pool) => pool,
            _ => return Err(BoundedPoolPartitionCommitError::TypedRecordMismatch),
        };
        if first_pool.partition_side() != Some(BoundedPoolPartitionSide::First)
            || second_pool.partition_side() != Some(BoundedPoolPartitionSide::Second)
            || !first_pool.has_complementary_partition_lineage(second_pool)
        {
            return Err(BoundedPoolPartitionCommitError::TypedRecordMismatch);
        }
        let lineage = first_pool.partition_lineage()
            .ok_or(BoundedPoolPartitionCommitError::TypedRecordMismatch)?;
        if lineage.partition_id() != record.partition_id() {
            return Err(BoundedPoolPartitionCommitError::TypedRecordMismatch);
        }
        let expected_record = AggregatePartitionRecord::new(
            lineage.partition_id(),
            record.definition_id(),
            record.definition_version(),
            record.profile_id(),
            source_owner,
            first_owner,
            second_owner,
            lineage.source_total(),
            first_pool.source_total(),
            second_pool.source_total(),
            lineage.source_unresolved_remainder(),
            first_pool.unresolved_remainder(),
            second_pool.unresolved_remainder(),
            lineage.first_fraction(),
            lineage.second_fraction(),
        ).map_err(|_| BoundedPoolPartitionCommitError::TypedRecordMismatch)?;
        if !transaction.matches_aggregate_partition(&expected_record)
            || record.source_total() != BoundedQuantitySnapshot::from_interval(lineage.source_total())
            || record.first_total() != BoundedQuantitySnapshot::from_interval(first_pool.source_total())
            || record.second_total() != BoundedQuantitySnapshot::from_interval(second_pool.source_total())
            || record.source_unresolved_remainder() != BoundedQuantitySnapshot::from_interval(lineage.source_unresolved_remainder())
            || record.first_unresolved_remainder() != BoundedQuantitySnapshot::from_interval(first_pool.unresolved_remainder())
            || record.second_unresolved_remainder() != BoundedQuantitySnapshot::from_interval(second_pool.unresolved_remainder())
            || record.first_fraction() != lineage.first_fraction()
            || record.second_fraction() != lineage.second_fraction()
        {
            return Err(BoundedPoolPartitionCommitError::TypedRecordMismatch);
        }
        self.commit_aggregate_partition(
            expected_basis, resulting_revision, candidate, request, execution, transaction,
        ).map_err(BoundedPoolPartitionCommitError::AtomicCommit)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn commit_bounded_resource_pool_transfer_candidate(
        &mut self,
        expected_basis: &SnapshotId,
        resulting_revision: SnapshotId,
        organism_id: &OrganismId,
        source: InternalResourceType,
        destination: InternalResourceType,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<(), BoundedPoolTransferCommitError> {
        let record = transaction.bounded_pool_transfer()
            .ok_or(BoundedPoolTransferCommitError::MissingTypedTransferRecord)?;
        let (source_owner, destination_owner) = (
            format!("{}/R{}", organism_id.as_str(), source.ordinal()),
            format!("{}/R{}", organism_id.as_str(), destination.ordinal()),
        );
        if record.organism_id() != organism_id.as_str()
            || record.source_resource_ordinal() != source.ordinal()
            || record.destination_resource_ordinal() != destination.ordinal()
            || record.source_owner_reference() != source_owner
            || record.destination_owner_reference() != destination_owner
        {
            return Err(BoundedPoolTransferCommitError::TypedRecordMismatch);
        }
        if transaction.commit_scope().len() != 1
            || transaction.state_changes().len() != 1
            || transaction.conservation_accounting_references().len() != 1
            || !transaction.phase_volume_effects().is_empty()
            || request.input_references().len() != 1
            || request.target_references().len() != 1
            || request.input_references().first().map(String::as_str) != Some(source_owner.as_str())
            || request.target_references().first().map(String::as_str) != Some(destination_owner.as_str())
        {
            return Err(BoundedPoolTransferCommitError::TypedRecordMismatch);
        }
        if !transaction.commit_scope().iter().any(|scope| {
            scope.domain() == CommitScopeDomain::Organism && scope.reference() == organism_id.as_str()
        }) {
            return Err(BoundedPoolTransferCommitError::CommitScopeMismatch);
        }
        if !transaction.state_changes().iter().any(|change| {
            change.domain() == StateChangeDomain::OwnershipAllocation
                && change.reference() == record.state_change_reference()
        }) {
            return Err(BoundedPoolTransferCommitError::StateChangeReferenceMismatch);
        }
        if !transaction.conservation_accounting_references().iter().any(|reference| {
            reference == record.conservation_reference()
        }) {
            return Err(BoundedPoolTransferCommitError::ConservationReferenceMismatch);
        }
        let (candidate, moved_pool) = self.stage_bounded_resource_pool_transfer_candidate(
            expected_basis, organism_id, source, destination,
        ).map_err(BoundedPoolTransferCommitError::Candidate)?;
        let expected_record = BoundedPoolTransferRecord::new(
            organism_id.as_str(), source.ordinal(), destination.ordinal(),
            source_owner, destination_owner, record.state_change_reference(),
            record.conservation_reference(), &moved_pool,
        ).map_err(|_| BoundedPoolTransferCommitError::TypedRecordMismatch)?;
        if !transaction.matches_bounded_pool_transfer(&expected_record) {
            return Err(BoundedPoolTransferCommitError::TypedRecordMismatch);
        }
        self.commit_bounded_pool_transfer(expected_basis, resulting_revision, candidate, request, execution, transaction)
            .map_err(BoundedPoolTransferCommitError::AtomicCommit)
    }
}

/// Stage a D1 proposal against the exact VersionedState snapshot it evaluated.
/// The proposal's environmental and internal evidence is revalidated against
/// the current authoritative owners before a candidate is returned.
impl VersionedState<SimulationRuntimeState> {
    /// Build a proof-bound aggregate chemistry candidate only from the exact
    /// snapshot that supplied the proof. The caller still publishes through
    /// the shared transaction coordinator; stale state is rejected before
    /// any candidate mutation is attempted.
    pub fn stage_verified_aggregate_chemical_effect_candidate(
        &self,
        expected_snapshot: &SnapshotId,
        effect: &VerifiedAggregateChemicalEffect,
        profile_catalog: &ProfileCatalog,
        profile_version: u32,
        material_catalog: &MaterialCatalog,
    ) -> Result<SimulationRuntimeState, AggregateChemicalEffectStageError> {
        if self.revision() != expected_snapshot
            || effect.proposal().feasible_set_evidence().source_snapshot_ref()
                != expected_snapshot.as_str()
        {
            return Err(AggregateChemicalEffectStageError::Runtime(RuntimeStateError::StaleSnapshot));
        }
        let mut candidate = self.value().clone();
        candidate.stage_verified_aggregate_chemical_effect(
            effect, profile_catalog, profile_version, material_catalog,
        )?;
        Ok(candidate)
    }

    /// Build a bounded refinement candidate against the exact authoritative
    /// revision. The authoritative state remains untouched until normal commit.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn stage_bounded_resource_pool_refinement_candidate(
        &self,
        expected_basis: &SnapshotId,
        organism_id: &OrganismId,
        resource_type: InternalResourceType,
        policy: AdaptiveResolutionPolicy,
        composition: &BoundedComposition,
        evidence: CompositionEvidence,
        catalog: &crate::material::MaterialCatalog,
    ) -> Result<(SimulationRuntimeState, BoundedMixedResolutionPool), RuntimeStateError> {
        if self.revision() != expected_basis {
            return Err(RuntimeStateError::StaleSnapshot);
        }
        let mut candidate = self.value().clone();
        let bounded = candidate.stage_bounded_resource_pool_refinement(
            organism_id, resource_type, policy, composition, evidence, catalog,
        )?;
        Ok((candidate, bounded))
    }

    /// Build an indivisible whole-pool ownership-transfer candidate. No
    /// constituent allocation can be withdrawn through this operation.
    /// Build a three-owner partition candidate against the exact authoritative
    /// revision. The candidate removes the source pool and installs both
    /// complementary bounded destinations; authoritative state is untouched.
    #[allow(clippy::too_many_arguments)]
    pub fn stage_bounded_resource_pool_partition_candidate(
        &self,
        expected_basis: &SnapshotId,
        organism_id: &OrganismId,
        source: InternalResourceType,
        first_destination: InternalResourceType,
        second_destination: InternalResourceType,
        partition_id: &str,
        first_fraction: f64,
    ) -> Result<(SimulationRuntimeState, BoundedMixedResolutionPool, BoundedMixedResolutionPool), RuntimeStateError> {
        if self.revision() != expected_basis {
            return Err(RuntimeStateError::StaleSnapshot);
        }
        let mut candidate = self.value().clone();
        let (first, second) = candidate.stage_bounded_resource_pool_partition(
            organism_id, source, first_destination, second_destination,
            partition_id, first_fraction,
        )?;
        Ok((candidate, first, second))
    }

    pub fn stage_bounded_resource_pool_transfer_candidate(
        &self,
        expected_basis: &SnapshotId,
        organism_id: &OrganismId,
        source: InternalResourceType,
        destination: InternalResourceType,
    ) -> Result<(SimulationRuntimeState, BoundedMixedResolutionPool), RuntimeStateError> {
        if self.revision() != expected_basis {
            return Err(RuntimeStateError::StaleSnapshot);
        }
        let mut candidate = self.value().clone();
        let bounded = candidate.stage_bounded_resource_pool_transfer(
            organism_id, source, destination,
        )?;
        Ok((candidate, bounded))
    }

    /// Build a refinement candidate against the exact authoritative revision.
    /// The caller supplies the normal transaction metadata to VersionedState::commit;
    /// this method never publishes or mutates the authoritative value.
    pub(crate) fn stage_adaptive_resource_pool_refinement_candidate(
        &self,
        expected_basis: &SnapshotId,
        organism_id: &OrganismId,
        resource_type: InternalResourceType,
        policy: AdaptiveResolutionPolicy,
        catalog: &crate::material::MaterialCatalog,
    ) -> Result<SimulationRuntimeState, RuntimeStateError> {
        if self.revision() != expected_basis {
            return Err(RuntimeStateError::StaleSnapshot);
        }
        let mut candidate = self.value().clone();
        candidate.stage_adaptive_resource_pool_refinement(
            organism_id, resource_type, policy, catalog,
        )?;
        Ok(candidate)
    }

    /// Build a coarsening candidate against the exact authoritative revision.
    /// Publication remains the responsibility of the existing transaction commit.
    pub(crate) fn stage_mixed_resource_pool_coarsening_candidate(
        &self,
        expected_basis: &SnapshotId,
        organism_id: &OrganismId,
        resource_type: InternalResourceType,
        policy: AdaptiveResolutionPolicy,
    ) -> Result<SimulationRuntimeState, RuntimeStateError> {
        if self.revision() != expected_basis {
            return Err(RuntimeStateError::StaleSnapshot);
        }
        let mut candidate = self.value().clone();
        candidate.stage_mixed_resource_pool_coarsening(
            organism_id, resource_type, policy,
        )?;
        Ok(candidate)
    }

    pub(crate) fn stage_identified_resource_pool_coarsening_candidate(
        &self,
        expected_basis: &SnapshotId,
        organism_id: &OrganismId,
        resource_type: InternalResourceType,
        policy: AdaptiveResolutionPolicy,
        evidence: crate::resolution::CompositionEvidence,
    ) -> Result<SimulationRuntimeState, RuntimeStateError> {
        if self.revision() != expected_basis {
            return Err(RuntimeStateError::StaleSnapshot);
        }
        let mut candidate = self.value().clone();
        candidate.stage_identified_resource_pool_coarsening(
            organism_id, resource_type, policy, evidence,
        )?;
        Ok(candidate)
    }

    /// Execute the shared transformation staging path and publish its complete
    /// candidate through the one AUD-089 transaction boundary.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_transformation_candidate(
        &mut self,
        expected_snapshot: &SnapshotId,
        resulting_revision: SnapshotId,
        definition: &TransformationDefinition,
        proposal: &TransformationProposal,
        atp_owner_ref: Option<&str>,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<(), TransformationCommitError> {
        if request.id() != proposal.request_id()
            || request.definition_id() != definition.id()
            || request.definition_version() != definition.version_label()
        {
            return Err(TransformationCommitError::RequestDefinitionMismatch);
        }
        let candidate = self.stage_transformation_effects_candidate(
            expected_snapshot, definition, proposal, atp_owner_ref,
        ).map_err(TransformationCommitError::Candidate)?;
        self.commit(
            expected_snapshot, resulting_revision, candidate,
            request, execution, transaction,
        ).map_err(TransformationCommitError::Commit)
    }

    /// Commit a D3 transformation with its gradient-energy debit staged
    /// into the same candidate as all declared material/phase effects.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_d3_transformation_candidate(
        &mut self,
        expected_snapshot: &SnapshotId,
        resulting_revision: SnapshotId,
        definition: &TransformationDefinition,
        proposal: &TransformationProposal,
        atp_owner_ref: Option<&str>,
        organism_id: &OrganismId,
        contract: &D3ProtonCoupledExportContract,
        gradient: &D3ProtonElectrochemicalGradientState,
        proton_amount: AmountOfSubstanceMol,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<EnergyJoule, TransformationCommitError> {
        if request.id() != proposal.request_id()
            || request.definition_id() != definition.id()
            || request.definition_version() != definition.version_label()
        {
            return Err(TransformationCommitError::RequestDefinitionMismatch);
        }
        if !contract.is_execution_ready()
            || definition.profile_id() != contract.profile_id()
        {
            return Err(TransformationCommitError::D3ContractNotExecutionReady);
        }
        if !definition.required_capabilities().contains(&(
            contract.capability_id().clone(),
            contract.capability_version(),
        ))
            || definition.category() != crate::transformation::TransformationFunctionalCategory::AcquisitionAndRelease
            || definition.accounting() != crate::transformation::TransformationAccountingRule::MultiMaterialIdentityPreservingTransfer
        {
            return Err(TransformationCommitError::D3DefinitionMismatch);
        }
        let lactate = contract.lactate();
        let proton = contract.proton();
        if proposal.input_effects().len() != 2 || proposal.output_effects().len() != 2 {
            return Err(TransformationCommitError::D3DefinitionMismatch);
        }
        let mut lactate_source = false;
        let mut proton_source = false;
        let mut lactate_destination = None;
        let mut proton_destination = None;
        let mut declared_proton_amount = None;
        let mut proton_ratio_matches = false;
        for effect in proposal.input_effects() {
            let port = definition.inputs().iter().find(|port| port.id() == effect.port_id())
                .ok_or(TransformationCommitError::D3DefinitionMismatch)?;
            if effect.material().material_id() == lactate.material_id()
                && effect.material().material_version() == lactate.material_version()
                && port.location() == TransformationAccountingLocation::OrganismProductInventory
                && effect.owner_ref() == format!("{}/products", organism_id.as_str())
            {
                lactate_source = true;
            }
            if effect.material().material_id() == proton.material_id()
                && effect.material().material_version() == proton.material_version()
                && port.location() == TransformationAccountingLocation::OrganismCytosolicSolutes
                && effect.owner_ref() == format!("{}/cytosol", organism_id.as_str())
            {
                proton_source = true;
                proton_ratio_matches = contract.proton_per_lactate().value().is_some_and(|ratio| {
                    port.stoichiometric_coefficient().numerator() == ratio.protons()
                        && port.stoichiometric_coefficient().denominator() == ratio.lactate()
                });
                declared_proton_amount = match effect.quantity() {
                    MaterialQuantity::Amount(amount) => Some(amount),
                    _ => return Err(TransformationCommitError::D3DefinitionMismatch),
                };
            }
        }
        for effect in proposal.output_effects() {
            let port = definition.outputs().iter().find(|port| port.id() == effect.port_id())
                .ok_or(TransformationCommitError::D3DefinitionMismatch)?;
            if port.location() != TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous) {
                continue;
            }
            if effect.material().material_id() == lactate.material_id()
                && effect.material().material_version() == lactate.material_version()
            {
                lactate_destination = Some(effect.owner_ref().to_owned());
            }
            if effect.material().material_id() == proton.material_id()
                && effect.material().material_version() == proton.material_version()
            {
                proton_destination = Some(effect.owner_ref().to_owned());
            }
        }
        if !lactate_source || !proton_source || !proton_ratio_matches
            || lactate_destination.is_none()
            || lactate_destination != proton_destination
            || declared_proton_amount != Some(proton_amount)
            || !transaction.state_changes().iter().any(|change| change.domain() == StateChangeDomain::Energy)
            || !transaction.commit_scope().iter().any(|scope| scope.domain() == CommitScopeDomain::Organism && scope.reference() == organism_id.as_str())
        {
            return Err(TransformationCommitError::D3DefinitionMismatch);
        }
        let destination_id = lactate_destination.as_deref()
            .ok_or(TransformationCommitError::D3DefinitionMismatch)?;
        if transaction.state_changes().iter().filter(|change| change.domain() == StateChangeDomain::MaterialInventory).count() < 4
            || !transaction.commit_scope().iter().any(|scope| {
                scope.domain() == CommitScopeDomain::Environment && scope.reference() == destination_id
            })
        {
            return Err(TransformationCommitError::D3DefinitionMismatch);
        }
        let organism = self.value().organisms().iter()
            .find(|organism| organism.organism_id() == organism_id)
            .ok_or(TransformationCommitError::D3DefinitionMismatch)?;
        let destination_patch = self.value().world().patches().iter()
            .find(|patch| patch.id().as_str() == destination_id)
            .ok_or(TransformationCommitError::D3DefinitionMismatch)?;
        if !organism.spatial_state().footprint().contains(destination_patch.coordinate()) {
            return Err(TransformationCommitError::D3DefinitionMismatch);
        }
        let mut candidate = self.stage_transformation_effects_candidate(
            expected_snapshot, definition, proposal, atp_owner_ref,
        ).map_err(TransformationCommitError::Candidate)?;
        let work = candidate.stage_d3_gradient_energy_debit(
            organism_id, contract, gradient, expected_snapshot,
            resulting_revision.clone(), proton_amount,
        ).map_err(TransformationCommitError::Candidate)?;
        self.commit(
            expected_snapshot, resulting_revision, candidate,
            request, execution, transaction,
        ).map_err(TransformationCommitError::Commit)?;
        Ok(work)
    }

    /// Build a complete transformation candidate from the exact evaluated
    /// snapshot. The candidate is isolated until the caller publishes it with
    /// the shared AUD-089 commit coordinator.
    pub fn stage_transformation_effects_candidate(
        &self,
        expected_snapshot: &SnapshotId,
        definition: &TransformationDefinition,
        proposal: &TransformationProposal,
        atp_owner_ref: Option<&str>,
    ) -> Result<SimulationRuntimeState, RuntimeStateError> {
        if self.revision() != expected_snapshot || proposal.snapshot_id() != expected_snapshot {
            return Err(RuntimeStateError::StaleSnapshot);
        }
        let mut candidate = self.value().clone();
        candidate.stage_transformation_effects(definition, proposal, atp_owner_ref)?;
        Ok(candidate)
    }

    /// Stage one snapshot-pinned R6-to-product conversion. The candidate is
    /// isolated from authoritative state and must still be published through
    /// the shared AUD-089 commit coordinator.
    #[allow(clippy::too_many_arguments)]
    pub fn stage_r6_to_product_inventory_conversion_candidate(
        &self,
        expected_snapshot: &SnapshotId,
        organism_id: &OrganismId,
        input_material_id: &MaterialDefinitionId,
        input_material_version: u32,
        input_quantity: AmountOfSubstanceMol,
        output_material_id: &MaterialDefinitionId,
        output_material_version: u32,
        output_quantity: AmountOfSubstanceMol,
        atp_effect: TransformationAtpEffect,
    ) -> Result<(SimulationRuntimeState, MaterialConversionReceipt), RuntimeStateError> {
        if self.revision() != expected_snapshot {
            return Err(RuntimeStateError::StaleSnapshot);
        }
        let mut candidate = self.value().clone();
        let receipt = candidate.stage_r6_to_product_inventory_conversion(
            organism_id, input_material_id, input_material_version, input_quantity,
            output_material_id, output_material_version, output_quantity, atp_effect,
        )?;
        Ok((candidate, receipt))
    }

    pub fn stage_d1_acquisition_candidate(
        &self,
        proposal: &D1AcquisitionProposal,
        source_coordinate: PatchCoordinate,
    ) -> Result<(SimulationRuntimeState, MaterialTransferReceipt), D1ProposalApplicationError> {
        if self.revision() != proposal.snapshot_id() {
            return Err(D1ProposalApplicationError::StaleSnapshot);
        }
        let mut candidate = self.value().clone();
        let patch = candidate.world().patch_at(source_coordinate)
            .ok_or(D1ProposalApplicationError::Runtime(
                RuntimeStateError::Environment(EnvironmentError::CoordinateNotPresent),
            ))?;
        if patch.id() != proposal.source_patch_id() {
            return Err(D1ProposalApplicationError::SourcePatchMismatch);
        }
        PatchBoundExternalFreeSubstrate::new(
            patch,
            self.revision().clone(),
            proposal.external_state().clone(),
        ).map_err(D1ProposalApplicationError::ExternalSource)?;

        let external_amount = proposal.external_state().amount()
            .ok_or(D1ProposalApplicationError::MissingProposalAmount)?;
        let uptake_amount = proposal.amount().value()
            .ok_or(D1ProposalApplicationError::MissingProposalAmount)?;
        if uptake_amount.value() > external_amount.value() {
            return Err(D1ProposalApplicationError::UptakeExceedsObservedFreeSubstrate);
        }

        let organism = candidate.organisms().iter()
            .find(|organism| organism.organism_id() == proposal.organism_id())
            .ok_or(D1ProposalApplicationError::Runtime(RuntimeStateError::OrganismNotFound))?;
        let internal_state = organism.cytosol()
            .and_then(|cytosol| cytosol.free_substrate_state(
                proposal.material_id(), proposal.material_version(),
            ))
            .ok_or(D1ProposalApplicationError::InternalSourceMismatch)?;
        if &internal_state != proposal.internal_state() {
            return Err(D1ProposalApplicationError::InternalSourceMismatch);
        }

        let FunctionalMachineryContents::Present(realizers) = organism.machinery().contents() else {
            return Err(D1ProposalApplicationError::CapabilityRealizerMismatch);
        };
        let Some(realizer) = realizers.iter().find(|realizer| {
            realizer.capability_id() == proposal.capability_id()
        }) else {
            return Err(D1ProposalApplicationError::CapabilityRealizerMismatch);
        };
        if realizer.class() != FunctionalMachineryClass::Fm02GlucoseAcquisition
            || realizer.condition() != FunctionalRealizerCondition::Functional
            || realizer.host_structure() != proposal.host_structure_id()
        {
            return Err(D1ProposalApplicationError::CapabilityRealizerMismatch);
        }
        // D1 is a membrane-mediated acquisition capability. A matching FM-02
        // label and host ID are insufficient if the referenced host is not an
        // intact, functional cytoplasmic membrane in the current organism state.
        let host_structure_is_functional_membrane =
            has_functional_d1_membrane_host(organism, proposal.host_structure_id());
        if !host_structure_is_functional_membrane {
            return Err(D1ProposalApplicationError::CapabilityRealizerMismatch);
        }
        let Some(instance) = organism.machinery().capability_instances().iter().find(|instance| {
            instance.capability_id() == proposal.capability_id()
        }) else {
            return Err(D1ProposalApplicationError::CapabilityRealizerMismatch);
        };
        if instance.definition_version() != proposal.capability_definition_version()
            || instance.profile_id() != proposal.profile_id()
            || instance.host_structure() != proposal.host_structure_id()
            || !instance.expression().is_execution_ready()
            || instance.expression().relative_abundance().is_none_or(|value| value <= 0.0)
        {
            return Err(D1ProposalApplicationError::CapabilityRealizerMismatch);
        }

        let organism_index = candidate.organisms().iter()
            .position(|organism| organism.organism_id() == proposal.organism_id())
            .ok_or(D1ProposalApplicationError::Runtime(RuntimeStateError::OrganismNotFound))?;
        let current_cytosol = candidate.organisms()[organism_index].cytosol()
            .ok_or(D1ProposalApplicationError::InternalSourceMismatch)?;
        let updated_cytosol = current_cytosol.with_free_substrate_increment(
            proposal.material_id(), proposal.material_version(), proposal.amount(),
        ).map_err(D1ProposalApplicationError::CytosolUpdate)?;

        let receipt = candidate.stage_material_transfer_to_r6(
            source_coordinate,
            proposal.organism_id(),
            proposal.material_id(),
            proposal.material_version(),
            MaterialQuantity::Amount(*uptake_amount),
        )?;
        let updated_organism = candidate.organisms()[organism_index].clone()
            .with_cytosol_state(updated_cytosol)
            .map_err(D1ProposalApplicationError::OrganismRevalidation)?;
        candidate.organisms[organism_index] = updated_organism;
        Ok((candidate, receipt))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransformationCommitError {
    RequestDefinitionMismatch,
    D3ContractNotExecutionReady,
    D3DefinitionMismatch,
    Candidate(RuntimeStateError),
    Commit(AtomicCommitError),
}

impl fmt::Display for TransformationCommitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RequestDefinitionMismatch => f.write_str("operation request, proposal and transformation definition identities do not match"),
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
        if material_quantity_is_zero(updated) {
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

fn material_quantity_is_positive(quantity: MaterialQuantity) -> bool {
    match quantity {
        MaterialQuantity::Amount(value) => value.value() > 0.0,
        MaterialQuantity::Mass(value) => value.value() > 0.0,
        MaterialQuantity::Count(value) => value > 0,
    }
}

fn material_quantity_is_zero(quantity: MaterialQuantity) -> bool {
    match quantity {
        MaterialQuantity::Amount(value) => value.value() == 0.0,
        MaterialQuantity::Mass(value) => value.value() == 0.0,
        MaterialQuantity::Count(value) => value == 0,
    }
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
        }
    }
}
impl std::error::Error for RuntimeStateError {}


#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{
        d3::{D3GradientEnergyReserve, D3ProtonCoupledExportContract, D3ProtonElectrochemicalGradientState, D3ProtonGradientDirection, D3ProtonLactateRatio},
        capability::{CapabilitySubstrateReference, EvidenceValue, TransportResponseLawReference},
        configuration::{ParameterProvenance, ParameterStatus},
        operation_execution::OperationExecution,
        request::{OperationRequest, OperationRequestOrigin, OperationRequestOutcome},
        transaction::{CommitScopeDomain, CommitScopeReference, StateChangeDomain, StateChangeReference, Transaction, VersionedState},
        environment::{
            BoundaryCondition, EnvironmentalConditions, OrganismHeading, OrganismSpatialState,
            Patch, SpatialFootprint, WorldGeometry, WorldOrigin, WorldPosition,
        },
        identity::{CapabilityId, GenomeId, GenomeVersionId, MaterialDefinitionId, OperationExecutionId, OperationRequestId, OrganismId, PatchId, ProfileId, SnapshotId, StructureId, TransactionId, TransformationDefinitionId, WorldId},
        organism::{
            AcquiredMaterialContents, AcquiredMaterialInventory, AtpReserve,
            BiologicalConditionState, FunctionalMachineryClass, FunctionalMachineryContents,
            FunctionalRealizerCondition, FunctionalRealizerState, OrganismConditionContents,
            OrganismConditionState, OrganismInformationContents, OrganismInformationState,
            OrganismMachineryState, OrganismMaterialState, OrganismResourceState,
            OrganismProductInventory, OrganismProductInventoryContents, OrganismCytosolicSoluteInventory,
            OrganismStructureContents, OrganismStructureState, OrganismLifecycleState,
            GenomeProfileBinding, HeritableInformationState, InformationIntegrity,
            MaterialDefinitionReference, PeptidoglycanCarrierContents, ResourcePoolState,
            StructureComposition, StructureKind, StructureState, StructuralFunction,
            StructuralIntegrity,
        },
        quantity::{
            AmountOfSubstanceMol, LengthMetre, MassKg, MaterialQuantity, PhValue,
            PressurePascal, TemperatureKelvin, MaterialQuantityBasis,
        },
        transformation::{
            TransformationAccountingRule,
            TransformationFunctionalCategory, TransformationInputDisposition,
            TransformationInputEffect, TransformationInputPort, TransformationKineticSpecification,
            TransformationOutputEffect, TransformationOutputKind, TransformationOutputPort,
            TransformationAtpSpecification, TransformationProposal, TransformationMaterialTransfer, RationalCoefficient,
        },
    };

    fn inventory_entry(id: &str, quantity: MaterialQuantity) -> MaterialInventoryEntry {
        MaterialInventoryEntry::new(MaterialDefinitionId::new(id).unwrap(), 1, quantity).unwrap()
    }

    fn world_with_phase(phase: Option<PatchMaterialPhase>) -> World {
        let geometry = WorldGeometry::new(
            LengthMetre::new(1.0).unwrap(),
            LengthMetre::new(2.0).unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
        ).unwrap();
        let glucose = MaterialDefinitionId::new("material:glucose").unwrap();
        let patch = Patch::new(
            PatchId::new("patch:0").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![inventory_entry(
                "material:glucose",
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
            )],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(293.15).unwrap(),
                PhValue::new(7.0).unwrap(),
                Some(PressurePascal::new(101_325.0).unwrap()),
            ),
        ).unwrap();
        let patch = if let Some(phase) = phase {
            patch.with_phase_material_inventories(vec![
                PhaseMaterialInventoryEntry::new(
                    glucose, 1, phase,
                    MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
                ).unwrap(),
            ]).unwrap()
        } else {
            patch
        };
        World::new(
            WorldId::new("world:test").unwrap(),
            geometry,
            BoundaryCondition::Closed,
            vec![patch],
        ).unwrap()
    }

    fn world_with_d3_aqueous_destination() -> World {
        let geometry = WorldGeometry::new(
            LengthMetre::new(1.0).unwrap(),
            LengthMetre::new(2.0).unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
        ).unwrap();
        let lactate = MaterialDefinitionId::new("material:lactate-equivalent").unwrap();
        let proton = MaterialDefinitionId::new("material:proton-equivalent").unwrap();
        let initial = AmountOfSubstanceMol::new(0.1).unwrap();
        let patch = Patch::new(
            PatchId::new("patch:0").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![
                inventory_entry("material:lactate-equivalent", MaterialQuantity::Amount(initial)),
                inventory_entry("material:proton-equivalent", MaterialQuantity::Amount(initial)),
            ],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(293.15).unwrap(),
                PhValue::new(7.0).unwrap(),
                Some(PressurePascal::new(101_325.0).unwrap()),
            ),
        ).unwrap().with_phase_material_inventories(vec![
            PhaseMaterialInventoryEntry::new(
                lactate, 1, PatchMaterialPhase::Aqueous, MaterialQuantity::Amount(initial),
            ).unwrap(),
            PhaseMaterialInventoryEntry::new(
                proton, 1, PatchMaterialPhase::Aqueous, MaterialQuantity::Amount(initial),
            ).unwrap(),
        ]).unwrap();
        World::new(
            WorldId::new("world:d3-test").unwrap(), geometry,
            BoundaryCondition::Closed, vec![patch],
        ).unwrap()
    }

    fn world_with_phase_volumes() -> World {
        let geometry = WorldGeometry::new(
            LengthMetre::new(1.0).unwrap(),
            LengthMetre::new(2.0).unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
        ).unwrap();
        let patch = Patch::new(
            PatchId::new("patch:0").unwrap(),
            PatchCoordinate::new(0, 0),
            Vec::new(),
            EnvironmentalConditions::new(
                TemperatureKelvin::new(293.15).unwrap(),
                PhValue::new(7.0).unwrap(),
                Some(PressurePascal::new(101_325.0).unwrap()),
            ),
        ).unwrap().with_phase_volumes(PatchPhaseVolumes::new(
            VolumeCubicMetre::new(0.2).unwrap(),
            VolumeCubicMetre::new(0.1).unwrap(),
            VolumeCubicMetre::new(0.05).unwrap(),
            VolumeCubicMetre::new(0.1).unwrap(),
            Some(VolumeCubicMetre::new(0.2).unwrap()),
        ).unwrap());
        World::new(
            WorldId::new("world:volume-test").unwrap(),
            geometry,
            BoundaryCondition::Closed,
            vec![patch],
        ).unwrap()
    }

    fn world_with_two_phase_volume_patches() -> World {
        let geometry = WorldGeometry::new(
            LengthMetre::new(1.0).unwrap(),
            LengthMetre::new(2.0).unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
        ).unwrap();
        let conditions = EnvironmentalConditions::new(
            TemperatureKelvin::new(293.15).unwrap(),
            PhValue::new(7.0).unwrap(),
            Some(PressurePascal::new(101_325.0).unwrap()),
        );
        let make_patch = |id: &str, q: i32| Patch::new(
            PatchId::new(id).unwrap(),
            PatchCoordinate::new(q, 0),
            Vec::new(),
            conditions,
        ).unwrap().with_phase_volumes(PatchPhaseVolumes::new(
            VolumeCubicMetre::new(0.2).unwrap(),
            VolumeCubicMetre::new(0.1).unwrap(),
            VolumeCubicMetre::new(0.05).unwrap(),
            VolumeCubicMetre::new(0.1).unwrap(),
            Some(VolumeCubicMetre::new(0.2).unwrap()),
        ).unwrap());
        World::new(
            WorldId::new("world:two-volume-patches").unwrap(),
            geometry,
            BoundaryCondition::Closed,
            vec![make_patch("patch:0", 0), make_patch("patch:1", 1)],
        ).unwrap()
    }

    fn world() -> World {
        world_with_phase(Some(PatchMaterialPhase::Aqueous))
    }

    fn organism_with_d3_gradient_reserve(amount_j: f64, snapshot: &SnapshotId) -> OrganismStateAggregate {
        let base = organism(ResourcePoolContents::ExplicitlyAbsent);
        let organism_id = base.organism_id().clone();
        let profile_id = ProfileId::new("profile:d3-runtime-test").unwrap();
        let mut pools = base.materials().resources().pools().to_vec();
        pools[9] = ResourcePoolState::new(
            InternalResourceType::HeritableInformationMaterial,
            ResourcePoolContents::Present(vec![inventory_entry("material:r10-carrier", MaterialQuantity::Count(1))]),
        ).unwrap();
        let resources = OrganismResourceState::new(
            pools, base.materials().resources().atp_reserve(),
        ).unwrap();
        let materials = base.materials().with_resources(resources).unwrap();
        let products = OrganismProductInventory::new(OrganismProductInventoryContents::Present(vec![
            inventory_entry("material:lactate-equivalent", MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap())),
        ])).unwrap();
        let materials = materials.with_product_inventory(products).unwrap();
        let cytosol = OrganismCytosolicSoluteInventory::new(OrganismProductInventoryContents::Present(vec![
            inventory_entry("material:proton-equivalent", MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap())),
        ])).unwrap();
        let materials = materials.with_cytosolic_solutes(cytosol).unwrap();
        let proton = CapabilitySubstrateReference::new(
            MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1,
        ).unwrap();
        let reserve = D3GradientEnergyReserve::new(
            organism_id.clone(), profile_id.clone(), proton,
            snapshot.clone(), EnergyJoule::new(amount_j).unwrap(),
        ).unwrap();
        let materials = materials.with_d3_gradient_energy_reserve(reserve).unwrap();
        let information = OrganismInformationState::new(
            OrganismInformationContents::Present(HeritableInformationState::new(
                GenomeId::new("genome:d3-test").unwrap(),
                GenomeVersionId::new("genome-version:d3-test-1").unwrap(),
                InformationIntegrity::Intact,
                vec![MaterialDefinitionReference::new(
                    MaterialDefinitionId::new("material:r10-carrier").unwrap(), 1,
                ).unwrap()],
            ).unwrap()),
            &materials,
        ).unwrap().with_profile_binding(GenomeProfileBinding::new(
            GenomeId::new("genome:d3-test").unwrap(),
            GenomeVersionId::new("genome-version:d3-test-1").unwrap(),
            profile_id,
        )).unwrap();
        OrganismStateAggregate::new(
            organism_id, base.spatial_state().clone(), materials,
            base.structures().clone(), base.machinery().clone(),
            information, base.condition().clone(),
        ).unwrap()
    }

    fn d3_test_evidence_with_status<T>(
        profile: &ProfileId, value: T, unit: &str, label: &str, status: ParameterStatus,
    ) -> EvidenceValue<T> {
        let provenance = ParameterProvenance::new(
            unit, format!("evidence:{label}"), format!("D3 runtime test evidence: {label}"), profile.clone(),
        ).unwrap();
        EvidenceValue::new(status, Some(value), provenance, profile).unwrap()
    }

    fn d3_test_contract() -> D3ProtonCoupledExportContract {
        d3_test_contract_with_status(ParameterStatus::Approved)
    }

    fn d3_test_contract_with_status(status: ParameterStatus) -> D3ProtonCoupledExportContract {
        let profile = ProfileId::new("profile:d3-runtime-test").unwrap();
        D3ProtonCoupledExportContract::new(
            profile.clone(),
            CapabilityId::new("capability:d3-export").unwrap(),
            1,
            CapabilitySubstrateReference::new(MaterialDefinitionId::new("material:lactate-equivalent").unwrap(), 1).unwrap(),
            CapabilitySubstrateReference::new(MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1).unwrap(),
            d3_test_evidence_with_status(&profile, "profile-d3-transporter".to_owned(), "1", "transporter", status),
            d3_test_evidence_with_status(&profile, D3ProtonLactateRatio::new(1, 1).unwrap(), "mol/mol", "ratio", status),
            d3_test_evidence_with_status(&profile, D3ProtonGradientDirection::OutwardFavourable, "direction", "direction", status),
            d3_test_evidence_with_status(&profile, TransportResponseLawReference::new(
                "law:d3-runtime-test", 1, "profile-supported D3 runtime test response law",
            ).unwrap(), "1", "response-law", status),
        ).unwrap()
    }

    fn d3_test_gradient(snapshot: &SnapshotId) -> D3ProtonElectrochemicalGradientState {
        let profile = ProfileId::new("profile:d3-runtime-test").unwrap();
        let evidence = EvidenceValue::new(
            ParameterStatus::Approved, Some(20.0),
            ParameterProvenance::new("J/mol", "evidence:d3-gradient", "D3 runtime test gradient", profile.clone()).unwrap(),
            &profile,
        ).unwrap();
        D3ProtonElectrochemicalGradientState::new(
            profile,
            snapshot.clone(),
            CapabilitySubstrateReference::new(MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1).unwrap(),
            evidence,
        ).unwrap()
    }

    pub(crate) fn organism(r6_contents: ResourcePoolContents) -> OrganismStateAggregate {
        organism_with_membrane_state(
            r6_contents,
            StructureKind::CytoplasmicMembrane,
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        )
    }

    fn organism_with_membrane_state(
        r6_contents: ResourcePoolContents,
        membrane_kind: StructureKind,
        membrane_integrity: StructuralIntegrity,
        membrane_function: StructuralFunction,
    ) -> OrganismStateAggregate {
        let pools = InternalResourceType::ALL.into_iter().map(|kind| {
            let contents = if kind == InternalResourceType::UsableCarbohydrates {
                r6_contents.clone()
            } else {
                ResourcePoolContents::ExplicitlyAbsent
            };
            ResourcePoolState::new(kind, contents).unwrap()
        }).collect();
        let materials = OrganismMaterialState::new(
            OrganismResourceState::new(
                pools,
                AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
            ).unwrap(),
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Present(vec![
                inventory_entry("material:composite-seed", MaterialQuantity::Mass(MassKg::new(1.0).unwrap())),
            ])).unwrap(),
        ).unwrap();
        let membrane = StructureState::new(
            StructureId::new("structure:membrane").unwrap(),
            membrane_kind,
            1,
            StructureComposition::Present(vec![inventory_entry(
                "material:membrane-composition",
                MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
            )]),
            membrane_integrity,
            membrane_function,
        ).unwrap();
        let structures = OrganismStructureState::new(
            OrganismStructureContents::Present(vec![membrane]),
            PeptidoglycanCarrierContents::ExplicitlyAbsent,
            &materials,
        ).unwrap();
        let machinery = OrganismMachineryState::new(
            FunctionalMachineryContents::Present(vec![FunctionalRealizerState::new(
                CapabilityId::new("capability:glucose-uptake").unwrap(),
                FunctionalMachineryClass::Fm02GlucoseAcquisition,
                StructureId::new("structure:membrane").unwrap(),
                FunctionalRealizerCondition::Functional,
                Vec::new(),
            )]),
            &structures,
        ).unwrap();
        let information = OrganismInformationState::new(OrganismInformationContents::Unresolved, &materials).unwrap();
        let condition = OrganismConditionState::new(OrganismConditionContents::Present(
            BiologicalConditionState::new(OrganismLifecycleState::Living, None).unwrap(),
        ));
        OrganismStateAggregate::new(
            OrganismId::new("organism:1").unwrap(),
            OrganismSpatialState::new(
                WorldPosition::new(0.0, 0.0).unwrap(),
                OrganismHeading::H0,
                SpatialFootprint::new(vec![PatchCoordinate::new(0, 0)]).unwrap(),
            ),
            materials,
            structures,
            machinery,
            information,
            condition,
        ).unwrap()
    }

    pub(crate) fn adaptive_pool_fixture(
        characterization: crate::material::CompositionCharacterization,
    ) -> (crate::resolution::AdaptiveMaterialPool, crate::material::MaterialCatalog, MaterialDefinitionId, MaterialDefinitionId) {
        use crate::{
            identity::CatalogVersionId,
            material::{
                CompositionCharacterization,
                HeterogeneousComposition, MaterialConstituentFraction, MaterialDefinition,
                MaterialMassFraction,
            },
            resolution::{AdaptiveMaterialPool, CompositionEvidence, EvidencedComposition, ResolutionLevel},
        };
        let a = MaterialDefinitionId::new("material:adaptive-a").unwrap();
        let b = MaterialDefinitionId::new("material:adaptive-b").unwrap();
        let catalog = crate::material::MaterialCatalog::new(
            CatalogVersionId::new("catalog:adaptive-runtime-test").unwrap(),
            vec![
                MaterialDefinition::new(a.clone(), 1, "Adaptive A").unwrap(),
                MaterialDefinition::new(b.clone(), 1, "Adaptive B").unwrap(),
            ],
            vec![],
        ).unwrap();
        let b_fraction = if characterization == CompositionCharacterization::Complete { 0.75 } else { 0.50 };
        let composition = HeterogeneousComposition::new(
            characterization,
            vec![
                MaterialConstituentFraction::new(
                    a.clone(), 1, MaterialMassFraction::new(0.25).unwrap(),
                ).unwrap(),
                MaterialConstituentFraction::new(
                    b.clone(), 1, MaterialMassFraction::new(b_fraction).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        let evidenced = EvidencedComposition::new(
            composition,
            CompositionEvidence::new("fixture:adaptive-runtime", "runtime refinement test").unwrap(),
        );
        let pool = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(10.0).unwrap()),
            Some(evidenced),
        ).unwrap();
        let _ = std::marker::PhantomData::<CompositionCharacterization>;
        (pool, catalog, a, b)
    }

    pub(crate) fn adaptive_policy() -> AdaptiveResolutionPolicy {
        AdaptiveResolutionPolicy::new(
            1,
            crate::resolution::ResolutionLevel::AggregatePool,
            crate::resolution::ResolutionLevel::AggregatePool,
            crate::resolution::ResolutionLevel::DetailedChemicalSpecies,
            true,
            true,
        ).unwrap()
    }

    #[test]
    fn bounded_refinement_is_owned_by_r_pool_and_whole_pool_transfer_preserves_joint_state() {
        use crate::{
            material::CompositionCharacterization,
            resolution::{
                BoundedComposition, BoundedConstituentFraction, BoundedMassFraction,
                CompositionEvidence,
            },
        };
        let (adaptive, catalog, a, b) =
            adaptive_pool_fixture(CompositionCharacterization::Partial);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Partial,
            vec![
                BoundedConstituentFraction::new(
                    a, 1, BoundedMassFraction::new(0.20, 0.30).unwrap(),
                ).unwrap(),
                BoundedConstituentFraction::new(
                    b, 1, BoundedMassFraction::new(0.40, 0.50).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        let evidence = CompositionEvidence::new(
            "fixture:bounded-runtime",
            "bounded runtime ownership and transfer regression",
        ).unwrap();
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::Adaptive(adaptive))).unwrap();
        let organism_id = OrganismId::new("organism:1").unwrap();
        let basis = SnapshotId::new("snapshot:bounded-owner-basis").unwrap();
        let versioned = VersionedState::new(basis.clone(), runtime.clone());
        let stale_basis = SnapshotId::new("snapshot:bounded-stale-basis").unwrap();
        assert!(matches!(
            versioned.stage_bounded_resource_pool_refinement_candidate(
                &stale_basis, &organism_id, InternalResourceType::UsableCarbohydrates,
                adaptive_policy(), &composition, evidence.clone(), &catalog,
            ),
            Err(RuntimeStateError::StaleSnapshot)
        ));

        let bounded = runtime.stage_bounded_resource_pool_refinement(
            &organism_id,
            InternalResourceType::UsableCarbohydrates,
            adaptive_policy(),
            &composition,
            evidence,
            &catalog,
        ).unwrap();
        let before_transfer = runtime.clone();
        assert!(matches!(
            runtime.organisms()[0].materials().resources()
                .pool(InternalResourceType::UsableCarbohydrates).contents(),
            ResourcePoolContents::Bounded(_)
        ));

        let transferred = runtime.stage_bounded_resource_pool_transfer(
            &organism_id,
            InternalResourceType::UsableCarbohydrates,
            InternalResourceType::AminoAcidBuildingBlocks,
        ).unwrap();
        assert_eq!(transferred, bounded);
        let resources = runtime.organisms()[0].materials().resources();
        assert!(matches!(
            resources.pool(InternalResourceType::UsableCarbohydrates).contents(),
            ResourcePoolContents::ExplicitlyAbsent
        ));
        let ResourcePoolContents::Bounded(destination) =
            resources.pool(InternalResourceType::AminoAcidBuildingBlocks).contents()
        else {
            panic!("whole bounded pool must move to the destination R-pool");
        };
        assert_eq!(destination, &bounded);
        assert_eq!(destination.source_total(), bounded.source_total());
        assert_eq!(destination.unresolved_remainder(), bounded.unresolved_remainder());
        assert_eq!(destination.joint_composition(), bounded.joint_composition());
        assert_eq!(destination.evidence(), bounded.evidence());

        let after_success = runtime.clone();
        let failed = runtime.stage_bounded_resource_pool_transfer(
            &organism_id,
            InternalResourceType::AminoAcidBuildingBlocks,
            InternalResourceType::AminoAcidBuildingBlocks,
        );
        assert_eq!(failed, Err(RuntimeStateError::InvalidOwnerReference));
        assert_eq!(runtime, after_success);
        assert_ne!(before_transfer, runtime);
    }

    #[test]
    fn bounded_pool_partition_stages_source_debit_and_two_correlated_destination_credits() {
        use crate::{
            material::CompositionCharacterization,
            resolution::{BoundedComposition, BoundedConstituentFraction, BoundedMassFraction, CompositionEvidence},
        };
        let (adaptive, catalog, a, b) = adaptive_pool_fixture(CompositionCharacterization::Partial);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Partial,
            vec![
                BoundedConstituentFraction::new(a, 1, BoundedMassFraction::new(0.20, 0.30).unwrap()).unwrap(),
                BoundedConstituentFraction::new(b, 1, BoundedMassFraction::new(0.40, 0.50).unwrap()).unwrap(),
            ],
        ).unwrap();
        let evidence = CompositionEvidence::new("fixture:bcc161", "three-owner bounded partition").unwrap();
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::Adaptive(adaptive))).unwrap();
        let organism_id = OrganismId::new("organism:1").unwrap();
        runtime.stage_bounded_resource_pool_refinement(
            &organism_id, InternalResourceType::UsableCarbohydrates,
            adaptive_policy(), &composition, evidence, &catalog,
        ).unwrap();

        let before = runtime.clone();
        let source_total = match before.organisms()[0].materials().resources()
            .pool(InternalResourceType::UsableCarbohydrates).contents() {
                ResourcePoolContents::Bounded(pool) => pool.source_total(),
                _ => panic!("source pool must be bounded before partition"),
            };
        let (first, second) = runtime.stage_bounded_resource_pool_partition(
            &organism_id,
            InternalResourceType::UsableCarbohydrates,
            InternalResourceType::AminoAcidBuildingBlocks,
            InternalResourceType::FunctionalProteins,
            "partition:bcc161-runtime-01",
            0.3,
        ).unwrap();
        let resources = runtime.organisms()[0].materials().resources();
        assert!(matches!(
            resources.pool(InternalResourceType::UsableCarbohydrates).contents(),
            ResourcePoolContents::ExplicitlyAbsent
        ));
        let ResourcePoolContents::Bounded(first_owned) =
            resources.pool(InternalResourceType::AminoAcidBuildingBlocks).contents()
        else { panic!("first partition destination must be bounded"); };
        let ResourcePoolContents::Bounded(second_owned) =
            resources.pool(InternalResourceType::FunctionalProteins).contents()
        else { panic!("second partition destination must be bounded"); };
        assert_eq!(first_owned, &first);
        assert_eq!(second_owned, &second);
        assert!(first_owned.has_complementary_partition_lineage(second_owned));
        assert_eq!(first_owned.partition_lineage().unwrap().partition_id(), "partition:bcc161-runtime-01");
        assert_eq!(first_owned.partition_side(), Some(crate::resolution::BoundedPoolPartitionSide::First));
        assert_eq!(second_owned.partition_side(), Some(crate::resolution::BoundedPoolPartitionSide::Second));
        assert_eq!(
            first.source_total().checked_add(second.source_total()).unwrap(),
            source_total,
        );
    }

    #[test]
    fn bounded_pool_partition_commit_publishes_all_three_owners_and_typed_evidence_once() {
        use crate::{
            material::CompositionCharacterization,
            resolution::{BoundedComposition, BoundedConstituentFraction, BoundedMassFraction, CompositionEvidence},
            transaction::{AggregatePartitionRecord, CommitScopeReference, StateChangeReference, TransactionError},
            aggregate_effect::AggregatePartitionDefinition,
            profile::{ProfileCatalog, ProfileDefinition},
            identity::CatalogVersionId,
        };
        let (adaptive, catalog, a, b) = adaptive_pool_fixture(CompositionCharacterization::Partial);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Partial,
            vec![
                BoundedConstituentFraction::new(a, 1, BoundedMassFraction::new(0.20, 0.30).unwrap()).unwrap(),
                BoundedConstituentFraction::new(b, 1, BoundedMassFraction::new(0.40, 0.50).unwrap()).unwrap(),
            ],
        ).unwrap();
        let evidence = CompositionEvidence::new("fixture:bcc161-commit", "atomic three-owner partition").unwrap();
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::Adaptive(adaptive))).unwrap();
        let organism_id = OrganismId::new("organism:1").unwrap();
        runtime.stage_bounded_resource_pool_refinement(
            &organism_id, InternalResourceType::UsableCarbohydrates,
            adaptive_policy(), &composition, evidence.clone(), &catalog,
        ).unwrap();

        let basis = SnapshotId::new("snapshot:bcc161-partition-before").unwrap();
        let resulting = SnapshotId::new("snapshot:bcc161-partition-after").unwrap();
        let mut versioned = VersionedState::new(basis.clone(), runtime);
        let (candidate, first, second) = versioned.stage_bounded_resource_pool_partition_candidate(
            &basis, &organism_id,
            InternalResourceType::UsableCarbohydrates,
            InternalResourceType::AminoAcidBuildingBlocks,
            InternalResourceType::FunctionalProteins,
            "partition:bcc161-commit-01", 0.3,
        ).unwrap();
        let lineage = first.partition_lineage().unwrap();
        let profile_id = ProfileId::new("profile:bcc161-test").unwrap();
        let definition_id = TransformationDefinitionId::new("transform:aggregate-partition").unwrap();
        let partition_definition = AggregatePartitionDefinition::new(definition_id.clone(), "v1", profile_id.clone()).unwrap();
        let profile = ProfileDefinition::new(profile_id.clone(), 1, vec![]).unwrap()
            .with_aggregate_partition_definitions(vec![partition_definition]).unwrap();
        let catalog_version = CatalogVersionId::new("catalog:bcc161-test").unwrap();
        let profile_catalog = ProfileCatalog::new(catalog_version.clone(), vec![profile]).unwrap();
        let record = AggregatePartitionRecord::new(
            "partition:bcc161-commit-01", definition_id.as_str(), "v1",
            profile_id.as_str(),
            "organism:1/R6", "organism:1/R2", "organism:1/R3",
            lineage.source_total(), first.source_total(), second.source_total(),
            lineage.source_unresolved_remainder(), first.unresolved_remainder(),
            second.unresolved_remainder(), lineage.first_fraction(), lineage.second_fraction(),
        ).unwrap();
        let request = OperationRequest::new(
            OperationRequestId::new("request:bcc161-partition").unwrap(),
            definition_id.clone(), "v1",
            OperationRequestOrigin::External { context: "aggregate partition commit test".to_owned() },
            vec!["organism:1/R6".to_owned()],
            vec!["organism:1/R2".to_owned(), "organism:1/R3".to_owned()],
        ).unwrap();
        let mut request = request;
        let mut execution = OperationExecution::new(
            OperationExecutionId::new("execution:bcc161-partition").unwrap(),
            request.id().clone(), None, basis.as_str(),
        ).unwrap();
        let partition_id = "partition:bcc161-commit-01";
        let transaction = Transaction::new(
            TransactionId::new("transaction:bcc161-partition").unwrap(),
            &request, &execution,
            vec![CommitScopeReference::new(CommitScopeDomain::Organism, organism_id.as_str()).unwrap()],
            basis.as_str(),
            vec![
                StateChangeReference::new(StateChangeDomain::OwnershipAllocation, format!("partition:{partition_id}:source-debit")).unwrap(),
                StateChangeReference::new(StateChangeDomain::OwnershipAllocation, format!("partition:{partition_id}:first-credit")).unwrap(),
                StateChangeReference::new(StateChangeDomain::OwnershipAllocation, format!("partition:{partition_id}:second-credit")).unwrap(),
            ],
            vec![format!("conservation:aggregate-partition:{partition_id}")],
            resulting.as_str(), "evidence:bcc161-partition", "order:bcc161-partition",
        ).unwrap().with_aggregate_partition(record);
        let disposition = transaction.aggregate_partition().unwrap().side_effect_ledger();
        assert!(disposition.is_energy_neutral_and_cofactor_free());
        assert_eq!(disposition.energy_delta().value(), 0.0);
        assert!(disposition.cofactor_effect_references().is_empty());

        let stale_basis = SnapshotId::new("snapshot:bcc161-partition-stale").unwrap();
        let mut rejected_request = request.clone();
        let mut rejected_execution = execution.clone();
        assert!(matches!(
            versioned.commit_bounded_resource_pool_partition_candidate(
                &stale_basis, resulting.clone(), candidate.clone(), &organism_id,
                InternalResourceType::UsableCarbohydrates,
                InternalResourceType::AminoAcidBuildingBlocks,
                InternalResourceType::FunctionalProteins,
                &profile_catalog, &catalog_version, 1,
                &mut rejected_request, &mut rejected_execution, transaction.clone(),
            ),
            Err(BoundedPoolPartitionCommitError::Candidate(RuntimeStateError::StaleSnapshot))
        ));
        assert_eq!(versioned.revision(), &basis);
        assert!(versioned.transactions().transactions().is_empty());
        assert!(rejected_request.outcome_history().is_empty());
        assert!(rejected_execution.events().is_empty());

        let wrong_catalog_version = CatalogVersionId::new("catalog:wrong").unwrap();
        assert!(matches!(
            versioned.commit_bounded_resource_pool_partition_candidate(
                &basis, resulting.clone(), candidate.clone(), &organism_id,
                InternalResourceType::UsableCarbohydrates,
                InternalResourceType::AminoAcidBuildingBlocks,
                InternalResourceType::FunctionalProteins,
                &profile_catalog, &wrong_catalog_version, 1,
                &mut rejected_request, &mut rejected_execution, transaction.clone(),
            ),
            Err(BoundedPoolPartitionCommitError::ProfileCatalogNotRetained)
        ));
        assert_eq!(versioned.revision(), &basis);
        assert!(versioned.transactions().transactions().is_empty());

        assert!(matches!(
            versioned.commit_bounded_resource_pool_partition_candidate(
                &basis, resulting.clone(), candidate.clone(), &organism_id,
                InternalResourceType::UsableCarbohydrates,
                InternalResourceType::AminoAcidBuildingBlocks,
                InternalResourceType::FunctionalProteins,
                &profile_catalog, &catalog_version, 2,
                &mut rejected_request, &mut rejected_execution, transaction.clone(),
            ),
            Err(BoundedPoolPartitionCommitError::ProfileVersionNotPinned)
        ));
        let (forged_candidate, _, _) = versioned.stage_bounded_resource_pool_partition_candidate(
            &basis, &organism_id,
            InternalResourceType::UsableCarbohydrates,
            InternalResourceType::AminoAcidBuildingBlocks,
            InternalResourceType::FunctionalProteins,
            "partition:bcc161-commit-01", 0.4,
        ).unwrap();
        assert!(matches!(
            versioned.commit_bounded_resource_pool_partition_candidate(
                &basis, resulting.clone(), forged_candidate, &organism_id,
                InternalResourceType::UsableCarbohydrates,
                InternalResourceType::AminoAcidBuildingBlocks,
                InternalResourceType::FunctionalProteins,
                &profile_catalog, &catalog_version, 1,
                &mut rejected_request, &mut rejected_execution, transaction.clone(),
            ),
            Err(BoundedPoolPartitionCommitError::TypedRecordMismatch)
        ));
        assert_eq!(versioned.revision(), &basis);
        assert!(versioned.transactions().transactions().is_empty());
        assert!(rejected_request.outcome_history().is_empty());
        assert!(rejected_execution.events().is_empty());

        // Seed a duplicate ID in a test-only cloned registry. Candidate and
        // profile validation succeed, so this failure occurs inside final
        // transaction-index staging, before request/execution/state publication.
        let mut duplicate_registry_state = versioned.clone();
        duplicate_registry_state.seed_transaction_for_test(transaction.clone()).unwrap();
        let before_failed_publish = duplicate_registry_state.value().clone();
        let mut duplicate_request = request.clone();
        let mut duplicate_execution = execution.clone();
        assert!(matches!(
            duplicate_registry_state.commit_bounded_resource_pool_partition_candidate(
                &basis, resulting.clone(), candidate.clone(), &organism_id,
                InternalResourceType::UsableCarbohydrates,
                InternalResourceType::AminoAcidBuildingBlocks,
                InternalResourceType::FunctionalProteins,
                &profile_catalog, &catalog_version, 1,
                &mut duplicate_request, &mut duplicate_execution, transaction.clone(),
            ),
            Err(BoundedPoolPartitionCommitError::AtomicCommit(
                AtomicCommitError::Transaction(TransactionError::DuplicateTransactionId)
            ))
        ));
        assert_eq!(duplicate_registry_state.revision(), &basis);
        assert_eq!(duplicate_registry_state.value(), &before_failed_publish);
        assert_eq!(duplicate_registry_state.transactions().transactions().len(), 1);
        assert!(duplicate_request.outcome_history().is_empty());
        assert!(duplicate_execution.events().is_empty());

        versioned.commit_bounded_resource_pool_partition_candidate(
            &basis, resulting.clone(), candidate, &organism_id,
            InternalResourceType::UsableCarbohydrates,
            InternalResourceType::AminoAcidBuildingBlocks,
            InternalResourceType::FunctionalProteins,
            &profile_catalog, &catalog_version, 1, &mut request, &mut execution, transaction,
        ).unwrap();
        assert_eq!(versioned.revision(), &resulting);
        assert!(matches!(
            versioned.value().organisms()[0].materials().resources()
                .pool(InternalResourceType::UsableCarbohydrates).contents(),
            ResourcePoolContents::ExplicitlyAbsent
        ));
        assert!(matches!(
            versioned.value().organisms()[0].materials().resources()
                .pool(InternalResourceType::AminoAcidBuildingBlocks).contents(),
            ResourcePoolContents::Bounded(_)
        ));
        assert!(matches!(
            versioned.value().organisms()[0].materials().resources()
                .pool(InternalResourceType::FunctionalProteins).contents(),
            ResourcePoolContents::Bounded(_)
        ));
        assert_eq!(versioned.transactions().transactions().len(), 1);
        assert_eq!(request.outcome_history().len(), 1);
        assert_eq!(execution.events().len(), 1);

    }

    #[test]
    fn typed_bounded_pool_transfer_commit_is_atomic_and_preserves_exact_pool_record() {
        use crate::{
            material::CompositionCharacterization,
            resolution::{BoundedComposition, BoundedConstituentFraction, BoundedMassFraction, CompositionEvidence},
            transaction::{BoundedPoolTransferRecord, CommitScopeDomain, CommitScopeReference, StateChangeDomain, StateChangeReference},
        };
        let (adaptive, catalog, a, b) = adaptive_pool_fixture(CompositionCharacterization::Partial);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Partial,
            vec![
                BoundedConstituentFraction::new(a, 1, BoundedMassFraction::new(0.20, 0.30).unwrap()).unwrap(),
                BoundedConstituentFraction::new(b, 1, BoundedMassFraction::new(0.40, 0.50).unwrap()).unwrap(),
            ],
        ).unwrap();
        let evidence = CompositionEvidence::new("fixture:bcc155", "typed transfer commit test").unwrap();
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::Adaptive(adaptive))).unwrap();
        let organism_id = OrganismId::new("organism:1").unwrap();
        let basis = SnapshotId::new("snapshot:bcc155-before").unwrap();
        let resulting = SnapshotId::new("snapshot:bcc155-after").unwrap();
        let versioned = VersionedState::new(basis.clone(), runtime);
        let bounded = versioned.value().clone();
        let mut candidate_runtime = bounded.clone();
        let pool = candidate_runtime.stage_bounded_resource_pool_refinement(
            &organism_id, InternalResourceType::UsableCarbohydrates, adaptive_policy(),
            &composition, evidence, &catalog,
        ).unwrap();
        let mut versioned = VersionedState::new(basis.clone(), candidate_runtime);
        let moved = versioned.value().organisms()[0].materials().resources()
            .pool(InternalResourceType::UsableCarbohydrates).contents();
        assert!(matches!(moved, ResourcePoolContents::Bounded(_)));
        let state_change = "ownership:organism:1/R6->R2";
        let conservation = "conservation:bounded-pool-whole-transfer";
        let record = BoundedPoolTransferRecord::new(
            organism_id.as_str(), InternalResourceType::UsableCarbohydrates.ordinal(),
            InternalResourceType::AminoAcidBuildingBlocks.ordinal(),
            "organism:1/R6", "organism:1/R2", state_change, conservation, &pool,
        ).unwrap();
        let request = OperationRequest::new(
            OperationRequestId::new("request:bcc155").unwrap(),
            TransformationDefinitionId::new("bounded.pool.transfer").unwrap(), "v1",
            OperationRequestOrigin::External { context: "bounded-pool transfer test".to_owned() },
            vec!["organism:1/R6".to_owned()], vec!["organism:1/R2".to_owned()],
        ).unwrap();
        let mut request = request;
        let mut execution = OperationExecution::new(
            OperationExecutionId::new("execution:bcc155").unwrap(), request.id().clone(),
            None, basis.as_str(),
        ).unwrap();
        let make_transaction = |request: &OperationRequest, execution: &OperationExecution, with_record: bool,
                               scope_reference: &str, state_reference: &str, conservation_reference: &str| {
            let transaction = Transaction::new(
                TransactionId::new(if with_record { "transaction:bcc155:success" } else { "transaction:bcc155:missing" }).unwrap(),
                request, execution,
                vec![CommitScopeReference::new(CommitScopeDomain::Organism, scope_reference).unwrap()],
                basis.as_str(),
                vec![StateChangeReference::new(StateChangeDomain::OwnershipAllocation, state_reference).unwrap()],
                vec![conservation_reference.to_owned()], resulting.as_str(), "evidence:bcc155", "order:bcc155",
            ).unwrap();
            if with_record { transaction.with_bounded_pool_transfer(record.clone()) } else { transaction }
        };
        let before = versioned.value().clone();
        let missing_record_transaction = make_transaction(&request, &execution, false, organism_id.as_str(), state_change, conservation);
        assert_eq!(
            versioned.commit_bounded_resource_pool_transfer_candidate(
                &basis, resulting.clone(), &organism_id,
                InternalResourceType::UsableCarbohydrates, InternalResourceType::AminoAcidBuildingBlocks,
                &mut request, &mut execution, missing_record_transaction,
            ),
            Err(BoundedPoolTransferCommitError::MissingTypedTransferRecord),
        );
        assert_eq!(versioned.value(), &before);
        assert!(versioned.transactions().transactions().is_empty());
        assert!(request.outcome_history().is_empty());
        assert!(execution.events().is_empty());

        let stale_basis = SnapshotId::new("snapshot:bcc155-stale").unwrap();
        let mut stale_state = versioned.clone();
        let mut stale_request = request.clone();
        let mut stale_execution = execution.clone();
        let stale_transaction = make_transaction(&stale_request, &stale_execution, true, organism_id.as_str(), state_change, conservation);
        assert_eq!(
            stale_state.commit_bounded_resource_pool_transfer_candidate(
                &stale_basis, resulting.clone(), &organism_id,
                InternalResourceType::UsableCarbohydrates, InternalResourceType::AminoAcidBuildingBlocks,
                &mut stale_request, &mut stale_execution, stale_transaction,
            ),
            Err(BoundedPoolTransferCommitError::Candidate(RuntimeStateError::StaleSnapshot)),
        );
        assert_eq!(stale_state.value(), &before);
        assert!(stale_state.transactions().transactions().is_empty());
        assert!(stale_request.outcome_history().is_empty());
        assert!(stale_execution.events().is_empty());

        let mut bad_scope_state = versioned.clone();
        let mut bad_scope_request = request.clone();
        let mut bad_scope_execution = execution.clone();
        let bad_scope_transaction = make_transaction(
            &bad_scope_request, &bad_scope_execution, true, "organism:other", state_change, conservation,
        );
        assert_eq!(
            bad_scope_state.commit_bounded_resource_pool_transfer_candidate(
                &basis, resulting.clone(), &organism_id,
                InternalResourceType::UsableCarbohydrates, InternalResourceType::AminoAcidBuildingBlocks,
                &mut bad_scope_request, &mut bad_scope_execution, bad_scope_transaction,
            ),
            Err(BoundedPoolTransferCommitError::CommitScopeMismatch),
        );
        assert_eq!(bad_scope_state.value(), &before);
        assert!(bad_scope_request.outcome_history().is_empty());
        assert!(bad_scope_execution.events().is_empty());

        let mut bad_state_change_state = versioned.clone();
        let mut bad_state_change_request = request.clone();
        let mut bad_state_change_execution = execution.clone();
        let bad_state_change_transaction = make_transaction(
            &bad_state_change_request, &bad_state_change_execution, true,
            organism_id.as_str(), "ownership:incorrect", conservation,
        );
        assert_eq!(
            bad_state_change_state.commit_bounded_resource_pool_transfer_candidate(
                &basis, resulting.clone(), &organism_id,
                InternalResourceType::UsableCarbohydrates, InternalResourceType::AminoAcidBuildingBlocks,
                &mut bad_state_change_request, &mut bad_state_change_execution, bad_state_change_transaction,
            ),
            Err(BoundedPoolTransferCommitError::StateChangeReferenceMismatch),
        );
        assert_eq!(bad_state_change_state.value(), &before);
        assert!(bad_state_change_request.outcome_history().is_empty());
        assert!(bad_state_change_execution.events().is_empty());

        let mut bad_conservation_state = versioned.clone();
        let mut bad_conservation_request = request.clone();
        let mut bad_conservation_execution = execution.clone();
        let bad_conservation_transaction = make_transaction(
            &bad_conservation_request, &bad_conservation_execution, true,
            organism_id.as_str(), state_change, "conservation:incorrect",
        );
        assert_eq!(
            bad_conservation_state.commit_bounded_resource_pool_transfer_candidate(
                &basis, resulting.clone(), &organism_id,
                InternalResourceType::UsableCarbohydrates, InternalResourceType::AminoAcidBuildingBlocks,
                &mut bad_conservation_request, &mut bad_conservation_execution, bad_conservation_transaction,
            ),
            Err(BoundedPoolTransferCommitError::ConservationReferenceMismatch),
        );
        assert_eq!(bad_conservation_state.value(), &before);
        assert!(bad_conservation_request.outcome_history().is_empty());
        assert!(bad_conservation_execution.events().is_empty());

        let valid_transaction = make_transaction(&request, &execution, true, organism_id.as_str(), state_change, conservation);

        let source_organism = versioned.value().organisms()[0].clone();
        let occupied_resources = source_organism.materials().resources().with_pool_contents(
            InternalResourceType::AminoAcidBuildingBlocks,
            ResourcePoolContents::Present(vec![inventory_entry(
                "material:occupied-destination",
                MaterialQuantity::Mass(MassKg::new(0.25).unwrap()),
            )]),
        ).unwrap();
        let occupied_materials = source_organism.materials().with_resources(occupied_resources).unwrap();
        let occupied_organism = source_organism.with_materials(occupied_materials).unwrap();
        let mut occupied_runtime = SimulationRuntimeState::new(world());
        occupied_runtime.register_organism(occupied_organism).unwrap();
        let mut occupied_state = VersionedState::new(basis.clone(), occupied_runtime);
        let mut occupied_request = request.clone();
        let mut occupied_execution = execution.clone();
        let occupied_transaction = make_transaction(
            &occupied_request, &occupied_execution, true, organism_id.as_str(), state_change, conservation,
        );
        assert_eq!(
            occupied_state.commit_bounded_resource_pool_transfer_candidate(
                &basis, resulting.clone(), &organism_id,
                InternalResourceType::UsableCarbohydrates, InternalResourceType::AminoAcidBuildingBlocks,
                &mut occupied_request, &mut occupied_execution, occupied_transaction,
            ),
            Err(BoundedPoolTransferCommitError::Candidate(RuntimeStateError::OwnerInventoryUnresolved)),
        );
        assert!(occupied_state.transactions().transactions().is_empty());
        assert!(occupied_request.outcome_history().is_empty());
        assert!(occupied_execution.events().is_empty());

        let mut wrong_source_state = versioned.clone();
        let mut wrong_source_request = request.clone();
        let mut wrong_source_execution = execution.clone();
        let wrong_source_transaction = make_transaction(&wrong_source_request, &wrong_source_execution, true, organism_id.as_str(), state_change, conservation);
        assert_eq!(
            wrong_source_state.commit_bounded_resource_pool_transfer_candidate(
                &basis, resulting.clone(), &organism_id,
                InternalResourceType::StoredCarbohydrates, InternalResourceType::AminoAcidBuildingBlocks,
                &mut wrong_source_request, &mut wrong_source_execution,
                wrong_source_transaction,
            ),
            Err(BoundedPoolTransferCommitError::TypedRecordMismatch),
        );
        let mut wrong_destination_state = versioned.clone();
        let mut wrong_destination_request = request.clone();
        let mut wrong_destination_execution = execution.clone();
        let wrong_destination_transaction = make_transaction(&wrong_destination_request, &wrong_destination_execution, true, organism_id.as_str(), state_change, conservation);
        assert_eq!(
            wrong_destination_state.commit_bounded_resource_pool_transfer_candidate(
                &basis, resulting.clone(), &organism_id,
                InternalResourceType::UsableCarbohydrates, InternalResourceType::StructuralCarbohydrates,
                &mut wrong_destination_request, &mut wrong_destination_execution,
                wrong_destination_transaction,
            ),
            Err(BoundedPoolTransferCommitError::TypedRecordMismatch),
        );
        let mut bypass_state = versioned.clone();
        let mut bypass_request = request.clone();
        let mut bypass_execution = execution.clone();
        let bypass_transaction = make_transaction(&bypass_request, &bypass_execution, true, organism_id.as_str(), state_change, conservation);
        assert_eq!(
            bypass_state.commit(
                &basis, resulting.clone(), before.clone(), &mut bypass_request,
                &mut bypass_execution, bypass_transaction,
            ),
            Err(AtomicCommitError::SpecializedCommitRequired),
        );
        versioned.commit_bounded_resource_pool_transfer_candidate(
            &basis, resulting, &organism_id,
            InternalResourceType::UsableCarbohydrates, InternalResourceType::AminoAcidBuildingBlocks,
            &mut request, &mut execution, valid_transaction,
        ).unwrap();
        let resources = versioned.value().organisms()[0].materials().resources();
        assert!(matches!(resources.pool(InternalResourceType::UsableCarbohydrates).contents(), ResourcePoolContents::ExplicitlyAbsent));
        assert!(matches!(resources.pool(InternalResourceType::AminoAcidBuildingBlocks).contents(), ResourcePoolContents::Bounded(_)));
        let committed = versioned.transactions().for_request(request.id()).unwrap();
        assert!(committed.bounded_pool_transfer().is_some());
        assert_eq!(versioned.transactions().transactions().len(), 1);
    }

    #[test]
    fn d5_style_conversion_consumes_identified_molar_substrate_from_mixed_r2_and_preserves_molar_remainder() {
        use crate::{
            identity::{OperationRequestId, ProfileId, TransformationDefinitionId},
            organism::MaterialDefinitionReference,
            quantity::MaterialQuantityBasis,
            resolution::{CompositionEvidence, MixedResolutionPool},
            transformation::{
                TransformationAccountingLocation, TransformationAccountingRule,
                TransformationAtpEffect, TransformationAtpSpecification,
                TransformationConstituentBalance, TransformationDefinition,
                TransformationFunctionalCategory, TransformationInputDisposition,
                TransformationInputEffect, TransformationInputPort,
                TransformationKineticSpecification, TransformationOutputEffect,
                TransformationOutputKind, TransformationOutputPort, TransformationProposal,
            },
        };
        let organism_id = OrganismId::new("organism:1").unwrap();
        let l_glutamate_id = MaterialDefinitionId::new("material:l-glutamate").unwrap();
        let d_glutamate_id = MaterialDefinitionId::new("material:d-glutamate").unwrap();
        let l_glutamate = MaterialDefinitionReference::new(l_glutamate_id.clone(), 1).unwrap();
        let d_glutamate = MaterialDefinitionReference::new(d_glutamate_id.clone(), 1).unwrap();
        let amount = |value| MaterialQuantity::Amount(AmountOfSubstanceMol::new(value).unwrap());
        let mixed = MixedResolutionPool::new_with_quantity_remainder(
            vec![inventory_entry("material:l-glutamate", amount(2.0))],
            amount(3.0),
            CompositionEvidence::new("evidence:mixed-r2", "unresolved molar amino-acid pool remainder").unwrap(),
        ).unwrap();
        let base_organism = organism(ResourcePoolContents::ExplicitlyAbsent);
        let resources = base_organism.materials().resources().with_pool_contents(
            InternalResourceType::AminoAcidBuildingBlocks,
            ResourcePoolContents::Mixed(mixed),
        ).unwrap();
        let materials = base_organism.materials().with_resources(resources).unwrap();
        let organism = base_organism.with_materials(materials).unwrap();
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism).unwrap();

        let definition_id = TransformationDefinitionId::new("d5.murI.mixed-r2").unwrap();
        let profile_id = ProfileId::new("profile:d5-mixed-r2-test").unwrap();
        let input = TransformationInputPort::new(
            "l-glutamate-in",
            TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::AminoAcidBuildingBlocks),
            l_glutamate.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationInputDisposition::Consumed,
        ).unwrap();
        let output = TransformationOutputPort::new(
            "d-glutamate-out",
            TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::AminoAcidBuildingBlocks),
            d_glutamate.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationOutputKind::Intermediate,
        ).unwrap();
        let definition = TransformationDefinition::new(
            definition_id.clone(), 1, profile_id,
            TransformationFunctionalCategory::BreakdownAndConversion,
            "L-glutamate to D-glutamate conversion from a mixed-resolution R2 pool",
            vec![input], vec![output], Vec::new(),
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let basis = SnapshotId::new("snapshot:d5-mixed-r2-before").unwrap();
        let extent = AmountOfSubstanceMol::new(1.0).unwrap();
        let proposal = TransformationProposal::new_with_port_effects(
            OperationRequestId::new("request:d5-mixed-r2").unwrap(),
            definition_id, 1, basis, MaterialQuantity::Amount(extent),
            vec![TransformationInputEffect::new(
                "l-glutamate-in", format!("{}/R2", organism_id.as_str()),
                l_glutamate, MaterialQuantity::Amount(extent),
            ).unwrap()],
            vec![TransformationOutputEffect::new(
                "d-glutamate-out", format!("{}/R2", organism_id.as_str()),
                d_glutamate, MaterialQuantity::Amount(extent),
            ).unwrap()],
            vec![
                TransformationConstituentBalance::new("C", amount(5.0), amount(5.0)).unwrap(),
                TransformationConstituentBalance::new("H", amount(9.0), amount(9.0)).unwrap(),
                TransformationConstituentBalance::new("N", amount(1.0), amount(1.0)).unwrap(),
                TransformationConstituentBalance::new("O", amount(4.0), amount(4.0)).unwrap(),
            ],
            TransformationAtpEffect::neutral(),
        ).unwrap();

        runtime.stage_transformation_effects(&definition, &proposal, None).unwrap();
        let organism = &runtime.organisms()[0];
        let pool = organism.materials().resources()
            .pool(InternalResourceType::AminoAcidBuildingBlocks);
        let ResourcePoolContents::Mixed(mixed_after) = pool.contents() else {
            panic!("D5 substrate consumption must preserve the mixed R2 owner");
        };
        assert_eq!(mixed_after.identified().len(), 2);
        assert_eq!(mixed_after.identified().iter().find(|entry| entry.material_id() == &l_glutamate_id).unwrap().quantity(), amount(1.0));
        assert_eq!(mixed_after.identified().iter().find(|entry| entry.material_id() == &d_glutamate_id).unwrap().quantity(), amount(1.0));
        assert_eq!(mixed_after.unresolved_remainder(), amount(3.0));
        assert_eq!(mixed_after.total_quantity().unwrap(), amount(5.0));
        assert_eq!(mixed_after.information().identified_constituent_count(), 2);
        assert_eq!(mixed_after.information().effect(), crate::resolution::ResolutionInformationEffect::UnresolvedRemainderPreserved);
    }

    #[test]
    fn runtime_refinement_replaces_complete_aggregate_pool_with_conserved_material_entries() {
        let (adaptive, catalog, a, b) = adaptive_pool_fixture(
            crate::material::CompositionCharacterization::Complete,
        );
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::Adaptive(adaptive))).unwrap();

        let proposal = runtime.stage_adaptive_resource_pool_refinement(
            &OrganismId::new("organism:1").unwrap(),
            InternalResourceType::UsableCarbohydrates,
            adaptive_policy(),
            &catalog,
        ).unwrap();

        let pool = runtime.organisms()[0].materials().resources()
            .pool(InternalResourceType::UsableCarbohydrates);
        let ResourcePoolContents::Present(entries) = pool.contents() else {
            panic!("complete adaptive pool should become identified inventory");
        };
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].material_id(), &a);
        assert_eq!(entries[0].quantity(), MaterialQuantity::Mass(MassKg::new(2.5).unwrap()));
        assert_eq!(entries[1].material_id(), &b);
        assert_eq!(entries[1].quantity(), MaterialQuantity::Mass(MassKg::new(7.5).unwrap()));
        assert_eq!(proposal.source_total(), MaterialQuantity::Mass(MassKg::new(10.0).unwrap()));
        assert_eq!(proposal.unresolved_remainder().value(), 0.0);
    }

    #[test]
    fn runtime_refinement_preserves_partial_composition_as_mixed_owner() {
        let (adaptive, catalog, _, _) = adaptive_pool_fixture(
            crate::material::CompositionCharacterization::Partial,
        );
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::Adaptive(adaptive))).unwrap();

        let proposal = runtime.stage_adaptive_resource_pool_refinement(
            &OrganismId::new("organism:1").unwrap(),
            InternalResourceType::UsableCarbohydrates,
            adaptive_policy(),
            &catalog,
        ).unwrap();
        let pool = runtime.organisms()[0].materials().resources()
            .pool(InternalResourceType::UsableCarbohydrates);
        let ResourcePoolContents::Mixed(mixed) = pool.contents() else {
            panic!("partial refinement must retain an explicit mixed-resolution owner");
        };
        assert_eq!(mixed.identified(), proposal.allocations());
        assert_eq!(mixed.information(), proposal.information());
        assert_eq!(mixed.unresolved_remainder(), MaterialQuantity::Mass(proposal.unresolved_remainder()));
        assert_eq!(mixed.total_quantity().unwrap(), proposal.source_total());
        assert_eq!(
            mixed.characterization(),
            crate::material::CompositionCharacterization::Partial,
        );
    }

    #[test]
    fn versioned_runtime_refinement_candidate_is_revision_bound_and_non_mutating() {
        let (adaptive, catalog, _, _) = adaptive_pool_fixture(
            crate::material::CompositionCharacterization::Complete,
        );
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::Adaptive(adaptive))).unwrap();
        let basis = SnapshotId::new("snapshot:adaptive-basis").unwrap();
        let versioned = VersionedState::new(basis.clone(), runtime.clone());

        let candidate = versioned.stage_adaptive_resource_pool_refinement_candidate(
            &basis,
            &OrganismId::new("organism:1").unwrap(),
            InternalResourceType::UsableCarbohydrates,
            adaptive_policy(),
            &catalog,
        ).unwrap();
        assert_eq!(versioned.value(), &runtime);
        assert_ne!(candidate, runtime);
        assert_eq!(
            versioned.stage_adaptive_resource_pool_refinement_candidate(
                &SnapshotId::new("snapshot:stale-adaptive-basis").unwrap(),
                &OrganismId::new("organism:1").unwrap(),
                InternalResourceType::UsableCarbohydrates,
                adaptive_policy(),
                &catalog,
            ),
            Err(RuntimeStateError::StaleSnapshot),
        );
    }

    #[test]
    fn adaptive_refinement_candidate_publishes_only_through_atomic_transaction_commit() {
        let (adaptive, catalog, a, b) = adaptive_pool_fixture(
            crate::material::CompositionCharacterization::Complete,
        );
        let mut initial = SimulationRuntimeState::new(world());
        initial.register_organism(organism(ResourcePoolContents::Adaptive(adaptive))).unwrap();
        let basis = SnapshotId::new("state:adaptive-before").unwrap();
        let resulting = SnapshotId::new("state:adaptive-after").unwrap();
        let mut versioned = VersionedState::new(basis.clone(), initial);
        let candidate = versioned.stage_adaptive_resource_pool_refinement_candidate(
            &basis,
            &OrganismId::new("organism:1").unwrap(),
            InternalResourceType::UsableCarbohydrates,
            adaptive_policy(),
            &catalog,
        ).unwrap();

        let mut request = OperationRequest::new(
            OperationRequestId::new("request:adaptive-refinement").unwrap(),
            TransformationDefinitionId::new("operation:adaptive-resolution-refinement").unwrap(),
            "v1",
            OperationRequestOrigin::External { context: "adaptive-runtime-test".to_owned() },
            vec!["organism:1/R6:aggregate".to_owned()],
            vec!["organism:1/R6:identified-materials".to_owned()],
        ).unwrap();
        let mut execution = OperationExecution::new(
            OperationExecutionId::new("execution:adaptive-refinement").unwrap(),
            request.id().clone(),
            None,
            basis.as_str(),
        ).unwrap();
        let transaction = Transaction::new(
            TransactionId::new("transaction:adaptive-refinement").unwrap(),
            &request,
            &execution,
            vec![CommitScopeReference::new(
                CommitScopeDomain::Organism, "organism:1",
            ).unwrap()],
            basis.as_str(),
            vec![
                StateChangeReference::new(
                    StateChangeDomain::MaterialInventory, "adaptive-refinement:R6",
                ).unwrap(),
            ],
            vec!["conservation:10kg-before-equals-10kg-after".to_owned()],
            resulting.as_str(),
            "evidence:composition-fixture-adaptive-runtime",
            "order:single-organism-owner-replacement",
        ).unwrap();

        versioned.commit(
            &basis,
            resulting.clone(),
            candidate,
            &mut request,
            &mut execution,
            transaction,
        ).unwrap();

        assert_eq!(versioned.revision(), &resulting);
        assert_eq!(versioned.transactions().transactions().len(), 1);
        assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
        assert_eq!(execution.events().len(), 1);
        let pool = versioned.value().organisms()[0].materials().resources()
            .pool(InternalResourceType::UsableCarbohydrates);
        let ResourcePoolContents::Present(entries) = pool.contents() else {
            panic!("committed R6 should contain identified material entries");
        };
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].material_id(), &a);
        assert_eq!(entries[1].material_id(), &b);
    }

    #[test]
    fn runtime_refines_partial_aggregate_into_mixed_owner_and_coarsens_back_losslessly() {
        let (adaptive, catalog, a, b) = adaptive_pool_fixture(
            crate::material::CompositionCharacterization::Partial,
        );
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::Adaptive(adaptive))).unwrap();
        let organism_id = OrganismId::new("organism:1").unwrap();
        let refined = runtime.stage_adaptive_resource_pool_refinement(
            &organism_id,
            InternalResourceType::UsableCarbohydrates,
            adaptive_policy(),
            &catalog,
        ).unwrap();
        let pool = runtime.organisms()[0].materials().resources()
            .pool(InternalResourceType::UsableCarbohydrates);
        let ResourcePoolContents::Mixed(mixed) = pool.contents() else {
            panic!("partial composition must retain a mixed owner");
        };
        assert_eq!(mixed.identified().len(), 2);
        assert_eq!(mixed.identified()[0].material_id(), &a);
        assert_eq!(mixed.identified()[1].material_id(), &b);
        assert_eq!(mixed.unresolved_remainder(), MaterialQuantity::Mass(MassKg::new(2.5).unwrap()));
        assert_eq!(mixed.total_quantity().unwrap(), refined.source_total());

        let coarsened = runtime.stage_mixed_resource_pool_coarsening(
            &organism_id,
            InternalResourceType::UsableCarbohydrates,
            adaptive_policy(),
        ).unwrap();
        let pool = runtime.organisms()[0].materials().resources()
            .pool(InternalResourceType::UsableCarbohydrates);
        let ResourcePoolContents::Adaptive(aggregate) = pool.contents() else {
            panic!("coarsened owner should be aggregate");
        };
        assert_eq!(aggregate.total_quantity(), refined.source_total());
        assert_eq!(
            aggregate.composition().unwrap().composition().characterization(),
            crate::material::CompositionCharacterization::Partial,
        );
        assert_eq!(coarsened.source_total(), refined.source_total());
        let refined_again = aggregate.propose_mass_refinement(adaptive_policy(), &catalog).unwrap();
        assert_eq!(refined_again.allocations(), refined.allocations());
        assert_eq!(refined_again.unresolved_remainder(), refined.unresolved_remainder());
    }

    #[test]
    fn identified_inventory_coarsens_with_caller_supplied_evidence_and_conserves_mass() {
        let entries = vec![
            inventory_entry("material:coarsen-a", MaterialQuantity::Mass(MassKg::new(2.5).unwrap())),
            inventory_entry("material:coarsen-b", MaterialQuantity::Mass(MassKg::new(7.5).unwrap())),
        ];
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::Present(entries))).unwrap();
        let proposal = runtime.stage_identified_resource_pool_coarsening(
            &OrganismId::new("organism:1").unwrap(),
            InternalResourceType::UsableCarbohydrates,
            adaptive_policy(),
            crate::resolution::CompositionEvidence::new(
                "catalog:verified-inventory", "coarsen explicit identified R6 inventory",
            ).unwrap(),
        ).unwrap();
        let pool = runtime.organisms()[0].materials().resources()
            .pool(InternalResourceType::UsableCarbohydrates);
        let ResourcePoolContents::Adaptive(aggregate) = pool.contents() else {
            panic!("identified inventory should coarsen to aggregate");
        };
        assert_eq!(aggregate.total_quantity(), MaterialQuantity::Mass(MassKg::new(10.0).unwrap()));
        assert_eq!(
            aggregate.composition().unwrap().composition().characterization(),
            crate::material::CompositionCharacterization::Complete,
        );
        assert_eq!(proposal.source_total(), MaterialQuantity::Mass(MassKg::new(10.0).unwrap()));
    }

    #[test]
    fn versioned_mixed_pool_coarsening_candidate_is_revision_bound_and_non_mutating() {
        let (adaptive, catalog, _, _) = adaptive_pool_fixture(
            crate::material::CompositionCharacterization::Partial,
        );
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::Adaptive(adaptive))).unwrap();
        let organism_id = OrganismId::new("organism:1").unwrap();
        runtime.stage_adaptive_resource_pool_refinement(
            &organism_id,
            InternalResourceType::UsableCarbohydrates,
            adaptive_policy(),
            &catalog,
        ).unwrap();
        let basis = SnapshotId::new("snapshot:mixed-coarsen-basis").unwrap();
        let versioned = VersionedState::new(basis.clone(), runtime.clone());
        let candidate = versioned.stage_mixed_resource_pool_coarsening_candidate(
            &basis, &organism_id, InternalResourceType::UsableCarbohydrates, adaptive_policy(),
        ).unwrap();
        assert_eq!(versioned.value(), &runtime);
        assert_ne!(candidate, runtime);
        assert_eq!(
            versioned.stage_mixed_resource_pool_coarsening_candidate(
                &SnapshotId::new("snapshot:stale-mixed-coarsen").unwrap(),
                &organism_id, InternalResourceType::UsableCarbohydrates, adaptive_policy(),
            ),
            Err(RuntimeStateError::StaleSnapshot),
        );
    }

    #[test]
    fn d3_commit_moves_lactate_and_proton_and_debits_gradient_energy_atomically() {
        let current = SnapshotId::new("snapshot:d3-atomic-current").unwrap();
        let next = SnapshotId::new("snapshot:d3-atomic-next").unwrap();
        let profile = ProfileId::new("profile:d3-runtime-test").unwrap();
        let capability = CapabilityId::new("capability:d3-export").unwrap();
        let lactate = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:lactate-equivalent").unwrap(), 1,
        ).unwrap();
        let proton = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1,
        ).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("mvs.lactate.release_export").unwrap(),
            1, profile.clone(), TransformationFunctionalCategory::AcquisitionAndRelease,
            "Move lactate and coupled proton into the organism's local aqueous environment.",
            vec![
                TransformationInputPort::new(
                    "lactate-in", TransformationAccountingLocation::OrganismProductInventory,
                    lactate.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
                    TransformationInputDisposition::Transferred,
                ).unwrap(),
                TransformationInputPort::new(
                    "proton-in", TransformationAccountingLocation::OrganismCytosolicSolutes,
                    proton.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
                    TransformationInputDisposition::Transferred,
                ).unwrap().with_stoichiometric_coefficient(RationalCoefficient::new(1, 1).unwrap()).unwrap(),
            ],
            vec![
                TransformationOutputPort::new(
                    "lactate-out", TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
                    lactate.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
                    TransformationOutputKind::TransferredMaterial,
                ).unwrap(),
                TransformationOutputPort::new(
                    "proton-out", TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
                    proton.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
                    TransformationOutputKind::TransferredMaterial,
                ).unwrap(),
            ],
            vec![(capability.clone(), 1)],
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::MultiMaterialIdentityPreservingTransfer,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let request = OperationRequest::new(
            OperationRequestId::new("request:d3-atomic").unwrap(),
            definition.id().clone(), definition.version_label(),
            OperationRequestOrigin::External { context: "D3 atomic integration test".to_owned() },
            vec!["organism:1/products".to_owned(), "organism:1/cytosol".to_owned()],
            vec!["patch:0".to_owned()],
        ).unwrap();
        let amount = AmountOfSubstanceMol::new(1.0).unwrap();
        let quantity = MaterialQuantity::Amount(amount);
        let proposal = TransformationProposal::new_with_port_effects(
            request.id().clone(), definition.id().clone(), definition.version(),
            current.clone(), quantity,
            vec![
                TransformationInputEffect::new("lactate-in", "organism:1/products", lactate.clone(), quantity).unwrap(),
                TransformationInputEffect::new("proton-in", "organism:1/cytosol", proton.clone(), quantity).unwrap(),
            ],
            vec![
                TransformationOutputEffect::new("lactate-out", "patch:0", lactate.clone(), quantity).unwrap(),
                TransformationOutputEffect::new("proton-out", "patch:0", proton.clone(), quantity).unwrap(),
            ],
            Vec::new(), TransformationAtpEffect::neutral(),
        ).unwrap();
        let contract = d3_test_contract();
        let gradient = d3_test_gradient(&current);
        let organism_id = OrganismId::new("organism:1").unwrap();
        let mut runtime = SimulationRuntimeState::new(world_with_d3_aqueous_destination());
        runtime.register_organism(organism_with_d3_gradient_reserve(100.0, &current)).unwrap();
        let mut state = VersionedState::new(current.clone(), runtime);
        let mut request = request;
        let mut execution = OperationExecution::new(
            OperationExecutionId::new("execution:d3-atomic").unwrap(),
            request.id().clone(), None, current.as_str(),
        ).unwrap();
        let transaction = Transaction::new(
            TransactionId::new("transaction:d3-atomic").unwrap(),
            &request, &execution,
            vec![
                CommitScopeReference::new(CommitScopeDomain::Organism, "organism:1").unwrap(),
                CommitScopeReference::new(CommitScopeDomain::Environment, "patch:0").unwrap(),
            ],
            current.as_str(),
            vec![
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:lactate-debit").unwrap(),
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:proton-debit").unwrap(),
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:lactate-credit").unwrap(),
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:proton-credit").unwrap(),
                StateChangeReference::new(StateChangeDomain::Energy, "change:gradient-energy-debit").unwrap(),
            ],
            vec![
                "conservation:d3-lactate-transfer".to_owned(),
                "conservation:d3-proton-transfer".to_owned(),
                "conservation:d3-gradient-work".to_owned(),
            ],
            next.as_str(), "evidence:d3-atomic", "order:d3-atomic",
        ).unwrap();

        let mut rejected_state = state.clone();
        let mut rejected_request = request.clone();
        let mut rejected_execution = execution.clone();
        let rejected_contract = d3_test_contract_with_status(ParameterStatus::Provisional);
        assert_eq!(
            rejected_state.commit_d3_transformation_candidate(
                &current, next.clone(), &definition, &proposal, None, &organism_id,
                &rejected_contract, &gradient, amount, &mut rejected_request,
                &mut rejected_execution, transaction.clone(),
            ),
            Err(TransformationCommitError::D3ContractNotExecutionReady),
        );
        assert_eq!(rejected_state, state);
        assert_eq!(rejected_request.latest_outcome(), None);

        let work = state.commit_d3_transformation_candidate(
            &current, next.clone(), &definition, &proposal, None, &organism_id,
            &contract, &gradient, amount, &mut request, &mut execution, transaction,
        ).unwrap();

        assert_eq!(work, EnergyJoule::new(20.0).unwrap());
        assert_eq!(state.revision(), &next);
        assert_eq!(state.transactions().transactions().len(), 1);
        assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
        let organism = &state.value().organisms()[0];
        assert!(matches!(organism.materials().product_inventory().contents(), OrganismProductInventoryContents::ExplicitlyAbsent));
        assert!(matches!(organism.materials().cytosolic_solutes().contents(), OrganismProductInventoryContents::ExplicitlyAbsent));
        let reserve = organism.materials().d3_gradient_energy_reserve().unwrap();
        assert_eq!(reserve.amount(), EnergyJoule::new(80.0).unwrap());
        assert_eq!(reserve.snapshot_id(), &next);
        let patch = &state.value().world().patches()[0];
        for material_id in [lactate.material_id(), proton.material_id()] {
            let inventory = patch.material_inventories().iter().find(|entry| entry.material_id() == material_id).unwrap();
            assert_eq!(inventory.quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.1).unwrap()));
            let phase = patch.phase_material_inventories().unwrap().iter().find(|entry| entry.material_id() == material_id).unwrap();
            assert_eq!(phase.phase(), PatchMaterialPhase::Aqueous);
            assert_eq!(phase.quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.1).unwrap()));
        }
    }

    #[test]
    fn d3_gradient_debit_stages_with_material_candidate_and_rejects_insufficient_reserve() {
        let current = SnapshotId::new("snapshot:d3-runtime-current").unwrap();
        let next = SnapshotId::new("snapshot:d3-runtime-next").unwrap();
        let contract = d3_test_contract();
        let gradient = d3_test_gradient(&current);
        let organism_id = OrganismId::new("organism:1").unwrap();
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism_with_d3_gradient_reserve(100.0, &current)).unwrap();

        let work = runtime.stage_d3_gradient_energy_debit(
            &organism_id, &contract, &gradient, &current, next.clone(),
            AmountOfSubstanceMol::new(0.5).unwrap(),
        ).unwrap();
        assert_eq!(work, EnergyJoule::new(10.0).unwrap());
        let reserve = runtime.organisms()[0].materials().d3_gradient_energy_reserve().unwrap();
        assert_eq!(reserve.amount(), EnergyJoule::new(90.0).unwrap());
        assert_eq!(reserve.snapshot_id(), &next);

        let before = runtime.clone();
        let refreshed_gradient = d3_test_gradient(&next);
        let error = runtime.stage_d3_gradient_energy_debit(
            &organism_id, &contract, &refreshed_gradient, &next,
            SnapshotId::new("snapshot:d3-runtime-after-failure").unwrap(),
            AmountOfSubstanceMol::new(5.0).unwrap(),
        );
        assert_eq!(
            error,
            Err(RuntimeStateError::D3GradientReserve(D3ContractError::GradientEnergyReserveInsufficient)),
        );
        assert_eq!(runtime, before);
        assert_eq!(
            runtime.stage_d3_gradient_energy_debit(
                &organism_id, &contract, &gradient, &next,
                SnapshotId::new("snapshot:d3-runtime-stale-attempt").unwrap(),
                AmountOfSubstanceMol::new(0.5).unwrap(),
            ),
            Err(RuntimeStateError::D3GradientReserve(D3ContractError::DrivingForceNotExecutionReady)),
        );
        assert_eq!(runtime, before);
    }

    #[test]
    fn transformation_owner_resolution_enforces_declared_location_and_identity() {
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();

        assert!(matches!(
            runtime.resolve_transformation_owner(
                TransformationAccountingLocation::EnvironmentalMaterial,
                "patch:0",
            ),
            Ok(ResolvedTransformationOwner::EnvironmentalPatch(_)),
        ));
        assert!(matches!(
            runtime.resolve_transformation_owner(
                TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
                "organism:1/R6",
            ),
            Ok(ResolvedTransformationOwner::Organism(_)),
        ));
        assert!(matches!(
            runtime.resolve_transformation_owner(
                TransformationAccountingLocation::AssembledStructure,
                "structure:membrane",
            ),
            Ok(ResolvedTransformationOwner::Structure { .. }),
        ));
        assert!(matches!(
            runtime.resolve_transformation_owner(
                TransformationAccountingLocation::OrganismAcquiredMaterial,
                "organism:1/acquired",
            ),
            Ok(ResolvedTransformationOwner::Organism(_)),
        ));
        assert!(matches!(
            runtime.resolve_transformation_owner(
                TransformationAccountingLocation::OrganismProductInventory,
                "organism:1/products",
            ),
            Ok(ResolvedTransformationOwner::Organism(_)),
        ));
        assert_eq!(
            runtime.resolve_transformation_owner(
                TransformationAccountingLocation::OrganismProductInventory,
                "organism:1/acquired",
            ).unwrap_err(),
            TransformationOwnerResolutionError::OwnerLocationMismatch,
        );
        assert_eq!(
            runtime.resolve_transformation_owner(
                TransformationAccountingLocation::EnvironmentalOutput,
                "organism:1",
            ).unwrap_err(),
            TransformationOwnerResolutionError::OwnerLocationMismatch,
        );
        assert_eq!(
            runtime.resolve_transformation_owner(
                TransformationAccountingLocation::EnvironmentalMaterial,
                "  ",
            ).unwrap_err(),
            TransformationOwnerResolutionError::EmptyOwnerReference,
        );
    }

    #[test]
    fn independent_multi_port_effects_resolve_through_declared_inventory_locations() {
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();

        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:generic-test").unwrap(), 1,
        ).unwrap();
        let profile = crate::identity::ProfileId::new("profile:owner-resolution-test").unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.multi-owner-effects").unwrap(),
            1,
            profile,
            TransformationFunctionalCategory::BreakdownAndConversion,
            "Exercise independent multi-input and multi-output owner resolution.",
            vec![
                TransformationInputPort::new(
                    "input-a", TransformationAccountingLocation::OrganismAcquiredMaterial,
                    material.clone(), crate::quantity::MaterialQuantityBasis::AmountOfSubstance,
                    true, TransformationInputDisposition::Consumed,
                ).unwrap(),
                TransformationInputPort::new(
                    "input-b", TransformationAccountingLocation::OrganismAcquiredMaterial,
                    material.clone(), crate::quantity::MaterialQuantityBasis::AmountOfSubstance,
                    true, TransformationInputDisposition::Consumed,
                ).unwrap(),
            ],
            vec![
                TransformationOutputPort::new(
                    "output-a", TransformationAccountingLocation::OrganismProductInventory,
                    material.clone(), crate::quantity::MaterialQuantityBasis::AmountOfSubstance,
                    true, TransformationOutputKind::Product,
                ).unwrap(),
                TransformationOutputPort::new(
                    "output-b", TransformationAccountingLocation::OrganismProductInventory,
                    material, crate::quantity::MaterialQuantityBasis::AmountOfSubstance,
                    true, TransformationOutputKind::Coproduct,
                ).unwrap(),
            ],
            vec![],
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
        let proposal = TransformationProposal::new_with_port_effects(
            OperationRequestId::new("request:owner-resolution-test").unwrap(),
            definition.id().clone(),
            definition.version(),
            SnapshotId::new("snapshot:owner-resolution-test").unwrap(),
            quantity,
            vec![
                TransformationInputEffect::new(
                    "input-a", "organism:1/acquired",
                    MaterialDefinitionReference::new(MaterialDefinitionId::new("material:generic-test").unwrap(), 1).unwrap(),
                    quantity,
                ).unwrap(),
                TransformationInputEffect::new(
                    "input-b", "organism:1/acquired",
                    MaterialDefinitionReference::new(MaterialDefinitionId::new("material:generic-test").unwrap(), 1).unwrap(),
                    quantity,
                ).unwrap(),
            ],
            vec![
                TransformationOutputEffect::new(
                    "output-a", "organism:1/products",
                    MaterialDefinitionReference::new(MaterialDefinitionId::new("material:generic-test").unwrap(), 1).unwrap(),
                    quantity,
                ).unwrap(),
                TransformationOutputEffect::new(
                    "output-b", "organism:1/products",
                    MaterialDefinitionReference::new(MaterialDefinitionId::new("material:generic-test").unwrap(), 1).unwrap(),
                    quantity,
                ).unwrap(),
            ],
            vec![],
            TransformationAtpEffect::neutral(),
        ).unwrap();

        let resolved = runtime.resolve_transformation_effect_owners(&definition, &proposal).unwrap();
        assert_eq!(resolved.inputs.len(), 2);
        assert_eq!(resolved.outputs.len(), 2);
        assert!(resolved.inputs.iter().all(|(_, owner)| matches!(owner, ResolvedTransformationOwner::Organism(_))));
        assert!(resolved.outputs.iter().all(|(_, owner)| matches!(owner, ResolvedTransformationOwner::Organism(_))));
    }

    #[test]
    fn transformation_staging_requires_refinement_for_material_inside_adaptive_r_pool() {
        let (adaptive, _catalog, material_id, _) = adaptive_pool_fixture(
            crate::material::CompositionCharacterization::Complete,
        );
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::Adaptive(adaptive))).unwrap();
        let material = MaterialDefinitionReference::new(material_id, 1).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.adaptive-input-resolution").unwrap(),
            1,
            ProfileId::new("profile:adaptive-input-resolution").unwrap(),
            TransformationFunctionalCategory::BreakdownAndConversion,
            "A material-specific transfer must not consume an aggregate owner directly.",
            vec![TransformationInputPort::new(
                "r6-input",
                TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
                material.clone(),
                MaterialQuantityBasis::Mass,
                true,
                TransformationInputDisposition::Transferred,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "product-output",
                TransformationAccountingLocation::OrganismProductInventory,
                material.clone(),
                MaterialQuantityBasis::Mass,
                true,
                TransformationOutputKind::TransferredMaterial,
            ).unwrap()],
            Vec::new(),
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::IdentityPreservingTransfer,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let quantity = MaterialQuantity::Mass(MassKg::new(1.0).unwrap());
        let proposal = TransformationProposal::new(
            OperationRequestId::new("request:adaptive-input-resolution").unwrap(),
            definition.id().clone(),
            definition.version(),
            SnapshotId::new("snapshot:adaptive-input-resolution").unwrap(),
            quantity,
            vec![TransformationMaterialTransfer::new(
                "r6-input", "product-output",
                "organism:1/R6", "organism:1/products", material, quantity,
            ).unwrap()],
            Vec::new(),
            TransformationAtpEffect::neutral(),
        ).unwrap();
        let before = runtime.clone();
        assert_eq!(
            runtime.stage_transformation_effects(&definition, &proposal, None),
            Err(RuntimeStateError::TransformationResolutionRequirement(
                crate::transformation::TransformationEvaluationReason::InputRefinementRequired,
            )),
        );
        assert_eq!(runtime, before);
    }

    #[test]
    fn transformation_staging_requires_refinement_for_adaptive_r_pool_output() {
        let (adaptive, _, _, _) = adaptive_pool_fixture(
            crate::material::CompositionCharacterization::Complete,
        );
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::Adaptive(adaptive))).unwrap();
        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:composite-seed").unwrap(), 1,
        ).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.adaptive-output-resolution").unwrap(),
            1,
            ProfileId::new("profile:adaptive-output-resolution").unwrap(),
            TransformationFunctionalCategory::BreakdownAndConversion,
            "A material-specific output cannot be credited into an unresolved aggregate owner.",
            vec![TransformationInputPort::new(
                "acquired-input",
                TransformationAccountingLocation::OrganismAcquiredMaterial,
                material.clone(),
                MaterialQuantityBasis::Mass,
                true,
                TransformationInputDisposition::Transferred,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "r6-output",
                TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
                material.clone(),
                MaterialQuantityBasis::Mass,
                true,
                TransformationOutputKind::TransferredMaterial,
            ).unwrap()],
            Vec::new(),
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::IdentityPreservingTransfer,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let quantity = MaterialQuantity::Mass(MassKg::new(0.25).unwrap());
        let proposal = TransformationProposal::new(
            OperationRequestId::new("request:adaptive-output-resolution").unwrap(),
            definition.id().clone(),
            definition.version(),
            SnapshotId::new("snapshot:adaptive-output-resolution").unwrap(),
            quantity,
            vec![TransformationMaterialTransfer::new(
                "acquired-input", "r6-output",
                "organism:1/acquired", "organism:1/R6", material, quantity,
            ).unwrap()],
            Vec::new(),
            TransformationAtpEffect::neutral(),
        ).unwrap();
        let before = runtime.clone();
        assert_eq!(
            runtime.stage_transformation_effects(&definition, &proposal, None),
            Err(RuntimeStateError::TransformationResolutionRequirement(
                crate::transformation::TransformationEvaluationReason::OutputRefinementRequired,
            )),
        );
        assert_eq!(runtime, before);
    }

    #[test]
    fn independent_effect_staging_moves_material_across_organism_owners_atomically() {
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();
        let material_id = MaterialDefinitionId::new("material:composite-seed").unwrap();
        let material = MaterialDefinitionReference::new(material_id.clone(), 1).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.acquired-to-r1").unwrap(),
            1,
            crate::identity::ProfileId::new("profile:owner-staging-test").unwrap(),
            TransformationFunctionalCategory::BreakdownAndConversion,
            "Move an explicitly accounted material between two organism-owned locations.",
            vec![TransformationInputPort::new(
                "acquired-input",
                TransformationAccountingLocation::OrganismAcquiredMaterial,
                material.clone(),
                MaterialQuantityBasis::Mass,
                true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "r1-output",
                TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::Water),
                material.clone(),
                MaterialQuantityBasis::Mass,
                true,
                TransformationOutputKind::TransferredMaterial,
            ).unwrap()],
            Vec::new(),
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let quantity = MaterialQuantity::Mass(MassKg::new(1.0).unwrap());
        let proposal = TransformationProposal::new_with_port_effects(
            OperationRequestId::new("request:owner-staging-success").unwrap(),
            definition.id().clone(),
            definition.version(),
            SnapshotId::new("snapshot:owner-staging").unwrap(),
            quantity,
            vec![TransformationInputEffect::new(
                "acquired-input", "organism:1/acquired", material.clone(), quantity,
            ).unwrap()],
            vec![TransformationOutputEffect::new(
                "r1-output", "organism:1/R1", material.clone(), quantity,
            ).unwrap()],
            Vec::new(),
            TransformationAtpEffect::neutral(),
        ).unwrap();

        runtime.stage_transformation_effects(&definition, &proposal, None).unwrap();
        let organism = &runtime.organisms()[0];
        assert!(matches!(
            organism.materials().acquired_material().contents(),
            AcquiredMaterialContents::ExplicitlyAbsent,
        ));
        let ResourcePoolContents::Present(r1) = organism.materials().resources()
            .pool(InternalResourceType::Water).contents() else {
            panic!("R1 is credited by the staged transformation");
        };
        assert_eq!(r1.len(), 1);
        assert_eq!(r1[0].material_id(), &material_id);
        assert_eq!(r1[0].quantity(), quantity);
    }

    #[test]
    fn failed_independent_effect_staging_leaves_every_candidate_owner_unchanged() {
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();
        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:composite-seed").unwrap(), 1,
        ).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.insufficient-acquired").unwrap(),
            1,
            crate::identity::ProfileId::new("profile:owner-staging-test").unwrap(),
            TransformationFunctionalCategory::BreakdownAndConversion,
            "Reject an input debit that exceeds the authoritative inventory.",
            vec![TransformationInputPort::new(
                "acquired-input",
                TransformationAccountingLocation::OrganismAcquiredMaterial,
                material.clone(),
                MaterialQuantityBasis::Mass,
                true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "r1-output",
                TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::Water),
                material.clone(),
                MaterialQuantityBasis::Mass,
                true,
                TransformationOutputKind::TransferredMaterial,
            ).unwrap()],
            Vec::new(),
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let quantity = MaterialQuantity::Mass(MassKg::new(2.0).unwrap());
        let proposal = TransformationProposal::new_with_port_effects(
            OperationRequestId::new("request:owner-staging-failure").unwrap(),
            definition.id().clone(),
            definition.version(),
            SnapshotId::new("snapshot:owner-staging").unwrap(),
            quantity,
            vec![TransformationInputEffect::new(
                "acquired-input", "organism:1/acquired", material.clone(), quantity,
            ).unwrap()],
            vec![TransformationOutputEffect::new(
                "r1-output", "organism:1/R1", material, quantity,
            ).unwrap()],
            Vec::new(),
            TransformationAtpEffect::neutral(),
        ).unwrap();
        let before = runtime.clone();
        assert!(matches!(
            runtime.stage_transformation_effects(&definition, &proposal, None),
            Err(RuntimeStateError::Quantity(QuantityError::Negative)),
        ));
        assert_eq!(runtime, before);
    }

    #[test]
    fn shared_transformation_path_commits_candidate_and_request_history_together() {
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();
        let snapshot = SnapshotId::new("snapshot:owner-commit").unwrap();
        let resulting = SnapshotId::new("snapshot:owner-commit-next").unwrap();
        let material_id = MaterialDefinitionId::new("material:composite-seed").unwrap();
        let material = MaterialDefinitionReference::new(material_id.clone(), 1).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.shared-commit").unwrap(),
            1,
            crate::identity::ProfileId::new("profile:owner-commit-test").unwrap(),
            TransformationFunctionalCategory::BreakdownAndConversion,
            "Exercise the shared stage-and-commit boundary.",
            vec![TransformationInputPort::new(
                "acquired-input", TransformationAccountingLocation::OrganismAcquiredMaterial,
                material.clone(), MaterialQuantityBasis::Mass, true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "r1-output", TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::Water),
                material.clone(), MaterialQuantityBasis::Mass, true,
                TransformationOutputKind::TransferredMaterial,
            ).unwrap()],
            Vec::new(),
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let request = OperationRequest::new(
            OperationRequestId::new("request:owner-commit").unwrap(),
            definition.id().clone(),
            definition.version_label(),
            OperationRequestOrigin::External { context: "runtime integration test".to_owned() },
            vec!["organism:1/acquired".to_owned()],
            vec!["organism:1/R1".to_owned()],
        ).unwrap();
        let proposal = TransformationProposal::new_with_port_effects(
            request.id().clone(), definition.id().clone(), definition.version(),
            snapshot.clone(), MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
            vec![TransformationInputEffect::new(
                "acquired-input", "organism:1/acquired", material.clone(),
                MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
            ).unwrap()],
            vec![TransformationOutputEffect::new(
                "r1-output", "organism:1/R1", material.clone(),
                MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
            ).unwrap()],
            Vec::new(), TransformationAtpEffect::neutral(),
        ).unwrap();
        let mut execution = OperationExecution::new(
            crate::identity::OperationExecutionId::new("execution:owner-commit").unwrap(),
            request.id().clone(), None, snapshot.as_str(),
        ).unwrap();
        let transaction = Transaction::new(
            TransactionId::new("transaction:owner-commit").unwrap(),
            &request, &execution,
            vec![CommitScopeReference::new(
                CommitScopeDomain::Organism, "organism:1",
            ).unwrap()],
            snapshot.as_str(),
            vec![
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:acquired-debit").unwrap(),
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:R1-credit").unwrap(),
            ],
            vec!["conservation:composite-seed-transfer".to_owned()],
            resulting.as_str(), "evidence:owner-commit", "order:owner-commit",
        ).unwrap();
        let mut request = request;
        let mut state = VersionedState::new(snapshot.clone(), runtime);
        state.commit_transformation_candidate(
            &snapshot, resulting.clone(), &definition, &proposal, None,
            &mut request, &mut execution, transaction,
        ).unwrap();

        assert_eq!(state.revision(), &resulting);
        assert_eq!(state.transactions().transactions().len(), 1);
        assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
        assert!(matches!(
            execution.events().last().map(|event| event.kind()),
            Some(crate::operation_execution::OperationExecutionEventKind::OutcomeRecorded {
                outcome: OperationRequestOutcome::Committed,
                transaction_id: Some(_),
            })
        ));
        let organism = &state.value().organisms()[0];
        assert!(matches!(
            organism.materials().acquired_material().contents(),
            AcquiredMaterialContents::ExplicitlyAbsent,
        ));
        assert!(matches!(
            organism.materials().resources().pool(InternalResourceType::Water).contents(),
            ResourcePoolContents::Present(entries) if entries.len() == 1
                && entries[0].material_id() == &material_id
        ));
    }

    #[test]
    fn environmental_phase_debit_and_atp_credit_stage_through_the_shared_effect_path() {
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();
        let material_id = MaterialDefinitionId::new("material:glucose").unwrap();
        let material = MaterialDefinitionReference::new(material_id.clone(), 1).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.environment-to-r6-atp").unwrap(),
            1,
            crate::identity::ProfileId::new("profile:environment-stage-test").unwrap(),
            TransformationFunctionalCategory::AcquisitionAndRelease,
            "Debit one explicit environmental phase allocation and credit R6 and ATP.",
            vec![TransformationInputPort::new(
                "environment-input", TransformationAccountingLocation::EnvironmentalMaterial,
                material.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "r6-output", TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
                material.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
                TransformationOutputKind::TransferredMaterial,
            ).unwrap()],
            Vec::new(),
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::PerExtent {
                consumed: RationalCoefficient::new(0, 1).unwrap(),
                produced: RationalCoefficient::new(1, 4).unwrap(),
            },
        ).unwrap();
        let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
        let proposal = TransformationProposal::new_with_port_effects(
            OperationRequestId::new("request:environment-stage").unwrap(),
            definition.id().clone(), definition.version(),
            SnapshotId::new("snapshot:environment-stage").unwrap(), quantity,
            vec![TransformationInputEffect::new(
                "environment-input", "patch:0", material.clone(), quantity,
            ).unwrap()],
            vec![TransformationOutputEffect::new(
                "r6-output", "organism:1/R6", material, quantity,
            ).unwrap()],
            Vec::new(),
            TransformationAtpEffect::new(
                AmountOfSubstanceMol::new(0.0).unwrap(),
                AmountOfSubstanceMol::new(0.25).unwrap(),
            ),
        ).unwrap();

        runtime.stage_transformation_effects(&definition, &proposal, Some("organism:1/atp")).unwrap();
        let patch = &runtime.world().patches()[0];
        assert_eq!(patch.material_inventories()[0].quantity(), MaterialQuantity::Amount(
            AmountOfSubstanceMol::new(1.0).unwrap(),
        ));
        assert_eq!(patch.phase_material_inventories().unwrap()[0].quantity(), MaterialQuantity::Amount(
            AmountOfSubstanceMol::new(1.0).unwrap(),
        ));
        let organism = &runtime.organisms()[0];
        let ResourcePoolContents::Present(r6) = organism.materials().resources()
            .pool(InternalResourceType::UsableCarbohydrates).contents() else {
            panic!("R6 is credited by the staged effect");
        };
        assert_eq!(r6[0].quantity(), quantity);
        assert_eq!(organism.materials().resources().atp_reserve().amount().value(), 0.25);
    }

    #[test]
    fn phase_qualified_environmental_output_updates_the_declared_phase_and_aggregate() {
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();
        let material_id = MaterialDefinitionId::new("material:composite-seed").unwrap();
        let material = MaterialDefinitionReference::new(material_id.clone(), 1).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.acquired-to-explicit-environmental-phase").unwrap(),
            1,
            crate::identity::ProfileId::new("profile:phase-output-test").unwrap(),
            TransformationFunctionalCategory::AcquisitionAndRelease,
            "Transfer acquired material into an explicitly declared environmental phase.",
            vec![TransformationInputPort::new(
                "acquired-input",
                TransformationAccountingLocation::OrganismAcquiredMaterial,
                material.clone(),
                MaterialQuantityBasis::Mass,
                true,
                TransformationInputDisposition::Transferred,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "environmental-output",
                TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
                material.clone(),
                MaterialQuantityBasis::Mass,
                true,
                TransformationOutputKind::TransferredMaterial,
            ).unwrap()],
            Vec::new(),
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::IdentityPreservingTransfer,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let quantity = MaterialQuantity::Mass(MassKg::new(1.0).unwrap());
        let proposal = TransformationProposal::new_with_port_effects(
            OperationRequestId::new("request:phase-output").unwrap(),
            definition.id().clone(),
            definition.version(),
            SnapshotId::new("snapshot:phase-output").unwrap(),
            quantity,
            vec![TransformationInputEffect::new(
                "acquired-input", "organism:1/acquired", material.clone(), quantity,
            ).unwrap()],
            vec![TransformationOutputEffect::new(
                "environmental-output", "patch:0", material, quantity,
            ).unwrap()],
            Vec::new(),
            TransformationAtpEffect::neutral(),
        ).unwrap();

        runtime.stage_transformation_effects(&definition, &proposal, None).unwrap();

        let organism = &runtime.organisms()[0];
        assert!(matches!(
            organism.materials().acquired_material().contents(),
            AcquiredMaterialContents::ExplicitlyAbsent,
        ));
        let patch = &runtime.world().patches()[0];
        assert_eq!(
            patch.material_inventories().iter()
                .find(|entry| entry.material_id().as_str() == "material:composite-seed")
                .unwrap().quantity(),
            quantity,
        );
        assert_eq!(
            patch.phase_material_inventories().unwrap().iter()
                .find(|entry| entry.material_id().as_str() == "material:composite-seed")
                .unwrap().phase(),
            PatchMaterialPhase::Aqueous,
        );
        assert_eq!(
            patch.phase_material_inventories().unwrap().iter()
                .find(|entry| entry.material_id().as_str() == "material:composite-seed")
                .unwrap().quantity(),
            quantity,
        );
    }

    #[test]
    fn acquired_material_can_be_incorporated_into_an_existing_structure() {
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();
        let material_id = MaterialDefinitionId::new("material:composite-seed").unwrap();
        let material = MaterialDefinitionReference::new(material_id.clone(), 1).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.acquired-to-structure").unwrap(),
            1,
            crate::identity::ProfileId::new("profile:structure-stage-test").unwrap(),
            TransformationFunctionalCategory::AssemblyAndConstruction,
            "Transfer acquired material into an explicitly identified structure composition.",
            vec![TransformationInputPort::new(
                "acquired-input", TransformationAccountingLocation::OrganismAcquiredMaterial,
                material.clone(), MaterialQuantityBasis::Mass, true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "structure-output", TransformationAccountingLocation::AssembledStructure,
                material.clone(), MaterialQuantityBasis::Mass, true,
                TransformationOutputKind::StructuralIncorporation,
            ).unwrap()],
            Vec::new(),
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let quantity = MaterialQuantity::Mass(MassKg::new(1.0).unwrap());
        let proposal = TransformationProposal::new_with_port_effects(
            OperationRequestId::new("request:structure-stage").unwrap(),
            definition.id().clone(), definition.version(),
            SnapshotId::new("snapshot:structure-stage").unwrap(), quantity,
            vec![TransformationInputEffect::new(
                "acquired-input", "organism:1/acquired", material.clone(), quantity,
            ).unwrap()],
            vec![TransformationOutputEffect::new(
                "structure-output", "structure:membrane", material, quantity,
            ).unwrap()],
            Vec::new(), TransformationAtpEffect::neutral(),
        ).unwrap();

        runtime.stage_transformation_effects(&definition, &proposal, None).unwrap();
        let organism = &runtime.organisms()[0];
        assert!(matches!(
            organism.materials().acquired_material().contents(),
            AcquiredMaterialContents::ExplicitlyAbsent,
        ));
        let OrganismStructureContents::Present(structures) = organism.structures().structures() else {
            panic!("structure collection remains resolved");
        };
        let StructureComposition::Present(composition) = structures[0].composition() else {
            panic!("structure composition remains resolved");
        };
        assert!(composition.iter().any(|entry| entry.material_id() == &material_id));
    }

    #[test]
    fn d1_requires_exact_intact_functional_cytoplasmic_membrane_host() {
        let host = StructureId::new("structure:membrane").unwrap();
        let functional = organism(ResourcePoolContents::ExplicitlyAbsent);
        assert!(has_functional_d1_membrane_host(&functional, &host));

        let damaged = organism_with_membrane_state(
            ResourcePoolContents::ExplicitlyAbsent,
            StructureKind::CytoplasmicMembrane,
            StructuralIntegrity::Damaged,
            StructuralFunction::Functional,
        );
        assert!(!has_functional_d1_membrane_host(&damaged, &host));

        let impaired = organism_with_membrane_state(
            ResourcePoolContents::ExplicitlyAbsent,
            StructureKind::CytoplasmicMembrane,
            StructuralIntegrity::Intact,
            StructuralFunction::Impaired,
        );
        assert!(!has_functional_d1_membrane_host(&impaired, &host));

        let wrong_structure = organism_with_membrane_state(
            ResourcePoolContents::ExplicitlyAbsent,
            StructureKind::Accessory,
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        );
        assert!(!has_functional_d1_membrane_host(&wrong_structure, &host));
    }

    #[test]
    fn patch_to_r6_transfer_debits_and_credits_equal_typed_quantity_once() {
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();

        let receipt = runtime.stage_material_transfer_to_r6(
            PatchCoordinate::new(0, 0),
            &OrganismId::new("organism:1").unwrap(),
            &MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
        ).unwrap();

        assert_eq!(receipt.quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()));
        assert_eq!(receipt.source_quantity_before(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()));
        assert_eq!(receipt.source_quantity_after(), Some(MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.5).unwrap())));
        assert_eq!(receipt.destination_quantity_before(), None);
        assert_eq!(receipt.destination_quantity_after(), receipt.quantity());
        assert_eq!(receipt.atp_reserve_before(), receipt.atp_reserve_after());
        let source = runtime.world().patch_at(PatchCoordinate::new(0, 0)).unwrap()
            .material_inventories().iter().find(|entry| entry.material_id().as_str() == "material:glucose").unwrap();
        assert_eq!(source.quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.5).unwrap()));
        let aqueous: Vec<_> = runtime.world().patch_at(PatchCoordinate::new(0, 0)).unwrap()
            .aqueous_material_inventory().unwrap().collect();
        assert_eq!(aqueous.len(), 1);
        assert_eq!(aqueous[0].quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.5).unwrap()));

        let organism = &runtime.organisms()[0];
        let r6 = organism.materials().resources().pool(InternalResourceType::UsableCarbohydrates);
        let ResourcePoolContents::Present(entries) = r6.contents() else { panic!("R6 should now be present") };
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].quantity(), receipt.quantity());
        assert_eq!(organism.materials().resources().atp_reserve().amount(), AmountOfSubstanceMol::new(0.0).unwrap());
        assert_eq!(organism.materials().acquired_material().contents(),
            &AcquiredMaterialContents::Present(vec![inventory_entry("material:composite-seed", MaterialQuantity::Mass(MassKg::new(1.0).unwrap()))]));
    }



    #[test]
    fn transfer_debits_only_the_aqueous_share_of_a_multi_phase_inventory() {
        let geometry = WorldGeometry::new(
            LengthMetre::new(1.0).unwrap(),
            LengthMetre::new(2.0).unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
        ).unwrap();
        let glucose = MaterialDefinitionId::new("material:glucose").unwrap();
        let patch = Patch::new(
            PatchId::new("patch:0").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![inventory_entry(
                "material:glucose",
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
            )],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(293.15).unwrap(),
                PhValue::new(7.0).unwrap(),
                Some(PressurePascal::new(101_325.0).unwrap()),
            ),
        ).unwrap().with_phase_material_inventories(vec![
            PhaseMaterialInventoryEntry::new(
                glucose.clone(), 1, PatchMaterialPhase::Aqueous,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            ).unwrap(),
            PhaseMaterialInventoryEntry::new(
                glucose, 1, PatchMaterialPhase::MineralSolid,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            ).unwrap(),
        ]).unwrap();
        let world = World::new(
            WorldId::new("world:two-phase").unwrap(),
            geometry,
            BoundaryCondition::Closed,
            vec![patch],
        ).unwrap();
        let mut runtime = SimulationRuntimeState::new(world);
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();

        runtime.stage_material_transfer_to_r6(
            PatchCoordinate::new(0, 0),
            &OrganismId::new("organism:1").unwrap(),
            &MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
        ).unwrap();

        let patch = runtime.world().patch_at(PatchCoordinate::new(0, 0)).unwrap();
        assert_eq!(patch.material_inventories()[0].quantity(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.5).unwrap()));
        let allocations = patch.phase_material_inventories().unwrap();
        let aqueous = allocations.iter().find(|entry| entry.phase() == PatchMaterialPhase::Aqueous).unwrap();
        let solid = allocations.iter().find(|entry| entry.phase() == PatchMaterialPhase::MineralSolid).unwrap();
        assert_eq!(aqueous.quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()));
        assert_eq!(solid.quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()));
    }

    #[test]
    fn transfer_rejects_a_non_molar_quantity_basis() {
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();
        let before = runtime.clone();
        let result = runtime.stage_material_transfer_to_r6(
            PatchCoordinate::new(0, 0),
            &OrganismId::new("organism:1").unwrap(),
            &MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            MaterialQuantity::Mass(MassKg::new(0.001).unwrap()),
        );
        assert_eq!(result, Err(RuntimeStateError::D1RequiresMolarAmount));
        assert_eq!(runtime, before);
    }

    #[test]
    fn transfer_rejects_a_patch_outside_the_organism_footprint() {
        let geometry = WorldGeometry::new(
            LengthMetre::new(1.0).unwrap(),
            LengthMetre::new(2.0).unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
        ).unwrap();
        let conditions = EnvironmentalConditions::new(
            TemperatureKelvin::new(293.15).unwrap(),
            PhValue::new(7.0).unwrap(),
            Some(PressurePascal::new(101_325.0).unwrap()),
        );
        let make_patch = |id: &str, coordinate: PatchCoordinate| {
            Patch::new(
                PatchId::new(id).unwrap(),
                coordinate,
                vec![inventory_entry(
                    "material:glucose",
                    MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
                )],
                conditions,
            ).unwrap().with_phase_material_inventories(vec![
                PhaseMaterialInventoryEntry::new(
                    MaterialDefinitionId::new("material:glucose").unwrap(), 1,
                    PatchMaterialPhase::Aqueous,
                    MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
                ).unwrap(),
            ]).unwrap()
        };
        let world = World::new(
            WorldId::new("world:two-patches").unwrap(),
            geometry,
            BoundaryCondition::Closed,
            vec![
                make_patch("patch:0", PatchCoordinate::new(0, 0)),
                make_patch("patch:1", PatchCoordinate::new(1, 0)),
            ],
        ).unwrap();
        let mut runtime = SimulationRuntimeState::new(world);
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();
        let before = runtime.clone();
        let result = runtime.stage_material_transfer_to_r6(
            PatchCoordinate::new(1, 0),
            &OrganismId::new("organism:1").unwrap(),
            &MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
        );
        assert_eq!(result, Err(RuntimeStateError::OrganismDoesNotOccupySourcePatch));
        assert_eq!(runtime, before);
    }

    #[test]
    fn transfer_requires_a_complete_phase_partition() {
        let mut runtime = SimulationRuntimeState::new(world_with_phase(None));
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();
        let before = runtime.clone();
        let result = runtime.stage_material_transfer_to_r6(
            PatchCoordinate::new(0, 0),
            &OrganismId::new("organism:1").unwrap(),
            &MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
        );
        assert_eq!(result, Err(RuntimeStateError::PhasePartitionUnresolved));
        assert_eq!(runtime, before);
    }

    #[test]
    fn transfer_rejects_material_confined_to_non_aqueous_phase() {
        let mut runtime = SimulationRuntimeState::new(world_with_phase(Some(PatchMaterialPhase::MineralSolid)));
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();
        let before = runtime.clone();
        let result = runtime.stage_material_transfer_to_r6(
            PatchCoordinate::new(0, 0),
            &OrganismId::new("organism:1").unwrap(),
            &MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
        );
        assert_eq!(result, Err(RuntimeStateError::SourceNotAqueous));
        assert_eq!(runtime, before);
    }

    #[test]
    fn insufficient_source_leaves_candidate_unchanged() {
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();
        let before = runtime.clone();
        let result = runtime.stage_material_transfer_to_r6(
            PatchCoordinate::new(0, 0),
            &OrganismId::new("organism:1").unwrap(),
            &MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
        );
        assert_eq!(result, Err(RuntimeStateError::Quantity(QuantityError::Negative)));
        assert_eq!(runtime, before);
    }

    #[test]
    fn unresolved_r6_blocks_transfer_without_debiting_source() {
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::Unresolved)).unwrap();
        let before = runtime.clone();
        let result = runtime.stage_material_transfer_to_r6(
            PatchCoordinate::new(0, 0),
            &OrganismId::new("organism:1").unwrap(),
            &MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
        );
        assert_eq!(result, Err(RuntimeStateError::UnresolvedR6));
        assert_eq!(runtime, before);
    }
    #[test]
    fn destination_basis_mismatch_rejects_transfer_without_partial_debit() {
        let r6 = ResourcePoolContents::Present(vec![inventory_entry(
            "material:glucose",
            MaterialQuantity::Mass(MassKg::new(0.25).unwrap()),
        )]);
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(r6)).unwrap();
        let before = runtime.clone();
        let result = runtime.stage_material_transfer_to_r6(
            PatchCoordinate::new(0, 0),
            &OrganismId::new("organism:1").unwrap(),
            &MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
        );
        assert_eq!(result, Err(RuntimeStateError::Quantity(QuantityError::IncompatibleBasis)));
        assert_eq!(runtime, before);
    }

    #[test]
    fn transfer_rejects_nonpositive_quantity_and_wrong_material_version() {
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();
        let before = runtime.clone();
        let zero = runtime.stage_material_transfer_to_r6(
            PatchCoordinate::new(0, 0),
            &OrganismId::new("organism:1").unwrap(),
            &MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
        );
        assert_eq!(zero, Err(RuntimeStateError::NonPositiveTransfer));
        let wrong_version = runtime.stage_material_transfer_to_r6(
            PatchCoordinate::new(0, 0),
            &OrganismId::new("organism:1").unwrap(),
            &MaterialDefinitionId::new("material:glucose").unwrap(),
            2,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
        );
        assert_eq!(wrong_version, Err(RuntimeStateError::MaterialVersionMismatch));
        assert_eq!(runtime, before);
    }

    #[test]
    fn transfer_candidate_publishes_with_one_transaction_or_not_at_all() {
        let mut initial = SimulationRuntimeState::new(world());
        initial.register_organism(organism(ResourcePoolContents::ExplicitlyAbsent)).unwrap();
        let mut candidate = initial.clone();
        let receipt = candidate.stage_material_transfer_to_r6(
            PatchCoordinate::new(0, 0),
            &OrganismId::new("organism:1").unwrap(),
            &MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
        ).unwrap();

        let basis = SnapshotId::new("state:before").unwrap();
        let resulting = SnapshotId::new("state:after").unwrap();
        let mut versioned = VersionedState::new(basis.clone(), initial);
        let mut request = OperationRequest::new(
            OperationRequestId::new("request:d1").unwrap(),
            TransformationDefinitionId::new("mvs.glucose.selective_passive_uptake").unwrap(),
            "v1",
            OperationRequestOrigin::External { context: "runtime-transfer-test".to_owned() },
            vec!["environment:patch:0/material:glucose".to_owned()],
            vec!["organism:1/R6".to_owned()],
        ).unwrap();
        let mut execution = OperationExecution::new(
            OperationExecutionId::new("execution:d1").unwrap(),
            request.id().clone(),
            None,
            "state:before",
        ).unwrap();
        let transaction = Transaction::new(
            TransactionId::new("transaction:d1").unwrap(),
            &request,
            &execution,
            vec![
                CommitScopeReference::new(CommitScopeDomain::Environment, receipt.source_patch_id().as_str()).unwrap(),
                CommitScopeReference::new(CommitScopeDomain::Organism, receipt.organism_id().as_str()).unwrap(),
            ],
            basis.as_str(),
            vec![
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "receipt:source-debit").unwrap(),
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "receipt:R6-credit").unwrap(),
            ],
            vec!["receipt:equal-material-quantity-and-ATP-unchanged".to_owned()],
            resulting.as_str(),
            "evidence:runtime-transfer-test",
            "order:runtime-transfer-test",
        ).unwrap();

        versioned.commit(
            &basis,
            resulting.clone(),
            candidate,
            &mut request,
            &mut execution,
            transaction,
        ).unwrap();

        assert_eq!(versioned.revision(), &resulting);
        assert_eq!(versioned.transactions().transactions().len(), 1);
        assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
        assert_eq!(versioned.value().world().patch_at(PatchCoordinate::new(0, 0)).unwrap().material_inventories()[0].quantity(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.5).unwrap()));
        let ResourcePoolContents::Present(entries) = versioned.value().organisms()[0].materials().resources()
            .pool(InternalResourceType::UsableCarbohydrates).contents() else { panic!("R6 should be present") };
        assert_eq!(entries[0].quantity(), receipt.quantity());
        assert_eq!(execution.events().len(), 1);
    }

    #[test]
    fn supported_phase_volume_effect_updates_the_declared_patch_category() {
        let mut runtime = SimulationRuntimeState::new(world_with_phase_volumes());
        let effect = crate::transformation::TransformationPhaseVolumeEffect::supported(
            "patch:0",
            TransformationPhaseVolumeCategory::Aqueous,
            TransformationPhaseVolumeDirection::Increase,
            VolumeCubicMetre::new(0.05).unwrap(),
            "change:test-phase-volume",
            "test:explicit-aggregate-volume-basis",
            "test:fixture-evidence",
        ).unwrap();

        runtime.apply_transformation_phase_volume_effect(&effect).unwrap();

        let volumes = runtime.world().patches()[0].phase_volumes().unwrap();
        assert_eq!(volumes.aqueous().value(), 0.25);
        assert_eq!(volumes.mineral_solid().value(), 0.1);
    }

    #[test]
    fn phase_volume_effect_rejects_underflow_and_capacity_overflow_without_mutation() {
        let mut runtime = SimulationRuntimeState::new(world_with_phase_volumes());
        let before = runtime.world().clone();
        let underflow = crate::transformation::TransformationPhaseVolumeEffect::supported(
            "patch:0",
            TransformationPhaseVolumeCategory::Aqueous,
            TransformationPhaseVolumeDirection::Decrease,
            VolumeCubicMetre::new(0.3).unwrap(),
            "change:test-phase-volume",
            "test:explicit-aggregate-volume-basis",
            "test:fixture-evidence",
        ).unwrap();
        assert_eq!(
            runtime.apply_transformation_phase_volume_effect(&underflow),
            Err(RuntimeStateError::PhaseVolumeUnderflow),
        );
        assert_eq!(runtime.world(), &before);

        let overflow = crate::transformation::TransformationPhaseVolumeEffect::supported(
            "patch:0",
            TransformationPhaseVolumeCategory::Aqueous,
            TransformationPhaseVolumeDirection::Increase,
            VolumeCubicMetre::new(2.0).unwrap(),
            "change:test-phase-volume",
            "test:explicit-aggregate-volume-basis",
            "test:fixture-evidence",
        ).unwrap();
        assert!(matches!(
            runtime.apply_transformation_phase_volume_effect(&overflow),
            Err(RuntimeStateError::Environment(EnvironmentError::PhaseVolumeExceedsCapacity)),
        ));
        assert_eq!(runtime.world(), &before);
    }

    #[test]
    fn supported_phase_transition_updates_source_and_destination_categories_together() {
        let mut runtime = SimulationRuntimeState::new(world_with_phase_volumes());
        let before = runtime.world().patches()[0].phase_volumes().unwrap().occupied_volume().unwrap().value();
        let source = crate::transformation::TransformationPhaseVolumeEffect::supported(
            "patch:0",
            TransformationPhaseVolumeCategory::Aqueous,
            TransformationPhaseVolumeDirection::Decrease,
            VolumeCubicMetre::new(0.05).unwrap(),
            "change:phase-transition-aqueous",
            "test:explicit-volume-preserving-phase-transition",
            "test:synthetic-phase-transition",
        ).unwrap();
        let destination = crate::transformation::TransformationPhaseVolumeEffect::supported(
            "patch:0",
            TransformationPhaseVolumeCategory::OrganicParticles,
            TransformationPhaseVolumeDirection::Increase,
            VolumeCubicMetre::new(0.05).unwrap(),
            "change:phase-transition-organic",
            "test:explicit-volume-preserving-phase-transition",
            "test:synthetic-phase-transition",
        ).unwrap();

        runtime.stage_transformation_phase_volume_effects(&[source, destination]).unwrap();

        let volumes = runtime.world().patches()[0].phase_volumes().unwrap();
        assert!((volumes.aqueous().value() - 0.15).abs() < 1.0e-12);
        assert!((volumes.organic_particles().value() - 0.10).abs() < 1.0e-12);
        let after = volumes.occupied_volume().unwrap().value();
        assert!((after - before).abs() < 1.0e-12);
    }

    #[test]
    fn multi_patch_phase_volume_staging_is_all_or_none() {
        let mut runtime = SimulationRuntimeState::new(world_with_two_phase_volume_patches());
        let before = runtime.world().clone();
        let first = crate::transformation::TransformationPhaseVolumeEffect::supported(
            "patch:0",
            TransformationPhaseVolumeCategory::Aqueous,
            TransformationPhaseVolumeDirection::Increase,
            VolumeCubicMetre::new(0.01).unwrap(),
            "change:patch-0-aqueous",
            "test:explicit-aggregate-volume-basis",
            "test:multi-patch-fixture",
        ).unwrap();
        let second = crate::transformation::TransformationPhaseVolumeEffect::supported(
            "patch:1",
            TransformationPhaseVolumeCategory::Aqueous,
            TransformationPhaseVolumeDirection::Increase,
            VolumeCubicMetre::new(2.0).unwrap(),
            "change:patch-1-aqueous",
            "test:explicit-aggregate-volume-basis",
            "test:multi-patch-fixture",
        ).unwrap();

        assert!(matches!(
            runtime.stage_transformation_phase_volume_effects(&[first, second]),
            Err(RuntimeStateError::Environment(EnvironmentError::PhaseVolumeExceedsCapacity)),
        ));
        assert_eq!(runtime.world(), &before);
    }

    #[test]
    fn unresolved_phase_volume_effect_blocks_but_explicit_no_effect_is_a_noop() {
        let mut runtime = SimulationRuntimeState::new(world());
        let before = runtime.world().clone();
        let no_effect = crate::transformation::TransformationPhaseVolumeEffect::explicit_no_effect(
            "patch:0",
            TransformationPhaseVolumeCategory::Aqueous,
            "test:operation-contract-establishes-no-occupancy-change",
        ).unwrap();
        runtime.apply_transformation_phase_volume_effect(&no_effect).unwrap();
        assert_eq!(runtime.world(), &before);

        let unresolved = crate::transformation::TransformationPhaseVolumeEffect::unresolved(
            "patch:0",
            TransformationPhaseVolumeCategory::Aqueous,
            "test:physical-volume-basis-not-established",
        ).unwrap();
        assert_eq!(
            runtime.apply_transformation_phase_volume_effect(&unresolved),
            Err(RuntimeStateError::PhaseVolumeEffectUnresolved),
        );
        assert_eq!(runtime.world(), &before);
    }

}
