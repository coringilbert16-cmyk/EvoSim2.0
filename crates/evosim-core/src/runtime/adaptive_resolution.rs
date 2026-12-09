//! Runtime implementation for adaptive resolution.

use super::*;

impl SimulationRuntimeState {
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
        self.ensure_pool_not_correlated(organism_id, destination)?;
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
        self.ensure_pool_not_correlated(organism_id, first_destination)?;
        self.ensure_pool_not_correlated(organism_id, second_destination)?;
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
}
