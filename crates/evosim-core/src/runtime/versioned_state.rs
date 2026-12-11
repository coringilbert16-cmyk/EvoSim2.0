//! Runtime implementation for versioned state.

use super::*;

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

    /// Commit an aggregate chemical transformation whose physical joule
    /// debit is backed by the organism's profile/snapshot-pinned D3 reserve.
    /// The joule debit, material/cofactor/ATP/phase effects and transaction
    /// record are published together through the aggregate commit boundary.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_verified_aggregate_chemical_effect_with_d3_energy(
        &mut self,
        expected_snapshot: &SnapshotId,
        resulting_revision: SnapshotId,
        effect: &VerifiedAggregateChemicalEffect,
        profile_catalog: &ProfileCatalog,
        profile_version: u32,
        material_catalog: &MaterialCatalog,
        organism_id: &OrganismId,
        contract: &D3ProtonCoupledExportContract,
        gradient: &D3ProtonElectrochemicalGradientState,
        proton_amount: AmountOfSubstanceMol,
        request: &mut OperationRequest,
        execution: &mut OperationExecution,
        transaction: Transaction,
    ) -> Result<EnergyJoule, AggregateChemicalEffectCommitError> {
        let proposal = effect.proposal();
        let energy_binding = proposal.physical_energy_effect()
            .ok_or(AggregateChemicalEffectCommitError::MissingPhysicalEnergyOwner)?;
        let expected_owner = format!("{}/d3-gradient", organism_id.as_str());
        let expected_proton_owner = format!("{}/cytosol", organism_id.as_str());
        let proton_quantity = crate::quantity::MaterialQuantity::Amount(proton_amount);
        let proposal_has_exact_proton_input = proposal.inputs().iter().any(|input| {
            input.owner_ref() == expected_proton_owner
                && input.material().material_id() == contract.proton().material_id()
                && input.material().material_version() == contract.proton().material_version()
                && input.disposition() == crate::aggregate_chemistry::AggregateInputDisposition::Consumed
                && input.quantity().minimum() == proton_quantity
                && input.quantity().maximum() == proton_quantity
        });
        let proof_has_exact_proton_transfer = effect.proof().molar_identity_transfers().iter().any(|transfer| {
            transfer.input_owner_ref() == expected_proton_owner
                && transfer.material().material_id() == contract.proton().material_id()
                && transfer.material().material_version() == contract.proton().material_version()
                && transfer.quantity() == proton_amount
        });
        if energy_binding.owner_ref() != expected_owner
            || energy_binding.evidence_reference() != proposal.energy().evidence_reference()
            || proposal.definition().profile_id() != contract.profile_id()
            || proposal.energy().produced_joules().value() != 0.0
            || request.definition_id() != proposal.definition().definition_id()
            || request.definition_version() != format!("v{}", proposal.definition().definition_version())
        {
            return Err(AggregateChemicalEffectCommitError::PhysicalEnergyOwnerMismatch);
        }
        if !proposal_has_exact_proton_input || !proof_has_exact_proton_transfer {
            return Err(AggregateChemicalEffectCommitError::PhysicalEnergyProtonCouplingMismatch);
        }
        if self.revision() != expected_snapshot
            || proposal.feasible_set_evidence().source_snapshot_ref() != expected_snapshot.as_str()
        {
            return Err(AggregateChemicalEffectCommitError::StaleSnapshot);
        }

        let mut candidate = self.value().clone();
        candidate.stage_verified_aggregate_chemical_effect_with_physical_energy(
            effect, profile_catalog, profile_version, material_catalog,
        ).map_err(AggregateChemicalEffectCommitError::Stage)?;
        let work = candidate.stage_d3_gradient_energy_debit(
            organism_id,
            contract,
            gradient,
            expected_snapshot,
            resulting_revision.clone(),
            proton_amount,
        ).map_err(AggregateChemicalEffectCommitError::Runtime)?;
        if work != proposal.energy().consumed_joules() {
            return Err(AggregateChemicalEffectCommitError::PhysicalEnergyAmountMismatch);
        }

        let record = AggregateChemicalEffectRecord::from_verified_effect(effect, profile_version)
            .map_err(AggregateChemicalEffectCommitError::Transaction)?;
        self.commit_aggregate_chemical_effect(
            expected_snapshot,
            resulting_revision,
            candidate,
            request,
            execution,
            transaction,
            &record,
        ).map_err(AggregateChemicalEffectCommitError::Commit)?;
        Ok(work)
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
        if !transaction.matches_regional_structure_effects(proposal.regional_structure_effects()) {
            return Err(TransformationCommitError::RegionalStructureTransactionRecordMismatch);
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

