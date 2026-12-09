//! Runtime implementation for material transfer.

use super::*;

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
        if !quantity.is_positive() {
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
        if source_remainder.is_zero() {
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
        if phase_remainder.is_zero() {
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
            source_quantity_after: if source_remainder.is_zero() { None } else { Some(source_remainder) },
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
