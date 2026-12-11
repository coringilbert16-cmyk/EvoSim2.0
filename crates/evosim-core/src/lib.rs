//! Authoritative, UI-independent EvoSim2.0 simulation kernel.
//!
//! This foundation owns run provenance, an initial validated world, and the
//! simulation clock. It does not yet execute biological or environmental
//! processes. Traceability: EVO-SW-001 and EVO-CONFIG-001.

use std::fmt;

pub mod body_geometry;
pub mod mechanics;
pub mod body_footprint;
pub mod aggregate_effect;
pub mod aggregate_chemistry;
pub mod aggregate_feasible_set;
pub mod capability;
pub mod catalytic_kinetics;
pub mod d3;
pub mod d4_source;
pub mod compartment;
pub mod configuration;
pub mod environment;
pub mod execution;
pub mod founder;
pub mod founder_profile;
pub mod identity;
pub mod material;
pub mod m1_initial_field;
pub mod m1_founder_baseline;
pub mod m1_founder_initializer;
pub mod m1_profile;
pub mod m1_catalog;
pub mod m1_world;
pub mod m1_configuration;
pub mod organism;
pub mod profile;
pub mod operation_execution;
pub mod orthophosphate;
pub mod pg_chemistry;
pub mod pg_pathway;
pub mod regional_repair;
pub mod quantity;
pub mod resolution;
pub mod runtime;
pub mod transaction;
pub mod target_demand;
pub mod transformation;
pub mod request;
pub mod renderer_projection;

#[cfg(test)]
mod d1_integration_tests;

use configuration::{
    ConfigurationError, EnvironmentConfiguration, RunConfiguration, RunParameterSet,
};
use environment::World;
use identity::{CapabilityId, MaterialDefinitionId, OrganismId, ProfileId, RunId, SnapshotId, TransformationDefinitionId};
use profile::ProfileCatalog;
use operation_execution::OperationExecution;
use request::OperationRequest;
use runtime::{AggregateChemicalEffectStageError, D1ProposalApplicationError, MaterialConversionReceipt, MaterialTransferReceipt, ResolvedTransformationOwner, RuntimeStateError, SimulationRuntimeState, TransformationCommitError, TransformationEffectResolutionError, BoundedPoolPartitionCommitError};
use material::MaterialCatalog;
use organism::{InternalResourceType, MaterialDefinitionReference};
use resolution::{
    AdaptiveResolutionPolicy, AdaptiveResolutionPolicyOverride, ResolutionPolicyError,
};
use quantity::{EnergyJoule, MaterialQuantity, AmountOfSubstanceMol};
use transformation::{
    TransformationAccountingLocation, TransformationAccountingRule, TransformationAtpEffect,
    TransformationEngine, TransformationEvaluationContext, TransformationEvaluationReason,
    TransformationFunctionalCategory, TransformationInputDisposition, TransformationInputEffect,
    TransformationMaterialTransfer, TransformationOutputEffect, TransformationOutputKind,
    TransformationProposal, TransformationProposalError, TransformationRuleResult,
};
use capability::D1AcquisitionProposal;
use d3::{D3ProtonCoupledExportContract, D3ProtonElectrochemicalGradientState};
use environment::PatchCoordinate;
use transaction::{AggregateChemicalEffectRecord, AtomicCommitError, CommitScopeDomain, StateChangeDomain, Transaction, TransactionError, TransactionRegistry, VersionedState};

pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Supported schema for immutable environment-configuration records.
pub const ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION: u32 = 1;
/// Supported schema for persisted simulation-state snapshots. This version is independent
/// of the environment-configuration schema retained inside a snapshot.
pub const SIMULATION_SNAPSHOT_SCHEMA_VERSION: u32 = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimulationError {
    TickOverflow,
    UnsupportedConfigurationSchema { actual: u32, expected: u32 },
    InvalidConfiguration(ConfigurationError),
    InvalidSnapshot(String),
    AtomicCommit(String),
    AdaptiveResolutionPolicyNotConfigured,
    InvalidAdaptiveResolutionPolicy(ResolutionPolicyError),
    DuplicateProcessExecutionId,
    UnknownProcessExecutionId,
}

impl fmt::Display for SimulationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TickOverflow => write!(f, "simulation tick overflow"),
            Self::UnsupportedConfigurationSchema { actual, expected } => write!(
                f,
                "configuration schema {actual} is not supported (expected {expected})"
            ),
            Self::InvalidConfiguration(error) => {
                write!(f, "invalid run configuration: {error}")
            }
            Self::InvalidSnapshot(message) => write!(f, "invalid snapshot: {message}"),
            Self::AtomicCommit(message) => write!(f, "simulation atomic commit failed: {message}"),
            Self::AdaptiveResolutionPolicyNotConfigured => {
                f.write_str("run has no adaptive-resolution policy pin")
            }
            Self::InvalidAdaptiveResolutionPolicy(error) => {
                write!(f, "adaptive-resolution policy override is invalid: {error:?}")
            }
            Self::DuplicateProcessExecutionId => f.write_str("process execution ID is already retained in this run"),
            Self::UnknownProcessExecutionId => f.write_str("process execution ID is not retained in this run"),
        }
    }
}

impl std::error::Error for SimulationError {}

/// Failure while resolving the run/state/process policy or staging an
/// adaptive-resolution candidate against the authoritative runtime revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdaptiveResolutionCandidateError {
    Policy(SimulationError),
    Runtime(RuntimeStateError),
}

impl From<SimulationError> for AdaptiveResolutionCandidateError {
    fn from(error: SimulationError) -> Self { Self::Policy(error) }
}

impl From<RuntimeStateError> for AdaptiveResolutionCandidateError {
    fn from(error: RuntimeStateError) -> Self { Self::Runtime(error) }
}

/// Failure while staging or atomically committing a D1 acquisition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum D1AcquisitionCommitError {
    RunProfileMismatch { expected: ProfileId, actual: ProfileId },
    ProfileCatalogNotRetained,
    ProfileVersionNotPinned,
    ProfileDefinitionNotRetained { profile_version: u32 },
    CapabilityDefinitionNotInRunProfile { capability_id: CapabilityId, definition_version: u32 },
    CapabilityDefinitionEvidenceMismatch,
    MaterialCatalogNotRetained,
    MaterialDefinitionNotInRunCatalog { material_id: MaterialDefinitionId, material_version: u32 },
    WrongTransformationDefinition,
    TransformationDefinitionNotInRunProfile { definition_id: TransformationDefinitionId, definition_version: String },
    InvalidTransformationMaterialReference,
    TransformationProposal(TransformationProposalError),
    TransformationEvaluationRejected(TransformationEvaluationReason),
    UnsupportedPhaseVolumeEffect,
    Staging(D1ProposalApplicationError),
    Commit(AtomicCommitError),
}

impl fmt::Display for D1AcquisitionCommitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RunProfileMismatch { expected, actual } => write!(f, "D1 proposal profile {actual} does not match active run profile {expected}"),
            Self::ProfileCatalogNotRetained => f.write_str("D1 commit requires the active run's retained profile catalog"),
            Self::ProfileVersionNotPinned => f.write_str("D1 commit requires an exact profile version pin in the active run"),
            Self::ProfileDefinitionNotRetained { profile_version } => write!(f, "active run profile version {profile_version} is absent from the retained profile catalog"),
            Self::CapabilityDefinitionNotInRunProfile { capability_id, definition_version } => write!(f, "D1 capability {capability_id} version {definition_version} is absent from the active run profile"),
            Self::CapabilityDefinitionEvidenceMismatch => f.write_str("D1 proposal does not match the accepted substrate and response-law evidence in the run-pinned capability definition"),
            Self::MaterialCatalogNotRetained => f.write_str("D1 commit requires the run-pinned material catalog"),
            Self::MaterialDefinitionNotInRunCatalog { material_id, material_version } => write!(f, "D1 material {material_id} version {material_version} is absent from the run-pinned material catalog"),
            Self::WrongTransformationDefinition => f.write_str("D1 acquisition request must reference mvs.glucose.selective_passive_uptake v1"),
            Self::TransformationDefinitionNotInRunProfile { definition_id, definition_version } => write!(f, "transformation definition {definition_id} version {definition_version} is absent from the run-pinned profile"),
            Self::InvalidTransformationMaterialReference => f.write_str("D1 proposal material identity/version cannot form a valid shared transformation reference"),
            Self::TransformationProposal(error) => write!(f, "D1 shared transformation proposal is invalid: {error}"),
            Self::TransformationEvaluationRejected(reason) => write!(f, "D1 shared transformation validation rejected the proposal: {reason:?}"),
            Self::UnsupportedPhaseVolumeEffect => f.write_str("D1 specialized acquisition cannot commit phase-volume effects until its physical volume contract is explicitly defined"),
            Self::Staging(error) => write!(f, "D1 acquisition staging failed: {error}"),
            Self::Commit(error) => write!(f, "D1 acquisition commit failed: {error}"),
        }
    }
}

impl std::error::Error for D1AcquisitionCommitError {}

/// Failure while evaluating, staging or committing one R6-to-product conversion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaterialConversionCommitError {
    UnsupportedPhaseVolumeEffect,
    ProfileCatalogNotRetained,
    ProfileVersionNotPinned,
    ProfileDefinitionNotRetained { profile_version: u32 },
    TransformationDefinitionNotInRunProfile { definition_id: TransformationDefinitionId, definition_version: String },
    MaterialCatalogNotRetained,
    OrganismNotFound,
    UnsupportedConversionRoute,
    OwnerReferenceMismatch,
    RequestReferenceMismatch,
    CommitRecordMismatch,
    TransformationEvaluationRejected(TransformationEvaluationReason),
    Staging(RuntimeStateError),
    Commit(AtomicCommitError),
}

impl fmt::Display for MaterialConversionCommitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedPhaseVolumeEffect => f.write_str("R6-to-product conversion cannot commit environmental phase-volume effects through its specialized intracellular adapter"),
            Self::ProfileCatalogNotRetained => f.write_str("material conversion requires the active run's retained profile catalog"),
            Self::ProfileVersionNotPinned => f.write_str("material conversion requires an exact run profile version"),
            Self::ProfileDefinitionNotRetained { profile_version } => write!(f, "run profile version {profile_version} is absent from the retained catalog"),
            Self::TransformationDefinitionNotInRunProfile { definition_id, definition_version } => write!(f, "transformation {definition_id} version {definition_version} is absent from the run-pinned profile"),
            Self::MaterialCatalogNotRetained => f.write_str("material conversion requires the run-pinned material catalog"),
            Self::OrganismNotFound => f.write_str("material conversion owner is not present in the authoritative runtime state"),
            Self::UnsupportedConversionRoute => f.write_str("this commit path supports one consumed R6 input and one product-inventory output with molar quantities"),
            Self::OwnerReferenceMismatch => f.write_str("material conversion source and destination must resolve to the same organism owner"),
            Self::RequestReferenceMismatch => f.write_str("operation request input and target references must identify the conversion owner"),
            Self::CommitRecordMismatch => f.write_str("execution and transaction records do not fully identify this conversion's owner, basis, result, and material/constituent/energy effects"),
            Self::TransformationEvaluationRejected(reason) => write!(f, "shared transformation evaluation did not propose a valid conversion: {reason:?}"),
            Self::Staging(error) => write!(f, "material conversion candidate staging failed: {error}"),
            Self::Commit(error) => write!(f, "material conversion AUD-089 commit failed: {error}"),
        }
    }
}
impl std::error::Error for MaterialConversionCommitError {}

/// Failure while evaluating, validating and committing a generic shared
/// transformation against the active run's pinned catalogs and AUD-089 record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransformationExecutionCommitError {
    ProfileCatalogNotRetained,
    ProfileVersionNotPinned,
    ProfileDefinitionNotRetained { profile_version: u32 },
    DefinitionProfileMismatch,
    TransformationDefinitionNotInRunProfile,
    MaterialCatalogNotRetained,
    MaterialDefinitionNotInRunCatalog { material_id: MaterialDefinitionId, material_version: u32 },
    RequestProposalMismatch,
    D3ContractMismatch,
    D4SourceAuthorization(crate::d4_source::D4AqueousSourceError),
    D4ProposalMismatch,
    CapabilityOwnerRequired,
    CapabilityOwnerNotFound,
    UnexpectedCapabilityOwner,
    SpecializedR6AdapterRequired,
    Proposal(TransformationProposalError),
    OwnerResolution(TransformationEffectResolutionError),
    EvaluationRejected(TransformationEvaluationReason),
    ExecutionContextMismatch,
    TransactionRecordMismatch,
    MissingCommitScope { domain: CommitScopeDomain, reference: String },
    Staging(TransformationCommitError),
}

impl fmt::Display for TransformationExecutionCommitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProfileCatalogNotRetained => f.write_str("generic transformation commit requires the active run's retained profile catalog"),
            Self::ProfileVersionNotPinned => f.write_str("generic transformation commit requires an exact run profile version"),
            Self::ProfileDefinitionNotRetained { profile_version } => write!(f, "run profile version {profile_version} is absent from the retained profile catalog"),
            Self::DefinitionProfileMismatch => f.write_str("transformation definition profile does not match the active run profile"),
            Self::TransformationDefinitionNotInRunProfile => f.write_str("exact transformation definition ID/version is absent from the run-pinned profile"),
            Self::MaterialCatalogNotRetained => f.write_str("generic transformation commit requires the run-pinned material catalog"),
            Self::MaterialDefinitionNotInRunCatalog { material_id, material_version } => write!(f, "material {material_id} version {material_version} is absent from the run-pinned catalog"),
            Self::RequestProposalMismatch => f.write_str("operation request and transformation proposal identities or definition versions do not match"),
            Self::D3ContractMismatch => f.write_str("D3 contract does not match the run-pinned transformation, capability, proton material and owner"),
            Self::D4SourceAuthorization(error) => write!(f, "D4 source authorization failed: {error:?}"),
            Self::D4ProposalMismatch => f.write_str("D4 proposal must be one exact aqueous-phase to acquired-material identity transfer bounded by the matched source deficit"),
            Self::CapabilityOwnerRequired => f.write_str("a definition with required capabilities needs an explicit capability-owner organism"),
            Self::CapabilityOwnerNotFound => f.write_str("explicit capability-owner organism is not present in the authoritative runtime"),
            Self::UnexpectedCapabilityOwner => f.write_str("a capability-owner organism was supplied for a definition with no capability requirements"),
            Self::SpecializedR6AdapterRequired => f.write_str("R6 material effects require a route-specific adapter to preserve cytosol-backed substrate state; use the established specialized entry point"),
            Self::Proposal(error) => write!(f, "legacy paired effects could not be normalized into the shared port-effect form: {error}"),
            Self::OwnerResolution(error) => write!(f, "transformation owner resolution failed: {error}"),
            Self::EvaluationRejected(reason) => write!(f, "shared Transformation Engine rejected the proposal: {reason:?}"),
            Self::ExecutionContextMismatch => f.write_str("OperationExecution evaluation context does not match the proposal snapshot"),
            Self::TransactionRecordMismatch => f.write_str("transaction record does not cover the request, definition, state basis, effects, conservation domains and commit order"),
            Self::MissingCommitScope { domain, reference } => write!(f, "transaction commit scope is missing {domain:?} owner {reference}"),
            Self::Staging(error) => write!(f, "shared transformation staging/commit failed: {error}"),
        }
    }
}
impl std::error::Error for TransformationExecutionCommitError {}

/// Failure while validating and atomically publishing a proof-bound
/// aggregate chemical effect through the active run's pinned catalogs.
#[derive(Debug, Clone, PartialEq)]
pub enum AggregateChemicalEffectCommitError {
    RequestProposalMismatch,
    ExecutionContextMismatch,
    TransactionRecordMismatch,
    OwnerResolution(runtime::AggregateChemicalEffectResolutionError),
    MissingCommitScope { domain: CommitScopeDomain, reference: String },
    MissingMaterialStateChanges,
    Staging(AggregateChemicalEffectStageError),
    AtomicCommit(AtomicCommitError),
    Transaction(TransactionError),
}

impl fmt::Display for AggregateChemicalEffectCommitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RequestProposalMismatch => f.write_str("aggregate chemical request does not match the proof-bound operation definition"),
            Self::ExecutionContextMismatch => f.write_str("aggregate chemical execution context does not match the proof source snapshot"),
            Self::TransactionRecordMismatch => f.write_str("aggregate chemical transaction does not retain the exact proof, ports, source composition, derived output and side-effect ledger"),
            Self::OwnerResolution(error) => write!(f, "aggregate chemical owner resolution failed: {error:?}"),
            Self::MissingCommitScope { domain, reference } => write!(f, "aggregate chemical commit scope is missing {domain:?} owner {reference}"),
            Self::MissingMaterialStateChanges => f.write_str("aggregate chemical transaction lacks material inventory state-change references for all consumed ports and the bounded output pool"),
            Self::Staging(error) => write!(f, "aggregate chemical candidate staging failed: {error:?}"),
            Self::AtomicCommit(error) => write!(f, "aggregate chemical atomic publication failed: {error}"),
            Self::Transaction(error) => write!(f, "aggregate chemical transaction record is invalid: {error}"),
        }
    }
}
impl std::error::Error for AggregateChemicalEffectCommitError {}

/// Validated run setup. Its environment and version pins are copied from one
/// immutable environment configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct SimulationConfig<P> {
    run_configuration: RunConfiguration,
    environment_configuration: EnvironmentConfiguration<P>,
    initial_world: World,
    profile_catalog: Option<ProfileCatalog>,
    material_catalog: Option<MaterialCatalog>,
    adaptive_resolution_policy: Option<AdaptiveResolutionPolicy>,
    state_resolution_policy_override: Option<AdaptiveResolutionPolicyOverride>,
}

impl<P: RunParameterSet + Clone> SimulationConfig<P> {
    pub fn new(
        run_id: RunId,
        seed: u64,
        environment: &EnvironmentConfiguration<P>,
    ) -> Result<Self, SimulationError> {
        let actual_schema = environment.schema_version().value();
        if actual_schema != ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION {
            return Err(SimulationError::UnsupportedConfigurationSchema {
                actual: actual_schema,
                expected: ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION,
            });
        }
        Ok(Self {
            run_configuration: RunConfiguration::new(run_id, seed, environment)
                .map_err(SimulationError::InvalidConfiguration)?,
            environment_configuration: environment.clone(),
            initial_world: environment.initial_world().clone(),
            profile_catalog: None,
            material_catalog: None,
            adaptive_resolution_policy: None,
            state_resolution_policy_override: None,
        })
    }

    /// Attach the immutable profile catalog selected for this run. Its catalog
    /// version must match the environment configuration pin, and its exact
    /// profile version must resolve without fallback.
    pub fn with_profile_catalog(mut self, catalog: ProfileCatalog) -> Result<Self, SimulationError> {
        if catalog.catalog_version() != self.run_configuration.catalog_version_id() {
            return Err(SimulationError::InvalidSnapshot("profile catalog version does not match run catalog pin".into()));
        }
        let profile_version = self.run_configuration.profile_version().ok_or_else(||
            SimulationError::InvalidSnapshot("run configuration has no explicit profile version pin".into())
        )?;
        if catalog.resolve_profile(self.run_configuration.profile_id(), profile_version).is_none() {
            return Err(SimulationError::InvalidSnapshot("exact profile ID/version is absent from pinned profile catalog".into()));
        }
        self.profile_catalog = Some(catalog);
        Ok(self)
    }

    /// Attach the immutable material catalog selected by this run's existing
    /// catalog-version pin. Material identities/compositions are never
    /// resolved by a latest-version fallback.
    pub fn with_material_catalog(mut self, catalog: MaterialCatalog) -> Result<Self, SimulationError> {
        if catalog.version_id() != self.run_configuration.catalog_version_id() {
            return Err(SimulationError::InvalidSnapshot(
                "material catalog version does not match run catalog pin".into(),
            ));
        }
        self.material_catalog = Some(catalog);
        Ok(self)
    }
    
    /// Pin the run-level adaptive-resolution policy. State and process
    /// overrides are resolved against this immutable upper/lower envelope.
    pub fn with_adaptive_resolution_policy(
        mut self,
        policy: AdaptiveResolutionPolicy,
    ) -> Self {
        self.adaptive_resolution_policy = Some(policy);
        self
    }

    pub const fn adaptive_resolution_policy(&self) -> Option<AdaptiveResolutionPolicy> {
        self.adaptive_resolution_policy
    }


    /// Retain a state-level override that applies to every process in this run
    /// unless a process supplies a further narrowing override.
    pub fn with_state_resolution_policy_override(
        mut self,
        policy_override: AdaptiveResolutionPolicyOverride,
    ) -> Self {
        self.state_resolution_policy_override = Some(policy_override);
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SimulationState<P> {
    schema_version: u32,
    engine_version: String,
    run_configuration: RunConfiguration,
    environment_configuration: EnvironmentConfiguration<P>,
    profile_catalog: Option<ProfileCatalog>,
    material_catalog: Option<MaterialCatalog>,
    adaptive_resolution_policy: Option<AdaptiveResolutionPolicy>,
    state_resolution_policy_override: Option<AdaptiveResolutionPolicyOverride>,
    process_execution_history: Vec<execution::ProcessExecution>,
    runtime_state: VersionedState<SimulationRuntimeState>,
    tick: u64,
}

impl<P: Clone> SimulationState<P> {
    pub fn initialize(config: SimulationConfig<P>) -> Self {
        let revision = SnapshotId::new(format!("simulation:{}:snapshot:0", config.run_configuration.run_id()))
            .expect("validated RunId makes initial snapshot identity nonblank");
        Self {
            schema_version: SIMULATION_SNAPSHOT_SCHEMA_VERSION,
            engine_version: ENGINE_VERSION.to_owned(),
            run_configuration: config.run_configuration,
            environment_configuration: config.environment_configuration,
            profile_catalog: config.profile_catalog,
            material_catalog: config.material_catalog,
            adaptive_resolution_policy: config.adaptive_resolution_policy,
            state_resolution_policy_override: config.state_resolution_policy_override,
            process_execution_history: Vec::new(),
            runtime_state: VersionedState::new(revision, SimulationRuntimeState::new(config.initial_world)),
            tick: 0,
        }
    }

    /// Advance the foundation clock by one discrete tick.
    /// This does not yet execute biological or environmental processes.
    pub fn step(&mut self) -> Result<(), SimulationError> {
        self.tick = self
            .tick
            .checked_add(1)
            .ok_or(SimulationError::TickOverflow)?;
        Ok(())
    }

    pub const fn schema_version(&self) -> u32 {
        self.schema_version
    }

    pub fn engine_version(&self) -> &str {
        &self.engine_version
    }

    pub fn run_configuration(&self) -> &RunConfiguration {
        &self.run_configuration
    }

    pub fn environment_configuration(&self) -> &EnvironmentConfiguration<P> {
        &self.environment_configuration
    }

    pub fn profile_catalog(&self) -> Option<&ProfileCatalog> { self.profile_catalog.as_ref() }

    pub fn material_catalog(&self) -> Option<&MaterialCatalog> { self.material_catalog.as_ref() }

    pub const fn adaptive_resolution_policy(&self) -> Option<AdaptiveResolutionPolicy> {
        self.adaptive_resolution_policy
    }

    /// Retained process invocations for this run. The history is included in snapshots.
    pub fn process_execution_history(&self) -> &[execution::ProcessExecution] {
        &self.process_execution_history
    }

    /// Retain a new process invocation under its stable process-execution identity.
    pub fn record_process_execution(
        &mut self,
        process: execution::ProcessExecution,
    ) -> Result<(), SimulationError> {
        if self.process_execution_history.iter().any(|existing| existing.id() == process.id()) {
            return Err(SimulationError::DuplicateProcessExecutionId);
        }
        self.process_execution_history.push(process);
        Ok(())
    }

    /// Replace a retained invocation after appending attempts or operation records.
    pub fn update_process_execution(
        &mut self,
        process: execution::ProcessExecution,
    ) -> Result<(), SimulationError> {
        let Some(existing) = self.process_execution_history.iter_mut()
            .find(|existing| existing.id() == process.id()) else {
            return Err(SimulationError::UnknownProcessExecutionId);
        };
        *existing = process;
        Ok(())
    }

    /// Resolve state then process overrides against the immutable run policy.
    /// Each layer may narrow the parent's level envelope or disable transitions,
    /// but cannot widen the run's bounds or re-enable a disabled transition.
    pub fn resolve_adaptive_resolution_policy(
        &self,
        process_override: Option<AdaptiveResolutionPolicyOverride>,
    ) -> Result<AdaptiveResolutionPolicy, SimulationError> {
        let mut effective = self.adaptive_resolution_policy
            .ok_or(SimulationError::AdaptiveResolutionPolicyNotConfigured)?;
        if let Some(state_override) = self.state_resolution_policy_override {
            effective = state_override.apply_to(effective)
                .map_err(SimulationError::InvalidAdaptiveResolutionPolicy)?;
        }
        if let Some(process_override) = process_override {
            effective = process_override.apply_to(effective)
                .map_err(SimulationError::InvalidAdaptiveResolutionPolicy)?;
        }
        Ok(effective)
    }

    /// Resolve the retained run and state policies with the override attached
    /// to this exact process invocation.
    pub fn resolve_adaptive_resolution_policy_for_process(
        &self,
        process: &execution::ProcessExecution,
    ) -> Result<AdaptiveResolutionPolicy, SimulationError> {
        self.resolve_adaptive_resolution_policy(process.adaptive_resolution_policy_override())
    }

    /// Stage bounded mass refinement using the policy chain retained by
    /// this run and the exact process invocation.
    #[allow(clippy::too_many_arguments)]
    pub fn stage_bounded_resource_pool_refinement_candidate_for_process(
        &self,
        expected_basis: &SnapshotId,
        organism_id: &OrganismId,
        resource_type: InternalResourceType,
        composition: &resolution::BoundedComposition,
        evidence: resolution::CompositionEvidence,
        catalog: &MaterialCatalog,
        process: &execution::ProcessExecution,
    ) -> Result<(SimulationRuntimeState, resolution::BoundedMixedResolutionPool), AdaptiveResolutionCandidateError> {
        let policy = self.resolve_adaptive_resolution_policy_for_process(process)?;
        self.runtime_state.stage_bounded_resource_pool_refinement_candidate(
            expected_basis, organism_id, resource_type, policy, composition, evidence, catalog,
        ).map_err(AdaptiveResolutionCandidateError::Runtime)
    }

    /// Stage exact identified-material refinement through the authoritative
    /// run → state → process policy chain.
    pub fn stage_adaptive_resource_pool_refinement_candidate_for_process(
        &self,
        expected_basis: &SnapshotId,
        organism_id: &OrganismId,
        resource_type: InternalResourceType,
        catalog: &MaterialCatalog,
        process: &execution::ProcessExecution,
    ) -> Result<SimulationRuntimeState, AdaptiveResolutionCandidateError> {
        let policy = self.resolve_adaptive_resolution_policy_for_process(process)?;
        self.runtime_state.stage_adaptive_resource_pool_refinement_candidate(
            expected_basis, organism_id, resource_type, policy, catalog,
        ).map_err(AdaptiveResolutionCandidateError::Runtime)
    }

    /// Stage mixed-pool coarsening through the authoritative policy chain.
    pub fn stage_mixed_resource_pool_coarsening_candidate_for_process(
        &self,
        expected_basis: &SnapshotId,
        organism_id: &OrganismId,
        resource_type: InternalResourceType,
        process: &execution::ProcessExecution,
    ) -> Result<SimulationRuntimeState, AdaptiveResolutionCandidateError> {
        let policy = self.resolve_adaptive_resolution_policy_for_process(process)?;
        self.runtime_state.stage_mixed_resource_pool_coarsening_candidate(
            expected_basis, organism_id, resource_type, policy,
        ).map_err(AdaptiveResolutionCandidateError::Runtime)
    }

    /// Stage identified-pool coarsening through the authoritative policy chain.
    pub fn stage_identified_resource_pool_coarsening_candidate_for_process(
        &self,
        expected_basis: &SnapshotId,
        organism_id: &OrganismId,
        resource_type: InternalResourceType,
        evidence: resolution::CompositionEvidence,
        process: &execution::ProcessExecution,
    ) -> Result<SimulationRuntimeState, AdaptiveResolutionCandidateError> {
        let policy = self.resolve_adaptive_resolution_policy_for_process(process)?;
        self.runtime_state.stage_identified_resource_pool_coarsening_candidate(
            expected_basis, organism_id, resource_type, policy, evidence,
        ).map_err(AdaptiveResolutionCandidateError::Runtime)
    }

    /// Stage an aggregate chemical effect using only this run's retained
    /// profile and material catalogs. Callers cannot substitute a different
    /// profile version or material catalog at the SimulationState boundary.
    /// The returned runtime is an isolated candidate and is not yet published.
    pub fn stage_aggregate_chemical_effect_candidate(
        &self,
        effect: &aggregate_chemistry::VerifiedAggregateChemicalEffect,
    ) -> Result<SimulationRuntimeState, runtime::AggregateChemicalEffectStageError> {
        let definition = effect.proposal().definition();
        if definition.profile_id() != self.run_configuration.profile_id() {
            return Err(runtime::AggregateChemicalEffectStageError::RunProfileMismatch);
        }
        let profile_version = self.run_configuration.profile_version().ok_or(
            runtime::AggregateChemicalEffectStageError::ProfileVersionNotPinned,
        )?;
        let profile_catalog = self.profile_catalog.as_ref().ok_or(
            runtime::AggregateChemicalEffectStageError::ProfileCatalogNotRetained,
        )?;
        if profile_catalog.resolve_profile(self.run_configuration.profile_id(), profile_version).is_none() {
            return Err(runtime::AggregateChemicalEffectStageError::ProfileCatalogNotRetained);
        }
        let material_catalog = self.material_catalog.as_ref().ok_or(
            runtime::AggregateChemicalEffectStageError::MaterialCatalogNotRetained,
        )?;
        self.runtime_state.stage_verified_aggregate_chemical_effect_candidate(
            self.runtime_state.revision(),
            effect,
            profile_catalog,
            profile_version,
            material_catalog,
        )
    }

    /// Validate the typed proof/port transaction record, derive all required
    /// owner scopes, stage against this run's pinned catalogs and publish the
    /// resulting candidate through the shared AUD-089 atomic commit boundary.
    pub fn commit_aggregate_chemical_effect(
        &mut self,
        effect: &aggregate_chemistry::VerifiedAggregateChemicalEffect,
        resulting_revision: SnapshotId,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<(), AggregateChemicalEffectCommitError> {
        let expected_snapshot = self.runtime_state.revision().clone();
        let proposal = effect.proposal();
        let definition = proposal.definition();
        let profile_version = self.run_configuration.profile_version().ok_or(
            AggregateChemicalEffectCommitError::Staging(AggregateChemicalEffectStageError::ProfileVersionNotPinned),
        )?;

        if request.id() != execution.request_id()
            || request.definition_id() != definition.definition_id()
            || request.definition_version() != format!("v{}", definition.definition_version())
            || transaction.request_id() != request.id()
            || transaction.operation_execution_id() != execution.id()
            || transaction.definition_id() != definition.definition_id()
            || transaction.definition_version() != format!("v{}", definition.definition_version())
        {
            return Err(AggregateChemicalEffectCommitError::RequestProposalMismatch);
        }
        if proposal.feasible_set_evidence().source_snapshot_ref() != expected_snapshot.as_str()
            || execution.evaluation_context_reference() != expected_snapshot.as_str()
            || transaction.state_basis_reference() != expected_snapshot.as_str()
            || transaction.resulting_state_reference() != resulting_revision.as_str()
        {
            return Err(AggregateChemicalEffectCommitError::ExecutionContextMismatch);
        }

        let expected_record = AggregateChemicalEffectRecord::from_verified_effect(effect, profile_version)
            .map_err(AggregateChemicalEffectCommitError::Transaction)?;
        if !transaction.matches_aggregate_chemical_effect(&expected_record)
            || transaction.aggregate_partition().is_some()
            || transaction.bounded_pool_transfer().is_some()
            || !transaction.matches_aggregate_chemical_phase_volume_effects(&expected_record)
            || !transaction.conservation_accounting_references().iter().any(|reference|
                reference == expected_record.proof_reference()
            )
            || !transaction.conservation_accounting_references().iter().any(|reference|
                reference == expected_record.method_reference()
            )
            || transaction.commit_scope().is_empty()
        {
            return Err(AggregateChemicalEffectCommitError::TransactionRecordMismatch);
        }
        let has_port_state_change = |port: &transaction::AggregateChemicalPortRecord| {
            transaction.state_changes().iter().any(|change|
                change.domain() == StateChangeDomain::MaterialInventory
                    && change.reference() == port.port_id()
            )
        };
        if expected_record.inputs().iter().any(|port| !has_port_state_change(port))
            || expected_record.outputs().iter().any(|port| !has_port_state_change(port))
        {
            return Err(AggregateChemicalEffectCommitError::MissingMaterialStateChanges);
        }

        let resolved = self.runtime_state.value()
            .resolve_aggregate_chemical_effect_owners(effect)
            .map_err(AggregateChemicalEffectCommitError::OwnerResolution)?;
        let owner_scope = |owner: ResolvedTransformationOwner<'_>| -> (CommitScopeDomain, String) {
            match owner {
                ResolvedTransformationOwner::EnvironmentalPatch(patch) =>
                    (CommitScopeDomain::Environment, patch.id().as_str().to_owned()),
                ResolvedTransformationOwner::Organism(organism) =>
                    (CommitScopeDomain::Organism, organism.organism_id().as_str().to_owned()),
                ResolvedTransformationOwner::Structure { organism, .. } =>
                    (CommitScopeDomain::Organism, organism.organism_id().as_str().to_owned()),
            }
        };
        let mut required_scopes: Vec<(CommitScopeDomain, String)> = Vec::new();
        let mut add_scope = |scope: (CommitScopeDomain, String)| {
            if !required_scopes.contains(&scope) { required_scopes.push(scope); }
        };
        for (_, owner) in &resolved.inputs { add_scope(owner_scope(*owner)); }
        for (_, owner) in &resolved.outputs { add_scope(owner_scope(*owner)); }
        for cofactor in proposal.cofactors() {
            let location = cofactor.accounting_location().ok_or(
                AggregateChemicalEffectCommitError::TransactionRecordMismatch,
            )?;
            let owner = self.runtime_state.value()
                .resolve_transformation_owner(location, cofactor.owner_ref())
                .map_err(|error| AggregateChemicalEffectCommitError::OwnerResolution(
                    runtime::AggregateChemicalEffectResolutionError::Owner(error),
                ))?;
            add_scope(owner_scope(owner));
            let state_change_reference = cofactor.state_change_reference().ok_or(
                AggregateChemicalEffectCommitError::TransactionRecordMismatch,
            )?;
            let expected_domain = if cofactor.direction()
                == crate::aggregate_chemistry::AggregateCofactorDirection::Retained
            {
                StateChangeDomain::CofactorAvailability
            } else {
                StateChangeDomain::MaterialInventory
            };
            if !transaction.state_changes().iter().any(|change|
                change.domain() == expected_domain
                    && change.reference() == state_change_reference
            ) {
                return Err(AggregateChemicalEffectCommitError::MissingMaterialStateChanges);
            }
        }
        for (domain, reference) in required_scopes {
            if !transaction.commit_scope().iter().any(|scope|
                scope.domain() == domain && scope.reference() == reference
            ) {
                return Err(AggregateChemicalEffectCommitError::MissingCommitScope { domain, reference });
            }
        }
        let mut side_effect_scopes: Vec<(CommitScopeDomain, String)> = Vec::new();
        let expected_atp_state_change = if let Some(atp) = proposal.atp_effect() {
            if atp.is_neutral() {
                None
            } else {
                let (organism_id, sublocation) = atp.owner_ref().split_once('/')
                    .ok_or(AggregateChemicalEffectCommitError::TransactionRecordMismatch)?;
                if sublocation != "atp"
                    || !transaction.state_changes().iter().any(|change|
                        change.domain() == StateChangeDomain::Energy
                            && change.reference() == atp.state_change_reference()
                    )
                {
                    return Err(AggregateChemicalEffectCommitError::MissingMaterialStateChanges);
                }
                side_effect_scopes.push((CommitScopeDomain::Organism, organism_id.to_owned()));
                Some(atp.state_change_reference())
            }
        } else {
            None
        };

        let mut supported_phase_state_changes = Vec::new();
        for effect in proposal.phase_volume_effects() {
            side_effect_scopes.push((
                CommitScopeDomain::Environment,
                effect.patch_owner_ref().to_owned(),
            ));
            if let crate::transformation::TransformationPhaseVolumeDisposition::Supported {
                state_change_reference, ..
            } = effect.disposition()
            {
                if !transaction.state_changes().iter().any(|change|
                    change.domain() == StateChangeDomain::PhaseVolume
                        && change.reference() == state_change_reference
                ) {
                    return Err(AggregateChemicalEffectCommitError::MissingMaterialStateChanges);
                }
                supported_phase_state_changes.push(state_change_reference.as_str());
            }
        }
        if transaction.state_changes().iter().any(|change| {
            (change.domain() == StateChangeDomain::Energy
                && expected_atp_state_change != Some(change.reference()))
                || (change.domain() == StateChangeDomain::PhaseVolume
                    && !supported_phase_state_changes.contains(&change.reference()))
        }) {
            return Err(AggregateChemicalEffectCommitError::TransactionRecordMismatch);
        }
        for (domain, reference) in side_effect_scopes {
            if !transaction.commit_scope().iter().any(|scope|
                scope.domain() == domain && scope.reference() == reference
            ) {
                return Err(AggregateChemicalEffectCommitError::MissingCommitScope {
                    domain, reference,
                });
            }
        }

        let candidate = self.stage_aggregate_chemical_effect_candidate(effect)
            .map_err(AggregateChemicalEffectCommitError::Staging)?;
        self.runtime_state.commit_aggregate_chemical_effect(
            &expected_snapshot,
            resulting_revision,
            candidate,
            request,
            execution,
            transaction,
            &expected_record,
        ).map_err(AggregateChemicalEffectCommitError::AtomicCommit)
    }

    /// Assess a founder batch against this run's authoritative world,
    /// occupancy projection, the supplied material catalog and exact pinned
    /// profile catalog. This is read-only and does not publish founders.
    pub fn assess_founders(
        &self,
        requirements: &founder::M1BaselineRequirements,
        material_catalog: &material::MaterialCatalog,
        seeds: &[founder::FounderSeedEnvelope],
    ) -> Result<founder::IntegratedFounderBatchAssessment, founder::FounderAssessmentError> {
        let profile_catalog = self.profile_catalog.as_ref().ok_or(
            founder::FounderAssessmentError::ProfileCatalogNotRetained,
        )?;
        founder::assess_founder_batch_integrated(
            &self.run_configuration,
            self.world(),
            self.runtime_state.value().spatial_occupancy(),
            requirements,
            material_catalog,
            profile_catalog,
            seeds,
        )
    }

    /// Validate a founder against this run's retained, version-pinned profile catalog.
    pub fn validate_founder_profile(
        &self,
        envelope: &founder::FounderSeedEnvelope,
    ) -> Result<(), founder_profile::FounderProfileError> {
        let catalog = self.profile_catalog.as_ref().ok_or(
            founder_profile::FounderProfileError::ProfileCatalogNotRetained,
        )?;
        let profile_version = self.run_configuration.profile_version().ok_or(
            founder_profile::FounderProfileError::ProfileVersionNotPinned,
        )?;
        founder_profile::validate_founder_profile(
            envelope,
            catalog,
            self.run_configuration.catalog_version_id(),
            profile_version,
        )
    }

    pub fn world(&self) -> &World {
        self.runtime_state.value().world()
    }

    /// The single versioned owner of world, organism aggregates and spatial occupancy.
    pub fn runtime_state(&self) -> &SimulationRuntimeState {
        self.runtime_state.value()
    }

    pub fn state_revision(&self) -> &SnapshotId {
        self.runtime_state.revision()
    }

    pub fn transactions(&self) -> &TransactionRegistry {
        self.runtime_state.transactions()
    }

    /// Commit one whole bounded R-pool ownership transfer. The typed transaction
    /// payload is checked against the exact candidate pool before the shared
    /// versioned coordinator publishes state and history together.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_bounded_resource_pool_transfer(
        &mut self,
        expected_basis: &SnapshotId,
        resulting_revision: SnapshotId,
        organism_id: &OrganismId,
        source: InternalResourceType,
        destination: InternalResourceType,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<(), runtime::BoundedPoolTransferCommitError> {
        self.runtime_state.commit_bounded_resource_pool_transfer_candidate(
            expected_basis, resulting_revision, organism_id, source, destination,
            request, execution, transaction,
        )
    }

    /// Stage and atomically commit one D1 uptake against this simulation's
    /// authoritative versioned runtime state. Evidence is revalidated during
    /// staging; request, execution and transaction records are published only
    /// if the complete candidate passes the shared AUD-089 commit coordinator.
    pub fn commit_d1_acquisition(
        &mut self,
        proposal: &D1AcquisitionProposal,
        source_coordinate: PatchCoordinate,
        resulting_revision: SnapshotId,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<MaterialTransferReceipt, D1AcquisitionCommitError> {
        // The specialized D1 staging path currently moves aqueous substrate
        // inventory but has no approved physical-volume effect contract.
        // Reject a transaction that attempts to smuggle in a volume change;
        // do not silently discard it or infer one from molar uptake.
        if !transaction.phase_volume_effects().is_empty() {
            return Err(D1AcquisitionCommitError::UnsupportedPhaseVolumeEffect);
        }
        if proposal.profile_id() != self.run_configuration.profile_id() {
            return Err(D1AcquisitionCommitError::RunProfileMismatch {
                expected: self.run_configuration.profile_id().clone(),
                actual: proposal.profile_id().clone(),
            });
        }
        let profile_catalog = self.profile_catalog.as_ref()
            .ok_or(D1AcquisitionCommitError::ProfileCatalogNotRetained)?;
        let profile_version = self.run_configuration.profile_version()
            .ok_or(D1AcquisitionCommitError::ProfileVersionNotPinned)?;
        let profile = profile_catalog.resolve_profile(
            self.run_configuration.profile_id(),
            profile_version,
        ).ok_or(D1AcquisitionCommitError::ProfileDefinitionNotRetained {
            profile_version,
        })?;
        let capability_definition = profile.resolve_capability(
            proposal.capability_id(),
            proposal.capability_definition_version(),
        ).ok_or(D1AcquisitionCommitError::CapabilityDefinitionNotInRunProfile {
            capability_id: proposal.capability_id().clone(),
            definition_version: proposal.capability_definition_version(),
        })?;
        let material_catalog = self.material_catalog.as_ref()
            .ok_or(D1AcquisitionCommitError::MaterialCatalogNotRetained)?;
        if material_catalog.resolve_definition(
            proposal.material_id(),
            proposal.material_version(),
        ).is_none() {
            return Err(D1AcquisitionCommitError::MaterialDefinitionNotInRunCatalog {
                material_id: proposal.material_id().clone(),
                material_version: proposal.material_version(),
            });
        }
        let accepts_proposed_substrate = capability_definition.accepted_substrates()
            .value()
            .is_some_and(|substrates| substrates.iter().any(|substrate| {
                substrate.material_id() == proposal.material_id()
                    && substrate.material_version() == proposal.material_version()
            }));
        let response_law_matches = capability_definition.response_law()
            .value()
            .is_some_and(|law| {
                law.law_id() == proposal.response_law_id()
                    && law.law_version() == proposal.response_law_version()
            });
        if !capability_definition.is_evidence_complete()
            || capability_definition.machinery_class()
                != crate::organism::FunctionalMachineryClass::Fm02GlucoseAcquisition
            || !accepts_proposed_substrate
            || !response_law_matches
        {
            return Err(D1AcquisitionCommitError::CapabilityDefinitionEvidenceMismatch);
        }

        let expected_definition_id = TransformationDefinitionId::new(
            "mvs.glucose.selective_passive_uptake",
        ).expect("canonical D1 definition ID is valid");
        if request.definition_id() != &expected_definition_id
            || request.definition_version() != "v1"
        {
            return Err(D1AcquisitionCommitError::WrongTransformationDefinition);
        }
        let transformation_definition = profile.resolve_transformation(
            request.definition_id(),
            request.definition_version(),
        ).ok_or_else(|| D1AcquisitionCommitError::TransformationDefinitionNotInRunProfile {
            definition_id: request.definition_id().clone(),
            definition_version: request.definition_version().to_owned(),
        })?;
        if !transformation_definition.required_capabilities().iter().any(|(id, version)| {
            id == proposal.capability_id() && *version == proposal.capability_definition_version()
        }) {
            return Err(D1AcquisitionCommitError::CapabilityDefinitionEvidenceMismatch);
        }

        // The D1-specific evaluator has already produced an eligible,
        // snapshot-bound proposal. Convert it to the shared typed effect
        // contract; the shared engine validates ports, material identity,
        // extent, profile/request/snapshot pins and ATP neutrality.
        let material_reference = MaterialDefinitionReference::new(
            proposal.material_id().clone(),
            proposal.material_version(),
        ).map_err(|_| D1AcquisitionCommitError::InvalidTransformationMaterialReference)?;
        let amount = *proposal.amount().value()
            .expect("D1 proposal constructor guarantees an execution-ready amount");
        let quantity = MaterialQuantity::Amount(amount);
        let transfer = TransformationMaterialTransfer::new(
            "environment-glucose",
            "r6-glucose",
            proposal.source_patch_id().as_str(),
            proposal.organism_id().as_str(),
            material_reference,
            quantity,
        ).map_err(D1AcquisitionCommitError::TransformationProposal)?;
        let shared_proposal = TransformationProposal::new(
            request.id().clone(),
            transformation_definition.id().clone(),
            transformation_definition.version(),
            proposal.snapshot_id().clone(),
            quantity,
            vec![transfer],
            Vec::new(),
            TransformationAtpEffect::neutral(),
        ).map_err(D1AcquisitionCommitError::TransformationProposal)?;
        let organism = self.runtime_state.value().organisms().iter()
            .find(|organism| organism.organism_id() == proposal.organism_id())
            .ok_or(D1AcquisitionCommitError::Staging(
                D1ProposalApplicationError::Runtime(RuntimeStateError::OrganismNotFound),
            ))?;
        let evaluation_context = TransformationEvaluationContext::new(
            self.run_configuration.profile_id(),
            proposal.snapshot_id(),
            Some(material_catalog),
        ).with_profile_definition(profile).with_profile_version(profile_version).with_organism(organism);
        let evaluation = TransformationEngine::evaluate(
            transformation_definition,
            request,
            &evaluation_context,
            TransformationRuleResult::proposed(shared_proposal),
        );
        if !evaluation.is_proposed() {
            return Err(D1AcquisitionCommitError::TransformationEvaluationRejected(
                evaluation.reason().unwrap_or(TransformationEvaluationReason::InvalidRuleResult),
            ));
        }

        let expected_basis = proposal.snapshot_id().clone();
        let (candidate, receipt) = self.runtime_state
            .stage_d1_acquisition_candidate(proposal, source_coordinate)
            .map_err(D1AcquisitionCommitError::Staging)?;
        self.runtime_state.commit(
            &expected_basis,
            resulting_revision,
            candidate,
            request,
            execution,
            transaction,
        ).map_err(D1AcquisitionCommitError::Commit)?;
        Ok(receipt)
    }

    /// Evaluate and atomically commit one R6-to-product material conversion.
    ///
    /// The shared engine validates the exact run-pinned definition, capability
    /// prerequisites, material composition, per-port stoichiometry and ATP
    /// effect. The runtime owner then stages R6 debit, cytosolic consumption,
    /// product credit and ATP delta together; the existing AUD-089 coordinator
    /// publishes the candidate and its request/execution/transaction records.
    pub fn commit_r6_product_conversion(
        &mut self,
        proposal: &TransformationProposal,
        resulting_revision: SnapshotId,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<MaterialConversionReceipt, MaterialConversionCommitError> {
        // D2 is an intracellular R6-to-product conversion. This specialized
        // adapter does not own environmental patch-volume effects; reject
        // either proposal or transaction payload rather than silently drop it.
        if !proposal.phase_volume_effects().is_empty()
            || !transaction.phase_volume_effects().is_empty()
        {
            return Err(MaterialConversionCommitError::UnsupportedPhaseVolumeEffect);
        }
        let profile_catalog = self.profile_catalog.as_ref()
            .ok_or(MaterialConversionCommitError::ProfileCatalogNotRetained)?;
        let profile_version = self.run_configuration.profile_version()
            .ok_or(MaterialConversionCommitError::ProfileVersionNotPinned)?;
        let profile = profile_catalog.resolve_profile(
            self.run_configuration.profile_id(), profile_version,
        ).ok_or(MaterialConversionCommitError::ProfileDefinitionNotRetained { profile_version })?;
        let definition = profile.resolve_transformation(
            request.definition_id(), request.definition_version(),
        ).ok_or_else(|| MaterialConversionCommitError::TransformationDefinitionNotInRunProfile {
            definition_id: request.definition_id().clone(),
            definition_version: request.definition_version().to_owned(),
        })?;
        let material_catalog = self.material_catalog.as_ref()
            .ok_or(MaterialConversionCommitError::MaterialCatalogNotRetained)?;

        if definition.category() != TransformationFunctionalCategory::BreakdownAndConversion
            || definition.accounting() != TransformationAccountingRule::ConstituentBalancedConversion
            || definition.inputs().len() != 1
            || definition.outputs().len() != 1
            || proposal.material_transfers().len() != 1
        {
            return Err(MaterialConversionCommitError::UnsupportedConversionRoute);
        }
        let input = &definition.inputs()[0];
        let output = &definition.outputs()[0];
        let transfer = &proposal.material_transfers()[0];
        if input.location() != TransformationAccountingLocation::OrganismResourcePool(
            organism::InternalResourceType::UsableCarbohydrates,
        ) || input.disposition() != TransformationInputDisposition::Consumed
            || output.location() != TransformationAccountingLocation::OrganismProductInventory
            || output.kind() != TransformationOutputKind::Product
            || input.quantity_basis() != quantity::MaterialQuantityBasis::AmountOfSubstance
            || output.quantity_basis() != quantity::MaterialQuantityBasis::AmountOfSubstance
        {
            return Err(MaterialConversionCommitError::UnsupportedConversionRoute);
        }
        if transfer.source_owner_ref() != transfer.destination_owner_ref() {
            return Err(MaterialConversionCommitError::OwnerReferenceMismatch);
        }
        let organism_id = OrganismId::new(transfer.source_owner_ref().to_owned())
            .map_err(|_| MaterialConversionCommitError::OwnerReferenceMismatch)?;
        let owner_ref = organism_id.as_str();
        let input_path = format!("{owner_ref}/R6/");
        let output_path = format!("{owner_ref}/product-inventory/");
        let input_material_id = transfer.input_material().material_id().as_str();
        let output_material_id = transfer.output_material().material_id().as_str();
        let input_reference_matches = request.input_references().iter().any(|reference| {
            reference.strip_prefix(&input_path)
                .is_some_and(|suffix| suffix.starts_with(input_material_id))
        });
        let output_reference_matches = request.target_references().iter().any(|reference| {
            reference.strip_prefix(&output_path)
                .is_some_and(|suffix| suffix.starts_with(output_material_id))
        });
        if !input_reference_matches || !output_reference_matches {
            return Err(MaterialConversionCommitError::RequestReferenceMismatch);
        }
        if execution.request_id() != request.id()
            || execution.evaluation_context_reference() != proposal.snapshot_id().as_str()
            || transaction.request_id() != request.id()
            || transaction.operation_execution_id() != execution.id()
            || transaction.definition_id() != definition.id()
            || transaction.definition_version() != definition.version_label()
            || transaction.state_basis_reference() != proposal.snapshot_id().as_str()
            || transaction.resulting_state_reference() != resulting_revision.as_str()
            || transaction.commit_scope().len() != 1
            || transaction.commit_scope()[0].domain() != CommitScopeDomain::Organism
            || transaction.commit_scope()[0].reference() != owner_ref
            || transaction.state_changes().iter().filter(|change| change.domain() == StateChangeDomain::MaterialInventory).count() < 2
            || !transaction.state_changes().iter().any(|change| change.domain() == StateChangeDomain::Constituent)
            || !transaction.state_changes().iter().any(|change| change.domain() == StateChangeDomain::Energy)
            || transaction.conservation_accounting_references().is_empty()
        {
            return Err(MaterialConversionCommitError::CommitRecordMismatch);
        }
        let organism = self.runtime_state.value().organisms().iter()
            .find(|organism| organism.organism_id() == &organism_id)
            .ok_or(MaterialConversionCommitError::OrganismNotFound)?;
        let context = TransformationEvaluationContext::new(
            self.run_configuration.profile_id(),
            proposal.snapshot_id(),
            Some(material_catalog),
        ).with_profile_definition(profile)
            .with_profile_version(profile_version)
            .with_organism(organism);
        let evaluation = TransformationEngine::evaluate(
            definition,
            request,
            &context,
            TransformationRuleResult::proposed(proposal.clone()),
        );
        if !evaluation.is_proposed() {
            return Err(MaterialConversionCommitError::TransformationEvaluationRejected(
                evaluation.reason().unwrap_or(TransformationEvaluationReason::InvalidRuleResult),
            ));
        }
        let MaterialQuantity::Amount(input_quantity) = transfer.input_quantity() else {
            return Err(MaterialConversionCommitError::UnsupportedConversionRoute);
        };
        let MaterialQuantity::Amount(output_quantity) = transfer.output_quantity() else {
            return Err(MaterialConversionCommitError::UnsupportedConversionRoute);
        };
        let (candidate, receipt) = self.runtime_state
            .stage_r6_to_product_inventory_conversion_candidate(
                proposal.snapshot_id(),
                &organism_id,
                transfer.input_material().material_id(),
                transfer.input_material().material_version(),
                input_quantity,
                transfer.output_material().material_id(),
                transfer.output_material().material_version(),
                output_quantity,
                proposal.atp_effect(),
            )
            .map_err(MaterialConversionCommitError::Staging)?;
        self.runtime_state.commit(
            proposal.snapshot_id(),
            resulting_revision,
            candidate,
            request,
            execution,
            transaction,
        ).map_err(MaterialConversionCommitError::Commit)?;
        Ok(receipt)
    }

    /// Commit one demand-bound D4 aqueous acquisition through the shared
    /// transformation evaluator and AUD-089 atomic transaction boundary.
    ///
    /// The source match is a conservative authorization ceiling. The current
    /// runtime snapshot remains authoritative: the generic staging path debits
    /// the live patch inventory and rejects insufficient stock or stale basis.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_d4_aqueous_acquisition(
        &mut self,
        source_match: &crate::d4_source::D4AqueousSourceMatch,
        proposal: &TransformationProposal,
        resulting_revision: SnapshotId,
        atp_owner_ref: Option<&str>,
        capability_owner_ref: Option<&str>,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<(), TransformationExecutionCommitError> {
        if request.id() != proposal.request_id()
            || request.definition_id() != proposal.definition_id()
            || request.definition_version() != format!("v{}", proposal.definition_version())
            || !proposal.phase_volume_effects().is_empty()
        {
            return Err(TransformationExecutionCommitError::D4ProposalMismatch);
        }
        // Accept either the legacy paired identity-transfer representation or
        // the general independent-port representation, then apply one set of
        // D4 source/destination checks to the normalized view.
        let (input_owner, input_material, input_quantity, output_owner, output_material, output_quantity) =
            if proposal.input_effects().len() == 1 && proposal.output_effects().len() == 1
                && proposal.material_transfers().is_empty()
            {
                let input = &proposal.input_effects()[0];
                let output = &proposal.output_effects()[0];
                (input.owner_ref(), input.material(), input.quantity(),
                 output.owner_ref(), output.material(), output.quantity())
            } else if proposal.input_effects().is_empty() && proposal.output_effects().is_empty()
                && proposal.material_transfers().len() == 1
            {
                let transfer = &proposal.material_transfers()[0];
                (transfer.source_owner_ref(), transfer.input_material(), transfer.input_quantity(),
                 transfer.destination_owner_ref(), transfer.output_material(), transfer.output_quantity())
            } else {
                return Err(TransformationExecutionCommitError::D4ProposalMismatch);
            };
        let authorized = source_match.authorize_acquisition(
            source_match.patch_id(),
            source_match.material_id(),
            source_match.material_version(),
            match input_quantity {
                MaterialQuantity::Amount(amount) => amount,
                _ => return Err(TransformationExecutionCommitError::D4ProposalMismatch),
            },
        ).map_err(TransformationExecutionCommitError::D4SourceAuthorization)?;
        let (output_organism, output_sublocation) = output_owner.split_once('/')
            .ok_or(TransformationExecutionCommitError::D4ProposalMismatch)?;
        let output_location = match output_sublocation {
            "acquired" => crate::transformation::TransformationAccountingLocation::OrganismAcquiredMaterial,
            "R2" => crate::transformation::TransformationAccountingLocation::OrganismResourcePool(
                crate::organism::InternalResourceType::AminoAcidBuildingBlocks,
            ),
            _ => return Err(TransformationExecutionCommitError::D4ProposalMismatch),
        };
        if input_owner != source_match.patch_id().as_str()
            || input_material.material_id() != source_match.material_id()
            || input_material.material_version() != source_match.material_version()
            || output_material != input_material
            || output_quantity != MaterialQuantity::Amount(authorized)
            || capability_owner_ref != Some(output_organism)
        {
            return Err(TransformationExecutionCommitError::D4ProposalMismatch);
        }

        let profile_catalog = self.profile_catalog.as_ref()
            .ok_or(TransformationExecutionCommitError::ProfileCatalogNotRetained)?;
        let profile_version = self.run_configuration.profile_version()
            .ok_or(TransformationExecutionCommitError::ProfileVersionNotPinned)?;
        let profile = profile_catalog.resolve_profile(
            self.run_configuration.profile_id(), profile_version,
        ).ok_or(TransformationExecutionCommitError::ProfileDefinitionNotRetained {
            profile_version,
        })?;
        let definition = profile.resolve_transformation(
            request.definition_id(), request.definition_version(),
        ).ok_or(TransformationExecutionCommitError::TransformationDefinitionNotInRunProfile)?;
        if definition.accounting() != crate::transformation::TransformationAccountingRule::IdentityPreservingTransfer
            || definition.inputs().len() != 1
            || definition.outputs().len() != 1
            || definition.inputs()[0].location()
                != crate::transformation::TransformationAccountingLocation::EnvironmentalMaterialInPhase(
                    crate::environment::PatchMaterialPhase::Aqueous,
                )
            || definition.outputs()[0].location() != output_location
            || definition.inputs()[0].disposition()
                != crate::transformation::TransformationInputDisposition::Transferred
            || definition.outputs()[0].kind()
                != crate::transformation::TransformationOutputKind::TransferredMaterial
            || definition.required_capabilities().is_empty()
        {
            return Err(TransformationExecutionCommitError::D4ProposalMismatch);
        }
        // A D4 transport realizer must explicitly accept this exact material
        // version and have an execution-ready response law. A capability name
        // or machinery instance alone is not substrate compatibility evidence.
        for (capability_id, capability_version) in definition.required_capabilities() {
            let capability = profile.resolve_capability(capability_id, *capability_version)
                .ok_or(TransformationExecutionCommitError::D4ProposalMismatch)?;
            let accepts_material = capability.accepted_substrates().value()
                .is_some_and(|substrates| substrates.iter().any(|substrate| {
                    substrate.material_id() == source_match.material_id()
                        && substrate.material_version() == source_match.material_version()
                }));
            if !capability.accepted_substrates().is_execution_ready()
                || !capability.response_law().is_execution_ready()
                || !accepts_material
            {
                return Err(TransformationExecutionCommitError::D4ProposalMismatch);
            }
        }

        self.commit_transformation(
            proposal, resulting_revision, atp_owner_ref, capability_owner_ref,
            request, execution, transaction,
        )
    }

    /// Evaluate one generic transformation against this run's exact profile
    /// and material catalogs, validate its transaction envelope, then stage
    /// and publish all supported owner effects through the shared AUD-089 path.
    ///
    /// D1 and transformations with additional derived-state requirements may
    /// retain specialized evaluators/adapters; they still use the same request,
    /// transaction and atomic publication contract.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_transformation(
        &mut self,
        proposal: &TransformationProposal,
        resulting_revision: SnapshotId,
        atp_owner_ref: Option<&str>,
        capability_owner_ref: Option<&str>,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<(), TransformationExecutionCommitError> {
        if request.id() != proposal.request_id()
            || request.definition_id() != proposal.definition_id()
            || request.definition_version() != format!("v{}", proposal.definition_version())
        {
            return Err(TransformationExecutionCommitError::RequestProposalMismatch);
        }

        let profile_catalog = self.profile_catalog.as_ref()
            .ok_or(TransformationExecutionCommitError::ProfileCatalogNotRetained)?;
        let profile_version = self.run_configuration.profile_version()
            .ok_or(TransformationExecutionCommitError::ProfileVersionNotPinned)?;
        let profile = profile_catalog.resolve_profile(
            self.run_configuration.profile_id(), profile_version,
        ).ok_or(TransformationExecutionCommitError::ProfileDefinitionNotRetained {
            profile_version,
        })?;
        let definition = profile.resolve_transformation(
            request.definition_id(), request.definition_version(),
        ).ok_or(TransformationExecutionCommitError::TransformationDefinitionNotInRunProfile)?;
        if definition.profile_id() != self.run_configuration.profile_id() {
            return Err(TransformationExecutionCommitError::DefinitionProfileMismatch);
        }

        // Preserve the legacy paired-transfer proposal API while routing both
        // proposal forms through one independent-port staging implementation.
        let normalized_proposal = if proposal.material_transfers().is_empty() {
            proposal.clone()
        } else {
            let inputs = proposal.material_transfers().iter().map(|transfer| {
                TransformationInputEffect::new(
                    transfer.input_port_id(), transfer.source_owner_ref(),
                    transfer.input_material().clone(), transfer.input_quantity(),
                )
            }).collect::<Result<Vec<_>, _>>()
                .map_err(TransformationExecutionCommitError::Proposal)?;
            let outputs = proposal.material_transfers().iter().map(|transfer| {
                TransformationOutputEffect::new(
                    transfer.output_port_id(), transfer.destination_owner_ref(),
                    transfer.output_material().clone(), transfer.output_quantity(),
                )
            }).collect::<Result<Vec<_>, _>>()
                .map_err(TransformationExecutionCommitError::Proposal)?;
            TransformationProposal::new_with_port_effects(
                proposal.request_id().clone(), proposal.definition_id().clone(),
                proposal.definition_version(), proposal.snapshot_id().clone(),
                proposal.extent(), inputs, outputs,
                proposal.constituent_balances().to_vec(), proposal.atp_effect(),
            ).map_err(TransformationExecutionCommitError::Proposal)?
                .with_phase_volume_effects(proposal.phase_volume_effects().to_vec())
        };

        // R6 is the cytosol-backed usable-substrate pool. Its biological
        // operations must update the derived cytosolic free-substrate view in
        // the same transaction, so they cannot bypass their route-specific
        // adapters through the generic material-owner path.
        let r6_input_effect = normalized_proposal.input_effects().iter().any(|effect| {
            definition.inputs().iter().find(|port| port.id() == effect.port_id()).is_some_and(|port| {
                port.location() == TransformationAccountingLocation::OrganismResourcePool(
                    organism::InternalResourceType::UsableCarbohydrates,
                ) && matches!(
                    port.disposition(),
                    TransformationInputDisposition::Consumed | TransformationInputDisposition::Transferred
                )
            })
        });
        let r6_output_effect = normalized_proposal.output_effects().iter().any(|effect| {
            definition.outputs().iter().find(|port| port.id() == effect.port_id()).is_some_and(|port| {
                port.location() == TransformationAccountingLocation::OrganismResourcePool(
                    organism::InternalResourceType::UsableCarbohydrates,
                )
            })
        });
        if r6_input_effect || r6_output_effect {
            return Err(TransformationExecutionCommitError::SpecializedR6AdapterRequired);
        }

        let material_catalog = self.material_catalog.as_ref()
            .ok_or(TransformationExecutionCommitError::MaterialCatalogNotRetained)?;
        let validate_material = |material_id: &MaterialDefinitionId, material_version: u32| {
            if material_catalog.resolve_definition(material_id, material_version).is_none() {
                Err(TransformationExecutionCommitError::MaterialDefinitionNotInRunCatalog {
                    material_id: material_id.clone(), material_version,
                })
            } else {
                Ok(())
            }
        };
        for transfer in normalized_proposal.material_transfers() {
            validate_material(transfer.input_material().material_id(), transfer.input_material().material_version())?;
            validate_material(transfer.output_material().material_id(), transfer.output_material().material_version())?;
        }
        for effect in normalized_proposal.input_effects() {
            validate_material(effect.material().material_id(), effect.material().material_version())?;
        }
        for effect in normalized_proposal.output_effects() {
            validate_material(effect.material().material_id(), effect.material().material_version())?;
        }

        let capability_organism = if definition.required_capabilities().is_empty() {
            if capability_owner_ref.is_some() {
                return Err(TransformationExecutionCommitError::UnexpectedCapabilityOwner);
            }
            None
        } else {
            let owner_ref = capability_owner_ref
                .ok_or(TransformationExecutionCommitError::CapabilityOwnerRequired)?;
            Some(self.runtime_state.value().organisms().iter().find(|organism| {
                organism.organism_id().as_str() == owner_ref
            }).ok_or(TransformationExecutionCommitError::CapabilityOwnerNotFound)?)
        };
        let mut context = TransformationEvaluationContext::new(
            self.run_configuration.profile_id(),
            normalized_proposal.snapshot_id(),
            Some(material_catalog),
        ).with_profile_definition(profile)
            .with_profile_version(profile_version);
        if let Some(organism) = capability_organism {
            context = context.with_organism(organism);
        }
        let evaluation = TransformationEngine::evaluate(
            definition,
            request,
            &context,
            TransformationRuleResult::proposed(normalized_proposal.clone()),
        );
        if !evaluation.is_proposed() {
            return Err(TransformationExecutionCommitError::EvaluationRejected(
                evaluation.reason().unwrap_or(TransformationEvaluationReason::InvalidRuleResult),
            ));
        }

        if !transaction.matches_phase_volume_effects(normalized_proposal.phase_volume_effects()) {
            return Err(TransformationExecutionCommitError::TransactionRecordMismatch);
        }

        if execution.request_id() != request.id()
            || execution.evaluation_context_reference() != normalized_proposal.snapshot_id().as_str()
            || transaction.request_id() != request.id()
            || transaction.operation_execution_id() != execution.id()
            || transaction.definition_id() != definition.id()
            || transaction.definition_version() != definition.version_label()
            || transaction.state_basis_reference() != normalized_proposal.snapshot_id().as_str()
            || transaction.resulting_state_reference() != resulting_revision.as_str()
            || transaction.conservation_accounting_references().is_empty()
        {
            return Err(TransformationExecutionCommitError::TransactionRecordMismatch);
        }

        let resolved = self.runtime_state.value()
            .resolve_transformation_effect_owners(definition, &normalized_proposal)
            .map_err(TransformationExecutionCommitError::OwnerResolution)?;
        let mut required_scopes: Vec<(CommitScopeDomain, String)> = Vec::new();
        let mut structure_changed = false;
        let mut material_changes_required = 0usize;
        let mut add_scope = |domain: CommitScopeDomain, reference: String| {
            if !required_scopes.iter().any(|(existing_domain, existing_reference)| {
                *existing_domain == domain && *existing_reference == reference
            }) {
                required_scopes.push((domain, reference));
            }
        };
        let owner_scope = |owner: ResolvedTransformationOwner<'_>| -> (CommitScopeDomain, String) {
            match owner {
                ResolvedTransformationOwner::EnvironmentalPatch(patch) => (
                    CommitScopeDomain::Environment, patch.id().as_str().to_owned(),
                ),
                ResolvedTransformationOwner::Organism(organism) => (
                    CommitScopeDomain::Organism, organism.organism_id().as_str().to_owned(),
                ),
                ResolvedTransformationOwner::Structure { organism, .. } => (
                    CommitScopeDomain::Organism, organism.organism_id().as_str().to_owned(),
                ),
            }
        };
        for (port_id, owner) in &resolved.inputs {
            let port = definition.inputs().iter().find(|port| port.id() == port_id)
                .ok_or(TransformationExecutionCommitError::TransactionRecordMismatch)?;
            if matches!(
                port.disposition(),
                TransformationInputDisposition::Consumed | TransformationInputDisposition::Transferred
            ) {
                let (domain, reference) = owner_scope(*owner);
                add_scope(domain, reference);
                material_changes_required += 1;
                structure_changed |= matches!(port.location(), TransformationAccountingLocation::AssembledStructure);
            }
        }
        for (port_id, owner) in &resolved.outputs {
            let port = definition.outputs().iter().find(|port| port.id() == port_id)
                .ok_or(TransformationExecutionCommitError::TransactionRecordMismatch)?;
            let (domain, reference) = owner_scope(*owner);
            add_scope(domain, reference);
            material_changes_required += 1;
            structure_changed |= matches!(port.location(), TransformationAccountingLocation::AssembledStructure);
        }
        if !normalized_proposal.atp_effect().is_neutral() {
            let owner_ref = atp_owner_ref.ok_or(TransformationExecutionCommitError::TransactionRecordMismatch)?;
            let (organism_id, sublocation) = owner_ref.split_once('/')
                .ok_or(TransformationExecutionCommitError::TransactionRecordMismatch)?;
            if sublocation != "atp" {
                return Err(TransformationExecutionCommitError::TransactionRecordMismatch);
            }
            add_scope(CommitScopeDomain::Organism, organism_id.to_owned());
        }
        for effect in normalized_proposal.phase_volume_effects() {
            add_scope(CommitScopeDomain::Environment, effect.patch_owner_ref().to_owned());
            if let transformation::TransformationPhaseVolumeDisposition::Supported {
                state_change_reference, ..
            } = effect.disposition() {
                if !transaction.state_changes().iter().any(|change| {
                    change.domain() == StateChangeDomain::PhaseVolume
                        && change.reference() == state_change_reference
                }) {
                    return Err(TransformationExecutionCommitError::TransactionRecordMismatch);
                }
            }
        }
        for (domain, reference) in required_scopes {
            if !transaction.commit_scope().iter().any(|scope| {
                scope.domain() == domain && scope.reference() == reference
            }) {
                return Err(TransformationExecutionCommitError::MissingCommitScope { domain, reference });
            }
        }
        if transaction.state_changes().iter().filter(|change| {
            change.domain() == StateChangeDomain::MaterialInventory
        }).count() < material_changes_required
            || (structure_changed && !transaction.state_changes().iter().any(|change| {
                change.domain() == StateChangeDomain::Structure
            }))
            || (!normalized_proposal.constituent_balances().is_empty()
                && !transaction.state_changes().iter().any(|change| {
                    change.domain() == StateChangeDomain::Constituent
                }))
            || (!normalized_proposal.atp_effect().is_neutral()
                && !transaction.state_changes().iter().any(|change| {
                    change.domain() == StateChangeDomain::Energy
                }))
            || (normalized_proposal.phase_volume_effects().iter().any(|effect| {
                matches!(effect.disposition(), transformation::TransformationPhaseVolumeDisposition::Supported { .. })
            }) && !transaction.state_changes().iter().any(|change| {
                change.domain() == StateChangeDomain::PhaseVolume
            }))
        {
            return Err(TransformationExecutionCommitError::TransactionRecordMismatch);
        }

        self.runtime_state.commit_transformation_candidate(
            normalized_proposal.snapshot_id(),
            resulting_revision,
            definition,
            &normalized_proposal,
            atp_owner_ref,
            request,
            execution,
            transaction,
        ).map_err(TransformationExecutionCommitError::Staging)
    }

    /// Commit the evidence-gated D3 lactate/proton export and its finite
    /// electrochemical-gradient energy debit through one AUD-089 transaction.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_d3_transformation(
        &mut self,
        proposal: &TransformationProposal,
        resulting_revision: SnapshotId,
        organism_id: &OrganismId,
        contract: &D3ProtonCoupledExportContract,
        gradient: &D3ProtonElectrochemicalGradientState,
        proton_amount: AmountOfSubstanceMol,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<EnergyJoule, TransformationExecutionCommitError> {
        if request.id() != proposal.request_id()
            || request.definition_id() != proposal.definition_id()
            || request.definition_version() != format!("v{}", proposal.definition_version())
        {
            return Err(TransformationExecutionCommitError::RequestProposalMismatch);
        }
        if contract.profile_id() != self.run_configuration.profile_id() || !contract.is_execution_ready() {
            return Err(TransformationExecutionCommitError::D3ContractMismatch);
        }
        let profile_catalog = self.profile_catalog.as_ref()
            .ok_or(TransformationExecutionCommitError::ProfileCatalogNotRetained)?;
        let profile_version = self.run_configuration.profile_version()
            .ok_or(TransformationExecutionCommitError::ProfileVersionNotPinned)?;
        let profile = profile_catalog.resolve_profile(
            self.run_configuration.profile_id(), profile_version,
        ).ok_or(TransformationExecutionCommitError::ProfileDefinitionNotRetained { profile_version })?;
        let definition = profile.resolve_transformation(
            request.definition_id(), request.definition_version(),
        ).ok_or(TransformationExecutionCommitError::TransformationDefinitionNotInRunProfile)?;
        if definition.profile_id() != self.run_configuration.profile_id()
            || !definition.required_capabilities().contains(&(
                contract.capability_id().clone(), contract.capability_version(),
            ))
        {
            return Err(TransformationExecutionCommitError::D3ContractMismatch);
        }
        let material_catalog = self.material_catalog.as_ref()
            .ok_or(TransformationExecutionCommitError::MaterialCatalogNotRetained)?;
        for reference in [contract.lactate(), contract.proton()] {
            if material_catalog.resolve_definition(reference.material_id(), reference.material_version()).is_none() {
                return Err(TransformationExecutionCommitError::MaterialDefinitionNotInRunCatalog {
                    material_id: reference.material_id().clone(),
                    material_version: reference.material_version(),
                });
            }
        }
        let organism = self.runtime_state.value().organisms().iter()
            .find(|organism| organism.organism_id() == organism_id)
            .ok_or(TransformationExecutionCommitError::CapabilityOwnerNotFound)?;
        let context = TransformationEvaluationContext::new(
            self.run_configuration.profile_id(), proposal.snapshot_id(), Some(material_catalog),
        ).with_profile_definition(profile)
            .with_profile_version(profile_version)
            .with_organism(organism);
        let evaluation = TransformationEngine::evaluate(
            definition, request, &context, TransformationRuleResult::proposed(proposal.clone()),
        );
        if !evaluation.is_proposed() {
            return Err(TransformationExecutionCommitError::EvaluationRejected(
                evaluation.reason().unwrap_or(TransformationEvaluationReason::InvalidRuleResult),
            ));
        }
        if execution.request_id() != request.id()
            || execution.evaluation_context_reference() != proposal.snapshot_id().as_str()
            || transaction.request_id() != request.id()
            || transaction.operation_execution_id() != execution.id()
            || transaction.definition_id() != definition.id()
            || transaction.definition_version() != definition.version_label()
            || transaction.state_basis_reference() != proposal.snapshot_id().as_str()
            || transaction.resulting_state_reference() != resulting_revision.as_str()
            || transaction.conservation_accounting_references().is_empty()
            || !transaction.matches_phase_volume_effects(proposal.phase_volume_effects())
            || transaction.state_changes().iter().filter(|change| change.domain() == StateChangeDomain::MaterialInventory).count() < 4
            || !transaction.state_changes().iter().any(|change| change.domain() == StateChangeDomain::Energy)
        {
            return Err(TransformationExecutionCommitError::TransactionRecordMismatch);
        }
        let environmental_owner = proposal.output_effects().iter()
            .find(|effect| effect.material().material_id() == contract.lactate().material_id()
                && effect.material().material_version() == contract.lactate().material_version())
            .map(|effect| effect.owner_ref().to_owned())
            .ok_or(TransformationExecutionCommitError::D3ContractMismatch)?;
        let (patch_id, sublocation) = environmental_owner.split_once('/')
            .unwrap_or((environmental_owner.as_str(), ""));
        if !sublocation.is_empty()
            || !transaction.commit_scope().iter().any(|scope| scope.domain() == CommitScopeDomain::Organism && scope.reference() == organism_id.as_str())
            || !transaction.commit_scope().iter().any(|scope| scope.domain() == CommitScopeDomain::Environment && scope.reference() == patch_id)
        {
            return Err(TransformationExecutionCommitError::D3ContractMismatch);
        }
        self.runtime_state.commit_d3_transformation_candidate(
            proposal.snapshot_id(), resulting_revision, definition, proposal, None,
            organism_id, contract, gradient, proton_amount, request, execution, transaction,
        ).map_err(TransformationExecutionCommitError::Staging)
    }

    /// Commit one profile-pinned, three-owner bounded R-pool partition.
    /// The run's retained profile catalog is authoritative for the definition
    /// and profile pins carried by the transaction record.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_bounded_resource_pool_partition(
        &mut self,
        expected_basis: &SnapshotId,
        resulting_revision: SnapshotId,
        candidate: SimulationRuntimeState,
        organism_id: &OrganismId,
        source: InternalResourceType,
        first_destination: InternalResourceType,
        second_destination: InternalResourceType,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<(), BoundedPoolPartitionCommitError> {
        let record = transaction.aggregate_partition()
            .ok_or(BoundedPoolPartitionCommitError::MissingTypedPartitionRecord)?;
        if record.profile_id() != self.run_configuration.profile_id().as_str() {
            return Err(BoundedPoolPartitionCommitError::ProfileMismatch);
        }
        let profile_catalog = self.profile_catalog.as_ref()
            .ok_or(BoundedPoolPartitionCommitError::ProfileCatalogNotRetained)?;
        let profile_version = self.run_configuration.profile_version()
            .ok_or(BoundedPoolPartitionCommitError::ProfileVersionNotPinned)?;
        let profile = profile_catalog.resolve_profile(
            self.run_configuration.profile_id(), profile_version,
        ).ok_or(BoundedPoolPartitionCommitError::ProfileDefinitionNotRetained)?;
        let definition_id = TransformationDefinitionId::new(record.definition_id())
            .map_err(|_| BoundedPoolPartitionCommitError::TypedRecordMismatch)?;
        let definition = profile.resolve_aggregate_partition(
            &definition_id, record.definition_version(),
        ).ok_or(BoundedPoolPartitionCommitError::ProfileDefinitionNotRetained)?;
        if definition.profile_id() != self.run_configuration.profile_id()
            || definition.definition_id().as_str() != record.definition_id()
            || definition.definition_version() != record.definition_version()
        {
            return Err(BoundedPoolPartitionCommitError::DefinitionMismatch);
        }
        self.runtime_state.commit_bounded_resource_pool_partition_candidate(
            expected_basis, resulting_revision, candidate, organism_id,
            source, first_destination, second_destination,
            profile_catalog, self.run_configuration.catalog_version_id(),
            profile_version, request, execution, transaction,
        )
    }

    /// Publish one fully validated cross-owner candidate through the AUD-089 commit boundary.
    pub fn commit_runtime_state(
        &mut self,
        expected_basis: &SnapshotId,
        resulting_revision: SnapshotId,
        candidate: SimulationRuntimeState,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<(), SimulationError> {
        self.runtime_state.commit(
            expected_basis,
            resulting_revision,
            candidate,
            request,
            execution,
            transaction,
        ).map_err(|error: AtomicCommitError| SimulationError::AtomicCommit(error.to_string()))
    }

    pub const fn tick(&self) -> u64 {
        self.tick
    }

    pub fn snapshot(&self) -> SimulationSnapshot<P> {
        SimulationSnapshot {
            schema_version: self.schema_version,
            engine_version: self.engine_version.clone(),
            run_configuration: self.run_configuration.clone(),
            environment_configuration: self.environment_configuration.clone(),
            profile_catalog: self.profile_catalog.clone(),
            material_catalog: self.material_catalog.clone(),
            adaptive_resolution_policy: self.adaptive_resolution_policy,
            state_resolution_policy_override: self.state_resolution_policy_override,
            process_execution_history: self.process_execution_history.clone(),
            runtime_state: self.runtime_state.clone(),
            tick: self.tick,
        }
    }

    pub fn restore(snapshot: SimulationSnapshot<P>) -> Result<Self, SimulationError> {
        if snapshot.schema_version != SIMULATION_SNAPSHOT_SCHEMA_VERSION {
            return Err(SimulationError::InvalidSnapshot(format!(
                "schema {} is not supported (expected {})",
                snapshot.schema_version, SIMULATION_SNAPSHOT_SCHEMA_VERSION
            )));
        }
        if !snapshot
            .run_configuration
            .matches_environment(&snapshot.environment_configuration)
        {
            return Err(SimulationError::InvalidSnapshot(
                "run configuration pins do not match the retained environment configuration".into(),
            ));
        }
        if let Some(catalog) = &snapshot.profile_catalog {
            if catalog.catalog_version() != snapshot.run_configuration.catalog_version_id() {
                return Err(SimulationError::InvalidSnapshot("retained profile catalog does not match run catalog pin".into()));
            }
            let profile_version = snapshot.run_configuration.profile_version().ok_or_else(||
                SimulationError::InvalidSnapshot("retained profile catalog has no corresponding profile version pin".into())
            )?;
            if catalog.resolve_profile(snapshot.run_configuration.profile_id(), profile_version).is_none() {
                return Err(SimulationError::InvalidSnapshot("retained profile catalog does not resolve the pinned profile ID/version".into()));
            }
        }
        if let Some(catalog) = &snapshot.material_catalog {
            if catalog.version_id() != snapshot.run_configuration.catalog_version_id() {
                return Err(SimulationError::InvalidSnapshot("retained material catalog does not match run catalog pin".into()));
            }
        }
        if snapshot.engine_version != ENGINE_VERSION {
            return Err(SimulationError::InvalidSnapshot(format!(
                "engine version {} is not supported (expected {})",
                snapshot.engine_version, ENGINE_VERSION
            )));
        }
        Ok(Self {
            schema_version: snapshot.schema_version,
            engine_version: snapshot.engine_version,
            run_configuration: snapshot.run_configuration,
            environment_configuration: snapshot.environment_configuration,
            profile_catalog: snapshot.profile_catalog,
            material_catalog: snapshot.material_catalog,
            adaptive_resolution_policy: snapshot.adaptive_resolution_policy,
            state_resolution_policy_override: snapshot.state_resolution_policy_override,
            process_execution_history: snapshot.process_execution_history,
            runtime_state: snapshot.runtime_state,
            tick: snapshot.tick,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SimulationSnapshot<P> {
    schema_version: u32,
    engine_version: String,
    run_configuration: RunConfiguration,
    environment_configuration: EnvironmentConfiguration<P>,
    profile_catalog: Option<ProfileCatalog>,
    material_catalog: Option<MaterialCatalog>,
    adaptive_resolution_policy: Option<AdaptiveResolutionPolicy>,
    state_resolution_policy_override: Option<AdaptiveResolutionPolicyOverride>,
    process_execution_history: Vec<execution::ProcessExecution>,
    runtime_state: VersionedState<SimulationRuntimeState>,
    tick: u64,
}

impl<P> SimulationSnapshot<P> {
    /// Engine version that produced this immutable snapshot.
    pub fn engine_version(&self) -> &str {
        &self.engine_version
    }

    /// Read-only committed transaction history retained by the authoritative
    /// versioned runtime state. No detached history is constructed.
    pub fn committed_transactions(&self) -> &[Transaction] {
        self.runtime_state.transactions().transactions()
    }

    pub const fn schema_version(&self) -> u32 {
        self.schema_version
    }

    pub fn run_configuration(&self) -> &RunConfiguration {
        &self.run_configuration
    }

    pub fn environment_configuration(&self) -> &EnvironmentConfiguration<P> {
        &self.environment_configuration
    }

    pub fn profile_catalog(&self) -> Option<&ProfileCatalog> { self.profile_catalog.as_ref() }

    pub fn material_catalog(&self) -> Option<&MaterialCatalog> { self.material_catalog.as_ref() }

    pub const fn adaptive_resolution_policy(&self) -> Option<AdaptiveResolutionPolicy> {
        self.adaptive_resolution_policy
    }
    pub const fn state_resolution_policy_override(&self) -> Option<AdaptiveResolutionPolicyOverride> {
        self.state_resolution_policy_override
    }

    pub fn world(&self) -> &World {
        self.runtime_state.value().world()
    }

    pub fn runtime_state(&self) -> &SimulationRuntimeState {
        self.runtime_state.value()
    }

    pub fn state_revision(&self) -> &SnapshotId {
        self.runtime_state.revision()
    }

    pub const fn tick(&self) -> u64 {
        self.tick
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        configuration::{
            ConfigurationParameter, EnvironmentConfiguration, EnvironmentConfigurationMetadata,
            ParameterProvenance, ParameterStatus, PatchConditionField, PatchConditionMetadata,
            PatchPhaseVolumeField, PatchPhaseVolumeMetadata,
        },
        environment::{
            BoundaryCondition, EnvironmentalConditions, Patch, PatchCoordinate, World,
            WorldGeometry, WorldOrigin,
        },
        identity::{
            CatalogVersionId, ConfigurationId, ConfigurationVersionId, ModelVersionId, ParameterId,
            PatchId, ProfileId, SchemaVersion, WorldId,
        },
        quantity::{LengthMetre, PhValue, PressurePascal, TemperatureKelvin},
    };

    fn environment_configuration(
        schema_version: u32,
    ) -> EnvironmentConfiguration<Vec<ConfigurationParameter<()>>> {
        let geometry = WorldGeometry::new(
            LengthMetre::new(0.5e-6).unwrap(),
            LengthMetre::new(5.0e-6).unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
        )
        .unwrap();
        let patch = Patch::new(
            PatchId::new("patch-0-0").unwrap(),
            PatchCoordinate::new(0, 0),
            Vec::new(),
            EnvironmentalConditions::new(
                TemperatureKelvin::new(293.15).unwrap(),
                PhValue::new(7.2).unwrap(),
                Some(PressurePascal::new(101_325.0).unwrap()),
            ),
        )
        .unwrap();
        let world = World::new(
            WorldId::new("world-1").unwrap(),
            geometry,
            BoundaryCondition::Closed,
            vec![patch],
        )
        .unwrap();
        let profile_id = ProfileId::new("profile:test").unwrap();
        let condition_metadata = [
            (PatchConditionField::Temperature, "K"),
            (PatchConditionField::Ph, "1"),
            (PatchConditionField::Pressure, "Pa"),
        ]
        .into_iter()
        .map(|(field, unit)| {
            PatchConditionMetadata::new(
                PatchId::new("patch-0-0").unwrap(),
                field,
                ParameterStatus::Provisional,
                ParameterProvenance::new(
                    unit,
                    "unit test",
                    "test-only environmental condition value",
                    profile_id.clone(),
                )
                .unwrap(),
                true,
            )
            .unwrap()
        })
        .collect();
        EnvironmentConfiguration::new(
            EnvironmentConfigurationMetadata::new(
                ConfigurationId::new("environment:test").unwrap(),
                ConfigurationVersionId::new("environment:test:v1").unwrap(),
                ModelVersionId::new("model:v1").unwrap(),
                CatalogVersionId::new("catalog:v1").unwrap(),
                SchemaVersion::new(schema_version),
                profile_id.clone(),
            )
            .unwrap(),
            vec![ConfigurationParameter::new(
                ParameterId::new("parameter:test-profile-marker").unwrap(),
                ParameterStatus::Approved,
                Some(()),
                ParameterProvenance::new(
                    "1",
                    "unit test",
                    "explicit marker proving the test profile is non-empty",
                    ProfileId::new("profile:test").unwrap(),
                )
                .unwrap(),
                true,
            )
            .unwrap()],
            world,
        )
        .with_patch_condition_metadata(condition_metadata)
        .with_patch_phase_volume_metadata(
            [
                PatchPhaseVolumeField::Aqueous,
                PatchPhaseVolumeField::MineralSolid,
                PatchPhaseVolumeField::OrganicParticles,
                PatchPhaseVolumeField::OtherOccupied,
                PatchPhaseVolumeField::UnoccupiedNonLiquid,
            ]
            .into_iter()
            .map(|field| {
                PatchPhaseVolumeMetadata::new(
                    PatchId::new("patch-0-0").unwrap(),
                    field,
                    ParameterStatus::Unresolved,
                    ParameterProvenance::new(
                        "m^3",
                        "unit test",
                        "phase-volume ledger intentionally absent",
                        profile_id.clone(),
                    )
                    .unwrap(),
                    false,
                )
                .unwrap()
            })
            .collect(),
        )
    }

    fn simulation_config(
        seed: u64,
        run_id: &str,
    ) -> SimulationConfig<Vec<ConfigurationParameter<()>>> {
        SimulationConfig::new(
            RunId::new(run_id).unwrap(),
            seed,
            &environment_configuration(ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION),
        )
        .unwrap()
    }

    #[test]
    fn simulation_state_commits_partition_through_run_pinned_profile_catalog() {
        use crate::{
            aggregate_effect::AggregatePartitionDefinition,
            identity::{OperationExecutionId, OperationRequestId, RunId, SnapshotId, TransactionId, TransformationDefinitionId},
            material::CompositionCharacterization,
            operation_execution::OperationExecution,
            organism::{InternalResourceType, ResourcePoolContents},
            profile::{ProfileCatalog, ProfileDefinition},
            request::{OperationRequest, OperationRequestOrigin},
            resolution::{BoundedComposition, BoundedConstituentFraction, BoundedMassFraction, CompositionEvidence},
            transaction::{CommitScopeDomain, CommitScopeReference, StateChangeDomain, StateChangeReference, Transaction, VersionedState},
        };

        let profile_id = ProfileId::new("profile:test").unwrap();
        let definition_id = TransformationDefinitionId::new("transform:aggregate-partition").unwrap();
        let definition = AggregatePartitionDefinition::new(
            definition_id.clone(), "v1", profile_id.clone(),
        ).unwrap();
        let profile = ProfileDefinition::new(profile_id.clone(), 1, vec![])
            .unwrap()
            .with_aggregate_partition_definitions(vec![definition])
            .unwrap();
        let catalog_version = CatalogVersionId::new("catalog:v1").unwrap();
        let profile_catalog = ProfileCatalog::new(catalog_version.clone(), vec![profile]).unwrap();
        let unpinned_environment = environment_configuration(ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION);
        let pinned_metadata = unpinned_environment.metadata().clone()
            .with_profile_version(1).unwrap();
        let environment = EnvironmentConfiguration::new(
            pinned_metadata,
            unpinned_environment.parameters().clone(),
            unpinned_environment.initial_world().clone(),
        )
        .with_patch_condition_metadata(unpinned_environment.patch_condition_metadata().to_vec())
        .with_patch_phase_volume_metadata(unpinned_environment.patch_phase_volume_metadata().to_vec())
        .with_patch_material_inventory_metadata(unpinned_environment.patch_material_inventory_metadata().to_vec());
        let config = SimulationConfig::new(
            RunId::new("partition-coordinator-test").unwrap(), 17, &environment,
        ).unwrap().with_profile_catalog(profile_catalog).unwrap();
        let mut state = SimulationState::initialize(config);

        let (adaptive, material_catalog, a, b) =
            crate::runtime::tests::adaptive_pool_fixture(CompositionCharacterization::Partial);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Partial,
            vec![
                BoundedConstituentFraction::new(a, 1, BoundedMassFraction::new(0.20, 0.30).unwrap()).unwrap(),
                BoundedConstituentFraction::new(b, 1, BoundedMassFraction::new(0.40, 0.50).unwrap()).unwrap(),
            ],
        ).unwrap();
        let evidence = CompositionEvidence::new(
            "fixture:simulation-state-partition",
            "run-pinned profile catalog coordinator test",
        ).unwrap();
        let organism_id = crate::identity::OrganismId::new("organism:1").unwrap();
        let mut runtime = state.runtime_state.value().clone();
        runtime.register_organism(
            crate::runtime::tests::organism(ResourcePoolContents::Adaptive(adaptive)),
        ).unwrap();
        runtime.stage_bounded_resource_pool_refinement(
            &organism_id, InternalResourceType::UsableCarbohydrates,
            crate::runtime::tests::adaptive_policy(), &composition, evidence, &material_catalog,
        ).unwrap();
        let basis = state.state_revision().clone();
        state.runtime_state = VersionedState::new(basis.clone(), runtime);
        let resulting = SnapshotId::new("simulation:partition-coordinator-test:snapshot:1").unwrap();
        let (candidate, first, second) = state.runtime_state.stage_bounded_resource_pool_partition_candidate(
            &basis, &organism_id,
            InternalResourceType::UsableCarbohydrates,
            InternalResourceType::AminoAcidBuildingBlocks,
            InternalResourceType::FunctionalProteins,
            "partition:simulation-state-01", 0.3,
        ).unwrap();
        let lineage = first.partition_lineage().unwrap();
        let record = crate::transaction::AggregatePartitionRecord::new(
            "partition:simulation-state-01", definition_id.as_str(), "v1", profile_id.as_str(),
            "organism:1/R6", "organism:1/R2", "organism:1/R3",
            lineage.source_total(), first.source_total(), second.source_total(),
            lineage.source_unresolved_remainder(), first.unresolved_remainder(),
            second.unresolved_remainder(), lineage.first_fraction(), lineage.second_fraction(),
        ).unwrap();
        let request = OperationRequest::new(
            OperationRequestId::new("request:simulation-state-partition").unwrap(),
            definition_id, "v1",
            OperationRequestOrigin::External { context: "SimulationState profile-pinned partition test".to_owned() },
            vec!["organism:1/R6".to_owned()],
            vec!["organism:1/R2".to_owned(), "organism:1/R3".to_owned()],
        ).unwrap();
        let mut request = request;
        let mut execution = OperationExecution::new(
            OperationExecutionId::new("execution:simulation-state-partition").unwrap(),
            request.id().clone(), None, basis.as_str(),
        ).unwrap();
        let partition_id = "partition:simulation-state-01";
        let transaction = Transaction::new(
            TransactionId::new("transaction:simulation-state-partition").unwrap(),
            &request, &execution,
            vec![CommitScopeReference::new(CommitScopeDomain::Organism, organism_id.as_str()).unwrap()],
            basis.as_str(),
            vec![
                StateChangeReference::new(StateChangeDomain::OwnershipAllocation, format!("partition:{partition_id}:source-debit")).unwrap(),
                StateChangeReference::new(StateChangeDomain::OwnershipAllocation, format!("partition:{partition_id}:first-credit")).unwrap(),
                StateChangeReference::new(StateChangeDomain::OwnershipAllocation, format!("partition:{partition_id}:second-credit")).unwrap(),
            ],
            vec![format!("conservation:aggregate-partition:{partition_id}")],
            resulting.as_str(), "evidence:simulation-state-partition", "order:simulation-state-partition",
        ).unwrap().with_aggregate_partition(record);

        state.commit_bounded_resource_pool_partition(
            &basis, resulting.clone(), candidate, &organism_id,
            InternalResourceType::UsableCarbohydrates,
            InternalResourceType::AminoAcidBuildingBlocks,
            InternalResourceType::FunctionalProteins,
            &mut request, &mut execution, transaction,
        ).unwrap();
        assert_eq!(state.state_revision(), &resulting);
        assert_eq!(state.transactions().transactions().len(), 1);
        assert_eq!(request.outcome_history().len(), 1);
        assert_eq!(execution.events().len(), 1);
        assert!(matches!(
            state.runtime_state().organisms()[0].materials().resources()
                .pool(InternalResourceType::UsableCarbohydrates).contents(),
            ResourcePoolContents::ExplicitlyAbsent
        ));
        assert!(matches!(
            state.runtime_state().organisms()[0].materials().resources()
                .pool(InternalResourceType::AminoAcidBuildingBlocks).contents(),
            ResourcePoolContents::Bounded(_)
        ));
        assert!(matches!(
            state.runtime_state().organisms()[0].materials().resources()
                .pool(InternalResourceType::FunctionalProteins).contents(),
            ResourcePoolContents::Bounded(_)
        ));
    }

    #[test]
    fn new_run_starts_at_zero_and_advances() {
        let mut state = SimulationState::initialize(simulation_config(42, "test-run"));
        assert_eq!(state.tick(), 0);
        state.step().unwrap();
        assert_eq!(state.tick(), 1);
        assert_eq!(state.run_configuration().seed(), 42);
        assert_eq!(state.run_configuration().run_id().as_str(), "test-run");
        assert_eq!(state.world().patches().len(), 1);
        assert!(state.runtime_state().organisms().is_empty());
        assert_eq!(state.state_revision().as_str(), "simulation:test-run:snapshot:0");
        assert!(state.transactions().transactions().is_empty());
    }

    #[test]
    fn snapshot_round_trip_preserves_run_pins_world_and_clock() {
        let mut state = SimulationState::initialize(simulation_config(7, "round-trip"));
        state.step().unwrap();
        state.step().unwrap();
        let restored = SimulationState::restore(state.snapshot()).unwrap();
        assert_eq!(restored, state);
        assert_eq!(restored.runtime_state().organisms().len(), state.runtime_state().organisms().len());
        assert_eq!(restored.state_revision(), state.state_revision());
        assert_eq!(
            restored
                .run_configuration()
                .configuration_version_id()
                .as_str(),
            "environment:test:v1"
        );
    }

    #[test]
    fn snapshot_retains_the_exact_environment_configuration_and_profile() {
        let state = SimulationState::initialize(simulation_config(9, "configuration-retention"));
        let snapshot = state.snapshot();
        let environment = snapshot.environment_configuration();
        assert_eq!(environment.id().as_str(), "environment:test");
        assert_eq!(environment.profile_id().as_str(), "profile:test");
        assert_eq!(
            environment.parameters()[0].id().as_str(),
            "parameter:test-profile-marker"
        );
        assert_eq!(
            environment.parameters()[0]
                .provenance()
                .profile_scope()
                .as_str(),
            "profile:test"
        );
        assert_eq!(
            snapshot.run_configuration().profile_id().as_str(),
            environment.profile_id().as_str()
        );
    }

    #[test]
    fn rejects_unknown_snapshot_schema() {
        let mut snapshot = SimulationState::initialize(simulation_config(1, "test")).snapshot();
        snapshot.schema_version = SIMULATION_SNAPSHOT_SCHEMA_VERSION + 1;
        assert!(SimulationState::restore(snapshot).is_err());
    }

    #[test]
    fn rejects_snapshot_when_run_environment_schema_pin_mismatches_retained_environment() {
        let mut snapshot = SimulationState::initialize(simulation_config(1, "test")).snapshot();
        snapshot.run_configuration = RunConfiguration::new(
            RunId::new("test").unwrap(),
            1,
            &environment_configuration(ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION + 1),
        )
        .unwrap();
        // The snapshot schema remains supported; rejection is specifically the
        // mismatched environment-schema pin retained by RunConfiguration.
        assert_eq!(snapshot.schema_version, SIMULATION_SNAPSHOT_SCHEMA_VERSION);
        assert!(SimulationState::restore(snapshot).is_err());
    }

    #[test]
    fn rejects_snapshot_when_retained_configuration_does_not_match_run_pins() {
        let mut snapshot =
            SimulationState::initialize(simulation_config(1, "pin-mismatch")).snapshot();
        let environment = snapshot.environment_configuration.clone();
        snapshot.environment_configuration = EnvironmentConfiguration::new(
            EnvironmentConfigurationMetadata::new(
                ConfigurationId::new("environment:other").unwrap(),
                ConfigurationVersionId::new("environment:other:v1").unwrap(),
                environment.model_version_id().clone(),
                environment.catalog_version_id().clone(),
                environment.schema_version(),
                environment.profile_id().clone(),
            )
            .unwrap(),
            environment.parameters().clone(),
            environment.initial_world().clone(),
        )
        .with_patch_condition_metadata(environment.patch_condition_metadata().to_vec())
        .with_patch_phase_volume_metadata(environment.patch_phase_volume_metadata().to_vec());
        assert!(matches!(
            SimulationState::restore(snapshot),
            Err(SimulationError::InvalidSnapshot(_))
        ));
    }

    #[test]
    fn rejects_snapshot_from_another_engine_version() {
        let mut snapshot = SimulationState::initialize(simulation_config(1, "test")).snapshot();
        snapshot.engine_version = "future-engine".into();
        assert!(SimulationState::restore(snapshot).is_err());
    }

    #[test]
    fn rejects_unsupported_environment_configuration_schema() {
        assert_eq!(
            SimulationConfig::new(
                RunId::new("unsupported").unwrap(),
                1,
                &environment_configuration(ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION + 1),
            )
            .unwrap_err(),
            SimulationError::UnsupportedConfigurationSchema {
                actual: ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION + 1,
                expected: ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION,
            }
        );
    }

    #[test]
    fn rejects_tick_overflow_without_mutating_state() {
        let mut state = SimulationState::initialize(simulation_config(1, "overflow"));
        state.tick = u64::MAX;
        let before = state.clone();
        assert_eq!(state.step(), Err(SimulationError::TickOverflow));
        assert_eq!(state, before);
    }

    #[test]
    fn aggregate_chemical_effect_commit_is_end_to_end_stale_safe_and_failure_atomic() {
        use crate::{
            aggregate_chemistry::{
                AggregateChemicalEffectProposal, AggregateChemicalInput, AggregateChemicalOutput,
                AggregateEnergyEffect, AggregateInputDisposition, AggregateOutputDisposition,
            },
            aggregate_feasible_set::{
                verify_aggregate_feasible_set, tests as aggregate_fixtures,
                AggregateChemicalYield, AggregateConstituentTransformation,
            },
            environment::{
                BoundaryCondition, EnvironmentalConditions, Patch, PatchPhaseVolumes, World,
                WorldGeometry, WorldOrigin,
            },
            identity::{
                OperationExecutionId, OperationRequestId, SnapshotId, TransactionId,
                TransformationDefinitionId, MaterialDefinitionId, PatchId, WorldId,
            },
            material::{CompositionCharacterization, MaterialInventoryEntry},
            operation_execution::OperationExecution,
            organism::{InternalResourceType, ResourcePoolContents},
            profile::{ProfileCatalog, ProfileDefinition},
            request::{OperationRequest, OperationRequestOrigin, OperationRequestOutcome},
            resolution::{BoundedComposition, BoundedConstituentFraction, BoundedMassFraction, CompositionEvidence, MixedResolutionPool},
            runtime::{AggregateChemicalEffectStageError, SimulationRuntimeState},
            transaction::{
                AggregateChemicalEffectRecord, CommitScopeDomain, CommitScopeReference,
                StateChangeDomain, StateChangeReference, Transaction, VersionedState,
            },
            transformation::TransformationAccountingLocation,
            quantity::{EnergyJoule, LengthMetre, MassKg, MaterialQuantity, PhValue, PressurePascal, TemperatureKelvin, VolumeCubicMetre},
        };

        let profile_id = ProfileId::new("profile:test").unwrap();
        let catalog = aggregate_fixtures::catalog(vec![
            aggregate_fixtures::material_definition("source-a", "element-e"),
            aggregate_fixtures::material_definition("source-b", "element-e"),
            aggregate_fixtures::material_definition("product-a", "element-e"),
            aggregate_fixtures::material_definition("coproduct-a", "element-e"),
            aggregate_fixtures::material_definition("product-b", "element-e"),
            aggregate_fixtures::material_definition("coproduct-b", "element-e"),
            aggregate_fixtures::material_definition("cofactor", "element-e"),
            aggregate_fixtures::material_definition("background-r6", "element-e"),
        ]);
        let profile_definition = crate::aggregate_chemistry::AggregateChemicalEffectDefinition::new(
            TransformationDefinitionId::new("test.aggregate-conversion").unwrap(),
            1,
            profile_id.clone(),
            crate::aggregate_chemistry::AggregateChemicalOperationKind::ChemicalConversion,
        ).unwrap();
        let profile_catalog = ProfileCatalog::new(
            CatalogVersionId::new("catalog:v1").unwrap(),
            vec![ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
                .with_aggregate_chemical_effect_definitions(vec![profile_definition]).unwrap()],
        ).unwrap();

        let base_environment = environment_configuration(ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION);
        let pinned_metadata = base_environment.metadata().clone().with_profile_version(1).unwrap();
        let environment = EnvironmentConfiguration::new(
            pinned_metadata,
            base_environment.parameters().clone(),
            base_environment.initial_world().clone(),
        )
        .with_patch_condition_metadata(base_environment.patch_condition_metadata().to_vec())
        .with_patch_phase_volume_metadata(base_environment.patch_phase_volume_metadata().to_vec())
        .with_patch_material_inventory_metadata(base_environment.patch_material_inventory_metadata().to_vec());
        let config = SimulationConfig::new(
            RunId::new("aggregate-chemical-commit-test").unwrap(),
            41,
            &environment,
        ).unwrap()
            .with_profile_catalog(profile_catalog.clone()).unwrap()
            .with_material_catalog(catalog.clone()).unwrap();
        let mut state = SimulationState::initialize(config);
        let basis = state.state_revision().clone();

        let patch = Patch::new(
            PatchId::new("patch:0").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![
                MaterialInventoryEntry::new(
                    MaterialDefinitionId::new("source-a").unwrap(),
                    1,
                    MaterialQuantity::Mass(MassKg::new(0.4).unwrap()),
                ).unwrap(),
            ],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(293.15).unwrap(),
                PhValue::new(7.2).unwrap(),
                Some(PressurePascal::new(101_325.0).unwrap()),
            ),
        ).unwrap().with_phase_volumes(PatchPhaseVolumes::new(
            VolumeCubicMetre::new(1.0e-30).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            None,
        ).unwrap());
        let patch_b = Patch::new(
            PatchId::new("patch:1").unwrap(),
            PatchCoordinate::new(0, 1),
            vec![MaterialInventoryEntry::new(
                MaterialDefinitionId::new("source-b").unwrap(),
                1,
                MaterialQuantity::Mass(MassKg::new(0.6).unwrap()),
            ).unwrap()],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(293.15).unwrap(),
                PhValue::new(7.2).unwrap(),
                Some(PressurePascal::new(101_325.0).unwrap()),
            ),
        ).unwrap();
        let world = World::new(
            WorldId::new("world:aggregate-chemical-commit-test").unwrap(),
            WorldGeometry::new(
                LengthMetre::new(0.5e-6).unwrap(),
                LengthMetre::new(5.0e-6).unwrap(),
                WorldOrigin::new(0.0, 0.0).unwrap(),
            ).unwrap(),
            BoundaryCondition::Closed,
            vec![patch, patch_b],
        ).unwrap();
        let r6_evidence = CompositionEvidence::new(
            "fixture:r6-mixed-output",
            "pre-existing identified R6 material with unresolved remainder",
        ).unwrap();
        let r7_evidence = CompositionEvidence::new(
            "fixture:r7-mixed-output",
            "pre-existing identified R7 material with unresolved remainder",
        ).unwrap();
        let r6_mixed = MixedResolutionPool::new(
            vec![MaterialInventoryEntry::new(
                MaterialDefinitionId::new("background-r6").unwrap(),
                1,
                MaterialQuantity::Mass(MassKg::new(0.2).unwrap()),
            ).unwrap()],
            MassKg::new(0.5).unwrap(),
            r6_evidence,
        ).unwrap();
        let r7_mixed = MixedResolutionPool::new(
            vec![MaterialInventoryEntry::new(
                MaterialDefinitionId::new("background-r7").unwrap(),
                1,
                MaterialQuantity::Mass(MassKg::new(0.3).unwrap()),
            ).unwrap()],
            MassKg::new(0.7).unwrap(),
            r7_evidence,
        ).unwrap();
        let base_organism = crate::runtime::tests::organism(ResourcePoolContents::Mixed(r6_mixed));
        let resources = base_organism.materials().resources()
            .with_pool_contents(InternalResourceType::StoredCarbohydrates, ResourcePoolContents::Mixed(r7_mixed))
            .unwrap();
        let materials = base_organism.materials().with_resources(resources).unwrap();
        let organism = base_organism.with_materials(materials).unwrap();
        let mut runtime = SimulationRuntimeState::new(world);
        runtime.register_organism(organism).unwrap();
        state.runtime_state = VersionedState::new(basis.clone(), runtime);

        let composition = BoundedComposition::new(
            CompositionCharacterization::Complete,
            vec![
                BoundedConstituentFraction::new(
                    MaterialDefinitionId::new("source-a").unwrap(),
                    1,
                    BoundedMassFraction::new(0.4, 0.4).unwrap(),
                ).unwrap(),
                BoundedConstituentFraction::new(
                    MaterialDefinitionId::new("source-b").unwrap(),
                    1,
                    BoundedMassFraction::new(0.6, 0.6).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        let pool = aggregate_fixtures::aggregate_pool_with_source(
            composition, &catalog, 1.0, basis.as_str(),
        );
        let rule_a = AggregateConstituentTransformation::new(
            aggregate_fixtures::reference("source-a"),
            vec![
                AggregateChemicalYield::new(
                    aggregate_fixtures::reference("product-a"),
                    0.4,
                    AggregateOutputDisposition::Product,
                ).unwrap(),
                AggregateChemicalYield::new(
                    aggregate_fixtures::reference("coproduct-a"),
                    0.6,
                    AggregateOutputDisposition::Coproduct,
                ).unwrap(),
            ],
        ).unwrap();
        let rule_b = AggregateConstituentTransformation::new(
            aggregate_fixtures::reference("source-b"),
            vec![
                AggregateChemicalYield::new(
                    aggregate_fixtures::reference("product-b"),
                    0.5,
                    AggregateOutputDisposition::Product,
                ).unwrap(),
                AggregateChemicalYield::new(
                    aggregate_fixtures::reference("coproduct-b"),
                    0.5,
                    AggregateOutputDisposition::Coproduct,
                ).unwrap(),
            ],
        ).unwrap();
        let proof = verify_aggregate_feasible_set(&pool, &catalog, &[rule_a, rule_b]).unwrap();
        let proposal = aggregate_fixtures::proposal_from_proof(
            &proof,
            false,
            true,
            "patch:0",
            TransformationAccountingLocation::EnvironmentalMaterial,
            "organism:1/R6",
            TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
        );
        let mut inputs = proposal.inputs().to_vec();
        let second_input = inputs.get(1).expect("proof should expose second input constituent");
        inputs[1] = AggregateChemicalInput::new(
            second_input.port_id(),
            "patch:1",
            second_input.material().clone(),
            second_input.quantity(),
            AggregateInputDisposition::Consumed,
        ).unwrap().with_accounting_location(TransformationAccountingLocation::EnvironmentalMaterial);
        let mut outputs = proposal.outputs().to_vec();
        for output_index in [1usize, 3usize] {
            let sibling = outputs.get(output_index).expect("proof should expose each coproduct output");
            outputs[output_index] = AggregateChemicalOutput::new(
                sibling.port_id(),
                "organism:1/R7",
                sibling.material().clone(),
                sibling.quantity(),
                sibling.disposition(),
            ).unwrap().with_accounting_location(
                TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::StoredCarbohydrates),
            );
        }
        let proposal = AggregateChemicalEffectProposal::new(
            proposal.definition().clone(),
            inputs,
            outputs,
            proposal.energy().clone(),
            proposal.cofactors().to_vec(),
            vec![crate::transformation::TransformationPhaseVolumeEffect::supported(
                "patch:0",
                crate::transformation::TransformationPhaseVolumeCategory::Aqueous,
                crate::transformation::TransformationPhaseVolumeDirection::Increase,
                VolumeCubicMetre::new(1.0e-31).unwrap(),
                "state:aggregate-phase-volume",
                "m^3",
                "evidence:aggregate-phase-volume",
            ).unwrap()],
            proposal.feasible_set_evidence().clone(),
        ).unwrap()
            .with_atp_effect(crate::aggregate_chemistry::AggregateAtpEffect::new(
                "organism:1/atp",
                AmountOfSubstanceMol::new(0.0).unwrap(),
                AmountOfSubstanceMol::new(0.25).unwrap(),
                "state:aggregate-atp-credit",
                "evidence:aggregate-atp-credit",
            ).unwrap())
            .with_cofactor_effect(crate::aggregate_chemistry::AggregateCofactorEffect::new(
                "organism:1/cytosol",
                aggregate_fixtures::reference("cofactor"),
                crate::quantity::MaterialQuantityInterval::new(
                    MaterialQuantity::Mass(MassKg::new(0.05).unwrap()),
                    MaterialQuantity::Mass(MassKg::new(0.05).unwrap()),
                ).unwrap(),
                crate::aggregate_chemistry::AggregateCofactorDirection::Produced,
                "evidence:aggregate-cofactor-credit",
            ).unwrap()
                .with_accounting_location(TransformationAccountingLocation::OrganismCytosolicSolutes)
                .with_state_change_reference("state:aggregate-cofactor-credit"))
            .with_cofactor_effect(crate::aggregate_chemistry::AggregateCofactorEffect::new(
                "organism:1/R6",
                aggregate_fixtures::reference("background-r6"),
                crate::quantity::MaterialQuantityInterval::new(
                    MaterialQuantity::Mass(MassKg::new(0.1).unwrap()),
                    MaterialQuantity::Mass(MassKg::new(0.1).unwrap()),
                ).unwrap(),
                crate::aggregate_chemistry::AggregateCofactorDirection::Retained,
                "evidence:aggregate-cofactor-retained",
            ).unwrap()
                .with_accounting_location(TransformationAccountingLocation::OrganismResourcePool(
                    InternalResourceType::UsableCarbohydrates,
                ))
                .with_state_change_reference("state:aggregate-cofactor-retained"));
        let effect = proposal.bind_feasible_set_proof(proof).unwrap();
        let resulting = SnapshotId::new("aggregate-chemical-commit-test:result:1").unwrap();
        let base_proposal = effect.proposal();
        let non_neutral_proposal = AggregateChemicalEffectProposal::new(
            base_proposal.definition().clone(),
            base_proposal.inputs().to_vec(),
            base_proposal.outputs().to_vec(),
            AggregateEnergyEffect::new(
                EnergyJoule::new(1.0).unwrap(),
                EnergyJoule::new(0.0).unwrap(),
                "evidence:unmodeled-energy",
            ).unwrap(),
            base_proposal.cofactors().to_vec(),
            base_proposal.phase_volume_effects().to_vec(),
            base_proposal.feasible_set_evidence().clone(),
        ).unwrap();
        let non_neutral_effect = non_neutral_proposal
            .bind_feasible_set_proof(effect.proof().clone()).unwrap();
        let mut unsupported_candidate = state.runtime_state.value().clone();
        let unsupported_before = unsupported_candidate.clone();
        assert_eq!(
            unsupported_candidate.stage_verified_aggregate_chemical_effect(
                &non_neutral_effect, &profile_catalog, 1, &catalog,
            ),
            Err(AggregateChemicalEffectStageError::UnsupportedSideEffects),
        );
        assert_eq!(unsupported_candidate, unsupported_before);


        let make_commit = |request_id: &str, execution_id: &str, transaction_id: &str| {
            let request = OperationRequest::new(
                OperationRequestId::new(request_id).unwrap(),
                TransformationDefinitionId::new("test.aggregate-conversion").unwrap(),
                "v1",
                OperationRequestOrigin::External {
                    context: "BCC164 generalized side-effect commit integration test".to_owned(),
                },
                vec!["patch:0".to_owned(), "patch:1".to_owned()],
                vec!["organism:1/R6".to_owned(), "organism:1/R7".to_owned()],
            ).unwrap();
            let execution = OperationExecution::new(
                OperationExecutionId::new(execution_id).unwrap(),
                request.id().clone(),
                None,
                basis.as_str(),
            ).unwrap();
            let record = AggregateChemicalEffectRecord::from_verified_effect(&effect, 1).unwrap();
        assert_eq!(record.inputs()[0].accounting_location(), TransformationAccountingLocation::EnvironmentalMaterial);
        assert_eq!(
            record.inputs()[0].disposition(),
            crate::transaction::AggregateChemicalPortDisposition::Input(
                crate::aggregate_chemistry::AggregateInputDisposition::Consumed,
            ),
        );
        assert_eq!(
            record.outputs()[0].accounting_location(),
            TransformationAccountingLocation::OrganismResourcePool(
                InternalResourceType::UsableCarbohydrates,
            ),
        );
        assert_eq!(
            record.outputs()[0].disposition(),
            crate::transaction::AggregateChemicalPortDisposition::Output(
                AggregateOutputDisposition::Product,
            ),
        );
            let transaction = Transaction::new(
                TransactionId::new(transaction_id).unwrap(),
                &request,
                &execution,
                vec![
                    CommitScopeReference::new(CommitScopeDomain::Environment, "patch:0").unwrap(),
                    CommitScopeReference::new(CommitScopeDomain::Environment, "patch:1").unwrap(),
                    CommitScopeReference::new(CommitScopeDomain::Organism, "organism:1").unwrap(),
                ],
                basis.as_str(),
                vec![
                    StateChangeReference::new(StateChangeDomain::MaterialInventory, "input-0").unwrap(),
                    StateChangeReference::new(StateChangeDomain::MaterialInventory, "input-1").unwrap(),
                    StateChangeReference::new(StateChangeDomain::MaterialInventory, "output-0").unwrap(),
                    StateChangeReference::new(StateChangeDomain::MaterialInventory, "output-1").unwrap(),
                    StateChangeReference::new(StateChangeDomain::MaterialInventory, "output-2").unwrap(),
                    StateChangeReference::new(StateChangeDomain::MaterialInventory, "output-3").unwrap(),
                    StateChangeReference::new(StateChangeDomain::Energy, "state:aggregate-atp-credit").unwrap(),
                    StateChangeReference::new(StateChangeDomain::MaterialInventory, "state:aggregate-cofactor-credit").unwrap(),
                    StateChangeReference::new(StateChangeDomain::CofactorAvailability, "state:aggregate-cofactor-retained").unwrap(),
                    StateChangeReference::new(StateChangeDomain::PhaseVolume, "state:aggregate-phase-volume").unwrap(),
                ],
                vec![
                    "proof:test".to_owned(),
                    effect.proof().method().to_owned(),
                ],
                resulting.as_str(),
                "evidence:bcc162-commit-integration",
                "order:bcc162-commit-integration",
            ).unwrap()
                .with_aggregate_chemical_effect(record)
                .with_phase_volume_effects(effect.proposal().phase_volume_effects());
            (request, execution, transaction)
        };

        let staging_probe = state.stage_aggregate_chemical_effect_candidate(&effect);
        assert!(staging_probe.is_ok(), "multi-owner aggregate staging failed: {staging_probe:?}");

        // A late failure in AUD-089 must leave every authoritative record untouched.
        let (mut rejected_request, mut rejected_execution, rejected_transaction) =
            make_commit("request:late-failure", "execution:late-failure", "transaction:late-failure");
        rejected_request.record_outcome(OperationRequestOutcome::Committed).unwrap();
        let before_failure = state.clone();
        let execution_before_failure = rejected_execution.clone();
        let rejected_result = state.commit_aggregate_chemical_effect(
            &effect, resulting.clone(), &mut rejected_request,
            &mut rejected_execution, rejected_transaction,
        );
        assert!(matches!(
            rejected_result,
            Err(AggregateChemicalEffectCommitError::AtomicCommit(
                AtomicCommitError::RequestOutcome(_),
            )),
        ), "unexpected multi-owner commit rejection: {rejected_result:?}");
        assert_eq!(state, before_failure);
        assert_eq!(rejected_execution, execution_before_failure);
        assert_eq!(rejected_request.outcome_history(), &[OperationRequestOutcome::Committed]);

        // A source proof from an older snapshot is rejected without publishing.
        let (mut stale_request, mut stale_execution, stale_transaction) =
            make_commit("request:stale", "execution:stale", "transaction:stale");
        let current_runtime = state.runtime_state.value().clone();
        let stale_revision = SnapshotId::new("aggregate-chemical-commit-test:stale-revision").unwrap();
        state.runtime_state = VersionedState::new(stale_revision, current_runtime);
        let before_stale = state.clone();
        assert_eq!(
            state.commit_aggregate_chemical_effect(
                &effect, resulting.clone(), &mut stale_request,
                &mut stale_execution, stale_transaction,
            ),
            Err(AggregateChemicalEffectCommitError::ExecutionContextMismatch),
        );
        assert_eq!(state, before_stale);
        assert!(stale_request.outcome_history().is_empty());
        assert!(stale_execution.events().is_empty());

        // Restore the exact proof basis and verify a complete successful publication.
        state.runtime_state = before_failure.runtime_state.clone();
        let (mut request, mut execution, transaction) =
            make_commit("request:success", "execution:success", "transaction:success");
        state.commit_aggregate_chemical_effect(
            &effect, resulting.clone(), &mut request, &mut execution, transaction,
        ).unwrap();

        assert_eq!(state.state_revision(), &resulting);
        assert_eq!(state.transactions().transactions().len(), 1);
        assert_eq!(request.outcome_history(), &[OperationRequestOutcome::Committed]);
        assert_eq!(execution.events().len(), 1);
        assert!(state.world().patches().iter().all(|patch| patch.material_inventories().is_empty()));
        assert!(
            (state.world().patches()[0].phase_volumes().unwrap().aqueous().value() - 1.1e-30).abs()
                < 1.0e-42,
        );
        let organism = &state.runtime_state().organisms()[0];
        let resources = organism.materials().resources();
        assert_eq!(
            resources.atp_reserve().amount(),
            AmountOfSubstanceMol::new(0.25).unwrap(),
        );
        let crate::organism::OrganismProductInventoryContents::Present(cofactor_entries) =
            organism.materials().cytosolic_solutes().contents() else {
            panic!("produced cofactor should be committed to the declared cytosolic owner");
        };
        assert!(cofactor_entries.iter().any(|entry|
            entry.material_id().as_str() == "cofactor"
                && entry.quantity() == MaterialQuantity::Mass(MassKg::new(0.05).unwrap())
        ));
        let ResourcePoolContents::Mixed(product_pool) = resources
            .pool(InternalResourceType::UsableCarbohydrates).contents() else {
            panic!("product output should preserve the mixed-resolution R6 pool");
        };
        let product_entries = product_pool.identified();
        assert_eq!(product_entries.len(), 3);
        assert_eq!(product_pool.unresolved_remainder(), MaterialQuantity::Mass(MassKg::new(0.5).unwrap()));
        assert!(matches!(
            product_entries.iter().find(|entry| entry.material_id().as_str() == "background-r6").unwrap().quantity(),
            MaterialQuantity::Mass(mass) if (mass.value() - 0.2).abs() < 1.0e-12
        ));
        assert!(matches!(
            product_entries.iter().find(|entry| entry.material_id().as_str() == "product-a").unwrap().quantity(),
            MaterialQuantity::Mass(mass) if (mass.value() - 0.16).abs() < 1.0e-12
        ));
        assert!(matches!(
            product_entries.iter().find(|entry| entry.material_id().as_str() == "product-b").unwrap().quantity(),
            MaterialQuantity::Mass(mass) if (mass.value() - 0.3).abs() < 1.0e-12
        ));
        let ResourcePoolContents::Mixed(coproduct_pool) = resources
            .pool(InternalResourceType::StoredCarbohydrates).contents() else {
            panic!("coproduct output should preserve the mixed-resolution R7 pool");
        };
        let coproduct_entries = coproduct_pool.identified();
        assert_eq!(coproduct_entries.len(), 3);
        assert_eq!(coproduct_pool.unresolved_remainder(), MaterialQuantity::Mass(MassKg::new(0.7).unwrap()));
        assert!(coproduct_entries.iter().any(|entry| entry.material_id().as_str() == "background-r7"));
        assert!(matches!(
            coproduct_entries.iter().find(|entry| entry.material_id().as_str() == "coproduct-a").unwrap().quantity(),
            MaterialQuantity::Mass(mass) if (mass.value() - 0.24).abs() < 1.0e-12
        ));
        assert!(matches!(
            coproduct_entries.iter().find(|entry| entry.material_id().as_str() == "coproduct-b").unwrap().quantity(),
            MaterialQuantity::Mass(mass) if (mass.value() - 0.3).abs() < 1.0e-12
        ));

        // The runtime retains one shared ledger for both owner pools. A
        // partial withdrawal changes the exact pool balance and ledger
        // together; an overdraw leaves the candidate untouched.
        let mut inventory_candidate = state.runtime_state().clone();
        assert_eq!(inventory_candidate.correlated_output_group_count(), 1);

        // The legacy R6 conversion primitive must not debit a registered
        // correlated output without updating its shared output ledger.
        assert!(matches!(
            inventory_candidate.stage_r6_to_product_inventory_conversion(
                &OrganismId::new("organism:1").unwrap(),
                &MaterialDefinitionId::new("product-a").unwrap(),
                1,
                AmountOfSubstanceMol::new(0.1).unwrap(),
                &MaterialDefinitionId::new("downstream-product").unwrap(),
                1,
                AmountOfSubstanceMol::new(0.1).unwrap(),
                TransformationAtpEffect::neutral(),
            ),
            Err(RuntimeStateError::CorrelatedOutputRequiresLedger),
        ));
        assert!(matches!(
            inventory_candidate.stage_material_transfer_to_r6(
                PatchCoordinate::new(0, 0),
                &OrganismId::new("organism:1").unwrap(),
                &MaterialDefinitionId::new("product-a").unwrap(),
                1,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.1).unwrap()),
            ),
            Err(RuntimeStateError::CorrelatedOutputRequiresLedger),
        ));
        assert!(matches!(
            inventory_candidate.stage_mixed_resource_pool_coarsening(
                &OrganismId::new("organism:1").unwrap(),
                InternalResourceType::UsableCarbohydrates,
                crate::runtime::tests::adaptive_policy(),
            ),
            Err(RuntimeStateError::CorrelatedOutputRequiresLedger),
        ));
        assert!((inventory_candidate.correlated_output_remaining_mass_kg(0, 0).unwrap() - 0.16).abs() < 1.0e-12);
        assert!((inventory_candidate.correlated_output_remaining_mass_kg(0, 1).unwrap() - 0.24).abs() < 1.0e-12);
        assert!((inventory_candidate.correlated_output_remaining_mass_kg(0, 2).unwrap() - 0.3).abs() < 1.0e-12);
        assert!((inventory_candidate.correlated_output_remaining_mass_kg(0, 3).unwrap() - 0.3).abs() < 1.0e-12);
        inventory_candidate.stage_correlated_output_withdrawal(0, 0, 0.1).unwrap();
        assert!(
            (inventory_candidate.correlated_output_remaining_mass_kg(0, 0).unwrap() - 0.06).abs()
                < 1.0e-12,
        );
        let withdrawn_resources = inventory_candidate.organisms()[0].materials().resources();
        let ResourcePoolContents::Mixed(withdrawn_product_pool) = withdrawn_resources
            .pool(InternalResourceType::UsableCarbohydrates).contents() else {
            panic!("partial withdrawal should preserve the mixed-resolution R6 pool");
        };
        let withdrawn_product_entries = withdrawn_product_pool.identified();
        assert_eq!(withdrawn_product_entries.len(), 3);
        assert_eq!(withdrawn_product_pool.unresolved_remainder(), MaterialQuantity::Mass(MassKg::new(0.5).unwrap()));
        let withdrawn_first = withdrawn_product_entries.iter()
            .find(|entry| entry.material_id().as_str() == "product-a").unwrap();
        let MaterialQuantity::Mass(withdrawn_mass) = withdrawn_first.quantity() else {
            panic!("correlated product withdrawal must remain mass-basis");
        };
        assert!((withdrawn_mass.value() - 0.06).abs() < 1.0e-12);
        let before_overdraw = inventory_candidate.clone();
        assert!(inventory_candidate.stage_correlated_output_withdrawal(0, 0, 0.07).is_err());
        assert_eq!(inventory_candidate, before_overdraw);
    }

    #[test]
    fn simulation_pins_run_resolution_policy_and_applies_state_then_process_overrides() {
        use resolution::ResolutionLevel;

        let environment = environment_configuration(ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION);
        let run_policy = AdaptiveResolutionPolicy::new(
            1,
            ResolutionLevel::AggregatePool,
            ResolutionLevel::FunctionalSubpool,
            ResolutionLevel::DetailedChemicalSpecies,
            true,
            true,
        ).unwrap();
        let state_override = AdaptiveResolutionPolicyOverride::new()
            .with_maximum_level(ResolutionLevel::IdentifiedMaterial);
        let config = SimulationConfig::new(
            RunId::new("adaptive-policy-override-test").unwrap(),
            7,
            &environment,
        ).unwrap()
            .with_adaptive_resolution_policy(run_policy)
            .with_state_resolution_policy_override(state_override);
        let state = SimulationState::initialize(config);

        assert_eq!(state.adaptive_resolution_policy(), Some(run_policy));
        let restored = SimulationState::restore(state.snapshot()).unwrap();
        assert_eq!(restored.adaptive_resolution_policy(), Some(run_policy));
        assert_eq!(
            restored.resolve_adaptive_resolution_policy(None),
            Ok(state_override.apply_to(run_policy).unwrap()),
        );
        assert_eq!(
            state.resolve_adaptive_resolution_policy(None),
            Ok(state_override.apply_to(run_policy).unwrap()),
        );

        let process_override = AdaptiveResolutionPolicyOverride::new()
            .with_default_level(ResolutionLevel::FunctionalSubpool)
            .with_refinement_enabled(false);
        let process = execution::ProcessExecution::new(
            identity::ProcessExecutionId::new("adaptive-policy-process").unwrap(),
            identity::ProcessDefinitionId::new("process:adaptive-policy").unwrap(),
            "v1",
            OrganismId::new("organism:adaptive-policy").unwrap(),
        ).unwrap().with_adaptive_resolution_policy_override(process_override);
        assert_eq!(process.adaptive_resolution_policy_override(), Some(process_override));
        let effective = state.resolve_adaptive_resolution_policy_for_process(&process).unwrap();
        assert_eq!(effective.maximum_level(), ResolutionLevel::IdentifiedMaterial);
        assert_eq!(effective.default_level(), ResolutionLevel::FunctionalSubpool);
        assert!(!effective.refinement_enabled());

        let widening = AdaptiveResolutionPolicyOverride::new()
            .with_maximum_level(ResolutionLevel::DetailedChemicalSpecies);
        assert_eq!(
            state.resolve_adaptive_resolution_policy(Some(widening)),
            Err(SimulationError::InvalidAdaptiveResolutionPolicy(
                ResolutionPolicyError::OverrideWidensParent,
            )),
        );
    }

    #[test]
    fn adaptive_refinement_candidate_obeys_process_override_and_keeps_authoritative_state_unchanged() {
        use resolution::ResolutionLevel;

        let environment = environment_configuration(ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION);
        let run_policy = AdaptiveResolutionPolicy::new(
            1,
            ResolutionLevel::AggregatePool,
            ResolutionLevel::AggregatePool,
            ResolutionLevel::DetailedChemicalSpecies,
            true,
            true,
        ).unwrap();
        let state_override = AdaptiveResolutionPolicyOverride::new()
            .with_maximum_level(ResolutionLevel::IdentifiedMaterial);
        let config = SimulationConfig::new(
            RunId::new("adaptive-refinement-policy-test").unwrap(),
            10,
            &environment,
        ).unwrap()
            .with_adaptive_resolution_policy(run_policy)
            .with_state_resolution_policy_override(state_override);
        let mut state = SimulationState::initialize(config);
        let basis = state.state_revision().clone();

        let (adaptive_pool, catalog, _, _) = crate::runtime::tests::adaptive_pool_fixture(
            crate::material::CompositionCharacterization::Complete,
        );
        let mut runtime = SimulationRuntimeState::new(environment.initial_world().clone());
        runtime.register_organism(crate::runtime::tests::organism(
            crate::organism::ResourcePoolContents::Adaptive(adaptive_pool),
        )).unwrap();
        state.runtime_state = VersionedState::new(basis.clone(), runtime);
        let before = state.runtime_state.value().clone();
        let organism_id = state.runtime_state.value().organisms()[0].organism_id().clone();

        let process = execution::ProcessExecution::new(
            identity::ProcessExecutionId::new("adaptive-refinement-process").unwrap(),
            identity::ProcessDefinitionId::new("process:adaptive-refinement").unwrap(),
            "v1",
            organism_id.clone(),
        ).unwrap().with_adaptive_resolution_policy_override(
            AdaptiveResolutionPolicyOverride::new().with_refinement_enabled(false),
        );
        assert_eq!(
            state.stage_adaptive_resource_pool_refinement_candidate_for_process(
                &basis,
                &organism_id,
                InternalResourceType::UsableCarbohydrates,
                &catalog,
                &process,
            ),
            Err(AdaptiveResolutionCandidateError::Runtime(
                RuntimeStateError::AdaptiveRefinement("RefinementNotPermitted".to_owned()),
            )),
        );
        assert_eq!(state.runtime_state.value(), &before);

        let process_without_override = execution::ProcessExecution::new(
            identity::ProcessExecutionId::new("adaptive-refinement-process-enabled").unwrap(),
            identity::ProcessDefinitionId::new("process:adaptive-refinement").unwrap(),
            "v1",
            organism_id.clone(),
        ).unwrap();
        let candidate = state.stage_adaptive_resource_pool_refinement_candidate_for_process(
            &basis,
            &organism_id,
            InternalResourceType::UsableCarbohydrates,
            &catalog,
            &process_without_override,
        ).unwrap();
        assert_eq!(state.runtime_state.value(), &before);
        assert_ne!(&candidate, &before);
        assert!(matches!(
            candidate.organisms()[0].materials().resources()
                .pool(InternalResourceType::UsableCarbohydrates).contents(),
            crate::organism::ResourcePoolContents::Present(_),
        ));
    }

    #[test]
    fn adaptive_candidate_entry_point_requires_the_run_pinned_policy() {
        let environment = environment_configuration(ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION);
        let config = SimulationConfig::new(
            RunId::new("adaptive-candidate-policy-required").unwrap(),
            9,
            &environment,
        ).unwrap();
        let state = SimulationState::initialize(config);
        let process = execution::ProcessExecution::new(
            identity::ProcessExecutionId::new("adaptive-candidate-process").unwrap(),
            identity::ProcessDefinitionId::new("process:adaptive-candidate").unwrap(),
            "v1",
            OrganismId::new("organism:adaptive-candidate").unwrap(),
        ).unwrap();
        let catalog = MaterialCatalog::new(
            identity::CatalogVersionId::new("adaptive-candidate-catalog").unwrap(),
            Vec::new(),
            Vec::new(),
        ).unwrap();
        assert_eq!(
            state.stage_adaptive_resource_pool_refinement_candidate_for_process(
                state.state_revision(),
                &OrganismId::new("organism:adaptive-candidate").unwrap(),
                InternalResourceType::UsableCarbohydrates,
                &catalog,
                &process,
            ),
            Err(AdaptiveResolutionCandidateError::Policy(
                SimulationError::AdaptiveResolutionPolicyNotConfigured,
            )),
        );
    }

    #[test]
    fn simulation_requires_a_run_resolution_policy_before_resolving_overrides() {
        let environment = environment_configuration(ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION);
        let config = SimulationConfig::new(
            RunId::new("adaptive-policy-missing-test").unwrap(),
            8,
            &environment,
        ).unwrap();
        let state = SimulationState::initialize(config);
        assert_eq!(
            state.resolve_adaptive_resolution_policy(None),
            Err(SimulationError::AdaptiveResolutionPolicyNotConfigured),
        );
    }

    #[test]
    fn process_execution_history_survives_snapshot_restore_and_rejects_duplicate_ids() {
        let environment = environment_configuration(ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION);
        let config = SimulationConfig::new(
            RunId::new("process-history-snapshot-test").unwrap(),
            9,
            &environment,
        ).unwrap();
        let mut state = SimulationState::initialize(config);
        let process = execution::ProcessExecution::new(
            identity::ProcessExecutionId::new("process:history-1").unwrap(),
            identity::ProcessDefinitionId::new("process-definition:maintenance").unwrap(),
            "v1",
            identity::OrganismId::new("organism:history-test").unwrap(),
        ).unwrap();
        state.record_process_execution(process.clone()).unwrap();
        assert_eq!(
            state.record_process_execution(process.clone()),
            Err(SimulationError::DuplicateProcessExecutionId),
        );
        let restored = SimulationState::restore(state.snapshot()).unwrap();
        assert_eq!(restored.process_execution_history(), &[process]);
    }


    #[test]
    fn mechanical_damage_adapter_commits_through_run_pinned_simulation_state() {
        use crate::{
            environment::PatchMaterialPhase,
            identity::{
                EventId, MaterialDefinitionId, OperationExecutionId, OperationRequestId,
                StructureId, TransactionId, TransformationDefinitionId,
            },
            material::{MaterialCatalog, MaterialDefinition, MaterialInventoryEntry},
            mechanics::{
                assess_mechanical_failure, build_regional_mechanical_damage_proposal,
                derive_event_structure_response, derive_localized_mechanical_damage_deficit,
                BendingStressSide, TransverseBendingEvent,
            },
            organism::{
                OrganismStateAggregate,
                OrganismStructureContents, OrganismStructureState, PeptidoglycanCarrierContents,
                ResourcePoolContents, StructureComposition, StructureRegionMaterialAllocation,
                StructureState, StructureSurfaceRegionState, StructuralFunction, StructuralIntegrity,
                StructureKind,
            },
            operation_execution::OperationExecution,
            profile::{ProfileCatalog, ProfileDefinition, ProfileMechanicalDamageYield},
            quantity::{
                AmountOfSubstanceMol, BendingMomentNewtonMetre,
                BendingSectionModulusCubicMetre, MaterialQuantity, StressPascal,
            },
            request::{OperationRequest, OperationRequestOrigin, OperationRequestOutcome},
            runtime::SimulationRuntimeState,
            transaction::{
                CommitScopeDomain, CommitScopeReference, StateChangeDomain, StateChangeReference,
                Transaction, VersionedState,
            },
            transformation::{
                TransformationAccountingLocation, TransformationAccountingRule,
                TransformationAtpSpecification, TransformationDefinition,
                TransformationFunctionalCategory, TransformationInputDisposition,
                TransformationInputPort, TransformationKineticSpecification,
                TransformationOutputKind, TransformationOutputPort,
            },
        };

        let profile_id = ProfileId::new("profile:test").unwrap();
        let material_id = MaterialDefinitionId::new("material:pg-damage-fixture").unwrap();
        let material = crate::organism::MaterialDefinitionReference::new(material_id.clone(), 1).unwrap();
        let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(10.0e-18).unwrap());

        // The profile-owned operation definition pins the exact consumed wall
        // material and the matching aqueous waste output.
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("transformation:regional-mechanical-damage").unwrap(),
            1,
            profile_id.clone(),
            TransformationFunctionalCategory::TurnoverRecyclingAndRepair,
            "Remove a mechanically shed PG material quantity and account for aqueous waste.",
            vec![TransformationInputPort::new(
                "pg-damage-input",
                TransformationAccountingLocation::AssembledStructure,
                material.clone(),
                quantity.basis(),
                true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "pg-aqueous-waste",
                TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
                material.clone(),
                quantity.basis(),
                true,
                TransformationOutputKind::Waste,
            ).unwrap()],
            Vec::new(),
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::IdentityPreservingTransfer,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
            .with_transformations(vec![definition.clone()]).unwrap();
        let catalog_version = CatalogVersionId::new("catalog:v1").unwrap();
        let profile_catalog = ProfileCatalog::new(catalog_version.clone(), vec![profile]).unwrap();
        let material_catalog = MaterialCatalog::new(
            catalog_version,
            vec![MaterialDefinition::new(material_id.clone(), 1, "PG damage fixture material").unwrap()],
            Vec::new(),
        ).unwrap();

        // Pin the test environment to profile v1 and give its patch an explicit,
        // initially empty phase partition so shed material can be credited.
        let base_environment = environment_configuration(ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION);
        let base_patch = base_environment.initial_world().patches()[0].clone();
        let patch = Patch::new(
            base_patch.id().clone(),
            base_patch.coordinate(),
            Vec::new(),
            base_patch.conditions(),
        ).unwrap().with_phase_material_inventories(Vec::new()).unwrap();
        let world = base_environment.initial_world().replace_patch(patch).unwrap();
        let environment = EnvironmentConfiguration::new(
            base_environment.metadata().clone().with_profile_version(1).unwrap(),
            base_environment.parameters().clone(),
            world,
        )
        .with_patch_condition_metadata(base_environment.patch_condition_metadata().to_vec())
        .with_patch_phase_volume_metadata(base_environment.patch_phase_volume_metadata().to_vec())
        .with_patch_material_inventory_metadata(base_environment.patch_material_inventory_metadata().to_vec());
        let config = SimulationConfig::new(
            RunId::new("mechanical-damage-run-pinned-test").unwrap(),
            73,
            &environment,
        ).unwrap()
        .with_profile_catalog(profile_catalog).unwrap()
        .with_material_catalog(material_catalog).unwrap();
        let mut state = SimulationState::initialize(config);

        // Build one synthetic founder with a fully accounted PG region.
        let base = crate::runtime::tests::organism(ResourcePoolContents::ExplicitlyAbsent);
        // The PG quantity is owned by the assembled sacculus below. Do not
        // also place it in acquired-material inventory: that would create two
        // owners for one finite quantity.
        let pg_entry = MaterialInventoryEntry::new(material_id.clone(), 1, quantity).unwrap();
        let pg = StructureState::new(
            StructureId::new("structure:pg").unwrap(),
            StructureKind::PeptidoglycanSacculus,
            1,
            StructureComposition::Present(vec![pg_entry.clone()]),
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap()
        .with_surface_regions(vec![StructureSurfaceRegionState::new(
            "surface:midpoint",
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap()]).unwrap()
        .with_regional_material_allocations(vec![
            StructureRegionMaterialAllocation::new("surface:midpoint", vec![pg_entry]).unwrap(),
        ]).unwrap();
        let OrganismStructureContents::Present(mut structures) = base.structures().structures().clone() else {
            panic!("base founder structures remain resolved");
        };
        structures.push(pg);
        let structure_state = OrganismStructureState::new(
            OrganismStructureContents::Present(structures),
            PeptidoglycanCarrierContents::ExplicitlyAbsent,
            base.materials(),
        ).unwrap();
        let organism = OrganismStateAggregate::new(
            base.organism_id().clone(),
            base.spatial_state().clone(),
            base.materials().clone(),
            structure_state,
            base.machinery().clone(),
            base.information().clone(),
            base.condition().clone(),
        ).unwrap();
        let mut runtime = SimulationRuntimeState::new(environment.initial_world().clone());
        runtime.register_organism(organism).unwrap();
        let basis = state.state_revision().clone();
        state.runtime_state = VersionedState::new(basis.clone(), runtime);

        // Exercise the complete calculation-to-proposal handoff with synthetic
        // evidence only; these values are test fixtures, not M1 production data.
        let event = TransverseBendingEvent::new(
            EventId::new("event:synthetic-pg-bend").unwrap(),
            0,
            "surface:midpoint",
            BendingMomentNewtonMetre::new(2.0e-15).unwrap(),
            BendingStressSide::Tensile,
        ).unwrap();
        let response = derive_event_structure_response(
            &event,
            1.0,
            BendingSectionModulusCubicMetre::new(1.0e-21).unwrap(),
        ).unwrap();
        let strength = crate::material::MechanicalFailureStrengthProperty::new(
            material_id.clone(),
            1,
            crate::material::MechanicalFailureMode::Tensile,
            StressPascal::new(1.0e6).unwrap(),
            crate::material::FailureStrengthEvidenceClass::Estimated,
            vec!["fixture:synthetic-damage-test".to_owned()],
            "synthetic test-only PG material",
            "test fixture strength",
            vec!["not a production biological parameter".to_owned()],
            crate::material::FailureStrengthUncertainty::NotEstablished {
                rationale: "synthetic integration fixture".to_owned(),
            },
        ).unwrap();
        let assessment = assess_mechanical_failure(response, &strength).unwrap();
        let yield_property = ProfileMechanicalDamageYield::new(
            StructureKind::PeptidoglycanSacculus,
            material.clone(),
            "surface:midpoint",
            StressPascal::new(1.0e6).unwrap(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0e-18).unwrap()),
            crate::material::FailureStrengthEvidenceClass::Estimated,
            vec!["fixture:synthetic-damage-test".to_owned()],
            "synthetic test-only PG region",
            "test-only proportional yield calibration",
            vec!["not a production biological parameter".to_owned()],
        ).unwrap();
        let deficit = derive_localized_mechanical_damage_deficit(
            assessment,
            &yield_property,
            StructureKind::PeptidoglycanSacculus,
            "surface:midpoint",
            &material,
            quantity,
        ).unwrap();
        let proposal = build_regional_mechanical_damage_proposal(
            &deficit,
            &definition,
            OperationRequestId::new("request:run-pinned-mechanical-damage").unwrap(),
            basis.clone(),
            "structure:pg",
            "patch-0-0",
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap().unwrap();

        let resulting = SnapshotId::new("simulation:mechanical-damage-run-pinned-test:snapshot:1").unwrap();
        let owner_ref = "structure:pg/surface:midpoint";
        let request = OperationRequest::new(
            proposal.request_id().clone(),
            definition.id().clone(),
            definition.version_label(),
            OperationRequestOrigin::External {
                context: "run-pinned mechanical damage adapter integration test".to_owned(),
            },
            vec![owner_ref.to_owned()],
            vec!["patch-0-0".to_owned()],
        ).unwrap();
        let mut request = request;
        let mut execution = OperationExecution::new(
            OperationExecutionId::new("execution:run-pinned-mechanical-damage").unwrap(),
            request.id().clone(),
            None,
            basis.as_str(),
        ).unwrap();
        let transaction = Transaction::new(
            TransactionId::new("transaction:run-pinned-mechanical-damage").unwrap(),
            &request,
            &execution,
            vec![
                CommitScopeReference::new(CommitScopeDomain::Organism, "organism:1").unwrap(),
                CommitScopeReference::new(CommitScopeDomain::Environment, "patch-0-0").unwrap(),
            ],
            basis.as_str(),
            vec![
                StateChangeReference::new(StateChangeDomain::Structure, owner_ref).unwrap(),
                StateChangeReference::new(StateChangeDomain::MaterialInventory, owner_ref).unwrap(),
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "patch-0-0").unwrap(),
            ],
            vec!["conservation:regional-pg-material-to-aqueous-waste".to_owned()],
            resulting.as_str(),
            "evidence:synthetic-run-pinned-mechanical-damage",
            "order:synthetic-run-pinned-mechanical-damage",
        ).unwrap().with_regional_structure_effects(proposal.regional_structure_effects());

        state.commit_transformation(
            &proposal,
            resulting.clone(),
            None,
            None,
            &mut request,
            &mut execution,
            transaction,
        ).unwrap();

        assert_eq!(state.state_revision(), &resulting);
        assert_eq!(state.transactions().transactions().len(), 1);
        assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
        assert_eq!(execution.events().len(), 1);
        let OrganismStructureContents::Present(committed_structures) =
            state.runtime_state().organisms()[0].structures().structures() else {
                panic!("committed founder structure set remains resolved");
            };
        let committed_pg = committed_structures.iter()
            .find(|structure| structure.id().as_str() == "structure:pg").unwrap();
        let region = committed_pg.surface_regions().unwrap().iter()
            .find(|region| region.region_id() == "surface:midpoint").unwrap();
        assert_eq!(region.integrity(), StructuralIntegrity::Damaged);
        assert_eq!(region.function(), StructuralFunction::Impaired);
        let allocation = committed_pg.regional_material_allocations().unwrap().iter()
            .find(|allocation| allocation.region_id() == "surface:midpoint").unwrap();
        assert_eq!(allocation.materials()[0].quantity(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(8.0e-18).unwrap()));
        let waste = state.world().patches()[0].phase_material_inventories().unwrap();
        assert_eq!(waste.len(), 1);
        assert_eq!(waste[0].material_id(), &material_id);
        assert_eq!(waste[0].quantity(), deficit.bounded_deficit());
    }

}

// The bridge needs exported C symbols; it contains no unsafe blocks or pointer dereferences.
#[cfg(target_arch = "wasm32")]
#[allow(unsafe_code)]
mod web_bridge;
