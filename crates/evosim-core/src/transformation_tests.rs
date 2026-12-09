
    use super::*;
    use crate::{
        identity::{CatalogVersionId, MaterialDefinitionId, OperationRequestId},
        material::{ChemicalComposition, CompositionCharacterization, ElementalMassComposition, ElementalMassFraction, ElementalStoichiometricAmount, HeterogeneousComposition, MaterialCatalog, MaterialComposition, MaterialConstituentFraction, MaterialDefinition, MaterialInventoryEntry, MaterialMassFraction},
        resolution::{AdaptiveMaterialPool, CompositionEvidence, MixedResolutionPool},
        request::OperationRequestOrigin,
    };

    fn definition() -> TransformationDefinition {
        let profile = ProfileId::new("profile:d1-engine-test").unwrap();
        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap();
        TransformationDefinition::new(
            TransformationDefinitionId::new("mvs.glucose.selective_passive_uptake").unwrap(),
            1,
            profile,
            TransformationFunctionalCategory::AcquisitionAndRelease,
            "Move compatible glucose from a local environmental patch into R6 without conversion.",
            vec![TransformationInputPort::new(
                "environment-glucose",
                TransformationAccountingLocation::EnvironmentalMaterial,
                material.clone(),
                MaterialQuantityBasis::AmountOfSubstance,
                true,
                TransformationInputDisposition::Transferred,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "r6-glucose",
                TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
                material,
                MaterialQuantityBasis::AmountOfSubstance,
                true,
                TransformationOutputKind::TransferredMaterial,
            ).unwrap()],
            vec![],
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::IdentityPreservingTransfer,
            TransformationAtpSpecification::Neutral,
        ).unwrap()
    }

    fn request(definition: &TransformationDefinition) -> OperationRequest {
        OperationRequest::new(
            OperationRequestId::new("request:d1-engine-test").unwrap(),
            definition.id().clone(),
            definition.version_label(),
            OperationRequestOrigin::External { context: "shared engine test".into() },
            vec!["patch:1/glucose".into()],
            vec!["organism:1/R6".into()],
        ).unwrap()
    }

    fn proposal(definition: &TransformationDefinition, snapshot: &SnapshotId) -> TransformationProposal {
        TransformationProposal::new(
            OperationRequestId::new("request:d1-engine-test").unwrap(),
            definition.id().clone(),
            definition.version(),
            snapshot.clone(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap()),
            vec![TransformationMaterialTransfer::new(
                "environment-glucose",
                "r6-glucose",
                "patch:1",
                "organism:1",
                MaterialDefinitionReference::new(
                    MaterialDefinitionId::new("material:glucose").unwrap(), 1,
                ).unwrap(),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap()),
            ).unwrap()],
            vec![],
            TransformationAtpEffect::neutral(),
        ).unwrap()
    }

    #[test]
    fn resolution_contract_accepts_identified_material_in_a_mixed_pool() {
        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap();
        let entry = MaterialInventoryEntry::new(
            material.material_id().clone(), material.material_version(),
            MaterialQuantity::Mass(MassKg::new(0.5).unwrap()),
        ).unwrap();
        let mixed = MixedResolutionPool::new(
            vec![entry], MassKg::new(0.5).unwrap(),
            CompositionEvidence::new("evidence:mixed-resolution-test", "identified substrate remains exact").unwrap(),
        ).unwrap();
        let requirement = TransformationResolutionRequirement::identified_material();
        assert!(validate_resource_pool_resolution(
            &ResourcePoolContents::Mixed(mixed.clone()), &material, requirement,
        ).is_ok());
        let unknown = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:unknown").unwrap(), 1,
        ).unwrap();
        assert!(matches!(
            validate_resource_pool_resolution(&ResourcePoolContents::Mixed(mixed), &unknown, requirement),
            Err(ResolutionValidationFailure::Deferred(
                TransformationEvaluationReason::InputMaterialUnidentified,
            )),
        ));
    }

    #[test]
    fn output_resolution_contract_allows_empty_and_mixed_identified_destinations() {
        let requirement = TransformationResolutionRequirement::identified_material();
        assert!(validate_resource_pool_output_resolution(
            &ResourcePoolContents::ExplicitlyAbsent, requirement,
        ).is_ok());
        let material = MaterialDefinitionId::new("material:output-identified").unwrap();
        let entry = MaterialInventoryEntry::new(
            material, 1, MaterialQuantity::Mass(MassKg::new(0.5).unwrap()),
        ).unwrap();
        let mixed = MixedResolutionPool::new(
            vec![entry], MassKg::new(0.5).unwrap(),
            CompositionEvidence::new("evidence:output-resolution-test", "known destination plus unknown remainder").unwrap(),
        ).unwrap();
        assert!(validate_resource_pool_output_resolution(
            &ResourcePoolContents::Mixed(mixed), requirement,
        ).is_ok());
    }

    #[test]
    fn output_resolution_contract_requests_refinement_for_aggregate_destination() {
        let requirement = TransformationResolutionRequirement::identified_material();
        let adaptive = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
            None,
        ).unwrap();
        assert!(matches!(
            validate_resource_pool_output_resolution(&ResourcePoolContents::Adaptive(adaptive), requirement),
            Err(ResolutionValidationFailure::Deferred(
                TransformationEvaluationReason::OutputRefinementRequired,
            )),
        ));
    }

    #[test]
    fn resolution_contract_defers_when_detailed_chemical_species_are_required() {
        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap();
        let entry = MaterialInventoryEntry::new(
            material.material_id().clone(), material.material_version(),
            MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
        ).unwrap();
        let requirement = TransformationResolutionRequirement::new(
            ResolutionLevel::DetailedChemicalSpecies,
            InsufficientResolutionAction::RequireRefinement,
        );
        assert!(matches!(
            validate_resource_pool_resolution(
                &ResourcePoolContents::Present(vec![entry]), &material, requirement,
            ),
            Err(ResolutionValidationFailure::Deferred(
                TransformationEvaluationReason::DetailedChemicalResolutionUnavailable,
            )),
        ));
    }

    #[test]
    fn material_input_ports_cannot_declare_a_requirement_below_identified_resolution() {
        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap();
        let port = TransformationInputPort::new(
            "substrate", TransformationAccountingLocation::OrganismResourcePool(
                InternalResourceType::UsableCarbohydrates,
            ), material, MaterialQuantityBasis::Mass, true,
            TransformationInputDisposition::Consumed,
        ).unwrap();
        assert_eq!(
            port.with_resolution_requirement(TransformationResolutionRequirement::new(
                ResolutionLevel::AggregatePool, InsufficientResolutionAction::RequireRefinement,
            )),
            Err(TransformationDefinitionError::InvalidResolutionRequirement),
        );
    }

    #[test]
    fn shared_engine_validates_independent_multi_input_and_multi_output_ports() {
        let profile = ProfileId::new("profile:multi-port-test").unwrap();
        let input_a_id = MaterialDefinitionId::new("material:input-a").unwrap();
        let input_b_id = MaterialDefinitionId::new("material:input-b").unwrap();
        let product_id = MaterialDefinitionId::new("material:product").unwrap();
        let coproduct_id = MaterialDefinitionId::new("material:coproduct").unwrap();
        let input_a = MaterialDefinitionReference::new(input_a_id.clone(), 1).unwrap();
        let input_b = MaterialDefinitionReference::new(input_b_id.clone(), 1).unwrap();
        let product = MaterialDefinitionReference::new(product_id.clone(), 1).unwrap();
        let coproduct = MaterialDefinitionReference::new(coproduct_id.clone(), 1).unwrap();
        let chemically_defined = |id: &str, symbol: &str| {
            MaterialDefinition::new(MaterialDefinitionId::new(id).unwrap(), 1, id)
                .unwrap()
                .with_composition(MaterialComposition::ChemicallyDefined(
                    ChemicalComposition::new(
                        id,
                        Some(vec![ElementalStoichiometricAmount::new(symbol, 2.0).unwrap()]),
                    ).unwrap(),
                ))
        };
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:multi-port-test").unwrap(),
            vec![
                chemically_defined("material:input-a", "C"),
                chemically_defined("material:input-b", "H"),
                chemically_defined("material:product", "C"),
                chemically_defined("material:coproduct", "H"),
            ],
            vec![],
        ).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.multi-port-conversion").unwrap(),
            1, profile.clone(), TransformationFunctionalCategory::BreakdownAndConversion,
            "Test independently represented inputs and outputs.",
            vec![
                TransformationInputPort::new("a", TransformationAccountingLocation::OrganismAcquiredMaterial, input_a.clone(), MaterialQuantityBasis::AmountOfSubstance, true, TransformationInputDisposition::Consumed).unwrap(),
                TransformationInputPort::new("b", TransformationAccountingLocation::OrganismAcquiredMaterial, input_b.clone(), MaterialQuantityBasis::AmountOfSubstance, true, TransformationInputDisposition::Consumed).unwrap(),
            ],
            vec![
                TransformationOutputPort::new("product", TransformationAccountingLocation::OrganismProductInventory, product.clone(), MaterialQuantityBasis::AmountOfSubstance, true, TransformationOutputKind::Product).unwrap(),
                TransformationOutputPort::new("coproduct", TransformationAccountingLocation::OrganismProductInventory, coproduct.clone(), MaterialQuantityBasis::AmountOfSubstance, true, TransformationOutputKind::Coproduct).unwrap(),
            ],
            vec![], TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let request = OperationRequest::new(
            OperationRequestId::new("request:multi-port-test").unwrap(),
            definition.id().clone(), definition.version_label(),
            OperationRequestOrigin::External { context: "multi-port validator regression".into() },
            vec!["organism:1/acquired".into()],
            vec!["organism:1/products".into()],
        ).unwrap();
        let snapshot = SnapshotId::new("snapshot:multi-port-test").unwrap();
        let extent = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
        let two = MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap());
        let proposal = TransformationProposal::new_with_port_effects(
            request.id().clone(), definition.id().clone(), 1, snapshot.clone(), extent,
            vec![
                TransformationInputEffect::new("a", "organism:1/acquired", input_a, extent).unwrap(),
                TransformationInputEffect::new("b", "organism:1/acquired", input_b, extent).unwrap(),
            ],
            vec![
                TransformationOutputEffect::new("product", "organism:1/products", product, extent).unwrap(),
                TransformationOutputEffect::new("coproduct", "organism:1/products", coproduct, extent).unwrap(),
            ],
            vec![
                TransformationConstituentBalance::new("C", two, two).unwrap(),
                TransformationConstituentBalance::new("H", two, two).unwrap(),
            ],
            TransformationAtpEffect::neutral(),
        ).unwrap();
        let context = TransformationEvaluationContext::new(&profile, &snapshot, Some(&catalog));
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context, TransformationRuleResult::proposed(proposal.clone()),
        );
        assert!(evaluation.is_proposed(), "{:?}", evaluation.reason());

        let mut wrong_extent = proposal.clone();
        wrong_extent.output_effects[1].quantity = two;
        let rejected = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(wrong_extent),
        );
        assert_eq!(
            rejected.reason(),
            Some(TransformationEvaluationReason::StoichiometricExtentMismatch),
        );

        let mut duplicate_output = proposal.clone();
        duplicate_output.output_effects[1].port_id = "product".to_owned();
        duplicate_output.output_effects[1].material =
            duplicate_output.output_effects[0].material.clone();
        let rejected = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(duplicate_output),
        );
        assert_eq!(
            rejected.reason(),
            Some(TransformationEvaluationReason::DuplicatePortEffect),
        );

        let mut missing_coproduct = proposal;
        missing_coproduct.output_effects.pop();
        let rejected = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(missing_coproduct),
        );
        assert_eq!(
            rejected.reason(),
            Some(TransformationEvaluationReason::MissingRequiredPortTransfer),
        );
    }

    #[test]
    fn shared_engine_balances_complete_heterogeneous_mass_fraction_compositions() {
        let profile = ProfileId::new("profile:mass-fraction-test").unwrap();
        let source_id = MaterialDefinitionId::new("material:composite-source").unwrap();
        let a_id = MaterialDefinitionId::new("material:constituent-a").unwrap();
        let b_id = MaterialDefinitionId::new("material:constituent-b").unwrap();
        let nested_id = MaterialDefinitionId::new("material:nested-composite").unwrap();
        let constituent = |id: MaterialDefinitionId, fraction: f64| {
            MaterialConstituentFraction::new(
                id, 1, MaterialMassFraction::new(fraction).unwrap(),
            ).unwrap()
        };
        let heterogeneous = |constituents| {
            MaterialComposition::Heterogeneous(
                HeterogeneousComposition::new(CompositionCharacterization::Complete, constituents).unwrap(),
            )
        };
        let source = MaterialDefinition::new(source_id.clone(), 1, "composite source").unwrap()
            .with_composition(heterogeneous(vec![
                constituent(nested_id.clone(), 0.5), constituent(a_id.clone(), 0.5),
            ]));
        let nested = MaterialDefinition::new(nested_id, 1, "nested composite").unwrap()
            .with_composition(heterogeneous(vec![
                constituent(a_id.clone(), 0.5), constituent(b_id.clone(), 0.5),
            ]));
        let chemical_leaf = |id: MaterialDefinitionId, name: &str| {
            MaterialDefinition::new(id, 1, name).unwrap()
                .with_composition(MaterialComposition::ChemicallyDefined(
                    ChemicalComposition::new(name, None).unwrap(),
                ))
        };
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:mass-fraction-test").unwrap(),
            vec![
                source, nested,
                chemical_leaf(a_id.clone(), "constituent-a"),
                chemical_leaf(b_id.clone(), "constituent-b"),
            ],
            vec![],
        ).unwrap();
        let source_ref = MaterialDefinitionReference::new(source_id, 1).unwrap();
        let product_a_ref = MaterialDefinitionReference::new(a_id.clone(), 1).unwrap();
        let product_b_ref = MaterialDefinitionReference::new(b_id.clone(), 1).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.mass-fraction-conversion").unwrap(),
            1, profile.clone(), TransformationFunctionalCategory::BreakdownAndConversion,
            "Partition a completely characterized composite by its declared mass fractions.",
            vec![TransformationInputPort::new(
                "source", TransformationAccountingLocation::OrganismAcquiredMaterial,
                source_ref.clone(), MaterialQuantityBasis::Mass, true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![
                TransformationOutputPort::new(
                    "product-a", TransformationAccountingLocation::OrganismProductInventory,
                    product_a_ref.clone(), MaterialQuantityBasis::Mass, true,
                    TransformationOutputKind::Product,
                ).unwrap().with_stoichiometric_coefficient(RationalCoefficient::new(3, 4).unwrap()).unwrap(),
                TransformationOutputPort::new(
                    "product-b", TransformationAccountingLocation::OrganismProductInventory,
                    product_b_ref.clone(), MaterialQuantityBasis::Mass, true,
                    TransformationOutputKind::Coproduct,
                ).unwrap().with_stoichiometric_coefficient(RationalCoefficient::new(1, 4).unwrap()).unwrap(),
            ],
            vec![], TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let request = OperationRequest::new(
            OperationRequestId::new("request:mass-fraction-test").unwrap(),
            definition.id().clone(), definition.version_label(),
            OperationRequestOrigin::External { context: "mass-fraction accounting regression".into() },
            vec!["organism:1/acquired".into()], vec!["organism:1/products".into()],
        ).unwrap();
        let snapshot = SnapshotId::new("snapshot:mass-fraction-test").unwrap();
        let mass = |value| MaterialQuantity::Mass(MassKg::new(value).unwrap());
        let proposal = TransformationProposal::new_with_port_effects(
            request.id().clone(), definition.id().clone(), 1, snapshot.clone(), mass(1.0),
            vec![TransformationInputEffect::new("source", "organism:1/acquired", source_ref, mass(1.0)).unwrap()],
            vec![
                TransformationOutputEffect::new("product-a", "organism:1/products", product_a_ref, mass(0.75)).unwrap(),
                TransformationOutputEffect::new("product-b", "organism:1/products", product_b_ref, mass(0.25)).unwrap(),
            ],
            vec![
                TransformationConstituentBalance::new("material:constituent-a@v1", mass(0.75), mass(0.75)).unwrap(),
                TransformationConstituentBalance::new("material:constituent-b@v1", mass(0.25), mass(0.25)).unwrap(),
            ],
            TransformationAtpEffect::neutral(),
        ).unwrap();
        let context = TransformationEvaluationContext::new(&profile, &snapshot, Some(&catalog));
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context, TransformationRuleResult::proposed(proposal.clone()),
        );
        assert!(evaluation.is_proposed(), "{:?}", evaluation.reason());

        let mut incorrect_ledger = proposal.clone();
        incorrect_ledger.constituent_balances[0].output_quantity = mass(0.70);
        let rejected = TransformationEngine::evaluate(
            &definition, &request, &context, TransformationRuleResult::proposed(incorrect_ledger),
        );
        assert_eq!(rejected.reason(), Some(TransformationEvaluationReason::ConstituentLedgerMismatch));

        let partial_source = MaterialDefinition::new(
            MaterialDefinitionId::new("material:composite-source").unwrap(), 1, "partial composite source",
        ).unwrap().with_composition(MaterialComposition::Heterogeneous(
            HeterogeneousComposition::new(CompositionCharacterization::Partial, vec![
                constituent(a_id.clone(), 0.5), constituent(b_id.clone(), 0.25),
            ]).unwrap(),
        ));
        let partial_catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:partial-mass-fraction-test").unwrap(),
            vec![
                partial_source,
                MaterialDefinition::new(a_id.clone(), 1, "constituent A").unwrap()
                    .with_composition(MaterialComposition::ChemicallyDefined(
                        ChemicalComposition::new("constituent-a", None).unwrap(),
                    )),
                MaterialDefinition::new(b_id, 1, "constituent B").unwrap()
                    .with_composition(MaterialComposition::ChemicallyDefined(
                        ChemicalComposition::new("constituent-b", None).unwrap(),
                    )),
            ],
            vec![],
        ).unwrap();
        let partial_context = TransformationEvaluationContext::new(&profile, &snapshot, Some(&partial_catalog));
        let partial_rejected = TransformationEngine::evaluate(
            &definition, &request, &partial_context, TransformationRuleResult::proposed(proposal),
        );
        assert_eq!(
            partial_rejected.reason(),
            Some(TransformationEvaluationReason::MaterialCompositionUnresolved),
        );
    }

    #[test]
    fn mass_basis_elemental_composition_balances_chemical_conversion_without_molecular_weights() {
        let fractions = |carbon: f64, hydrogen: f64, oxygen: f64| {
            ElementalMassComposition::new(vec![
                ElementalMassFraction::new("C", MaterialMassFraction::new(carbon).unwrap()).unwrap(),
                ElementalMassFraction::new("H", MaterialMassFraction::new(hydrogen).unwrap()).unwrap(),
                ElementalMassFraction::new("O", MaterialMassFraction::new(oxygen).unwrap()).unwrap(),
            ], "source:elemental-mass-regression", "directly declared synthetic regression composition").unwrap()
        };
        let chemical = |id: &str, name: &str, composition: ElementalMassComposition| {
            MaterialDefinition::new(MaterialDefinitionId::new(id).unwrap(), 1, name).unwrap()
                .with_composition(MaterialComposition::ChemicallyDefined(
                    ChemicalComposition::new(name, None).unwrap().with_elemental_mass_composition(composition),
                ))
        };
        let source_id = MaterialDefinitionId::new("material:mass-element-source").unwrap();
        let product_id = MaterialDefinitionId::new("material:mass-element-product").unwrap();
        let unbalanced_id = MaterialDefinitionId::new("material:mass-element-unbalanced").unwrap();
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:elemental-mass-balance").unwrap(),
            vec![
                chemical("material:mass-element-source", "source", fractions(0.4, 0.1, 0.5)),
                chemical("material:mass-element-product", "balanced product", fractions(0.4, 0.1, 0.5)),
                chemical("material:mass-element-unbalanced", "unbalanced product", fractions(0.4, 0.09, 0.51)),
            ],
            vec![],
        ).unwrap();
        let source_ref = MaterialDefinitionReference::new(source_id, 1).unwrap();
        let product_ref = MaterialDefinitionReference::new(product_id, 1).unwrap();
        let unbalanced_ref = MaterialDefinitionReference::new(unbalanced_id, 1).unwrap();
        let mass = |value| MaterialQuantity::Mass(MassKg::new(value).unwrap());
        let declared = vec![
            TransformationConstituentBalance::new("C", mass(0.4), mass(0.4)).unwrap(),
            TransformationConstituentBalance::new("H", mass(0.1), mass(0.1)).unwrap(),
            TransformationConstituentBalance::new("O", mass(0.5), mass(0.5)).unwrap(),
        ];
        assert_eq!(
            validate_mass_fraction_constituent_ledger(
                &catalog, vec![(&source_ref, mass(1.0))], vec![(&product_ref, mass(1.0))], &declared,
            ),
            Ok(()),
        );
        assert_eq!(
            validate_mass_fraction_constituent_ledger(
                &catalog, vec![(&source_ref, mass(1.0))], vec![(&unbalanced_ref, mass(1.0))], &declared,
            ),
            Err(TransformationEvaluationReason::ConstituentImbalance),
        );

        // Exercise the same mass-basis conservation through the public shared engine path.
        let profile = ProfileId::new("profile:elemental-mass-engine").unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.elemental-mass-conversion").unwrap(),
            1, profile.clone(), TransformationFunctionalCategory::BreakdownAndConversion,
            "Convert a mass-basis source while conserving its directly characterized elemental masses.",
            vec![TransformationInputPort::new(
                "source", TransformationAccountingLocation::OrganismAcquiredMaterial,
                source_ref.clone(), MaterialQuantityBasis::Mass, true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "product", TransformationAccountingLocation::OrganismProductInventory,
                product_ref.clone(), MaterialQuantityBasis::Mass, true,
                TransformationOutputKind::Product,
            ).unwrap()],
            vec![], TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let request = OperationRequest::new(
            OperationRequestId::new("request:elemental-mass-engine").unwrap(),
            definition.id().clone(), definition.version_label(),
            OperationRequestOrigin::External { context: "elemental mass-basis regression".into() },
            vec!["organism:1/acquired".into()], vec!["organism:1/products".into()],
        ).unwrap();
        let snapshot = SnapshotId::new("snapshot:elemental-mass-engine").unwrap();
        let proposal = TransformationProposal::new_with_port_effects(
            request.id().clone(), definition.id().clone(), 1, snapshot.clone(), mass(1.0),
            vec![TransformationInputEffect::new("source", "organism:1/acquired", source_ref, mass(1.0)).unwrap()],
            vec![TransformationOutputEffect::new("product", "organism:1/products", product_ref, mass(1.0)).unwrap()],
            declared.clone(), TransformationAtpEffect::neutral(),
        ).unwrap();
        let context = TransformationEvaluationContext::new(&profile, &snapshot, Some(&catalog));
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context, TransformationRuleResult::proposed(proposal),
        );
        assert!(evaluation.is_proposed(), "{:?}", evaluation.reason());

        let unbalanced_definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.elemental-mass-conversion-unbalanced").unwrap(),
            1, profile.clone(), TransformationFunctionalCategory::BreakdownAndConversion,
            "Reject a mass-basis product whose elemental mass composition is not conserved.",
            vec![TransformationInputPort::new(
                "source", TransformationAccountingLocation::OrganismAcquiredMaterial,
                MaterialDefinitionReference::new(MaterialDefinitionId::new("material:mass-element-source").unwrap(), 1).unwrap(),
                MaterialQuantityBasis::Mass, true, TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "unbalanced-product", TransformationAccountingLocation::OrganismProductInventory,
                unbalanced_ref.clone(), MaterialQuantityBasis::Mass, true,
                TransformationOutputKind::Product,
            ).unwrap()],
            vec![], TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let unbalanced_request = OperationRequest::new(
            OperationRequestId::new("request:elemental-mass-engine-unbalanced").unwrap(),
            unbalanced_definition.id().clone(), unbalanced_definition.version_label(),
            OperationRequestOrigin::External { context: "elemental mass-basis imbalance regression".into() },
            vec!["organism:1/acquired".into()], vec!["organism:1/products".into()],
        ).unwrap();
        let unbalanced_proposal = TransformationProposal::new_with_port_effects(
            unbalanced_request.id().clone(), unbalanced_definition.id().clone(), 1,
            snapshot.clone(), mass(1.0),
            vec![TransformationInputEffect::new(
                "source", "organism:1/acquired",
                MaterialDefinitionReference::new(MaterialDefinitionId::new("material:mass-element-source").unwrap(), 1).unwrap(),
                mass(1.0),
            ).unwrap()],
            vec![TransformationOutputEffect::new(
                "unbalanced-product", "organism:1/products", unbalanced_ref, mass(1.0),
            ).unwrap()],
            declared, TransformationAtpEffect::neutral(),
        ).unwrap();
        let rejected = TransformationEngine::evaluate(
            &unbalanced_definition, &unbalanced_request, &context,
            TransformationRuleResult::proposed(unbalanced_proposal),
        );
        assert_eq!(rejected.reason(), Some(TransformationEvaluationReason::ConstituentImbalance));
    }

    #[test]
    fn shared_engine_balances_multiple_mass_basis_inputs_and_products() {
        let profile = ProfileId::new("profile:multiport-elemental-mass").unwrap();
        let mass_fraction = |value| MaterialMassFraction::new(value).unwrap();
        let elemental = |pairs: &[(&str, f64)]| ElementalMassComposition::new(
            pairs.iter().map(|(symbol, value)| ElementalMassFraction::new(*symbol, mass_fraction(*value)).unwrap()).collect(),
            "source:multiport-elemental-mass-regression",
            "synthetic directly declared elemental mass composition",
        ).unwrap();
        let chemical = |id: &str, name: &str, pairs: &[(&str, f64)]| MaterialDefinition::new(
            MaterialDefinitionId::new(id).unwrap(), 1, name,
        ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
            ChemicalComposition::new(name, None).unwrap().with_elemental_mass_composition(elemental(pairs)),
        ));
        let a = chemical("material:multiport-input-a", "input A", &[("C", 0.5), ("H", 0.5)]);
        let b = chemical("material:multiport-input-b", "input B", &[("O", 0.5), ("N", 0.5)]);
        let c_product = chemical("material:multiport-product-c", "product C", &[("C", 0.5), ("O", 0.5)]);
        let d_product = chemical("material:multiport-product-d", "product D", &[("H", 0.5), ("N", 0.5)]);
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:multiport-elemental-mass").unwrap(),
            vec![a, b, c_product, d_product], vec![],
        ).unwrap();
        let a_ref = MaterialDefinitionReference::new(MaterialDefinitionId::new("material:multiport-input-a").unwrap(), 1).unwrap();
        let b_ref = MaterialDefinitionReference::new(MaterialDefinitionId::new("material:multiport-input-b").unwrap(), 1).unwrap();
        let c_ref = MaterialDefinitionReference::new(MaterialDefinitionId::new("material:multiport-product-c").unwrap(), 1).unwrap();
        let d_ref = MaterialDefinitionReference::new(MaterialDefinitionId::new("material:multiport-product-d").unwrap(), 1).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.multiport-elemental-mass-conversion").unwrap(),
            1, profile.clone(), TransformationFunctionalCategory::BreakdownAndConversion,
            "Recombine two material inputs into two products while conserving each elemental mass.",
            vec![
                TransformationInputPort::new("source-a", TransformationAccountingLocation::OrganismAcquiredMaterial, a_ref.clone(), MaterialQuantityBasis::Mass, true, TransformationInputDisposition::Consumed).unwrap(),
                TransformationInputPort::new("source-b", TransformationAccountingLocation::OrganismAcquiredMaterial, b_ref.clone(), MaterialQuantityBasis::Mass, true, TransformationInputDisposition::Consumed).unwrap(),
            ],
            vec![
                TransformationOutputPort::new("product-c", TransformationAccountingLocation::OrganismProductInventory, c_ref.clone(), MaterialQuantityBasis::Mass, true, TransformationOutputKind::Product).unwrap(),
                TransformationOutputPort::new("product-d", TransformationAccountingLocation::OrganismProductInventory, d_ref.clone(), MaterialQuantityBasis::Mass, true, TransformationOutputKind::Coproduct).unwrap(),
            ],
            vec![], TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let request = OperationRequest::new(
            OperationRequestId::new("request:multiport-elemental-mass").unwrap(),
            definition.id().clone(), definition.version_label(),
            OperationRequestOrigin::External { context: "multiport elemental mass regression".into() },
            vec!["organism:1/acquired".into()], vec!["organism:1/products".into()],
        ).unwrap();
        let snapshot = SnapshotId::new("snapshot:multiport-elemental-mass").unwrap();
        let mass = |value| MaterialQuantity::Mass(MassKg::new(value).unwrap());
        let proposal = TransformationProposal::new_with_port_effects(
            request.id().clone(), definition.id().clone(), 1, snapshot.clone(), mass(1.0),
            vec![
                TransformationInputEffect::new("source-a", "organism:1/acquired", a_ref, mass(1.0)).unwrap(),
                TransformationInputEffect::new("source-b", "organism:1/acquired", b_ref, mass(1.0)).unwrap(),
            ],
            vec![
                TransformationOutputEffect::new("product-c", "organism:1/products", c_ref, mass(1.0)).unwrap(),
                TransformationOutputEffect::new("product-d", "organism:1/products", d_ref, mass(1.0)).unwrap(),
            ],
            vec![
                TransformationConstituentBalance::new("C", mass(0.5), mass(0.5)).unwrap(),
                TransformationConstituentBalance::new("H", mass(0.5), mass(0.5)).unwrap(),
                TransformationConstituentBalance::new("O", mass(0.5), mass(0.5)).unwrap(),
                TransformationConstituentBalance::new("N", mass(0.5), mass(0.5)).unwrap(),
            ],
            TransformationAtpEffect::neutral(),
        ).unwrap();
        let context = TransformationEvaluationContext::new(&profile, &snapshot, Some(&catalog));
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context, TransformationRuleResult::proposed(proposal),
        );
        assert!(evaluation.is_proposed(), "{:?}", evaluation.reason());
    }

    #[test]
    fn mass_fraction_accounting_rejects_chemical_identity_changes_and_mixed_quantity_bases() {
        let chemical_id = MaterialDefinitionId::new("material:candidate-cysteine").unwrap();
        let chemical_ref = MaterialDefinitionReference::new(chemical_id.clone(), 1).unwrap();
        let mass = MaterialQuantity::Mass(MassKg::new(1.0).unwrap());
        let product_id = MaterialDefinitionId::new("material:cysteine-derived-product").unwrap();
        let product = MaterialDefinition::new(
            product_id.clone(), 1, "uncharacterized cysteine-derived product",
        ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
            ChemicalComposition::new("derived-product", None).unwrap(),
        ));
        let chemical_catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:chemical-mass-rejection").unwrap(),
            vec![
                MaterialDefinition::new(
                    MaterialDefinitionId::new("material:candidate-cysteine").unwrap(),
                    1, "candidate cysteine",
                ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
                    ChemicalComposition::new("cysteine", None).unwrap(),
                )),
                product,
            ],
            vec![],
        ).unwrap();
        let product_ref = MaterialDefinitionReference::new(product_id, 1).unwrap();
        assert_eq!(
            validate_mass_fraction_constituent_ledger(
                &chemical_catalog,
                vec![(&chemical_ref, mass)],
                vec![(&product_ref, mass)],
                &[],
            ),
            Err(TransformationEvaluationReason::ConstituentImbalance),
            "chemical identity changes must not be inferred from mass-fraction accounting",
        );

        let constituent_id = MaterialDefinitionId::new("material:mass-basis-constituent").unwrap();
        let mixture_id = MaterialDefinitionId::new("material:mass-basis-mixture").unwrap();
        let constituent = MaterialDefinition::new(
            constituent_id.clone(), 1, "mass-basis constituent",
        ).unwrap();
        let mixture = MaterialDefinition::new(
            mixture_id.clone(), 1, "mass-basis mixture",
        ).unwrap().with_composition(MaterialComposition::Heterogeneous(
            HeterogeneousComposition::new(
                CompositionCharacterization::Complete,
                vec![MaterialConstituentFraction::new(
                    constituent_id, 1, MaterialMassFraction::new(1.0).unwrap(),
                ).unwrap()],
            ).unwrap(),
        ));
        let mixture_catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:mixed-basis-rejection").unwrap(),
            vec![mixture, constituent],
            vec![],
        ).unwrap();
        let mixture_ref = MaterialDefinitionReference::new(mixture_id, 1).unwrap();
        assert_eq!(
            validate_mass_fraction_constituent_ledger(
                &mixture_catalog,
                vec![(&mixture_ref, mass)],
                vec![(&mixture_ref, MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()))],
                &[],
            ),
            Err(TransformationEvaluationReason::MaterialCompositionUnresolved),
            "one constituent ledger cannot silently combine mass and molar quantities",
        );

        let constituent_ref = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:mass-basis-constituent").unwrap(), 1,
        ).unwrap();
        assert_eq!(
            validate_mass_fraction_constituent_ledger(
                &mixture_catalog,
                vec![(&mixture_ref, mass)],
                vec![(&constituent_ref, mass)],
                &[],
            ),
            Err(TransformationEvaluationReason::MaterialCompositionUnresolved),
            "a material with no declared composition cannot be assumed to be a fully characterized leaf",
        );
    }

    #[test]
    fn shared_engine_validates_identity_preserving_transfer_and_neutral_atp() {
        let definition = definition();
        let request = request(&definition);
        let snapshot = SnapshotId::new("snapshot:1").unwrap();
        let context = TransformationEvaluationContext::new(definition.profile_id(), &snapshot, None);
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(proposal(&definition, &snapshot)),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Valid);
        assert_eq!(evaluation.outcome(), TransformationEvaluationOutcome::Proposed);
        assert!(evaluation.is_proposed());
    }

    #[test]
    fn shared_engine_rejects_proposal_from_another_snapshot() {
        let definition = definition();
        let request = request(&definition);
        let evaluated = SnapshotId::new("snapshot:1").unwrap();
        let current = SnapshotId::new("snapshot:2").unwrap();
        let context = TransformationEvaluationContext::new(definition.profile_id(), &current, None);
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(proposal(&definition, &evaluated)),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::SnapshotMismatch));
    }

    #[test]
    fn shared_engine_defers_definitions_without_kinetic_extent_rule() {
        let mut definition = definition();
        definition.kinetics = TransformationKineticSpecification::Unresolved;
        let request = request(&definition);
        let snapshot = SnapshotId::new("snapshot:1").unwrap();
        let context = TransformationEvaluationContext::new(definition.profile_id(), &snapshot, None);
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(proposal(&definition, &snapshot)),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Valid);
        assert_eq!(evaluation.outcome(), TransformationEvaluationOutcome::Deferred);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::KineticsUnresolved));
    }

    #[test]
    fn shared_engine_allows_explicit_atp_debit_for_identity_preserving_acquisition() {
        let mut definition = definition();
        definition.atp = TransformationAtpSpecification::PerExtent {
            consumed: RationalCoefficient::new(1, 10).unwrap(),
            produced: RationalCoefficient::new(0, 1).unwrap(),
        };
        let request = request(&definition);
        let snapshot = SnapshotId::new("snapshot:atp-coupled-uptake").unwrap();
        let mut proposal = proposal(&definition, &snapshot);
        proposal.atp_effect = TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.025).unwrap(),
            AmountOfSubstanceMol::new(0.0).unwrap(),
        );
        let context = TransformationEvaluationContext::new(definition.profile_id(), &snapshot, None);
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(proposal),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Valid);
        assert_eq!(evaluation.outcome(), TransformationEvaluationOutcome::Proposed);
        assert!(evaluation.is_proposed());
    }

    #[test]
    fn shared_engine_rejects_non_neutral_atp_for_neutral_transfer_definition() {
        let definition = definition();
        let request = request(&definition);
        let snapshot = SnapshotId::new("snapshot:1").unwrap();
        let mut proposal = proposal(&definition, &snapshot);
        proposal.atp_effect = TransformationAtpEffect::new(
            AmountOfSubstanceMol::new(0.0).unwrap(),
            AmountOfSubstanceMol::new(0.5).unwrap(),
        );
        let context = TransformationEvaluationContext::new(definition.profile_id(), &snapshot, None);
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(proposal),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::AtpEffectMismatch));
    }

    #[test]
    fn shared_engine_rejects_reusing_one_port_for_multiple_material_effects() {
        let definition = d2_definition();
        let request = d2_request(&definition);
        let snapshot = SnapshotId::new("snapshot:d2").unwrap();
        let mut proposal = d2_proposal(&definition, &snapshot, 0.5, true, 0.5);
        let effect = proposal.material_transfers()[0].clone();
        proposal.material_transfers = vec![effect.clone(), effect];
        let catalog = d2_material_catalog();
        let context = TransformationEvaluationContext::new(
            definition.profile_id(), &snapshot, Some(&catalog),
        );
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(proposal),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::DuplicatePortEffect));
    }

    #[test]
    fn shared_engine_rejects_unequal_identity_transfer_extent() {
        let definition = definition();
        let request = request(&definition);
        let snapshot = SnapshotId::new("snapshot:1").unwrap();
        let mut proposal = proposal(&definition, &snapshot);
        proposal.extent = MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap());
        let context = TransformationEvaluationContext::new(definition.profile_id(), &snapshot, None);
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(proposal),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::StoichiometricExtentMismatch));
    }
    fn d2_definition() -> TransformationDefinition {
        let profile = ProfileId::new("profile:d2-engine-test").unwrap();
        let glucose = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap();
        let lactate = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:lactate-equivalent").unwrap(), 1,
        ).unwrap();
        TransformationDefinition::new(
            TransformationDefinitionId::new("mvs.carbon.homolactic_fermentation").unwrap(),
            1,
            profile,
            TransformationFunctionalCategory::BreakdownAndConversion,
            "Convert one glucose-equivalent into two lactate-equivalents and two ATP.",
            vec![TransformationInputPort::new(
                "r6-glucose",
                TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
                glucose,
                MaterialQuantityBasis::AmountOfSubstance,
                true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "lactate-product",
                TransformationAccountingLocation::OrganismProductInventory,
                lactate,
                MaterialQuantityBasis::AmountOfSubstance,
                true,
                TransformationOutputKind::Product,
            ).unwrap().with_stoichiometric_coefficient(
                RationalCoefficient::new(2, 1).unwrap(),
            ).unwrap()],
            vec![],
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::PerExtent {
                consumed: RationalCoefficient::new(0, 1).unwrap(),
                produced: RationalCoefficient::new(2, 1).unwrap(),
            },
        ).unwrap()
    }

    fn d2_material_catalog() -> MaterialCatalog {
        let glucose = MaterialDefinition::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1, "glucose-equivalent",
        ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
            ChemicalComposition::new("C6H12O6", Some(vec![
                ElementalStoichiometricAmount::new("C", 6.0).unwrap(),
                ElementalStoichiometricAmount::new("H", 12.0).unwrap(),
                ElementalStoichiometricAmount::new("O", 6.0).unwrap(),
            ])).unwrap(),
        ));
        let lactate = MaterialDefinition::new(
            MaterialDefinitionId::new("material:lactate-equivalent").unwrap(), 1, "lactate-equivalent",
        ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
            ChemicalComposition::new("C3H6O3", Some(vec![
                ElementalStoichiometricAmount::new("C", 3.0).unwrap(),
                ElementalStoichiometricAmount::new("H", 6.0).unwrap(),
                ElementalStoichiometricAmount::new("O", 3.0).unwrap(),
            ])).unwrap(),
        ));
        MaterialCatalog::new(
            CatalogVersionId::new("catalog:d2-engine-test:v1").unwrap(),
            vec![glucose, lactate],
            Vec::new(),
        ).unwrap()
    }

    fn d2_request(definition: &TransformationDefinition) -> OperationRequest {
        OperationRequest::new(
            OperationRequestId::new("request:d2-engine-test").unwrap(),
            definition.id().clone(),
            definition.version_label(),
            OperationRequestOrigin::External { context: "shared D2 engine test".into() },
            vec!["organism:1/R6/glucose".into()],
            vec!["organism:1/product-inventory/lactate".into()],
        ).unwrap()
    }

    fn d2_proposal(
        definition: &TransformationDefinition,
        snapshot: &SnapshotId,
        lactate_amount: f64,
        include_oxygen: bool,
        atp_produced: f64,
    ) -> TransformationProposal {
        let extent = MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap());
        let input_material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap();
        let output_material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:lactate-equivalent").unwrap(), 1,
        ).unwrap();
        let input = |value| MaterialQuantity::Amount(AmountOfSubstanceMol::new(value).unwrap());
        let mut balances = vec![
            TransformationConstituentBalance::new("C", input(1.5), input(1.5)).unwrap(),
            TransformationConstituentBalance::new("H", input(3.0), input(3.0)).unwrap(),
        ];
        if include_oxygen {
            balances.push(TransformationConstituentBalance::new(
                "O", input(1.5), input(1.5),
            ).unwrap());
        }
        TransformationProposal::new(
            OperationRequestId::new("request:d2-engine-test").unwrap(),
            definition.id().clone(),
            definition.version(),
            snapshot.clone(),
            extent,
            vec![TransformationMaterialTransfer::new_conversion(
                "r6-glucose",
                "lactate-product",
                "organism:1",
                "organism:1",
                input_material,
                input(0.25),
                output_material,
                input(lactate_amount),
            ).unwrap()],
            balances,
            TransformationAtpEffect::new(
                AmountOfSubstanceMol::new(0.0).unwrap(),
                AmountOfSubstanceMol::new(atp_produced).unwrap(),
            ),
        ).unwrap()
    }

    #[test]
    fn shared_engine_balances_glucose_to_lactate_constituents_and_two_atp_per_extent() {
        let definition = d2_definition();
        let request = d2_request(&definition);
        let snapshot = SnapshotId::new("snapshot:d2").unwrap();
        let catalog = d2_material_catalog();
        let context = TransformationEvaluationContext::new(
            definition.profile_id(), &snapshot, Some(&catalog),
        );
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(d2_proposal(
                &definition, &snapshot, 0.5, true, 0.5,
            )),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Valid);
        assert_eq!(evaluation.outcome(), TransformationEvaluationOutcome::Proposed);
    }

    #[test]
    fn shared_engine_rejects_d2_conversion_with_wrong_product_extent() {
        let definition = d2_definition();
        let request = d2_request(&definition);
        let snapshot = SnapshotId::new("snapshot:d2").unwrap();
        let catalog = d2_material_catalog();
        let context = TransformationEvaluationContext::new(
            definition.profile_id(), &snapshot, Some(&catalog),
        );
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(d2_proposal(
                &definition, &snapshot, 0.49, true, 0.5,
            )),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::StoichiometricExtentMismatch));
    }

    #[test]
    fn shared_engine_rejects_d2_conversion_with_unbalanced_material_composition() {
        let definition = d2_definition();
        let request = d2_request(&definition);
        let snapshot = SnapshotId::new("snapshot:d2").unwrap();
        let glucose = MaterialDefinition::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1, "glucose-equivalent",
        ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
            ChemicalComposition::new("C6H12O6", Some(vec![
                ElementalStoichiometricAmount::new("C", 6.0).unwrap(),
                ElementalStoichiometricAmount::new("H", 12.0).unwrap(),
                ElementalStoichiometricAmount::new("O", 6.0).unwrap(),
            ])).unwrap(),
        ));
        let lactate = MaterialDefinition::new(
            MaterialDefinitionId::new("material:lactate-equivalent").unwrap(), 1, "lactate-equivalent",
        ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
            ChemicalComposition::new("C3H6O2", Some(vec![
                ElementalStoichiometricAmount::new("C", 3.0).unwrap(),
                ElementalStoichiometricAmount::new("H", 6.0).unwrap(),
                ElementalStoichiometricAmount::new("O", 2.0).unwrap(),
            ])).unwrap(),
        ));
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:d2-unbalanced:v1").unwrap(),
            vec![glucose, lactate],
            Vec::new(),
        ).unwrap();
        let context = TransformationEvaluationContext::new(
            definition.profile_id(), &snapshot, Some(&catalog),
        );
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(d2_proposal(
                &definition, &snapshot, 0.5, true, 0.5,
            )),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::ConstituentImbalance));
    }

    #[test]
    fn shared_engine_rejects_d2_conversion_with_an_incomplete_constituent_ledger() {
        let definition = d2_definition();
        let request = d2_request(&definition);
        let snapshot = SnapshotId::new("snapshot:d2").unwrap();
        let catalog = d2_material_catalog();
        let context = TransformationEvaluationContext::new(
            definition.profile_id(), &snapshot, Some(&catalog),
        );
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(d2_proposal(
                &definition, &snapshot, 0.5, false, 0.5,
            )),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::ConstituentLedgerMismatch));
    }

    #[test]
    fn shared_engine_rejects_d2_atp_yield_that_does_not_match_extent() {
        let definition = d2_definition();
        let request = d2_request(&definition);
        let snapshot = SnapshotId::new("snapshot:d2").unwrap();
        let catalog = d2_material_catalog();
        let context = TransformationEvaluationContext::new(
            definition.profile_id(), &snapshot, Some(&catalog),
        );
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(d2_proposal(
                &definition, &snapshot, 0.5, true, 0.4,
            )),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Invalid);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::AtpEffectMismatch));
    }

    #[test]
    fn shared_engine_defers_conversion_without_material_catalog() {
        let definition = d2_definition();
        let request = d2_request(&definition);
        let snapshot = SnapshotId::new("snapshot:d2").unwrap();
        let context = TransformationEvaluationContext::new(
            definition.profile_id(), &snapshot, None,
        );
        let evaluation = TransformationEngine::evaluate(
            &definition, &request, &context,
            TransformationRuleResult::proposed(d2_proposal(
                &definition, &snapshot, 0.5, true, 0.5,
            )),
        );
        assert_eq!(evaluation.validation_status(), TransformationValidationStatus::Valid);
        assert_eq!(evaluation.outcome(), TransformationEvaluationOutcome::Deferred);
        assert_eq!(evaluation.reason(), Some(TransformationEvaluationReason::MaterialCatalogNotRetained));
    }


    fn multi_material_transfer_fixture(proton_output: f64) -> (TransformationDefinition, TransformationProposal) {
        let profile = ProfileId::new("profile:multi-transfer-test").unwrap();
        let lactate = MaterialDefinitionReference::new(MaterialDefinitionId::new("material:test-lactate").unwrap(), 1).unwrap();
        let proton = MaterialDefinitionReference::new(MaterialDefinitionId::new("material:test-proton").unwrap(), 1).unwrap();
        let amount = |value| MaterialQuantity::Amount(AmountOfSubstanceMol::new(value).unwrap());
        let input_lactate = TransformationInputPort::new(
            "lactate-in", TransformationAccountingLocation::OrganismProductInventory,
            lactate.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationInputDisposition::Transferred,
        ).unwrap();
        let input_proton = TransformationInputPort::new(
            "proton-in", TransformationAccountingLocation::OrganismCytosolicSolutes,
            proton.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationInputDisposition::Transferred,
        ).unwrap().with_stoichiometric_coefficient(RationalCoefficient::new(2, 1).unwrap()).unwrap();
        let output_lactate = TransformationOutputPort::new(
            "lactate-out", TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
            lactate.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationOutputKind::TransferredMaterial,
        ).unwrap();
        let output_proton = TransformationOutputPort::new(
            "proton-out", TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
            proton.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
            TransformationOutputKind::TransferredMaterial,
        ).unwrap().with_stoichiometric_coefficient(RationalCoefficient::new(2, 1).unwrap()).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.multi-material-symport").unwrap(), 1,
            profile, TransformationFunctionalCategory::AcquisitionAndRelease,
            "Move two distinct material identities together without conversion.",
            vec![input_lactate, input_proton], vec![output_lactate, output_proton], vec![],
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::MultiMaterialIdentityPreservingTransfer,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let request_id = OperationRequestId::new("request:multi-material-symport").unwrap();
        let snapshot = SnapshotId::new("snapshot:multi-material-symport").unwrap();
        let proposal = TransformationProposal::new_with_port_effects(
            request_id, definition.id().clone(), 1, snapshot, amount(0.25),
            vec![
                TransformationInputEffect::new("lactate-in", "organism:test/products", lactate.clone(), amount(0.25)).unwrap(),
                TransformationInputEffect::new("proton-in", "organism:test/cytosol", proton.clone(), amount(0.5)).unwrap(),
            ],
            vec![
                TransformationOutputEffect::new("lactate-out", "patch:test", lactate, amount(0.25)).unwrap(),
                TransformationOutputEffect::new("proton-out", "patch:test", proton, amount(proton_output)).unwrap(),
            ],
            vec![], TransformationAtpEffect::neutral(),
        ).unwrap();
        (definition, proposal)
    }

    #[test]
    fn multi_material_identity_transfer_accepts_balanced_co_transport() {
        let (definition, proposal) = multi_material_transfer_fixture(0.5);
        assert_eq!(validate_proposal(&definition, &proposal, None), Ok(()));
    }

    #[test]
    fn multi_material_identity_transfer_rejects_unbalanced_species_quantity() {
        let (definition, proposal) = multi_material_transfer_fixture(0.4);
        assert_eq!(
            validate_proposal(&definition, &proposal, None),
            Err(TransformationEvaluationReason::StoichiometricExtentMismatch),
        );
    }

