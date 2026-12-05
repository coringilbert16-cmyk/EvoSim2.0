//! Founder seed envelopes and non-publishing initialization assessment.
//!
//! This module composes the available aggregate founder-state domains and
//! validates identity/spatial staging, but deliberately stops before
//! publication. Acquired-material provenance, profile-requiredness and
//! bootstrap feasibility remain unresolved; local state completeness is not
//! proof of a viable or publishable M1 founder.

use std::collections::HashSet;

use crate::{
    configuration::RunConfiguration,
    environment::{EnvironmentError, OrganismSpatialState, SpatialOccupancy, World},
    identity::{OrganismId, ProfileId, RunId},
    organism::{
        BiologicalConditionError, FunctionalMachineryError, InformationStateError,
        OrganismConditionState, OrganismInformationState, OrganismMachineryState,
        OrganismMaterialState, OrganismStructureState, StructureStateError,
    },
};

/// Required founder domains that are not yet represented by closed state
/// records in the implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FounderStateDomain {
    Structures,
    EssentialMachinery,
    HeritableInformationAndCarrier,
    BiologicalCondition,
    AcquiredMaterialCompatibilityAndProvenance,
    ProfileRequirednessAndBootstrapFeasibility,
}

/// Readiness is intentionally explicit: unresolved domains are not treated as
/// absent, empty, or zero-valued.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FounderDomainStatus {
    Resolved,
    Unresolved,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FounderSeedError {
    InvalidStructureState(StructureStateError),
    InvalidMachineryState(FunctionalMachineryError),
    InvalidInformationState(InformationStateError),
    InvalidConditionState(BiologicalConditionError),
}

impl std::fmt::Display for FounderSeedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidStructureState(error) => write!(f, "founder structure validation failed: {error}"),
            Self::InvalidMachineryState(error) => write!(f, "founder machinery validation failed: {error}"),
            Self::InvalidInformationState(error) => write!(f, "founder information validation failed: {error}"),
            Self::InvalidConditionState(error) => write!(f, "founder condition validation failed: {error}"),
        }
    }
}

impl std::error::Error for FounderSeedError {}

/// A profile/run-pinned founder candidate. This is a seed envelope, not a
/// materialized organism state root.
#[derive(Debug, Clone, PartialEq)]
pub struct FounderSeedEnvelope {
    run_id: RunId,
    profile_id: ProfileId,
    organism_id: OrganismId,
    spatial_state: OrganismSpatialState,
    materials: OrganismMaterialState,
    structures: OrganismStructureState,
    machinery: OrganismMachineryState,
    information: OrganismInformationState,
    condition: OrganismConditionState,
}

impl FounderSeedEnvelope {
    pub fn new(
        run_id: RunId,
        profile_id: ProfileId,
        organism_id: OrganismId,
        spatial_state: OrganismSpatialState,
        materials: OrganismMaterialState,
        structures: OrganismStructureState,
        machinery: OrganismMachineryState,
        information: OrganismInformationState,
        condition: OrganismConditionState,
    ) -> Result<Self, FounderSeedError> {
        let structures = OrganismStructureState::new(
            structures.structures().clone(),
            structures.pg_carrier().clone(),
            &materials,
        )
        .map_err(FounderSeedError::InvalidStructureState)?;
        let machinery = OrganismMachineryState::new(machinery.contents().clone(), &structures)
            .map_err(FounderSeedError::InvalidMachineryState)?;
        let information = OrganismInformationState::new(information.contents().clone(), &materials)
            .map_err(FounderSeedError::InvalidInformationState)?;
        let _ = &condition;
        Ok(Self {
            run_id,
            profile_id,
            organism_id,
            spatial_state,
            materials,
            structures,
            machinery,
            information,
            condition,
        })
    }

    pub fn run_id(&self) -> &RunId { &self.run_id }
    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub fn organism_id(&self) -> &OrganismId { &self.organism_id }
    pub fn spatial_state(&self) -> &OrganismSpatialState { &self.spatial_state }
    pub fn materials(&self) -> &OrganismMaterialState { &self.materials }
    pub fn structures(&self) -> &OrganismStructureState { &self.structures }
    pub fn machinery(&self) -> &OrganismMachineryState { &self.machinery }
    pub fn information(&self) -> &OrganismInformationState { &self.information }
    pub fn condition(&self) -> &OrganismConditionState { &self.condition }
}

/// Readiness result for one candidate. Unresolved state domains and profile
/// gates remain explicit blockers until their contracts are validated.
#[derive(Debug, Clone, PartialEq)]
pub struct FounderReadinessReport {
    organism_id: OrganismId,
    unresolved_domains: Vec<FounderStateDomain>,
}

impl FounderReadinessReport {
    pub fn organism_id(&self) -> &OrganismId { &self.organism_id }

    pub fn status(&self, domain: FounderStateDomain) -> FounderDomainStatus {
        if self.unresolved_domains.contains(&domain) {
            FounderDomainStatus::Unresolved
        } else {
            FounderDomainStatus::Resolved
        }
    }

    pub fn unresolved_domains(&self) -> &[FounderStateDomain] {
        &self.unresolved_domains
    }

    pub fn is_publishable(&self) -> bool {
        self.unresolved_domains.is_empty()
    }
}

/// Result of validating a complete founder batch against a cloned occupancy
/// projection. No organism or occupancy state is published by this operation.
#[derive(Debug, Clone, PartialEq)]
pub struct FounderBatchAssessment {
    reports: Vec<FounderReadinessReport>,
}

impl FounderBatchAssessment {
    pub fn reports(&self) -> &[FounderReadinessReport] { &self.reports }

    /// A batch is publishable only when every candidate has every required
    /// founder domain resolved. Profile-requiredness and acquired-material
    /// provenance remain unresolved until the selected profile is validated.
    pub fn is_publishable(&self) -> bool {
        !self.reports.is_empty() && self.reports.iter().all(FounderReadinessReport::is_publishable)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FounderAssessmentError {
    EmptyFounderBatch,
    DuplicateOrganismId,
    RunIdMismatch,
    ProfileIdMismatch,
    InvalidSpatialState(EnvironmentError),
}

impl std::fmt::Display for FounderAssessmentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyFounderBatch => f.write_str("founder batch must contain at least one candidate"),
            Self::DuplicateOrganismId => f.write_str("founder batch contains a duplicate organism ID"),
            Self::RunIdMismatch => f.write_str("founder seed run ID does not match the active run"),
            Self::ProfileIdMismatch => f.write_str("founder seed profile ID does not match the active profile"),
            Self::InvalidSpatialState(error) => write!(f, "founder spatial staging failed: {error}"),
        }
    }
}

impl std::error::Error for FounderAssessmentError {}

/// Validate identity pins and stage every candidate's explicit footprint in a
/// private clone of the existing occupancy projection. Any failure discards
/// the clone. Successful spatial staging still cannot publish founders while
/// required biological domains remain unresolved.
pub fn assess_founder_batch(
    run: &RunConfiguration,
    world: &World,
    existing_occupancy: &SpatialOccupancy,
    seeds: &[FounderSeedEnvelope],
) -> Result<FounderBatchAssessment, FounderAssessmentError> {
    if seeds.is_empty() {
        return Err(FounderAssessmentError::EmptyFounderBatch);
    }

    let mut seen = HashSet::with_capacity(seeds.len());
    let mut staged_occupancy = existing_occupancy.clone();
    let mut reports = Vec::with_capacity(seeds.len());

    for seed in seeds {
        if seed.run_id() != run.run_id() {
            return Err(FounderAssessmentError::RunIdMismatch);
        }
        if seed.profile_id() != run.profile_id() {
            return Err(FounderAssessmentError::ProfileIdMismatch);
        }
        if !seen.insert(seed.organism_id().clone()) {
            return Err(FounderAssessmentError::DuplicateOrganismId);
        }

        staged_occupancy
            .register(world, seed.organism_id().clone(), seed.spatial_state().clone())
            .map_err(FounderAssessmentError::InvalidSpatialState)?;

        let mut unresolved_domains = Vec::new();
        if !seed.structures().is_locally_resolved() {
            unresolved_domains.push(FounderStateDomain::Structures);
        }
        if !seed.machinery().is_locally_resolved() {
            unresolved_domains.push(FounderStateDomain::EssentialMachinery);
        }
        if !seed.information().is_locally_resolved() {
            unresolved_domains.push(FounderStateDomain::HeritableInformationAndCarrier);
        }
        if !seed.condition().is_locally_resolved() {
            unresolved_domains.push(FounderStateDomain::BiologicalCondition);
        }
        unresolved_domains.push(FounderStateDomain::AcquiredMaterialCompatibilityAndProvenance);
        unresolved_domains.push(FounderStateDomain::ProfileRequirednessAndBootstrapFeasibility);
        reports.push(FounderReadinessReport {
            organism_id: seed.organism_id().clone(),
            unresolved_domains,
        });
    }

    Ok(FounderBatchAssessment { reports })
}
