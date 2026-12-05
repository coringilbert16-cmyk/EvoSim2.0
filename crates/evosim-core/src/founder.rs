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
        AcquiredMaterialContents, FunctionalMachineryClass, FunctionalMachineryContents,
        FunctionalRealizerCondition,
        InformationIntegrity, OrganismConditionContents, OrganismInformationContents,
        OrganismLifecycleState, OrganismStateAggregate, OrganismStructureContents,
        PeptidoglycanCarrierContents, StructuralFunction, StructuralIntegrity,
        StructureComposition, StructureKind,
    },
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        environment::{
            OrganismHeading, OrganismSpatialState, PatchCoordinate, SpatialFootprint, WorldPosition,
        },
        identity::{CapabilityId, MaterialDefinitionId, OrganismId, StructureId},
        material::MaterialInventoryEntry,
        organism::{
            AcquiredMaterialContents, AcquiredMaterialInventory, AtpReserve,
            BiologicalConditionState, FunctionalRealizerState, InternalResourceType,
            OrganismConditionState, OrganismInformationState, OrganismMachineryState,
            OrganismMaterialState, OrganismResourceState, OrganismStructureState,
            PeptidoglycanCarrierContents, ResourcePoolContents, ResourcePoolState,
            StructureComposition, StructureState, StructuralFunction, StructuralIntegrity,
        },
        quantity::{AmountOfSubstanceMol, MassKg, MaterialQuantity},
    };

    fn material_entry(id: &str, quantity: MaterialQuantity) -> MaterialInventoryEntry {
        MaterialInventoryEntry::new(
            MaterialDefinitionId::new(id).unwrap(),
            1,
            quantity,
        )
        .unwrap()
    }

    fn partial_m1_organism() -> OrganismStateAggregate {
        let pools = InternalResourceType::ALL
            .into_iter()
            .map(|kind| {
                ResourcePoolState::new(kind, ResourcePoolContents::ExplicitlyAbsent).unwrap()
            })
            .collect();
        let materials = OrganismMaterialState::new(
            OrganismResourceState::new(
                pools,
                AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
            )
            .unwrap(),
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Present(vec![
                material_entry(
                    "material:composite-seed",
                    MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
                ),
            ]))
            .unwrap(),
        )
        .unwrap();
        let membrane = StructureState::new(
            StructureId::new("structure:membrane").unwrap(),
            StructureKind::CytoplasmicMembrane,
            1,
            StructureComposition::Present(vec![material_entry(
                "material:membrane-composition",
                MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
            )]),
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        )
        .unwrap();
        let structures = OrganismStructureState::new(
            OrganismStructureContents::Present(vec![membrane]),
            PeptidoglycanCarrierContents::ExplicitlyAbsent,
            &materials,
        )
        .unwrap();
        let machinery = OrganismMachineryState::new(
            FunctionalMachineryContents::Present(vec![FunctionalRealizerState::new(
                CapabilityId::new("capability:glucose-uptake").unwrap(),
                FunctionalMachineryClass::Fm02GlucoseAcquisition,
                StructureId::new("structure:membrane").unwrap(),
                FunctionalRealizerCondition::Functional,
                Vec::new(),
            )]),
            &structures,
        )
        .unwrap();
        let information = OrganismInformationState::new(
            OrganismInformationContents::Unresolved,
            &materials,
        )
        .unwrap();
        let condition = OrganismConditionState::new(OrganismConditionContents::Present(
            BiologicalConditionState::new(OrganismLifecycleState::Living, None).unwrap(),
        ));
        OrganismStateAggregate::new(
            OrganismId::new("organism:founder").unwrap(),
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
        )
        .unwrap()
    }

    #[test]
    fn m1_requirements_block_missing_structure_and_functional_machinery_classes() {
        let requirements = M1BaselineRequirements::new(ProfileId::new("profile:m1").unwrap());
        let blockers = requirements.evaluate(&partial_m1_organism());

        assert!(blockers.contains(
            &FounderRequirementBlocker::StructureCardinalityMismatch {
                kind: StructureKind::PeptidoglycanSacculus,
                actual_count: 0,
            }
        ));
        assert!(blockers.contains(&FounderRequirementBlocker::PgCarrierAbsent));
        assert!(blockers.contains(&FounderRequirementBlocker::MissingMachineryClass(
            FunctionalMachineryClass::Fm01BoundaryPassiveExchange
        )));
        assert!(!blockers.contains(&FounderRequirementBlocker::FounderNotLiving));
    }

    #[test]
    fn m1_requirements_are_bound_to_a_profile_id() {
        let profile_id = ProfileId::new("profile:m1").unwrap();
        let requirements = M1BaselineRequirements::new(profile_id.clone());
        assert_eq!(requirements.profile_id(), &profile_id);
        assert_eq!(M1BaselineRequirements::required_structure_kinds().len(), 2);
        assert_eq!(M1BaselineRequirements::required_machinery_classes().len(), 13);
    }
}

/// Founder-state domains and profile gates used by the M1 readiness assessment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FounderStateDomain {
    Structures,
    EssentialMachinery,
    HeritableInformationAndCarrier,
    BiologicalCondition,
    AcquiredMaterialInventory,
    AcquiredMaterialCompatibilityAndProvenance,
    ProfileRequirednessAndBootstrapFeasibility,
}

/// Readiness is intentionally explicit: unresolved domains are not treated as
/// absent, empty, or zero-valued.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FounderDomainStatus {
    Resolved,
    Unresolved,
    Blocked,
}

/// The approved M1 baseline's qualitative founder requirements. The
/// profile ID is supplied by the selected run; no profile ID or biological
/// quantity is invented here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct M1BaselineRequirements {
    profile_id: ProfileId,
}

impl M1BaselineRequirements {
    const REQUIRED_STRUCTURES: [StructureKind; 2] = [
        StructureKind::CytoplasmicMembrane,
        StructureKind::PeptidoglycanSacculus,
    ];

    const REQUIRED_MACHINERY: [FunctionalMachineryClass; 13] = [
        FunctionalMachineryClass::Fm01BoundaryPassiveExchange,
        FunctionalMachineryClass::Fm02GlucoseAcquisition,
        FunctionalMachineryClass::Fm03HomolacticCarbonAtp,
        FunctionalMachineryClass::Fm04LactateDisposition,
        FunctionalMachineryClass::Fm05DefinedSourceAcquisition,
        FunctionalMachineryClass::Fm06ConstituentProcessing,
        FunctionalMachineryClass::Fm07AminoAcidSupply,
        FunctionalMachineryClass::Fm08PeptidoglycanLifecycle,
        FunctionalMachineryClass::Fm09MembraneLipidRenewal,
        FunctionalMachineryClass::Fm10NucleotideCofactorSupply,
        FunctionalMachineryClass::Fm11InformationExpressionMachineryRenewal,
        FunctionalMachineryClass::Fm12IonPhOsmoticHomeostasis,
        FunctionalMachineryClass::Fm13MaintenanceCoordination,
    ];

    pub fn new(profile_id: ProfileId) -> Self {
        Self { profile_id }
    }

    pub fn profile_id(&self) -> &ProfileId {
        &self.profile_id
    }

    pub const fn required_structure_kinds() -> &'static [StructureKind] {
        &Self::REQUIRED_STRUCTURES
    }

    pub const fn required_machinery_classes() -> &'static [FunctionalMachineryClass] {
        &Self::REQUIRED_MACHINERY
    }

    fn evaluate(&self, organism: &OrganismStateAggregate) -> Vec<FounderRequirementBlocker> {
        let mut blockers = Vec::new();

        if let OrganismStructureContents::Present(structures) =
            organism.structures().structures()
        {
            for required in Self::REQUIRED_STRUCTURES {
                let matching: Vec<_> = structures
                    .iter()
                    .filter(|structure| structure.kind() == required)
                    .collect();
                if matching.len() != 1 {
                    blockers.push(FounderRequirementBlocker::StructureCardinalityMismatch {
                        kind: required,
                        actual_count: matching.len(),
                    });
                } else {
                    let structure = matching[0];
                    if matches!(
                        structure.composition(),
                        StructureComposition::Present(_)
                    ) && !structure.has_positive_composition()
                    {
                        blockers.push(
                            FounderRequirementBlocker::StructureCompositionNotPositive(required),
                        );
                    }
                    if structure.integrity() != StructuralIntegrity::Intact
                        || structure.function() != StructuralFunction::Functional
                    {
                        blockers.push(
                            FounderRequirementBlocker::StructureNotIntactAndFunctional(required),
                        );
                    }
                }
            }
        }

        match organism.structures().pg_carrier() {
            PeptidoglycanCarrierContents::Present(carrier) if !carrier.has_positive_total() => {
                blockers.push(FounderRequirementBlocker::PgCarrierNotPositive);
            }
            PeptidoglycanCarrierContents::ExplicitlyAbsent => {
                blockers.push(FounderRequirementBlocker::PgCarrierAbsent);
            }
            PeptidoglycanCarrierContents::Present(_)
            | PeptidoglycanCarrierContents::Unresolved => {}
        }

        if let FunctionalMachineryContents::Present(realizers) =
            organism.machinery().contents()
        {
            for required in Self::REQUIRED_MACHINERY {
                let matching: Vec<_> = realizers
                    .iter()
                    .filter(|realizer| realizer.class() == required)
                    .collect();
                if matching.is_empty() {
                    blockers.push(FounderRequirementBlocker::MissingMachineryClass(required));
                } else if !matching.iter().any(|realizer| {
                    let host_is_functional = match organism.structures().structures() {
                        OrganismStructureContents::Present(structures) => structures
                            .iter()
                            .find(|structure| structure.id() == realizer.host_structure())
                            .is_some_and(|structure| {
                                structure.integrity() == StructuralIntegrity::Intact
                                    && structure.function() == StructuralFunction::Functional
                                    && match structure.composition() {
                                        StructureComposition::Present(_) => {
                                            structure.has_positive_composition()
                                        }
                                        StructureComposition::Unresolved => true,
                                    }
                            }),
                        OrganismStructureContents::Unresolved => false,
                    };
                    realizer.condition() == FunctionalRealizerCondition::Functional
                        && host_is_functional
                }) {
                    blockers.push(
                        FounderRequirementBlocker::NoFunctionalRealizerForClass(required),
                    );
                }
            }
        }

        match organism.materials().acquired_material().contents() {
            AcquiredMaterialContents::Present(_) if !organism
                .materials()
                .acquired_material()
                .has_positive_stock() =>
            {
                blockers.push(FounderRequirementBlocker::AcquiredMaterialStockNotPositive);
            }
            AcquiredMaterialContents::ExplicitlyAbsent => {
                blockers.push(FounderRequirementBlocker::AcquiredMaterialStockAbsent);
            }
            AcquiredMaterialContents::Present(_) | AcquiredMaterialContents::Unresolved => {}
        }

        if let OrganismInformationContents::Present(information) =
            organism.information().contents()
        {
            if information.integrity() != InformationIntegrity::Intact {
                blockers.push(FounderRequirementBlocker::InformationCompromised);
            }
        }

        if let OrganismConditionContents::Present(condition) =
            organism.condition().contents()
        {
            if condition.lifecycle() != OrganismLifecycleState::Living {
                blockers.push(FounderRequirementBlocker::FounderNotLiving);
            }
        }

        blockers
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FounderRequirementBlocker {
    StructureCardinalityMismatch {
        kind: StructureKind,
        actual_count: usize,
    },
    StructureCompositionNotPositive(StructureKind),
    StructureNotIntactAndFunctional(StructureKind),
    PgCarrierAbsent,
    PgCarrierNotPositive,
    MissingMachineryClass(FunctionalMachineryClass),
    NoFunctionalRealizerForClass(FunctionalMachineryClass),
    AcquiredMaterialStockAbsent,
    AcquiredMaterialStockNotPositive,
    InformationCompromised,
    FounderNotLiving,
}

impl FounderRequirementBlocker {
    fn domain(&self) -> FounderStateDomain {
        match self {
            Self::StructureCardinalityMismatch { .. }
            | Self::StructureCompositionNotPositive(_)
            | Self::StructureNotIntactAndFunctional(_)
            | Self::PgCarrierAbsent
            | Self::PgCarrierNotPositive => FounderStateDomain::Structures,
            Self::MissingMachineryClass(_) | Self::NoFunctionalRealizerForClass(_) => {
                FounderStateDomain::EssentialMachinery
            }
            Self::AcquiredMaterialStockAbsent | Self::AcquiredMaterialStockNotPositive => {
                FounderStateDomain::AcquiredMaterialInventory
            }
            Self::InformationCompromised => FounderStateDomain::HeritableInformationAndCarrier,
            Self::FounderNotLiving => FounderStateDomain::BiologicalCondition,
        }
    }
}

/// A profile/run-pinned founder candidate. This is a seed envelope, not a
/// materialized organism state root.
#[derive(Debug, Clone, PartialEq)]
pub struct FounderSeedEnvelope {
    run_id: RunId,
    profile_id: ProfileId,
    organism: OrganismStateAggregate,
}

impl FounderSeedEnvelope {
    pub fn new(
        run_id: RunId,
        profile_id: ProfileId,
        organism: OrganismStateAggregate,
    ) -> Self {
        Self {
            run_id,
            profile_id,
            organism,
        }
    }

    pub fn run_id(&self) -> &RunId { &self.run_id }
    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub fn organism(&self) -> &OrganismStateAggregate { &self.organism }
    pub fn organism_id(&self) -> &OrganismId { self.organism.organism_id() }
}

/// Readiness result for one candidate. Unresolved state domains and profile
/// gates remain explicit blockers until their contracts are validated.
#[derive(Debug, Clone, PartialEq)]
pub struct FounderReadinessReport {
    organism_id: OrganismId,
    unresolved_domains: Vec<FounderStateDomain>,
    blocked_requirements: Vec<FounderRequirementBlocker>,
}

impl FounderReadinessReport {
    pub fn organism_id(&self) -> &OrganismId { &self.organism_id }

    pub fn status(&self, domain: FounderStateDomain) -> FounderDomainStatus {
        if self.blocked_requirements.iter().any(|blocker| blocker.domain() == domain) {
            FounderDomainStatus::Blocked
        } else if self.unresolved_domains.contains(&domain) {
            FounderDomainStatus::Unresolved
        } else {
            FounderDomainStatus::Resolved
        }
    }

    pub fn unresolved_domains(&self) -> &[FounderStateDomain] {
        &self.unresolved_domains
    }

    pub fn blocked_requirements(&self) -> &[FounderRequirementBlocker] {
        &self.blocked_requirements
    }

    pub fn is_publishable(&self) -> bool {
        self.unresolved_domains.is_empty() && self.blocked_requirements.is_empty()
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
    RequirementsProfileIdMismatch,
    InvalidSpatialState(EnvironmentError),
}

impl std::fmt::Display for FounderAssessmentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyFounderBatch => f.write_str("founder batch must contain at least one candidate"),
            Self::DuplicateOrganismId => f.write_str("founder batch contains a duplicate organism ID"),
            Self::RunIdMismatch => f.write_str("founder seed run ID does not match the active run"),
            Self::ProfileIdMismatch => f.write_str("founder seed profile ID does not match the active profile"),
            Self::RequirementsProfileIdMismatch => f.write_str("M1 founder requirements do not match the active profile"),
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
    requirements: &M1BaselineRequirements,
    seeds: &[FounderSeedEnvelope],
) -> Result<FounderBatchAssessment, FounderAssessmentError> {
    if seeds.is_empty() {
        return Err(FounderAssessmentError::EmptyFounderBatch);
    }
    if requirements.profile_id() != run.profile_id() {
        return Err(FounderAssessmentError::RequirementsProfileIdMismatch);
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
            .register(world, seed.organism_id().clone(), seed.organism().spatial_state().clone())
            .map_err(FounderAssessmentError::InvalidSpatialState)?;

        let mut unresolved_domains = Vec::new();
        if !seed.organism().structures().is_locally_resolved() {
            unresolved_domains.push(FounderStateDomain::Structures);
        }
        if !seed.organism().machinery().is_locally_resolved() {
            unresolved_domains.push(FounderStateDomain::EssentialMachinery);
        }
        if !seed.organism().information().is_locally_resolved() {
            unresolved_domains.push(FounderStateDomain::HeritableInformationAndCarrier);
        }
        if !seed.organism().condition().is_locally_resolved() {
            unresolved_domains.push(FounderStateDomain::BiologicalCondition);
        }
        if matches!(
            seed.organism().materials().acquired_material().contents(),
            AcquiredMaterialContents::Unresolved
        ) {
            unresolved_domains.push(FounderStateDomain::AcquiredMaterialInventory);
        }
        unresolved_domains.push(FounderStateDomain::AcquiredMaterialCompatibilityAndProvenance);
        unresolved_domains.push(FounderStateDomain::ProfileRequirednessAndBootstrapFeasibility);
        let blocked_requirements = requirements.evaluate(seed.organism());
        reports.push(FounderReadinessReport {
            organism_id: seed.organism_id().clone(),
            unresolved_domains,
            blocked_requirements,
        });
    }

    Ok(FounderBatchAssessment { reports })
}
