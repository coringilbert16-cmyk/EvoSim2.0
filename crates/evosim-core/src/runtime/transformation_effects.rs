//! Runtime implementation for transformation effects.

use super::*;

impl SimulationRuntimeState {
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
        self.stage_verified_aggregate_chemical_effect_inner(
            effect, profile_catalog, profile_version, material_catalog, false,
        )
    }

    pub(super) fn stage_verified_aggregate_chemical_effect_with_physical_energy(
        &mut self,
        effect: &VerifiedAggregateChemicalEffect,
        profile_catalog: &ProfileCatalog,
        profile_version: u32,
        material_catalog: &MaterialCatalog,
    ) -> Result<(), AggregateChemicalEffectStageError> {
        self.stage_verified_aggregate_chemical_effect_inner(
            effect, profile_catalog, profile_version, material_catalog, true,
        )
    }

    fn stage_verified_aggregate_chemical_effect_inner(
        &mut self,
        effect: &VerifiedAggregateChemicalEffect,
        profile_catalog: &ProfileCatalog,
        profile_version: u32,
        material_catalog: &MaterialCatalog,
        allow_physical_energy: bool,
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
        // Physical joules are admitted only through the dedicated commit
        // path that debits the profile/snapshot-pinned D3 reserve. Production
        // is not supported by that finite reserve adapter.
        if (proposal.energy().consumed_joules().value() != 0.0
            || proposal.energy().produced_joules().value() != 0.0)
            && (!allow_physical_energy
                || proposal.physical_energy_effect().is_none()
                || proposal.energy().produced_joules().value() != 0.0)
        {
            return Err(AggregateChemicalEffectStageError::UnsupportedSideEffects);
        }

        self.resolve_aggregate_chemical_effect_owners(effect)?;
        if effect.proof().source_composition().characterization()
            != crate::material::CompositionCharacterization::Complete
        {
            return Err(AggregateChemicalEffectStageError::UnsupportedPartialComposition);
        }
        if proposal.inputs().len()
            != effect.proof().input_bounds().len() + effect.proof().molar_identity_transfers().len()
        {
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
        if proposal.outputs().len()
            != output_edges.len() + effect.proof().molar_identity_transfers().len()
        {
            return Err(AggregateChemicalEffectStageError::UnsupportedOutputTopology);
        }
        for (index, output) in proposal.outputs().iter().enumerate() {
            let location = output.accounting_location()
                .ok_or(AggregateChemicalEffectStageError::UnsupportedOutputLocation)?;
            let is_molar_identity_transfer = effect.proof().molar_identity_transfers().iter()
                .any(|transfer| transfer.output_port_id() == output.port_id());
            let supported_location = if is_molar_identity_transfer {
                matches!(
                    location,
                    TransformationAccountingLocation::EnvironmentalMaterial
                        | TransformationAccountingLocation::EnvironmentalMaterialInPhase(_)
                )
            } else {
                matches!(location, TransformationAccountingLocation::OrganismResourcePool(_))
            };
            if !supported_location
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
            if let Some(transfer) = effect.proof().molar_identity_transfers().iter()
                .find(|transfer| transfer.input_port_id() == input.port_id())
            {
                candidate.apply_transformation_material_effect(
                    location,
                    input.owner_ref(),
                    input.material().material_id(),
                    input.material().material_version(),
                    MaterialQuantity::Amount(transfer.quantity()),
                    false,
                )?;
                continue;
            }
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
            if let Some(transfer) = effect.proof().molar_identity_transfers().iter()
                .find(|transfer| transfer.output_port_id() == output.port_id())
            {
                candidate.apply_transformation_material_effect(
                    location,
                    output.owner_ref(),
                    output.material().material_id(),
                    output.material().material_version(),
                    MaterialQuantity::Amount(transfer.quantity()),
                    true,
                )?;
                continue;
            }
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

        // Cofactors use the same typed material-owner adapter as principal
        // material effects, but remain separately identified in the transaction
        // record. Only exact quantities and explicit consumed/produced
        // directions are executable; retained or interval-valued effects need
        // a stronger inventory-presence/feasibility contract.
        for cofactor in proposal.cofactors() {
            if material_catalog.resolve_definition(
                cofactor.material().material_id(),
                cofactor.material().material_version(),
            ).is_none() {
                return Err(AggregateChemicalEffectStageError::CofactorMaterialNotInCatalog);
            }
            let location = cofactor.accounting_location()
                .ok_or(AggregateChemicalEffectStageError::UnsupportedSideEffects)?;
            let _owner = candidate.resolve_transformation_owner(location, cofactor.owner_ref())
                .map_err(|error| AggregateChemicalEffectStageError::OwnerResolution(
                    AggregateChemicalEffectResolutionError::Owner(error),
                ))?;
            let quantity = cofactor.quantity();
            if quantity.minimum() != quantity.maximum() {
                return Err(AggregateChemicalEffectStageError::NonPointMaterialQuantity);
            }
            if cofactor.direction()
                == crate::aggregate_chemistry::AggregateCofactorDirection::Retained
            {
                // Retention is a read-only availability contract. Probe the
                // exact owner inventory on a disposable clone; do not publish
                // a debit/credit pair or claim a material state change.
                let mut availability_probe = candidate.clone();
                availability_probe.apply_transformation_material_effect(
                    location,
                    cofactor.owner_ref(),
                    cofactor.material().material_id(),
                    cofactor.material().material_version(),
                    quantity.minimum(),
                    false,
                )?;
                availability_probe.apply_transformation_material_effect(
                    location,
                    cofactor.owner_ref(),
                    cofactor.material().material_id(),
                    cofactor.material().material_version(),
                    quantity.minimum(),
                    true,
                )?;
                continue;
            }
            let credit = match cofactor.direction() {
                crate::aggregate_chemistry::AggregateCofactorDirection::Consumed => false,
                crate::aggregate_chemistry::AggregateCofactorDirection::Produced => true,
                crate::aggregate_chemistry::AggregateCofactorDirection::Retained => unreachable!(),
            };
            candidate.apply_transformation_material_effect(
                location,
                cofactor.owner_ref(),
                cofactor.material().material_id(),
                cofactor.material().material_version(),
                quantity.minimum(),
                credit,
            )?;
        }

        // ATP is staged through its existing organism-owned reserve. This
        // remains a mol-ATP ledger and is never inferred from physical joules.
        if let Some(atp) = proposal.atp_effect() {
            candidate.apply_transformation_atp_effect(
                atp.owner_ref(),
                crate::transformation::TransformationAtpEffect::new(
                    atp.consumed(),
                    atp.produced(),
                ),
            )?;
        }

        // Apply every declared phase-volume effect to the same isolated
        // candidate. A missing ledger, underflow, capacity violation or
        // unresolved effect rejects the entire material + cofactor + volume
        // operation.
        candidate.stage_transformation_phase_volume_effects(
            proposal.phase_volume_effects(),
        )?;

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
            let is_regional_structure_delta = proposal.regional_structure_effects().iter().any(|regional| {
                regional.material_change() == crate::transformation::RegionalStructureMaterialChange::Remove
                    && regional.owner_reference() == effect.owner_ref()
                    && regional.material_id() == effect.material().material_id()
                    && regional.material_version() == effect.material().material_version()
                    && regional.quantity() == effect.quantity()
            });
            if port.location() == TransformationAccountingLocation::OrganismAtpReserve {
                // ATP's chemical identity participates in reaction balance, but
                // its one physical stock is debited by the ATP-reserve effect below.
                continue;
            }
            if !is_regional_structure_delta && matches!(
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
            let is_regional_structure_delta = proposal.regional_structure_effects().iter().any(|regional| {
                regional.material_change() == crate::transformation::RegionalStructureMaterialChange::Insert
                    && regional.owner_reference() == effect.owner_ref()
                    && regional.material_id() == effect.material().material_id()
                    && regional.material_version() == effect.material().material_version()
                    && regional.quantity() == effect.quantity()
            });
            if port.location() == TransformationAccountingLocation::OrganismAtpReserve {
                // ATP production is published to the same reserve, not to a
                // parallel chemical-material inventory.
                continue;
            }
            if !is_regional_structure_delta {
                staged.apply_transformation_material_effect(
                    port.location(), effect.owner_ref(), effect.material().material_id(),
                    effect.material().material_version(), effect.quantity(), true,
                )?;
            }
        }

        staged.stage_regional_structure_condition_effects(definition, proposal)?;
        staged.stage_transformation_phase_volume_effects(proposal.phase_volume_effects())?;

        let atp_effect = proposal.atp_effect();
        let declared_atp_owners = proposal.input_effects().iter().filter_map(|effect| {
            definition.inputs().iter().find(|port| port.id() == effect.port_id())
                .filter(|port| port.location() == TransformationAccountingLocation::OrganismAtpReserve)
                .map(|_| effect.owner_ref())
        }).chain(proposal.output_effects().iter().filter_map(|effect| {
            definition.outputs().iter().find(|port| port.id() == effect.port_id())
                .filter(|port| port.location() == TransformationAccountingLocation::OrganismAtpReserve)
                .map(|_| effect.owner_ref())
        }));
        if declared_atp_owners.into_iter().any(|owner| Some(owner) != atp_owner_ref) {
            return Err(RuntimeStateError::InvalidAtpOwner);
        }
        if !atp_effect.is_neutral() {
            let owner_ref = atp_owner_ref.ok_or(RuntimeStateError::AtpOwnerRequired)?;
            staged.apply_transformation_atp_effect(owner_ref, atp_effect)?;
        }

        *self = staged;
        Ok(())
    }

    pub(super) fn validate_transformation_input_resolution(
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

    pub(super) fn validate_transformation_output_resolution(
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

    pub(super) fn validate_one_output_resolution(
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

    pub(super) fn validate_one_input_resolution(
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

    pub(super) fn apply_environmental_material_in_phase(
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
            if updated.is_zero() {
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

    fn stage_regional_structure_condition_effects(
        &mut self,
        definition: &TransformationDefinition,
        proposal: &TransformationProposal,
    ) -> Result<(), RuntimeStateError> {
        // A region may lose or regain several distinct materials in one
        // operation, but it receives exactly one before/after condition
        // transition. Group the material deltas before mutating the candidate.
        let mut groups: Vec<Vec<&crate::transformation::TransformationRegionalStructureEffect>> = Vec::new();
        for effect in proposal.regional_structure_effects() {
            let owner_ref = effect.owner_reference();
            let material_matches = match effect.material_change() {
                crate::transformation::RegionalStructureMaterialChange::Remove => {
                    proposal.input_effects().iter().any(|input| {
                        input.owner_ref() == owner_ref
                            && input.material().material_id() == effect.material_id()
                            && input.material().material_version() == effect.material_version()
                            && input.quantity() == effect.quantity()
                            && definition.inputs().iter().any(|port| {
                                port.id() == input.port_id()
                                    && port.location() == TransformationAccountingLocation::AssembledStructure
                                    && matches!(
                                        port.disposition(),
                                        crate::transformation::TransformationInputDisposition::Consumed
                                            | crate::transformation::TransformationInputDisposition::Transferred
                                    )
                            })
                    })
                }
                crate::transformation::RegionalStructureMaterialChange::Insert => {
                    proposal.output_effects().iter().any(|output| {
                        output.owner_ref() == owner_ref
                            && output.material().material_id() == effect.material_id()
                            && output.material().material_version() == effect.material_version()
                            && output.quantity() == effect.quantity()
                            && definition.outputs().iter().any(|port| {
                                port.id() == output.port_id()
                                    && port.location() == TransformationAccountingLocation::AssembledStructure
                            })
                    })
                }
            };
            if !material_matches {
                return Err(RuntimeStateError::RegionalStructureEffectPortMismatch);
            }

            if let Some(group) = groups.iter_mut().find(|group| {
                group[0].structure_id() == effect.structure_id()
                    && group[0].region_id() == effect.region_id()
            }) {
                if group[0].expected_integrity() != effect.expected_integrity()
                    || group[0].expected_function() != effect.expected_function()
                    || group[0].next_integrity() != effect.next_integrity()
                    || group[0].next_function() != effect.next_function()
                {
                    return Err(RuntimeStateError::DuplicateRegionalStructureEffect);
                }
                group.push(effect);
            } else {
                groups.push(vec![effect]);
            }
        }

        for group in groups {
            let first = group[0];
            let mut owner_match = None;
            for (organism_index, organism) in self.organisms.iter().enumerate() {
                let OrganismStructureContents::Present(structures) = organism.structures().structures() else { continue; };
                if let Some(structure_index) = structures.iter().position(|structure| structure.id().as_str() == first.structure_id()) {
                    if owner_match.is_some() { return Err(RuntimeStateError::AmbiguousStructureOwner); }
                    owner_match = Some((organism_index, structure_index));
                }
            }
            let (organism_index, structure_index) = owner_match.ok_or(RuntimeStateError::OrganismNotFound)?;
            let organism = &self.organisms[organism_index];
            let OrganismStructureContents::Present(structures) = organism.structures().structures() else {
                return Err(RuntimeStateError::OwnerInventoryUnresolved);
            };
            let mut replacement = structures[structure_index].clone();
            for effect in group {
                replacement = replacement.apply_regional_material_change(
                    effect.region_id(),
                    effect.material_id(),
                    effect.material_version(),
                    effect.quantity(),
                    match effect.material_change() {
                        crate::transformation::RegionalStructureMaterialChange::Insert => RegionalMaterialChange::Insert,
                        crate::transformation::RegionalStructureMaterialChange::Remove => RegionalMaterialChange::Remove,
                    },
                ).map_err(|error| RuntimeStateError::OrganismState(
                    OrganismStateAggregateError::InvalidStructureState(error),
                ))?;
            }
            replacement = replacement.apply_regional_condition_transition(
                first.region_id(),
                first.expected_integrity(),
                first.expected_function(),
                first.next_integrity(),
                first.next_function(),
            ).map_err(|error| RuntimeStateError::OrganismState(
                OrganismStateAggregateError::InvalidStructureState(error),
            ))?;

            let mut next_structures = structures.clone();
            next_structures[structure_index] = replacement;
            let next_structure_state = OrganismStructureState::new(
                OrganismStructureContents::Present(next_structures),
                organism.structures().pg_carrier().clone(),
                organism.materials(),
            ).map_err(|error| RuntimeStateError::OrganismState(
                OrganismStateAggregateError::InvalidStructureState(error),
            ))?;
            self.organisms[organism_index] = organism.with_structure_state(next_structure_state)?;
        }
        Ok(())
    }

    pub(super) fn stage_transformation_phase_volume_effects(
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

    pub(super) fn apply_transformation_phase_volume_effect(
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

    pub(super) fn apply_transformation_atp_effect(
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

    pub(super) fn is_registered_correlated_output(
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

    pub(super) fn ensure_pool_not_correlated(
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

    pub(super) fn apply_transformation_material_effect(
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
    pub(super) fn apply_transformation_material_effect_inner(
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
                    if remaining.is_zero() {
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
                    TransformationAccountingLocation::OrganismAtpReserve => {
                        return Err(RuntimeStateError::InvalidAtpOwner);
                    }
                    _ => unreachable!("matched organism-owned inventory location"),
                };
                self.organisms[index] = organism.with_materials(next_materials)?;
                Ok(())
            }
            TransformationAccountingLocation::OrganismAtpReserve => {
                // ATP reserve is updated only by apply_transformation_atp_effect;
                // it is never a generic material inventory.
                Err(RuntimeStateError::InvalidAtpOwner)
            }
            TransformationAccountingLocation::AssembledStructure => {
                let (structure_ref, region_ref) = owner_ref.split_once('/').unwrap_or((owner_ref, ""));
                let mut owner_match = None;
                for (organism_index, organism) in self.organisms.iter().enumerate() {
                    let OrganismStructureContents::Present(structures) = organism.structures().structures() else { continue; };
                    if let Some(structure_index) = structures.iter().position(|structure| structure.id().as_str() == structure_ref) {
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
                let replacement_structure = if region_ref.is_empty() {
                    let StructureComposition::Present(mut entries) = structure.composition().clone() else {
                        return Err(RuntimeStateError::OwnerInventoryUnresolved);
                    };
                    adjust_material_inventory(&mut entries, material_id, material_version, quantity, credit)?;
                    if entries.is_empty() {
                        return Err(RuntimeStateError::EmptyStructureComposition);
                    }
                    structure.clone().with_composition(StructureComposition::Present(entries))
                } else {
                    structure.clone().apply_regional_material_change(
                        region_ref,
                        material_id,
                        material_version,
                        quantity,
                        if credit { RegionalMaterialChange::Insert } else { RegionalMaterialChange::Remove },
                    )
                }.map_err(|error| RuntimeStateError::OrganismState(
                    OrganismStateAggregateError::InvalidStructureState(error),
                ))?;
                next_structures[structure_index] = replacement_structure;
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
                if let Some(geometry) = organism.body_geometry() {
                    replacement = replacement.with_body_geometry(geometry.clone(), geometry.profile_version())?;
                }
                if let Some(topology) = organism.compartment_topology() {
                    replacement = replacement.with_compartment_topology(topology.clone())?;
                }
                if let Some(cytosol) = organism.cytosol() {
                    replacement = replacement.with_cytosol_state(cytosol.clone())?;
                }
                self.organisms[organism_index] = replacement;
                Ok(())
            }
        }
    }
}
