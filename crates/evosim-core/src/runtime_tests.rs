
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
            StructuralIntegrity, StructureRegionMaterialAllocation, StructureSurfaceRegionState,
        },
        quantity::{
            AmountOfSubstanceMol, LengthMetre, MassKg, MaterialQuantity, PhValue,
            PressurePascal, TemperatureKelvin, MaterialQuantityBasis,
        },
        transformation::{
            TransformationAccountingLocation, TransformationAccountingRule,
            TransformationFunctionalCategory, TransformationInputDisposition,
            TransformationInputEffect, TransformationInputPort, TransformationKineticSpecification,
            TransformationOutputEffect, TransformationOutputKind, TransformationOutputPort,
            TransformationAtpEffect, TransformationAtpSpecification, TransformationProposal, TransformationMaterialTransfer, RationalCoefficient,
            RegionalStructureMaterialChange, TransformationRegionalStructureEffect,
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
        organism_with_d3_gradient_reserve_for_profile(
            amount_j, snapshot, ProfileId::new("profile:d3-runtime-test").unwrap(),
        )
    }

    fn organism_with_d3_gradient_reserve_for_profile(
        amount_j: f64, snapshot: &SnapshotId, profile_id: ProfileId,
    ) -> OrganismStateAggregate {
        let base = organism(ResourcePoolContents::ExplicitlyAbsent);
        let organism_id = base.organism_id().clone();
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
        d3_test_contract_for_profile(
            ProfileId::new("profile:d3-runtime-test").unwrap(), status,
        )
    }

    fn d3_test_contract_for_profile(
        profile: ProfileId, status: ParameterStatus,
    ) -> D3ProtonCoupledExportContract {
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
        d3_test_gradient_for_profile(snapshot, ProfileId::new("profile:d3-runtime-test").unwrap())
    }

    fn d3_test_gradient_for_profile(
        snapshot: &SnapshotId, profile: ProfileId,
    ) -> D3ProtonElectrochemicalGradientState {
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

    fn organism_with_atp_reserve(
        r6_contents: ResourcePoolContents,
        atp_amount: f64,
    ) -> OrganismStateAggregate {
        let base = organism(r6_contents);
        let resources = OrganismResourceState::new(
            base.materials().resources().pools().to_vec(),
            AtpReserve::new(AmountOfSubstanceMol::new(atp_amount).unwrap()),
        ).unwrap();
        let materials = base.materials().with_resources(resources).unwrap();
        base.with_materials(materials).unwrap()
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
    fn aggregate_d3_energy_commit_rejects_unlinked_proton_extent_without_mutation() {
        use crate::aggregate_chemistry::{
            AggregateEnergyEffect, AggregatePhysicalEnergyEffect,
            AggregateChemicalEffectDefinition, AggregateChemicalOperationKind,
            AggregateOutputDisposition,
        };
        use crate::aggregate_feasible_set::{
            AggregateConstituentTransformation, AggregateChemicalYield,
            AggregateMolarIdentityTransferEvidence, verify_aggregate_feasible_set,
            verify_aggregate_feasible_set_with_molar_identity_transfers,
        };
        use crate::aggregate_feasible_set::tests::{
            aggregate_pool, aggregate_pool_with_source, catalog, material_definition,
            proposal_from_proof, reference,
        };
        use crate::material::CompositionCharacterization;
        use crate::resolution::{BoundedComposition, BoundedConstituentFraction, BoundedMassFraction};
        use crate::profile::{ProfileCatalog, ProfileDefinition};
        use crate::identity::{CatalogVersionId, TransformationDefinitionId};

        let material_catalog = catalog(vec![
            material_definition("source-a", "element-e"),
            material_definition("product-a", "element-e"),
            material_definition("material:proton-equivalent", "hydrogen"),
        ]);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Complete,
            vec![BoundedConstituentFraction::new(
                MaterialDefinitionId::new("source-a").unwrap(),
                1, BoundedMassFraction::new(1.0, 1.0).unwrap(),
            ).unwrap()],
        ).unwrap();
        let pool = aggregate_pool(composition.clone(), &material_catalog, 1.0);
        let rule = AggregateConstituentTransformation::new(
            reference("source-a"),
            vec![AggregateChemicalYield::new(
                reference("product-a"), 1.0, AggregateOutputDisposition::Product,
            ).unwrap()],
        ).unwrap();
        let proof = verify_aggregate_feasible_set(&pool, &material_catalog, std::slice::from_ref(&rule)).unwrap();
        let proposal = proposal_from_proof(
            &proof, false, true, "patch:0",
            TransformationAccountingLocation::EnvironmentalMaterial,
            "patch:0", TransformationAccountingLocation::EnvironmentalMaterial,
        ).with_energy_effect(AggregateEnergyEffect::new(
            crate::quantity::EnergyJoule::new(10.0).unwrap(), crate::quantity::EnergyJoule::new(0.0).unwrap(),
            "evidence:d3-gradient-work",
        ).unwrap()).with_physical_energy_effect(AggregatePhysicalEnergyEffect::new(
            "organism:1/d3-gradient",
            "change:aggregate-gradient-energy",
            "evidence:d3-gradient-work",
        ).unwrap());
        let verified = proposal.bind_feasible_set_proof(proof).unwrap();

        let profile_id = ProfileId::new("profile:test").unwrap();
        let profile_definition = AggregateChemicalEffectDefinition::new(
            TransformationDefinitionId::new("test.aggregate-conversion").unwrap(),
            1, profile_id.clone(), AggregateChemicalOperationKind::ChemicalConversion,
        ).unwrap();
        let profile_catalog = ProfileCatalog::new(
            CatalogVersionId::new("profile-catalog:d3-aggregate-test").unwrap(),
            vec![ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
                .with_aggregate_chemical_effect_definitions(vec![profile_definition]).unwrap()],
        ).unwrap();

        let current = SnapshotId::new("snapshot:aggregate-d3-current").unwrap();
        let next = SnapshotId::new("snapshot:aggregate-d3-next").unwrap();
        let source = MaterialDefinitionId::new("source-a").unwrap();
        let patch = Patch::new(
            PatchId::new("patch:0").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![MaterialInventoryEntry::new(
                source, 1, MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
            ).unwrap()],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(293.15).unwrap(), PhValue::new(7.0).unwrap(),
                Some(PressurePascal::new(101_325.0).unwrap()),
            ),
        ).unwrap();
        let world = World::new(
            WorldId::new("world:aggregate-d3-test").unwrap(),
            WorldGeometry::new(
                LengthMetre::new(1.0).unwrap(), LengthMetre::new(2.0).unwrap(),
                WorldOrigin::new(0.0, 0.0).unwrap(),
            ).unwrap(),
            BoundaryCondition::Closed, vec![patch],
        ).unwrap();
        let mut runtime = SimulationRuntimeState::new(world);
        runtime.register_organism(organism_with_d3_gradient_reserve_for_profile(
            100.0, &current, profile_id.clone(),
        )).unwrap();
        let mut state = VersionedState::new(current.clone(), runtime);
        let definition_id = TransformationDefinitionId::new("test.aggregate-conversion").unwrap();
        let request = OperationRequest::new(
            OperationRequestId::new("request:aggregate-d3-coupling").unwrap(),
            definition_id, "v1",
            OperationRequestOrigin::External { context: "aggregate/D3 coupling regression".to_owned() },
            vec!["patch:0".to_owned(), "organism:1/cytosol".to_owned()],
            vec!["organism:1/R6".to_owned(), "patch:0".to_owned()],
        ).unwrap();
        let mut request = request;
        let mut execution = OperationExecution::new(
            OperationExecutionId::new("execution:aggregate-d3-coupling").unwrap(),
            request.id().clone(), None, current.as_str(),
        ).unwrap();
        let record = crate::transaction::AggregateChemicalEffectRecord::from_verified_effect(
            &verified, 1,
        ).unwrap();
        let transaction = Transaction::new(
            TransactionId::new("transaction:aggregate-d3-coupling").unwrap(),
            &request, &execution,
            vec![
                CommitScopeReference::new(CommitScopeDomain::Environment, "patch:0").unwrap(),
                CommitScopeReference::new(CommitScopeDomain::Organism, "organism:1").unwrap(),
            ],
            current.as_str(),
            vec![
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:aggregate-input").unwrap(),
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:aggregate-output").unwrap(),
                StateChangeReference::new(StateChangeDomain::Energy, "change:aggregate-gradient-energy").unwrap(),
            ],
            vec!["conservation:aggregate-d3-coupling".to_owned()],
            next.as_str(), "evidence:aggregate-d3-coupling", "order:aggregate-d3-coupling",
        ).unwrap().with_aggregate_chemical_effect(record);

        let contract = d3_test_contract_for_profile(profile_id.clone(), ParameterStatus::Approved);
        let gradient = d3_test_gradient_for_profile(&current, profile_id);
        let before = state.clone();
        let request_before = request.clone();
        let execution_before = execution.clone();
        assert_eq!(
            state.commit_verified_aggregate_chemical_effect_with_d3_energy(
                &current, next.clone(), &verified, &profile_catalog, 1, &material_catalog,
                &OrganismId::new("organism:1").unwrap(), &contract, &gradient,
                AmountOfSubstanceMol::new(0.5).unwrap(), &mut request, &mut execution, transaction,
            ),
            Err(AggregateChemicalEffectCommitError::PhysicalEnergyProtonCouplingMismatch),
        );
        assert_eq!(state, before);
        assert_eq!(request, request_before);
        assert_eq!(execution, execution_before);

        // A second proof explicitly carries the molar identity transfer for
        // the proton substrate. The mass simplex remains mass-only; the proton
        // amount is independently evidenced and pinned to the same snapshot.
        let pool_with_snapshot = aggregate_pool_with_source(
            composition,
            &material_catalog,
            1.0,
            "snapshot:aggregate-d3-current",
        );
        let proton_transfer = AggregateMolarIdentityTransferEvidence::new(
            "proton-in",
            "proton-out",
            reference("material:proton-equivalent"),
            "organism:1/cytosol",
            "patch:0",
            TransformationAccountingLocation::OrganismCytosolicSolutes,
            TransformationAccountingLocation::EnvironmentalMaterial,
            AmountOfSubstanceMol::new(0.5).unwrap(),
            pool_with_snapshot.evidence().source_reference(),
            "evidence:d3-proton-transfer",
        ).unwrap();
        let proof_with_transfer = verify_aggregate_feasible_set_with_molar_identity_transfers(
            &pool_with_snapshot,
            &material_catalog,
            &[rule],
            vec![proton_transfer],
        ).unwrap();
        let proposal_with_transfer = proposal_from_proof(
            &proof_with_transfer,
            false,
            true,
            "patch:0",
            TransformationAccountingLocation::EnvironmentalMaterial,
            "organism:1/R6",
            TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
        ).with_energy_effect(AggregateEnergyEffect::new(
            EnergyJoule::new(10.0).unwrap(),
            EnergyJoule::new(0.0).unwrap(),
            "evidence:d3-gradient-work",
        ).unwrap()).with_physical_energy_effect(AggregatePhysicalEnergyEffect::new(
            "organism:1/d3-gradient",
            "change:aggregate-gradient-energy",
            "evidence:d3-gradient-work",
        ).unwrap());
        let verified_with_transfer = proposal_with_transfer
            .bind_feasible_set_proof(proof_with_transfer).unwrap();
        let record = crate::transaction::AggregateChemicalEffectRecord::from_verified_effect(
            &verified_with_transfer, 1,
        ).unwrap();
        let transaction_with_transfer = Transaction::new(
            TransactionId::new("transaction:aggregate-d3-coupled-success").unwrap(),
            &request,
            &execution,
            vec![
                CommitScopeReference::new(CommitScopeDomain::Environment, "patch:0").unwrap(),
                CommitScopeReference::new(CommitScopeDomain::Organism, "organism:1").unwrap(),
            ],
            current.as_str(),
            vec![
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:aggregate-input").unwrap(),
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:aggregate-output").unwrap(),
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:aggregate-proton-debit").unwrap(),
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "change:aggregate-proton-credit").unwrap(),
                StateChangeReference::new(StateChangeDomain::Energy, "change:aggregate-gradient-energy").unwrap(),
            ],
            vec!["conservation:aggregate-d3-coupling".to_owned()],
            next.as_str(),
            "evidence:aggregate-d3-coupling",
            "order:aggregate-d3-coupling",
        ).unwrap().with_aggregate_chemical_effect(record);

        let work = state.commit_verified_aggregate_chemical_effect_with_d3_energy(
            &current,
            next.clone(),
            &verified_with_transfer,
            &profile_catalog,
            1,
            &material_catalog,
            &OrganismId::new("organism:1").unwrap(),
            &contract,
            &gradient,
            AmountOfSubstanceMol::new(0.5).unwrap(),
            &mut request,
            &mut execution,
            transaction_with_transfer,
        ).unwrap();
        assert_eq!(work, EnergyJoule::new(10.0).unwrap());
        assert_eq!(state.revision(), &next);
        assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));
        let organism = &state.value().organisms()[0];
        assert_eq!(
            organism.materials().d3_gradient_energy_reserve().unwrap().amount(),
            EnergyJoule::new(90.0).unwrap(),
        );
        let OrganismProductInventoryContents::Present(cytosol) =
            organism.materials().cytosolic_solutes().contents() else {
            panic!("proton source inventory should remain explicitly identified");
        };
        assert_eq!(
            cytosol.iter().find(|entry| entry.material_id().as_str() == "material:proton-equivalent").unwrap().quantity(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
        );
        let patch = &state.value().world().patches()[0];
        assert_eq!(
            patch.material_inventories().iter()
                .find(|entry| entry.material_id().as_str() == "material:proton-equivalent")
                .unwrap().quantity(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
        );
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
            AmountOfSubstanceMol::new(4.5).unwrap(),
        );
        assert_eq!(
            error,
            Err(RuntimeStateError::D3GradientReserve(D3ContractError::GradientEnergyReserveDepleted)),
        );
        assert_eq!(runtime, before);
        assert_eq!(
            runtime.stage_d3_gradient_energy_debit(
                &organism_id, &contract, &refreshed_gradient, &next,
                SnapshotId::new("snapshot:d3-runtime-overdraw-attempt").unwrap(),
                AmountOfSubstanceMol::new(4.75).unwrap(),
            ),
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
    fn atp_material_stoichiometry_debits_the_single_atp_reserve_once_and_credits_adp() {
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism_with_atp_reserve(
            ResourcePoolContents::ExplicitlyAbsent, 1.0,
        )).unwrap();
        let atp = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:chebi-30616-atp").unwrap(), 1,
        ).unwrap();
        let adp = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:chebi-456216-adp").unwrap(), 1,
        ).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.atp-reserve-to-adp").unwrap(),
            1, ProfileId::new("profile:atp-reserve-test").unwrap(),
            TransformationFunctionalCategory::Synthesis,
            "Consume ATP from its one authoritative reserve and publish ADP as a cytosolic coproduct.",
            vec![TransformationInputPort::new(
                "atp", TransformationAccountingLocation::OrganismAtpReserve,
                atp.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "adp", TransformationAccountingLocation::OrganismCytosolicSolutes,
                adp.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
                TransformationOutputKind::Coproduct,
            ).unwrap()],
            Vec::new(), TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::PerExtent {
                consumed: RationalCoefficient::new(1, 1).unwrap(),
                produced: RationalCoefficient::new(0, 1).unwrap(),
            },
        ).unwrap();
        let extent = MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap());
        let proposal = TransformationProposal::new_with_port_effects(
            OperationRequestId::new("request:atp-reserve-test").unwrap(),
            definition.id().clone(), definition.version(),
            SnapshotId::new("snapshot:atp-reserve-test").unwrap(), extent,
            vec![TransformationInputEffect::new(
                "atp", "organism:1/atp", atp, extent,
            ).unwrap()],
            vec![TransformationOutputEffect::new(
                "adp", "organism:1/cytosol", adp.clone(), extent,
            ).unwrap()],
            Vec::new(),
            TransformationAtpEffect::new(
                AmountOfSubstanceMol::new(0.25).unwrap(),
                AmountOfSubstanceMol::new(0.0).unwrap(),
            ),
        ).unwrap();

        runtime.stage_transformation_effects(
            &definition, &proposal, Some("organism:1/atp"),
        ).unwrap();

        let organism = &runtime.organisms()[0];
        assert_eq!(
            organism.materials().resources().atp_reserve().amount(),
            AmountOfSubstanceMol::new(0.75).unwrap(),
        );
        let OrganismProductInventoryContents::Present(entries) =
            organism.materials().cytosolic_solutes().contents() else {
                panic!("ADP is credited to the cytosolic solute owner");
            };
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].material_id(), adp.material_id());
        assert_eq!(entries[0].quantity(), extent);
    }

    #[test]
    fn insufficient_atp_reserve_rejects_the_whole_chemical_effect() {
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism_with_atp_reserve(
            ResourcePoolContents::ExplicitlyAbsent, 0.1,
        )).unwrap();
        let atp = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:chebi-30616-atp").unwrap(), 1,
        ).unwrap();
        let adp = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:chebi-456216-adp").unwrap(), 1,
        ).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.atp-reserve-insufficient").unwrap(),
            1, ProfileId::new("profile:atp-reserve-test").unwrap(),
            TransformationFunctionalCategory::Synthesis,
            "Reject an ATP-consuming reaction when the authoritative reserve is insufficient.",
            vec![TransformationInputPort::new(
                "atp", TransformationAccountingLocation::OrganismAtpReserve,
                atp.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "adp", TransformationAccountingLocation::OrganismCytosolicSolutes,
                adp.clone(), MaterialQuantityBasis::AmountOfSubstance, true,
                TransformationOutputKind::Coproduct,
            ).unwrap()],
            Vec::new(), TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::PerExtent {
                consumed: RationalCoefficient::new(1, 1).unwrap(),
                produced: RationalCoefficient::new(0, 1).unwrap(),
            },
        ).unwrap();
        let extent = MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap());
        let proposal = TransformationProposal::new_with_port_effects(
            OperationRequestId::new("request:atp-insufficient").unwrap(),
            definition.id().clone(), definition.version(),
            SnapshotId::new("snapshot:atp-insufficient").unwrap(), extent,
            vec![TransformationInputEffect::new(
                "atp", "organism:1/atp", atp, extent,
            ).unwrap()],
            vec![TransformationOutputEffect::new(
                "adp", "organism:1/cytosol", adp.clone(), extent,
            ).unwrap()],
            Vec::new(),
            TransformationAtpEffect::new(
                AmountOfSubstanceMol::new(0.25).unwrap(),
                AmountOfSubstanceMol::new(0.0).unwrap(),
            ),
        ).unwrap();
        let before = runtime.clone();

        assert_eq!(
            runtime.stage_transformation_effects(
                &definition, &proposal, Some("organism:1/atp"),
            ),
            Err(RuntimeStateError::InsufficientAtp),
        );
        assert_eq!(runtime, before);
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
    fn transformation_effects_insert_material_into_a_named_pg_surface_region() {
        let base = organism(ResourcePoolContents::ExplicitlyAbsent);
        let pg_entry = inventory_entry(
            "material:pg-sacculus",
            MaterialQuantity::Mass(MassKg::new(10.0).unwrap()),
        );
        let pg = StructureState::new(
            StructureId::new("structure:pg").unwrap(),
            StructureKind::PeptidoglycanSacculus,
            1,
            StructureComposition::Present(vec![pg_entry.clone()]),
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap().with_surface_regions(vec![
            StructureSurfaceRegionState::new(
                "surface:outer",
                StructuralIntegrity::Intact,
                StructuralFunction::Functional,
            ).unwrap(),
        ]).unwrap().with_regional_material_allocations(vec![
            StructureRegionMaterialAllocation::new("surface:outer", vec![pg_entry]).unwrap(),
        ]).unwrap();

        let OrganismStructureContents::Present(mut structures) = base.structures().structures().clone() else {
            panic!("base organism structure set is resolved");
        };
        structures.push(pg);
        let structure_state = OrganismStructureState::new(
            OrganismStructureContents::Present(structures),
            base.structures().pg_carrier().clone(),
            base.materials(),
        ).unwrap();
        let organism_with_pg = OrganismStateAggregate::new(
            base.organism_id().clone(),
            base.spatial_state().clone(),
            base.materials().clone(),
            structure_state,
            base.machinery().clone(),
            base.information().clone(),
            base.condition().clone(),
        ).unwrap();
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism_with_pg).unwrap();

        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:composite-seed").unwrap(), 1,
        ).unwrap();
        let profile = ProfileId::new("profile:regional-pg-effect-test").unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.regional-pg-incorporation").unwrap(),
            1,
            profile,
            TransformationFunctionalCategory::BreakdownAndConversion,
            "Move an acquired material into one named PG surface region.",
            vec![TransformationInputPort::new(
                "acquired-input",
                TransformationAccountingLocation::OrganismAcquiredMaterial,
                material.clone(),
                MaterialQuantityBasis::Mass,
                true,
                TransformationInputDisposition::Consumed,
            ).unwrap()],
            vec![TransformationOutputPort::new(
                "regional-pg-output",
                TransformationAccountingLocation::AssembledStructure,
                material.clone(),
                MaterialQuantityBasis::Mass,
                true,
                TransformationOutputKind::StructuralIncorporation,
            ).unwrap()],
            Vec::new(),
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let quantity = MaterialQuantity::Mass(MassKg::new(1.0).unwrap());
        let proposal = TransformationProposal::new_with_port_effects(
            OperationRequestId::new("request:regional-pg-effect").unwrap(),
            definition.id().clone(),
            definition.version(),
            SnapshotId::new("snapshot:regional-pg-effect").unwrap(),
            quantity,
            vec![TransformationInputEffect::new(
                "acquired-input",
                "organism:1/acquired",
                material.clone(),
                quantity,
            ).unwrap()],
            vec![TransformationOutputEffect::new(
                "regional-pg-output",
                "structure:pg/surface:outer",
                material.clone(),
                quantity,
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
        let OrganismStructureContents::Present(structures) = organism.structures().structures() else {
            panic!("structure set remains resolved");
        };
        let pg = structures.iter().find(|structure| structure.id().as_str() == "structure:pg").unwrap();
        let StructureComposition::Present(parent) = pg.composition() else {
            panic!("PG composition remains resolved");
        };
        assert_eq!(parent.iter().find(|entry| entry.material_id() == material.material_id()).unwrap().quantity(), quantity);
        let region = pg.regional_material_allocations().unwrap().iter()
            .find(|allocation| allocation.region_id() == "surface:outer").unwrap();
        assert_eq!(region.materials().iter().find(|entry| entry.material_id() == material.material_id()).unwrap().quantity(), quantity);
    }

    #[test]
    fn regional_damage_effect_stages_material_removal_and_condition_change_once() {
        let base = organism(ResourcePoolContents::ExplicitlyAbsent);
        let pg_entry = inventory_entry(
            "material:pg-sacculus",
            MaterialQuantity::Mass(MassKg::new(10.0).unwrap()),
        );
        let crosslink_entry = inventory_entry(
            "material:pg-crosslink",
            MaterialQuantity::Mass(MassKg::new(2.0).unwrap()),
        );
        let pg = StructureState::new(
            StructureId::new("structure:pg").unwrap(),
            StructureKind::PeptidoglycanSacculus,
            1,
            StructureComposition::Present(vec![pg_entry.clone(), crosslink_entry.clone()]),
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap().with_surface_regions(vec![
            StructureSurfaceRegionState::new(
                "surface:outer",
                StructuralIntegrity::Intact,
                StructuralFunction::Functional,
            ).unwrap(),
        ]).unwrap().with_regional_material_allocations(vec![
            StructureRegionMaterialAllocation::new(
                "surface:outer", vec![pg_entry, crosslink_entry],
            ).unwrap(),
        ]).unwrap();

        let OrganismStructureContents::Present(mut structures) = base.structures().structures().clone() else {
            panic!("base organism structure set is resolved");
        };
        structures.push(pg);
        let structure_state = OrganismStructureState::new(
            OrganismStructureContents::Present(structures),
            base.structures().pg_carrier().clone(),
            base.materials(),
        ).unwrap();
        let organism_with_pg = OrganismStateAggregate::new(
            base.organism_id().clone(), base.spatial_state().clone(),
            base.materials().clone(), structure_state, base.machinery().clone(),
            base.information().clone(), base.condition().clone(),
        ).unwrap();
        let mut runtime = SimulationRuntimeState::new(world());
        runtime.register_organism(organism_with_pg).unwrap();

        let material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:pg-sacculus").unwrap(), 1,
        ).unwrap();
        let crosslink_material = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:pg-crosslink").unwrap(), 1,
        ).unwrap();
        let definition = TransformationDefinition::new(
            TransformationDefinitionId::new("test.regional-pg-damage").unwrap(),
            1, ProfileId::new("profile:regional-pg-damage-test").unwrap(),
            TransformationFunctionalCategory::AssemblyAndConstruction,
            "Remove multiple PG constituents from one region in a single damage operation.",
            vec![
                TransformationInputPort::new(
                    "regional-pg-damage-input",
                    TransformationAccountingLocation::AssembledStructure,
                    material.clone(), MaterialQuantityBasis::Mass, true,
                    TransformationInputDisposition::Consumed,
                ).unwrap(),
                TransformationInputPort::new(
                    "regional-crosslink-damage-input",
                    TransformationAccountingLocation::AssembledStructure,
                    crosslink_material.clone(), MaterialQuantityBasis::Mass, true,
                    TransformationInputDisposition::Consumed,
                ).unwrap(),
            ],
            vec![
                TransformationOutputPort::new(
                    "shed-fragment-output",
                    TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
                    material.clone(), MaterialQuantityBasis::Mass, true,
                    TransformationOutputKind::Waste,
                ).unwrap(),
                TransformationOutputPort::new(
                    "shed-crosslink-fragment-output",
                    TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous),
                    crosslink_material.clone(), MaterialQuantityBasis::Mass, true,
                    TransformationOutputKind::Waste,
                ).unwrap(),
            ],
            Vec::new(),
            TransformationKineticSpecification::EvidenceBoundExtent,
            TransformationAccountingRule::ConstituentBalancedConversion,
            TransformationAtpSpecification::Neutral,
        ).unwrap();
        let quantity = MaterialQuantity::Mass(MassKg::new(1.5).unwrap());
        let crosslink_quantity = MaterialQuantity::Mass(MassKg::new(0.25).unwrap());
        let owner_ref = "structure:pg/surface:outer";
        let proposal = TransformationProposal::new_with_port_effects(
            OperationRequestId::new("request:regional-pg-damage").unwrap(),
            definition.id().clone(), definition.version(),
            SnapshotId::new("snapshot:regional-pg-damage").unwrap(),
            quantity,
            vec![
                TransformationInputEffect::new(
                    "regional-pg-damage-input", owner_ref, material.clone(), quantity,
                ).unwrap(),
                TransformationInputEffect::new(
                    "regional-crosslink-damage-input", owner_ref, crosslink_material.clone(), crosslink_quantity,
                ).unwrap(),
            ],
            vec![
                TransformationOutputEffect::new(
                    "shed-fragment-output", "patch:0", material.clone(), quantity,
                ).unwrap(),
                TransformationOutputEffect::new(
                    "shed-crosslink-fragment-output", "patch:0", crosslink_material.clone(), crosslink_quantity,
                ).unwrap(),
            ],
            Vec::new(), TransformationAtpEffect::neutral(),
        ).unwrap().with_regional_structure_effects(vec![
            TransformationRegionalStructureEffect::new(
                "structure:pg", "surface:outer", material.material_id().clone(),
                material.material_version(), quantity, RegionalStructureMaterialChange::Remove,
                StructuralIntegrity::Intact, StructuralFunction::Functional,
                StructuralIntegrity::Damaged, StructuralFunction::Impaired,
            ).unwrap(),
            TransformationRegionalStructureEffect::new(
                "structure:pg", "surface:outer", crosslink_material.material_id().clone(),
                crosslink_material.material_version(), crosslink_quantity, RegionalStructureMaterialChange::Remove,
                StructuralIntegrity::Intact, StructuralFunction::Functional,
                StructuralIntegrity::Damaged, StructuralFunction::Impaired,
            ).unwrap(),
        ]);

        // Overdraw is rejected after waste-output staging on the isolated
        // candidate; neither the regional PG stock nor environmental stock
        // may be partially published.
        let overdraw_quantity = MaterialQuantity::Mass(MassKg::new(11.0).unwrap());
        let overdraw_crosslink = MaterialQuantity::Mass(MassKg::new(3.0).unwrap());
        let overdraw_proposal = TransformationProposal::new_with_port_effects(
            OperationRequestId::new("request:regional-pg-overdraw").unwrap(),
            definition.id().clone(), definition.version(),
            SnapshotId::new("snapshot:regional-pg-damage").unwrap(), overdraw_quantity,
            vec![
                TransformationInputEffect::new(
                    "regional-pg-damage-input", owner_ref, material.clone(), overdraw_quantity,
                ).unwrap(),
                TransformationInputEffect::new(
                    "regional-crosslink-damage-input", owner_ref, crosslink_material.clone(), overdraw_crosslink,
                ).unwrap(),
            ],
            vec![
                TransformationOutputEffect::new(
                    "shed-fragment-output", "patch:0", material.clone(), overdraw_quantity,
                ).unwrap(),
                TransformationOutputEffect::new(
                    "shed-crosslink-fragment-output", "patch:0", crosslink_material.clone(), overdraw_crosslink,
                ).unwrap(),
            ],
            Vec::new(), TransformationAtpEffect::neutral(),
        ).unwrap().with_regional_structure_effects(vec![
            TransformationRegionalStructureEffect::new(
                "structure:pg", "surface:outer", material.material_id().clone(),
                material.material_version(), overdraw_quantity, RegionalStructureMaterialChange::Remove,
                StructuralIntegrity::Intact, StructuralFunction::Functional,
                StructuralIntegrity::Damaged, StructuralFunction::Impaired,
            ).unwrap(),
            TransformationRegionalStructureEffect::new(
                "structure:pg", "surface:outer", crosslink_material.material_id().clone(),
                crosslink_material.material_version(), overdraw_crosslink, RegionalStructureMaterialChange::Remove,
                StructuralIntegrity::Intact, StructuralFunction::Functional,
                StructuralIntegrity::Damaged, StructuralFunction::Impaired,
            ).unwrap(),
        ]);
        let before_overdraw = runtime.clone();
        assert!(runtime.stage_transformation_effects(&definition, &overdraw_proposal, None).is_err());
        assert_eq!(runtime, before_overdraw);

        let snapshot = SnapshotId::new("snapshot:regional-pg-damage").unwrap();
        let resulting = SnapshotId::new("snapshot:regional-pg-damage-next").unwrap();
        let request = OperationRequest::new(
            proposal.request_id().clone(), definition.id().clone(), definition.version_label(),
            OperationRequestOrigin::External { context: "regional mechanical damage integration test".to_owned() },
            vec![owner_ref.to_owned()], vec!["patch:0".to_owned()],
        ).unwrap();
        let mut execution = OperationExecution::new(
            OperationExecutionId::new("execution:regional-pg-damage").unwrap(),
            request.id().clone(), None, snapshot.as_str(),
        ).unwrap();
        let transaction = Transaction::new(
            TransactionId::new("transaction:regional-pg-damage").unwrap(),
            &request, &execution,
            vec![
                CommitScopeReference::new(CommitScopeDomain::Organism, "organism:1").unwrap(),
                CommitScopeReference::new(CommitScopeDomain::Environment, "patch:0").unwrap(),
            ],
            snapshot.as_str(),
            vec![
                StateChangeReference::new(StateChangeDomain::Structure, owner_ref).unwrap(),
                StateChangeReference::new(StateChangeDomain::MaterialInventory, "patch:0").unwrap(),
            ],
            vec!["conservation:regional-pg-material-to-aqueous-waste".to_owned()],
            resulting.as_str(), "evidence:regional-pg-damage", "order:regional-pg-damage",
        ).unwrap().with_regional_structure_effects(proposal.regional_structure_effects());
        let mut request = request;
        let mut state = VersionedState::new(snapshot.clone(), runtime);

        // A transaction whose regional evidence differs from the proposal is
        // rejected before candidate publication or request/execution mutation.
        let before_failed_commit = state.clone();
        let mut mismatched_request = request.clone();
        let mut mismatched_execution = execution.clone();
        let mismatched_transaction = transaction.clone().with_regional_structure_effects(&[]);
        assert!(matches!(
            state.commit_transformation_candidate(
                &snapshot, resulting.clone(), &definition, &proposal, None,
                &mut mismatched_request, &mut mismatched_execution, mismatched_transaction,
            ),
            Err(TransformationCommitError::RegionalStructureTransactionRecordMismatch),
        ));
        assert_eq!(state, before_failed_commit);
        assert!(mismatched_request.outcome_history().is_empty());
        assert!(mismatched_execution.events().is_empty());

        // A stale basis is likewise failure-atomic.
        let stale_basis = SnapshotId::new("snapshot:regional-pg-damage-stale").unwrap();
        let mut stale_request = request.clone();
        let mut stale_execution = execution.clone();
        assert!(matches!(
            state.commit_transformation_candidate(
                &stale_basis, resulting.clone(), &definition, &proposal, None,
                &mut stale_request, &mut stale_execution, transaction.clone(),
            ),
            Err(TransformationCommitError::Candidate(RuntimeStateError::StaleSnapshot)),
        ));
        assert_eq!(state, before_failed_commit);
        assert!(stale_request.outcome_history().is_empty());
        assert!(stale_execution.events().is_empty());

        state.commit_transformation_candidate(
            &snapshot, resulting.clone(), &definition, &proposal, None,
            &mut request, &mut execution, transaction.clone(),
        ).unwrap();
        assert_eq!(state.revision(), &resulting);
        assert_eq!(state.transactions().transactions().len(), 1);
        assert_eq!(request.latest_outcome(), Some(OperationRequestOutcome::Committed));

        // Replaying the same proposal against its old basis cannot publish a
        // second damage debit or duplicate the transaction.
        let committed_state = state.clone();
        assert!(matches!(
            state.commit_transformation_candidate(
                &snapshot, resulting.clone(), &definition, &proposal, None,
                &mut request, &mut execution, transaction,
            ),
            Err(TransformationCommitError::Candidate(RuntimeStateError::StaleSnapshot)),
        ));
        assert_eq!(state, committed_state);
        assert_eq!(state.transactions().transactions().len(), 1);

        let OrganismStructureContents::Present(staged_structures) = state.value().organisms()[0].structures().structures() else {
            panic!("committed structure set remains resolved");
        };
        let staged_pg = staged_structures.iter()
            .find(|structure| structure.id().as_str() == "structure:pg").unwrap();
        let StructureComposition::Present(parent) = staged_pg.composition() else {
            panic!("committed PG composition remains resolved");
        };
        assert_eq!(parent[0].quantity(), MaterialQuantity::Mass(MassKg::new(8.5).unwrap()));
        assert_eq!(parent[1].quantity(), MaterialQuantity::Mass(MassKg::new(1.75).unwrap()));
        let allocation = staged_pg.regional_material_allocations().unwrap().iter()
            .find(|region| region.region_id() == "surface:outer").unwrap();
        assert_eq!(allocation.materials()[0].quantity(), MaterialQuantity::Mass(MassKg::new(8.5).unwrap()));
        assert_eq!(allocation.materials()[1].quantity(), MaterialQuantity::Mass(MassKg::new(1.75).unwrap()));
        let region = staged_pg.surface_regions().unwrap().iter()
            .find(|region| region.region_id() == "surface:outer").unwrap();
        assert_eq!(region.integrity(), StructuralIntegrity::Damaged);
        assert_eq!(region.function(), StructuralFunction::Impaired);

        let phase_inventory = state.value().world().patches()[0].phase_material_inventories().unwrap();
        assert_eq!(phase_inventory.iter()
            .find(|entry| entry.material_id() == material.material_id()).unwrap().quantity(), quantity);
        assert_eq!(phase_inventory.iter()
            .find(|entry| entry.material_id() == crosslink_material.material_id()).unwrap().quantity(), crosslink_quantity);
        let repair_demand = crate::regional_repair::RegionalRepairDemand::discover(
            state.transactions(), "structure:pg", "surface:outer",
        ).unwrap();
        assert_eq!(repair_demand.damage_operations().len(), 1);
        assert_eq!(repair_demand.deficits().len(), 2);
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

