//! Shared validation for transformation proposals: capabilities, resolution,
//! port effects, and matter/elemental conservation.

use super::*;

pub(super) enum ResolutionValidationFailure {
    Deferred(TransformationEvaluationReason),
    Infeasible(TransformationEvaluationReason),
    Invalid(TransformationEvaluationReason),
}

pub(super) fn validate_input_resolution_requirements(
    definition: &TransformationDefinition,
    proposal: &TransformationProposal,
    organism: Option<&OrganismStateAggregate>,
) -> Result<(), ResolutionValidationFailure> {
    // Static evaluation contexts may intentionally omit the live organism.
    // In that case the runtime staging guard remains authoritative and must
    // validate the contract before any state mutation.
    let Some(organism) = organism else { return Ok(()); };
    for port in definition.inputs() {
        if !matches!(port.location(), TransformationAccountingLocation::OrganismResourcePool(_)) {
            continue;
        }
        let is_used = proposal.input_effects().iter().any(|effect| effect.port_id() == port.id())
            || proposal.material_transfers().iter().any(|transfer| transfer.input_port_id() == port.id());
        if !is_used { continue; }
        let TransformationAccountingLocation::OrganismResourcePool(resource_type) = port.location() else { unreachable!() };
        let contents = organism.materials().resources().pool(resource_type).contents();
        validate_resource_pool_resolution(contents, port.material(), port.resolution_requirement())?;
    }
    Ok(())
}

pub(super) fn validate_output_resolution_requirements(
    definition: &TransformationDefinition,
    proposal: &TransformationProposal,
    organism: Option<&OrganismStateAggregate>,
) -> Result<(), ResolutionValidationFailure> {
    let Some(organism) = organism else { return Ok(()); };
    for port in definition.outputs() {
        let TransformationAccountingLocation::OrganismResourcePool(resource_type) = port.location() else {
            continue;
        };
        let is_used = proposal.output_effects().iter().any(|effect| effect.port_id() == port.id())
            || proposal.material_transfers().iter().any(|transfer| transfer.output_port_id() == port.id());
        if !is_used { continue; }
        validate_resource_pool_output_resolution(
            organism.materials().resources().pool(resource_type).contents(),
            port.resolution_requirement(),
        )?;
    }
    Ok(())
}

pub(super) fn validate_resource_pool_output_resolution(
    contents: &ResourcePoolContents,
    requirement: TransformationResolutionRequirement,
) -> Result<(), ResolutionValidationFailure> {
    if requirement.minimum_level() == ResolutionLevel::DetailedChemicalSpecies {
        return Err(ResolutionValidationFailure::Deferred(
            TransformationEvaluationReason::DetailedChemicalResolutionUnavailable,
        ));
    }
    match contents {
        ResourcePoolContents::Present(_) | ResourcePoolContents::Mixed(_)
        | ResourcePoolContents::ExplicitlyAbsent => Ok(()),
        ResourcePoolContents::Adaptive(_) | ResourcePoolContents::Bounded(_) => match requirement.insufficient_action() {
            InsufficientResolutionAction::RequireRefinement =>
                Err(ResolutionValidationFailure::Deferred(
                    TransformationEvaluationReason::OutputRefinementRequired,
                )),
            InsufficientResolutionAction::Defer =>
                Err(ResolutionValidationFailure::Deferred(
                    TransformationEvaluationReason::OutputResolutionBelowMinimum,
                )),
            InsufficientResolutionAction::Reject =>
                Err(ResolutionValidationFailure::Invalid(
                    TransformationEvaluationReason::OutputResolutionBelowMinimum,
                )),
        },
        ResourcePoolContents::Unresolved => Err(ResolutionValidationFailure::Deferred(
            TransformationEvaluationReason::OutputResolutionBelowMinimum,
        )),
    }
}

pub(crate) fn validate_runtime_resource_pool_output_resolution(
    contents: &ResourcePoolContents,
    requirement: TransformationResolutionRequirement,
) -> Result<(), TransformationEvaluationReason> {
    validate_resource_pool_output_resolution(contents, requirement).map_err(|failure| match failure {
        ResolutionValidationFailure::Deferred(reason)
        | ResolutionValidationFailure::Infeasible(reason)
        | ResolutionValidationFailure::Invalid(reason) => reason,
    })
}

pub(crate) fn validate_runtime_resource_pool_resolution(
    contents: &ResourcePoolContents,
    material: &MaterialDefinitionReference,
    requirement: TransformationResolutionRequirement,
) -> Result<(), TransformationEvaluationReason> {
    validate_resource_pool_resolution(contents, material, requirement).map_err(|failure| match failure {
        ResolutionValidationFailure::Deferred(reason)
        | ResolutionValidationFailure::Infeasible(reason)
        | ResolutionValidationFailure::Invalid(reason) => reason,
    })
}

pub(super) fn validate_resource_pool_resolution(
    contents: &ResourcePoolContents,
    material: &MaterialDefinitionReference,
    requirement: TransformationResolutionRequirement,
) -> Result<(), ResolutionValidationFailure> {
    if requirement.minimum_level() == ResolutionLevel::DetailedChemicalSpecies {
        return Err(ResolutionValidationFailure::Deferred(
            TransformationEvaluationReason::DetailedChemicalResolutionUnavailable,
        ));
    }
    let identified = |entries: &[crate::material::MaterialInventoryEntry]| {
        entries.iter().any(|entry| {
            entry.material_id() == material.material_id()
                && entry.material_version() == material.material_version()
        })
    };
    match contents {
        ResourcePoolContents::Present(entries) => {
            if identified(entries) { Ok(()) } else {
                Err(ResolutionValidationFailure::Infeasible(
                    TransformationEvaluationReason::InputMaterialUnavailable,
                ))
            }
        }
        ResourcePoolContents::Mixed(mixed) => {
            if identified(mixed.identified()) { Ok(()) }
            else if mixed.unresolved_remainder().is_positive() {
                Err(ResolutionValidationFailure::Deferred(
                    TransformationEvaluationReason::InputMaterialUnidentified,
                ))
            } else {
                Err(ResolutionValidationFailure::Infeasible(
                    TransformationEvaluationReason::InputMaterialUnavailable,
                ))
            }
        }
        // Bounded constituents are known identities, but their interval
        // allocations remain coupled and are not directly spendable.
        ResourcePoolContents::Bounded(_) => Err(ResolutionValidationFailure::Deferred(
            TransformationEvaluationReason::InputResolutionBelowMinimum,
        )),
        ResourcePoolContents::Adaptive(adaptive) => {
            let known = adaptive.composition().is_some_and(|composition| {
                composition.composition().constituents().iter().any(|constituent| {
                    constituent.material_id() == material.material_id()
                        && constituent.material_version() == material.material_version()
                })
            });
            if known {
                match requirement.insufficient_action() {
                    InsufficientResolutionAction::RequireRefinement =>
                        Err(ResolutionValidationFailure::Deferred(
                            TransformationEvaluationReason::InputRefinementRequired,
                        )),
                    InsufficientResolutionAction::Defer =>
                        Err(ResolutionValidationFailure::Deferred(
                            TransformationEvaluationReason::InputResolutionBelowMinimum,
                        )),
                    InsufficientResolutionAction::Reject =>
                        Err(ResolutionValidationFailure::Invalid(
                            TransformationEvaluationReason::InputResolutionBelowMinimum,
                        )),
                }
            } else {
                Err(ResolutionValidationFailure::Deferred(
                    TransformationEvaluationReason::InputMaterialUnidentified,
                ))
            }
        }
        ResourcePoolContents::ExplicitlyAbsent => Err(ResolutionValidationFailure::Infeasible(
            TransformationEvaluationReason::InputMaterialUnavailable,
        )),
        ResourcePoolContents::Unresolved => Err(ResolutionValidationFailure::Deferred(
            TransformationEvaluationReason::InputResolutionBelowMinimum,
        )),
    }
}

pub(super) enum CapabilityValidationFailure {
    Invalid(TransformationEvaluationReason),
    Infeasible(TransformationEvaluationReason),
    Deferred(TransformationEvaluationReason),
}

pub(super) fn validate_required_capabilities(
    definition: &TransformationDefinition,
    context: &TransformationEvaluationContext<'_>,
) -> Result<(), CapabilityValidationFailure> {
    if definition.required_capabilities().is_empty() {
        return Ok(());
    }
    let profile = context.profile_definition().ok_or(
        CapabilityValidationFailure::Invalid(TransformationEvaluationReason::CapabilityProfileNotRetained),
    )?;
    if profile.id() != context.active_profile() {
        return Err(CapabilityValidationFailure::Invalid(
            TransformationEvaluationReason::ProfileMismatch,
        ));
    }
    let expected_profile_version = context.profile_version().ok_or(
        CapabilityValidationFailure::Invalid(TransformationEvaluationReason::CapabilityProfileVersionNotPinned),
    )?;
    if profile.version() != expected_profile_version {
        return Err(CapabilityValidationFailure::Invalid(TransformationEvaluationReason::ProfileMismatch));
    }
    let organism = context.organism().ok_or(
        CapabilityValidationFailure::Deferred(TransformationEvaluationReason::OrganismStateNotRetained),
    )?;
    let profile_binding = organism.information().profile_binding().ok_or(
        CapabilityValidationFailure::Invalid(TransformationEvaluationReason::ProfileMismatch),
    )?;
    if profile_binding.profile_id() != context.active_profile() {
        return Err(CapabilityValidationFailure::Invalid(
            TransformationEvaluationReason::ProfileMismatch,
        ));
    }
    let realizers = match organism.machinery().contents() {
        FunctionalMachineryContents::Present(realizers) => realizers,
        FunctionalMachineryContents::Unresolved => {
            return Err(CapabilityValidationFailure::Deferred(
                TransformationEvaluationReason::MachineryStateUnresolved,
            ));
        }
    };
    for (capability_id, version) in definition.required_capabilities() {
        let machinery_class = if let Some(capability_definition) =
            profile.resolve_capability(capability_id, *version)
        {
            if !capability_definition.accepted_substrates().is_execution_ready()
                || !capability_definition.response_law().is_execution_ready()
            {
                return Err(CapabilityValidationFailure::Deferred(
                    TransformationEvaluationReason::RequiredCapabilityDefinitionUnresolved,
                ));
            }
            capability_definition.machinery_class()
        } else if let Some(capability_definition) =
            profile.resolve_catalytic_capability(capability_id, *version)
        {
            let reactions = capability_definition.catalyzed_transformations().value()
                .filter(|reactions| capability_definition.catalyzed_transformations().is_execution_ready()
                    && !reactions.is_empty())
                .ok_or(CapabilityValidationFailure::Deferred(
                    TransformationEvaluationReason::RequiredCapabilityDefinitionUnresolved,
                ))?;
            if !reactions.iter().any(|reaction|
                reaction.transformation_id() == definition.id()
                    && reaction.transformation_version() == definition.version()
            ) {
                return Err(CapabilityValidationFailure::Invalid(
                    TransformationEvaluationReason::RequiredCapabilityDoesNotCatalyzeTransformation,
                ));
            }
            capability_definition.machinery_class()
        } else {
            return Err(CapabilityValidationFailure::Invalid(
                TransformationEvaluationReason::RequiredCapabilityDefinitionNotInProfile,
            ));
        };
        let instance = organism.machinery().capability_instances().iter().find(|instance| {
            instance.capability_id() == capability_id && instance.definition_version() == *version
        }).ok_or(CapabilityValidationFailure::Infeasible(
            TransformationEvaluationReason::RequiredCapabilityNotInstantiated,
        ))?;
        let realizer = realizers.iter().find(|realizer| realizer.capability_id() == capability_id)
            .ok_or(CapabilityValidationFailure::Infeasible(
                TransformationEvaluationReason::RequiredCapabilityNotRealized,
            ))?;
        if instance.profile_id() != context.active_profile()
            || instance.machinery_class() != machinery_class
            || realizer.class() != machinery_class
            || instance.host_structure() != realizer.host_structure()
        {
            return Err(CapabilityValidationFailure::Invalid(
                TransformationEvaluationReason::CapabilityMachineryClassMismatch,
            ));
        }
        if !matches!(instance.expression().status(), ParameterStatus::Approved | ParameterStatus::Derived) {
            return Err(CapabilityValidationFailure::Deferred(
                TransformationEvaluationReason::CapabilityExpressionUnresolved,
            ));
        }
        let abundance = instance.expression().relative_abundance().ok_or(
            CapabilityValidationFailure::Deferred(
                TransformationEvaluationReason::CapabilityExpressionUnresolved,
            ),
        )?;
        if abundance <= 0.0 {
            return Err(CapabilityValidationFailure::Infeasible(
                TransformationEvaluationReason::CapabilityNotExpressed,
            ));
        }
        if realizer.condition() != FunctionalRealizerCondition::Functional {
            return Err(CapabilityValidationFailure::Infeasible(
                TransformationEvaluationReason::CapabilityNotFunctional,
            ));
        }
        let structures = match organism.structures().structures() {
            OrganismStructureContents::Present(structures) => structures,
            OrganismStructureContents::Unresolved => {
                return Err(CapabilityValidationFailure::Deferred(
                    TransformationEvaluationReason::StructureStateUnresolved,
                ));
            }
        };
        let host = structures.iter().find(|structure| structure.id() == instance.host_structure())
            .ok_or(CapabilityValidationFailure::Invalid(
                TransformationEvaluationReason::CapabilityHostStructureMismatch,
            ))?;
        if host.integrity() != StructuralIntegrity::Intact
            || host.function() != StructuralFunction::Functional
        {
            return Err(CapabilityValidationFailure::Infeasible(
                TransformationEvaluationReason::CapabilityHostNotFunctional,
            ));
        }
    }
    Ok(())
}

pub(super) fn validate_paired_port_effects(
    definition: &TransformationDefinition,
    proposal: &TransformationProposal,
) -> Result<(), TransformationEvaluationReason> {
    let mut used_inputs = HashSet::new();
    let mut used_outputs = HashSet::new();
    for transfer in proposal.material_transfers() {
        let input = definition.inputs().iter()
            .find(|port| port.id() == transfer.input_port_id())
            .ok_or(TransformationEvaluationReason::UnknownInputPort)?;
        let output = definition.outputs().iter()
            .find(|port| port.id() == transfer.output_port_id())
            .ok_or(TransformationEvaluationReason::UnknownOutputPort)?;
        if input.material() != transfer.input_material()
            || output.material() != transfer.output_material()
        {
            return Err(TransformationEvaluationReason::PortMaterialMismatch);
        }
        if input.quantity_basis() != transfer.input_quantity().basis()
            || output.quantity_basis() != transfer.output_quantity().basis()
        {
            return Err(TransformationEvaluationReason::PortQuantityBasisMismatch);
        }
        let expected_input = input.stoichiometric_coefficient().apply_quantity(proposal.extent())
            .map_err(|_| TransformationEvaluationReason::StoichiometricExtentMismatch)?;
        let expected_output = output.stoichiometric_coefficient().apply_quantity(proposal.extent())
            .map_err(|_| TransformationEvaluationReason::StoichiometricExtentMismatch)?;
        if expected_input != transfer.input_quantity() || expected_output != transfer.output_quantity() {
            return Err(TransformationEvaluationReason::StoichiometricExtentMismatch);
        }
        if !used_inputs.insert(input.id()) || !used_outputs.insert(output.id()) {
            return Err(TransformationEvaluationReason::DuplicatePortEffect);
        }
    }
    if definition.inputs().iter().any(|port| port.required() && !used_inputs.contains(port.id()))
        || definition.outputs().iter().any(|port| port.required() && !used_outputs.contains(port.id()))
    {
        return Err(TransformationEvaluationReason::MissingRequiredPortTransfer);
    }
    Ok(())
}

pub(super) fn validate_independent_port_effects(
    definition: &TransformationDefinition,
    proposal: &TransformationProposal,
) -> Result<(), TransformationEvaluationReason> {
    let mut used_inputs = HashSet::new();
    let mut used_outputs = HashSet::new();
    for effect in proposal.input_effects() {
        let port = definition.inputs().iter()
            .find(|port| port.id() == effect.port_id())
            .ok_or(TransformationEvaluationReason::UnknownInputPort)?;
        if port.material() != effect.material() {
            return Err(TransformationEvaluationReason::PortMaterialMismatch);
        }
        if port.quantity_basis() != effect.quantity().basis() {
            return Err(TransformationEvaluationReason::PortQuantityBasisMismatch);
        }
        let expected = port.stoichiometric_coefficient().apply_quantity(proposal.extent())
            .map_err(|_| TransformationEvaluationReason::StoichiometricExtentMismatch)?;
        if expected != effect.quantity() {
            return Err(TransformationEvaluationReason::StoichiometricExtentMismatch);
        }
        if !used_inputs.insert(port.id()) {
            return Err(TransformationEvaluationReason::DuplicatePortEffect);
        }
    }
    for effect in proposal.output_effects() {
        let port = definition.outputs().iter()
            .find(|port| port.id() == effect.port_id())
            .ok_or(TransformationEvaluationReason::UnknownOutputPort)?;
        if port.material() != effect.material() {
            return Err(TransformationEvaluationReason::PortMaterialMismatch);
        }
        if port.quantity_basis() != effect.quantity().basis() {
            return Err(TransformationEvaluationReason::PortQuantityBasisMismatch);
        }
        let expected = port.stoichiometric_coefficient().apply_quantity(proposal.extent())
            .map_err(|_| TransformationEvaluationReason::StoichiometricExtentMismatch)?;
        if expected != effect.quantity() {
            return Err(TransformationEvaluationReason::StoichiometricExtentMismatch);
        }
        if !used_outputs.insert(port.id()) {
            return Err(TransformationEvaluationReason::DuplicatePortEffect);
        }
    }
    if definition.inputs().iter().any(|port| port.required() && !used_inputs.contains(port.id()))
        || definition.outputs().iter().any(|port| port.required() && !used_outputs.contains(port.id()))
    {
        return Err(TransformationEvaluationReason::MissingRequiredPortTransfer);
    }
    Ok(())
}

pub(super) fn validate_proposal(
    definition: &TransformationDefinition,
    proposal: &TransformationProposal,
    material_catalog: Option<&MaterialCatalog>,
) -> Result<(), TransformationEvaluationReason> { 
    if !proposal.input_effects().is_empty() || !proposal.output_effects().is_empty() {
        if !proposal.material_transfers().is_empty() {
            return Err(TransformationEvaluationReason::InvalidRuleResult);
        }
        validate_independent_port_effects(definition, proposal)?;
    } else {
        validate_paired_port_effects(definition, proposal)?;
    }
    match definition.accounting() {
        TransformationAccountingRule::IdentityPreservingTransfer => {
            let identity_is_valid = if proposal.input_effects().is_empty() && proposal.output_effects().is_empty() {
                proposal.material_transfers().len() == 1
                    && proposal.material_transfers()[0].input_material() == proposal.material_transfers()[0].output_material()
                    && proposal.material_transfers()[0].input_quantity() == proposal.material_transfers()[0].output_quantity()
                    && proposal.extent() == proposal.material_transfers()[0].input_quantity()
            } else {
                proposal.input_effects().len() == 1
                    && proposal.output_effects().len() == 1
                    && proposal.input_effects()[0].material() == proposal.output_effects()[0].material()
                    && proposal.input_effects()[0].quantity() == proposal.output_effects()[0].quantity()
                    && proposal.extent() == proposal.input_effects()[0].quantity()
            };
            if !identity_is_valid || !proposal.constituent_balances().is_empty() {
                return Err(TransformationEvaluationReason::IdentityTransferMismatch);
            }
        }
        TransformationAccountingRule::MultiMaterialIdentityPreservingTransfer => {
            if !proposal.constituent_balances().is_empty() {
                return Err(TransformationEvaluationReason::AtpEffectMismatch);
            }
            if proposal.input_effects().len() < 2 || proposal.input_effects().len() != proposal.output_effects().len() {
                return Err(TransformationEvaluationReason::IdentityTransferMismatch);
            }
            for input in proposal.input_effects() {
                let outputs: Vec<_> = proposal.output_effects().iter().filter(|output| output.material() == input.material()).collect();
                if outputs.len() != 1 || outputs[0].quantity() != input.quantity() {
                    return Err(TransformationEvaluationReason::IdentityTransferMismatch);
                }
            }
        }
        TransformationAccountingRule::ConstituentBalancedConversion => {
            if proposal.constituent_balances().is_empty() {
                return Err(TransformationEvaluationReason::ConstituentAccountingMissing);
            }
            let catalog = material_catalog.ok_or(TransformationEvaluationReason::MaterialCatalogNotRetained)?;
            if proposal.input_effects().is_empty() && proposal.output_effects().is_empty() {
                validate_elemental_constituent_ledger(catalog, proposal)?;
            } else {
                validate_elemental_constituent_ledger_from_ports(catalog, proposal)?;
            }
        }
    }
    let atp_result = match definition.atp() {
        TransformationAtpSpecification::Neutral if !proposal.atp_effect().is_neutral() => {
            Err(TransformationEvaluationReason::AtpEffectMismatch)
        }
        TransformationAtpSpecification::Neutral => Ok(()),
        TransformationAtpSpecification::PerExtent { consumed, produced } => {
            let MaterialQuantity::Amount(extent) = proposal.extent() else {
                return Err(TransformationEvaluationReason::AtpEffectMismatch);
            };
            let expected_consumed = consumed.apply(extent)
                .map_err(|_| TransformationEvaluationReason::AtpEffectMismatch)?;
            let expected_produced = produced.apply(extent)
                .map_err(|_| TransformationEvaluationReason::AtpEffectMismatch)?;
            if proposal.atp_effect().consumed() == expected_consumed
                && proposal.atp_effect().produced() == expected_produced
            {
                Ok(())
            } else {
                Err(TransformationEvaluationReason::AtpEffectMismatch)
            }
        }
        TransformationAtpSpecification::Unresolved => Ok(()),
    };
    atp_result?;
    validate_atp_reserve_port_contract(definition)
}

fn validate_atp_reserve_port_contract(
    definition: &TransformationDefinition,
) -> Result<(), TransformationEvaluationReason> {
    const ATP_MATERIAL_ID: &str = "material:chebi-30616-atp";
    let inputs: Vec<_> = definition.inputs().iter()
        .filter(|port| port.location() == TransformationAccountingLocation::OrganismAtpReserve)
        .collect();
    let outputs: Vec<_> = definition.outputs().iter()
        .filter(|port| port.location() == TransformationAccountingLocation::OrganismAtpReserve)
        .collect();
    if inputs.is_empty() && outputs.is_empty() {
        // Preserve legacy abstract ATP-reserve transformations. New chemistry
        // pathways should declare ATP as a typed reserve-owned port.
        return Ok(());
    }
    if inputs.len() > 1 || outputs.len() > 1 {
        return Err(TransformationEvaluationReason::AtpEffectMismatch);
    }
    for port in inputs.iter().map(|port| port.material())
        .chain(outputs.iter().map(|port| port.material()))
    {
        if port.material_id().as_str() != ATP_MATERIAL_ID || port.material_version() != 1 {
            return Err(TransformationEvaluationReason::AtpEffectMismatch);
        }
    }
    let (consumed, produced) = match definition.atp() {
        TransformationAtpSpecification::PerExtent { consumed, produced } => (consumed, produced),
        TransformationAtpSpecification::Neutral | TransformationAtpSpecification::Unresolved =>
            return Err(TransformationEvaluationReason::AtpEffectMismatch),
    };
    match (inputs.first(), outputs.first()) {
        (Some(input), Some(output))
            if input.stoichiometric_coefficient() == consumed
                && output.stoichiometric_coefficient() == produced => Ok(()),
        (Some(input), None)
            if input.stoichiometric_coefficient() == consumed && produced.numerator() == 0 => Ok(()),
        (None, Some(output))
            if consumed.numerator() == 0 && output.stoichiometric_coefficient() == produced => Ok(()),
        _ => Err(TransformationEvaluationReason::AtpEffectMismatch),
    }
}

pub(super) fn validate_mass_fraction_constituent_ledger(
    catalog: &MaterialCatalog,
    inputs: Vec<(&MaterialDefinitionReference, MaterialQuantity)>,
    outputs: Vec<(&MaterialDefinitionReference, MaterialQuantity)>,
    declared: &[TransformationConstituentBalance],
) -> Result<(), TransformationEvaluationReason> {
    fn has_elemental_mass_composition(
        catalog: &MaterialCatalog,
        material_id: &MaterialDefinitionId,
        material_version: u32,
    ) -> Result<bool, TransformationEvaluationReason> {
        let definition = catalog.resolve_definition(material_id, material_version)
            .ok_or(TransformationEvaluationReason::MaterialDefinitionNotInCatalog)?;
        match definition.composition() {
            Some(MaterialComposition::ChemicallyDefined(composition)) =>
                Ok(composition.elemental_mass_composition().is_some()),
            Some(MaterialComposition::Heterogeneous(composition))
                if composition.characterization() == CompositionCharacterization::Complete => {
                    for constituent in composition.constituents() {
                        if !has_elemental_mass_composition(catalog, constituent.material_id(), constituent.material_version())? {
                            return Ok(false);
                        }
                    }
                    Ok(true)
                }
            Some(MaterialComposition::Heterogeneous(_)) | None => Ok(false),
        }
    }

    let mut all_have_elemental_mass_composition = true;
    for (material, quantity) in inputs.iter().chain(outputs.iter()) {
        if !matches!(quantity, MaterialQuantity::Mass(_)) {
            return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
        }
        all_have_elemental_mass_composition &= has_elemental_mass_composition(
            catalog, material.material_id(), material.material_version(),
        )?;
    }
    if all_have_elemental_mass_composition {
        return validate_elemental_mass_fraction_ledger(catalog, inputs, outputs, declared);
    }

    fn accumulate_identity_constituents(
        catalog: &MaterialCatalog,
        material_id: &MaterialDefinitionId,
        material_version: u32,
        mass: f64,
        totals: &mut std::collections::BTreeMap<String, f64>,
    ) -> Result<(), TransformationEvaluationReason> {
        let definition = catalog.resolve_definition(material_id, material_version)
            .ok_or(TransformationEvaluationReason::MaterialDefinitionNotInCatalog)?;
        match definition.composition() {
            Some(MaterialComposition::Heterogeneous(composition))
                if composition.characterization() == CompositionCharacterization::Complete => {
                    for constituent in composition.constituents() {
                        accumulate_identity_constituents(
                            catalog, constituent.material_id(), constituent.material_version(),
                            mass * constituent.mass_fraction().value(), totals,
                        )?;
                    }
                }
            // Without explicit elemental mass fractions, a chemical leaf is conserved
            // only by exact material identity and mass. No chemistry is inferred.
            Some(MaterialComposition::ChemicallyDefined(_)) => {
                let key = format!("{}@v{}", material_id, material_version);
                *totals.entry(key).or_default() += mass;
            }
            Some(MaterialComposition::Heterogeneous(_)) | None => {
                return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
            }
        }
        Ok(())
    }

    fn identity_totals(
        catalog: &MaterialCatalog,
        effects: Vec<(&MaterialDefinitionReference, MaterialQuantity)>,
    ) -> Result<std::collections::BTreeMap<String, f64>, TransformationEvaluationReason> {
        let mut totals = std::collections::BTreeMap::<String, f64>::new();
        for (material, quantity) in effects {
            let MaterialQuantity::Mass(mass) = quantity else {
                return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
            };
            accumulate_identity_constituents(catalog, material.material_id(), material.material_version(), mass.value(), &mut totals)?;
        }
        Ok(totals)
    }

    let input_totals = identity_totals(catalog, inputs)?;
    let output_totals = identity_totals(catalog, outputs)?;
    if input_totals != output_totals {
        return Err(TransformationEvaluationReason::ConstituentImbalance);
    }
    validate_declared_mass_constituent_totals(&input_totals, &output_totals, declared)
}

pub(super) fn validate_elemental_mass_fraction_ledger(
    catalog: &MaterialCatalog,
    inputs: Vec<(&MaterialDefinitionReference, MaterialQuantity)>,
    outputs: Vec<(&MaterialDefinitionReference, MaterialQuantity)>,
    declared: &[TransformationConstituentBalance],
) -> Result<(), TransformationEvaluationReason> {
    fn accumulate(
        catalog: &MaterialCatalog,
        material_id: &MaterialDefinitionId,
        material_version: u32,
        mass: f64,
        totals: &mut std::collections::BTreeMap<String, f64>,
    ) -> Result<(), TransformationEvaluationReason> {
        let definition = catalog.resolve_definition(material_id, material_version)
            .ok_or(TransformationEvaluationReason::MaterialDefinitionNotInCatalog)?;
        match definition.composition() {
            Some(MaterialComposition::ChemicallyDefined(composition)) => {
                let elemental = composition.elemental_mass_composition()
                    .ok_or(TransformationEvaluationReason::MaterialCompositionUnresolved)?;
                for fraction in elemental.fractions() {
                    *totals.entry(fraction.element_symbol().to_owned()).or_default()
                        += mass * fraction.mass_fraction().value();
                }
            }
            Some(MaterialComposition::Heterogeneous(composition))
                if composition.characterization() == CompositionCharacterization::Complete => {
                    for constituent in composition.constituents() {
                        accumulate(catalog, constituent.material_id(), constituent.material_version(),
                            mass * constituent.mass_fraction().value(), totals)?;
                    }
                }
            Some(MaterialComposition::Heterogeneous(_)) | None => {
                return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
            }
        }
        Ok(())
    }
    fn totals(
        catalog: &MaterialCatalog,
        effects: Vec<(&MaterialDefinitionReference, MaterialQuantity)>,
    ) -> Result<std::collections::BTreeMap<String, f64>, TransformationEvaluationReason> {
        let mut totals = std::collections::BTreeMap::<String, f64>::new();
        for (material, quantity) in effects {
            let MaterialQuantity::Mass(mass) = quantity else {
                return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
            };
            accumulate(catalog, material.material_id(), material.material_version(), mass.value(), &mut totals)?;
        }
        Ok(totals)
    }
    let input_totals = totals(catalog, inputs)?;
    let output_totals = totals(catalog, outputs)?;
    if input_totals != output_totals {
        return Err(TransformationEvaluationReason::ConstituentImbalance);
    }
    validate_declared_mass_constituent_totals(&input_totals, &output_totals, declared)
}

pub(super) fn validate_declared_mass_constituent_totals(
    input_totals: &std::collections::BTreeMap<String, f64>,
    output_totals: &std::collections::BTreeMap<String, f64>,
    declared: &[TransformationConstituentBalance],
) -> Result<(), TransformationEvaluationReason> {
    if declared.len() != input_totals.len() {
        return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
    }
    for (constituent, input_total) in input_totals {
        let balance = declared.iter().find(|balance| balance.constituent_id() == constituent)
            .ok_or(TransformationEvaluationReason::ConstituentLedgerMismatch)?;
        let (MaterialQuantity::Mass(input), MaterialQuantity::Mass(output)) =
            (balance.input_quantity(), balance.output_quantity())
        else { return Err(TransformationEvaluationReason::ConstituentLedgerMismatch); };
        if input.value() != *input_total || output.value() != output_totals[constituent] || input != output {
            return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
        }
    }
    Ok(())
}

pub(super) fn validate_elemental_constituent_ledger(
    catalog: &MaterialCatalog,
    proposal: &TransformationProposal,
) -> Result<(), TransformationEvaluationReason> {
    if proposal.material_transfers().iter().any(|transfer| {
        matches!(transfer.input_quantity(), MaterialQuantity::Mass(_))
            || matches!(transfer.output_quantity(), MaterialQuantity::Mass(_))
    }) {
        return validate_mass_fraction_constituent_ledger(
            catalog,
            proposal.material_transfers().iter()
                .map(|transfer| (transfer.input_material(), transfer.input_quantity()))
                .collect(),
            proposal.material_transfers().iter()
                .map(|transfer| (transfer.output_material(), transfer.output_quantity()))
                .collect(),
            proposal.constituent_balances(),
        );
    }
    let mut input_elements = std::collections::BTreeMap::<String, f64>::new();
    let mut output_elements = std::collections::BTreeMap::<String, f64>::new();
    for transfer in proposal.material_transfers() {
        let MaterialQuantity::Amount(input_amount) = transfer.input_quantity() else {
            return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
        };
        let MaterialQuantity::Amount(output_amount) = transfer.output_quantity() else {
            return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
        };
        let input_definition = catalog.resolve_definition(
            transfer.input_material().material_id(),
            transfer.input_material().material_version(),
        ).ok_or(TransformationEvaluationReason::MaterialDefinitionNotInCatalog)?;
        let output_definition = catalog.resolve_definition(
            transfer.output_material().material_id(),
            transfer.output_material().material_version(),
        ).ok_or(TransformationEvaluationReason::MaterialDefinitionNotInCatalog)?;
        let input_stoichiometry = match input_definition.composition() {
            Some(MaterialComposition::ChemicallyDefined(composition)) =>
                composition.elemental_stoichiometry().ok_or(
                    TransformationEvaluationReason::MaterialCompositionUnresolved,
                )?,
            _ => return Err(TransformationEvaluationReason::MaterialCompositionUnresolved),
        };
        let output_stoichiometry = match output_definition.composition() {
            Some(MaterialComposition::ChemicallyDefined(composition)) =>
                composition.elemental_stoichiometry().ok_or(
                    TransformationEvaluationReason::MaterialCompositionUnresolved,
                )?,
            _ => return Err(TransformationEvaluationReason::MaterialCompositionUnresolved),
        };
        for element in input_stoichiometry {
            *input_elements.entry(element.element_symbol().to_owned()).or_default()
                += input_amount.value() * element.amount();
        }
        for element in output_stoichiometry {
            *output_elements.entry(element.element_symbol().to_owned()).or_default()
                += output_amount.value() * element.amount();
        }
    }
    if input_elements != output_elements {
        return Err(TransformationEvaluationReason::ConstituentImbalance);
    }
    let declared = proposal.constituent_balances();
    if declared.len() != input_elements.len() {
        return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
    }
    for (element, input_total) in &input_elements {
        let balance = declared.iter().find(|balance| balance.constituent_id() == element)
            .ok_or(TransformationEvaluationReason::ConstituentLedgerMismatch)?;
        let (MaterialQuantity::Amount(input), MaterialQuantity::Amount(output)) =
            (balance.input_quantity(), balance.output_quantity())
        else {
            return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
        };
        if input.value() != *input_total
            || output.value() != output_elements[element]
            || input != output
        {
            return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
        }
    }
    Ok(())
}

pub(super) fn validate_elemental_constituent_ledger_from_ports(
    catalog: &MaterialCatalog,
    proposal: &TransformationProposal,
) -> Result<(), TransformationEvaluationReason> {
    if proposal.input_effects().iter().any(|effect| matches!(effect.quantity(), MaterialQuantity::Mass(_)))
        || proposal.output_effects().iter().any(|effect| matches!(effect.quantity(), MaterialQuantity::Mass(_)))
    {
        return validate_mass_fraction_constituent_ledger(
            catalog,
            proposal.input_effects().iter()
                .map(|effect| (effect.material(), effect.quantity()))
                .collect(),
            proposal.output_effects().iter()
                .map(|effect| (effect.material(), effect.quantity()))
                .collect(),
            proposal.constituent_balances(),
        );
    }
    let mut input_elements = std::collections::BTreeMap::<String, f64>::new();
    let mut output_elements = std::collections::BTreeMap::<String, f64>::new();
    for (material, quantity) in proposal.input_effects().iter()
        .map(|effect| (effect.material(), effect.quantity()))
    {
        let MaterialQuantity::Amount(amount) = quantity else {
            return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
        };
        let definition = catalog.resolve_definition(material.material_id(), material.material_version())
            .ok_or(TransformationEvaluationReason::MaterialDefinitionNotInCatalog)?;
        let stoichiometry = match definition.composition() {
            Some(MaterialComposition::ChemicallyDefined(composition)) =>
                composition.elemental_stoichiometry().ok_or(TransformationEvaluationReason::MaterialCompositionUnresolved)?,
            _ => return Err(TransformationEvaluationReason::MaterialCompositionUnresolved),
        };
        for element in stoichiometry {
            *input_elements.entry(element.element_symbol().to_owned()).or_default()
                += amount.value() * element.amount();
        }
    }
    for (material, quantity) in proposal.output_effects().iter()
        .map(|effect| (effect.material(), effect.quantity()))
    {
        let MaterialQuantity::Amount(amount) = quantity else {
            return Err(TransformationEvaluationReason::MaterialCompositionUnresolved);
        };
        let definition = catalog.resolve_definition(material.material_id(), material.material_version())
            .ok_or(TransformationEvaluationReason::MaterialDefinitionNotInCatalog)?;
        let stoichiometry = match definition.composition() {
            Some(MaterialComposition::ChemicallyDefined(composition)) =>
                composition.elemental_stoichiometry().ok_or(TransformationEvaluationReason::MaterialCompositionUnresolved)?,
            _ => return Err(TransformationEvaluationReason::MaterialCompositionUnresolved),
        };
        for element in stoichiometry {
            *output_elements.entry(element.element_symbol().to_owned()).or_default()
                += amount.value() * element.amount();
        }
    }
    if input_elements != output_elements {
        return Err(TransformationEvaluationReason::ConstituentImbalance);
    }
    let declared = proposal.constituent_balances();
    if declared.len() != input_elements.len() {
        return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
    }
    for (element, input_total) in &input_elements {
        let balance = declared.iter().find(|balance| balance.constituent_id() == element)
            .ok_or(TransformationEvaluationReason::ConstituentLedgerMismatch)?;
        let (MaterialQuantity::Amount(input), MaterialQuantity::Amount(output)) =
            (balance.input_quantity(), balance.output_quantity())
        else {
            return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
        };
        if input.value() != *input_total || output.value() != output_elements[element] || input != output {
            return Err(TransformationEvaluationReason::ConstituentLedgerMismatch);
        }
    }
    Ok(())
}
