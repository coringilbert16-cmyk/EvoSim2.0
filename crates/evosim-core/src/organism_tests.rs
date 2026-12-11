
    use super::*;
    use crate::{
        environment::{
            OrganismHeading, OrganismSpatialState, PatchCoordinate, SpatialFootprint, WorldPosition,
        },
        identity::MaterialDefinitionId,
        material::MaterialInventoryEntry,
        quantity::{AmountOfSubstanceMol, MassKg, MaterialQuantity},
    };

    fn entry(id: &str, version: u32, quantity: MaterialQuantity) -> MaterialInventoryEntry {
        MaterialInventoryEntry::new(
            MaterialDefinitionId::new(id).unwrap(),
            version,
            quantity,
        )
        .unwrap()
    }


    fn cytosol_provenance(profile: &ProfileId, unit: &str) -> crate::configuration::ParameterProvenance {
        crate::configuration::ParameterProvenance::new(
            unit, "M1 cytosol evidence", "explicit organism-owned compartment evidence", profile.clone(),
        ).unwrap()
    }

    fn evidence<T>(
        profile: &ProfileId,
        unit: &str,
        status: ParameterStatus,
        value: T,
    ) -> EvidenceValue<T> {
        EvidenceValue::new(status, Some(value), cytosol_provenance(profile, unit), profile).unwrap()
    }



    #[test]
    fn cytosol_snapshot_retains_uncertain_free_amount_and_volume_bounds() {
        let profile = ProfileId::new("profile:cytosol-interval").unwrap();
        let glucose = MaterialDefinitionId::new("material:glucose").unwrap();
        let amount = MaterialQuantityInterval::new(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
        ).unwrap();
        let entry = CytosolicFreeSubstrateBoundsEntry::new(
            glucose.clone(), 1, amount, cytosol_provenance(&profile, "mol"), &profile,
        ).unwrap();
        let volume = VolumeInterval::new(
            VolumeCubicMetre::new(2.0).unwrap(), VolumeCubicMetre::new(4.0).unwrap(),
        ).unwrap();
        let cytosol = OrganismCytosolState::new_with_interval_bounds(
            profile.clone(), volume, cytosol_provenance(&profile, "m^3"), vec![entry],
        ).unwrap();
        assert!(matches!(cytosol.free_substrates(), CytosolicFreeSubstrateContents::Unresolved));
        assert!(cytosol.free_substrate_state(&glucose, 1).is_none());
        let interval = cytosol.free_substrate_interval_state(&glucose, 1).unwrap();
        let concentration = interval.concentration_interval().unwrap();
        assert_eq!(concentration.minimum().value(), 0.25);
        assert_eq!(concentration.maximum().value(), 1.5);
        assert_eq!(interval.amount(), amount);
        assert_eq!(interval.volume(), volume);
        assert!(cytosol.free_substrate_interval_state(&glucose, 2).is_none());
    }

    #[test]
    fn uncertain_cytosol_free_amount_must_be_backed_by_exact_r6_version_and_upper_bound() {
        let profile = ProfileId::new("profile:cytosol-r6-bounds").unwrap();
        let glucose = MaterialDefinitionId::new("material:glucose").unwrap();
        let make_cytosol = |maximum| {
            let amount = MaterialQuantityInterval::new(
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(maximum).unwrap()),
            ).unwrap();
            let entry = CytosolicFreeSubstrateBoundsEntry::new(
                glucose.clone(), 1, amount, cytosol_provenance(&profile, "mol"), &profile,
            ).unwrap();
            OrganismCytosolState::new_with_interval_bounds(
                profile.clone(),
                VolumeInterval::new(VolumeCubicMetre::new(1.0).unwrap(), VolumeCubicMetre::new(2.0).unwrap()).unwrap(),
                cytosol_provenance(&profile, "m^3"), vec![entry],
            ).unwrap()
        };
        let r6 = ResourcePoolContents::Present(vec![entry(
            "material:glucose", 1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
        )]);
        assert_eq!(make_cytosol(2.0).validate_interval_bounds_against_r6(&r6), Ok(()));
        assert_eq!(
            make_cytosol(2.01).validate_interval_bounds_against_r6(&r6),
            Err(CytosolStateError::FreeSubstrateExceedsR6),
        );
        let wrong_version = ResourcePoolContents::Present(vec![entry(
            "material:glucose", 2,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
        )]);
        assert_eq!(
            make_cytosol(1.5).validate_interval_bounds_against_r6(&wrong_version),
            Err(CytosolStateError::SubstrateNotBackedByR6),
        );
    }

    #[test]
    fn cytosol_decrement_updates_exact_material_version_without_underflow() {
        let profile = ProfileId::new("profile:cytosol-decrement").unwrap();
        let glucose = MaterialDefinitionId::new("material:glucose").unwrap();
        let cytosol = OrganismCytosolState::new(
            profile.clone(),
            evidence(&profile, "m^3", ParameterStatus::Approved, VolumeCubicMetre::new(1.0).unwrap()),
            CytosolicFreeSubstrateContents::Present(vec![
                CytosolicFreeSubstrateEntry::new(
                    glucose.clone(), 1,
                    evidence(&profile, "mol", ParameterStatus::Derived, AmountOfSubstanceMol::new(0.5).unwrap()),
                    &profile,
                ).unwrap(),
            ]),
        ).unwrap();
        let updated = cytosol.with_free_substrate_decrement(
            &glucose, 1, AmountOfSubstanceMol::new(0.125).unwrap(),
        ).unwrap();
        let CytosolicFreeSubstrateContents::Present(entries) = updated.free_substrates() else {
            panic!("decremented cytosol remains present");
        };
        assert_eq!(entries[0].amount().value().unwrap().value(), 0.375);
        assert_eq!(
            cytosol.with_free_substrate_decrement(
                &glucose, 1, AmountOfSubstanceMol::new(0.75).unwrap(),
            ),
            Err(CytosolStateError::InsufficientFreeSubstrate),
        );
    }

    #[test]
    fn cytosol_free_substrate_increment_adds_to_existing_exact_version_as_derived_evidence() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let volume = EvidenceValue::new(
            ParameterStatus::Approved,
            Some(VolumeCubicMetre::new(1.0e-15).unwrap()),
            cytosol_provenance(&profile, "m^3"), &profile,
        ).unwrap();
        let prior = EvidenceValue::new(
            ParameterStatus::Approved,
            Some(AmountOfSubstanceMol::new(2.0e-16).unwrap()),
            cytosol_provenance(&profile, "mol"), &profile,
        ).unwrap();
        let entry = CytosolicFreeSubstrateEntry::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1, prior, &profile,
        ).unwrap();
        let cytosol = OrganismCytosolState::new(
            profile.clone(), volume, CytosolicFreeSubstrateContents::Present(vec![entry]),
        ).unwrap();
        let increment = EvidenceValue::new(
            ParameterStatus::Derived,
            Some(AmountOfSubstanceMol::new(0.5e-16).unwrap()),
            ParameterProvenance::new("mol", "D1 proposal", "supported uptake amount", profile.clone()).unwrap(),
            &profile,
        ).unwrap();

        let updated = cytosol.with_free_substrate_increment(
            &MaterialDefinitionId::new("material:glucose").unwrap(), 1, &increment,
        ).unwrap();
        let state = updated.free_substrate_state(
            &MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap();
        assert_eq!(state.amount().unwrap().value(), 2.5e-16);
        assert_eq!(state.concentration_mol_per_m3(), Some(0.25));
        let CytosolicFreeSubstrateContents::Present(entries) = updated.free_substrates() else {
            panic!("updated cytosol should contain the substrate");
        };
        assert_eq!(entries[0].amount().status(), ParameterStatus::Derived);
        assert!(entries[0].amount().provenance().source().contains("D1 proposal"));
    }

    #[test]
    fn organism_cytosol_state_builds_internal_substrate_from_shared_volume() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let volume = EvidenceValue::new(
            crate::configuration::ParameterStatus::Approved,
            Some(VolumeCubicMetre::new(1.0e-15).unwrap()),
            cytosol_provenance(&profile, "m^3"),
            &profile,
        ).unwrap();
        let amount = EvidenceValue::new(
            crate::configuration::ParameterStatus::Derived,
            Some(AmountOfSubstanceMol::new(2.5e-16).unwrap()),
            cytosol_provenance(&profile, "mol"),
            &profile,
        ).unwrap();
        let entry = CytosolicFreeSubstrateEntry::new(
            MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            amount,
            &profile,
        ).unwrap();
        let cytosol = OrganismCytosolState::new(
            profile.clone(),
            volume,
            CytosolicFreeSubstrateContents::Present(vec![entry]),
        ).unwrap();

        let state = cytosol.free_substrate_state(
            &MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).unwrap();
        assert_eq!(state.compartment(), SubstrateCompartment::InternalCytosol);
        assert_eq!(state.amount().unwrap().value(), 2.5e-16);
        assert_eq!(state.phase_volume().unwrap().value(), 1.0e-15);
        assert_eq!(state.concentration_mol_per_m3(), Some(0.25));
    }

    #[test]
    fn organism_cytosol_state_does_not_expose_provisional_amount_as_execution_ready() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let volume = EvidenceValue::new(
            crate::configuration::ParameterStatus::Approved,
            Some(VolumeCubicMetre::new(1.0).unwrap()),
            cytosol_provenance(&profile, "m^3"),
            &profile,
        ).unwrap();
        let amount = EvidenceValue::new(
            crate::configuration::ParameterStatus::Provisional,
            Some(AmountOfSubstanceMol::new(0.5).unwrap()),
            cytosol_provenance(&profile, "mol"),
            &profile,
        ).unwrap();
        let entry = CytosolicFreeSubstrateEntry::new(
            MaterialDefinitionId::new("material:glucose").unwrap(), 1, amount, &profile,
        ).unwrap();
        let cytosol = OrganismCytosolState::new(
            profile,
            volume,
            CytosolicFreeSubstrateContents::Present(vec![entry]),
        ).unwrap();
        assert!(cytosol.free_substrate_state(
            &MaterialDefinitionId::new("material:glucose").unwrap(), 1,
        ).is_none());
    }

    #[test]
    fn organism_cytosol_state_rejects_duplicate_material_versions() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let volume = EvidenceValue::new(
            crate::configuration::ParameterStatus::Approved,
            Some(VolumeCubicMetre::new(1.0).unwrap()),
            cytosol_provenance(&profile, "m^3"),
            &profile,
        ).unwrap();
        let make_entry = || CytosolicFreeSubstrateEntry::new(
            MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            EvidenceValue::new(
                crate::configuration::ParameterStatus::Approved,
                Some(AmountOfSubstanceMol::new(0.5).unwrap()),
                cytosol_provenance(&profile, "mol"),
                &profile,
            ).unwrap(),
            &profile,
        ).unwrap();
        assert_eq!(
            OrganismCytosolState::new(
                profile.clone(), volume,
                CytosolicFreeSubstrateContents::Present(vec![make_entry(), make_entry()]),
            ),
            Err(CytosolStateError::DuplicateSubstrate)
        );
    }

    #[test]
    fn resource_vocabulary_contains_exactly_the_ten_approved_categories() {
        assert_eq!(InternalResourceType::ALL.len(), 10);
        assert_eq!(
            InternalResourceType::ALL.map(InternalResourceType::ordinal),
            [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
        );
    }

    #[test]
    fn pool_keeps_each_materials_own_quantity_basis() {
        let pool = ResourcePoolState::new(
            InternalResourceType::AminoAcidBuildingBlocks,
            ResourcePoolContents::Present(vec![
                entry(
                    "material:amino-acid-a",
                    1,
                    MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
                ),
                entry(
                    "material:bulk-amino-acid-mixture",
                    1,
                    MaterialQuantity::Mass(MassKg::new(0.25).unwrap()),
                ),
            ]),
        )
        .unwrap();

        let ResourcePoolContents::Present(entries) = pool.contents() else {
            panic!("expected a present pool");
        };
        assert_eq!(entries.len(), 2);
        assert_eq!(
            entries[0].quantity().basis(),
            crate::quantity::MaterialQuantityBasis::AmountOfSubstance
        );
        assert_eq!(entries[1].quantity().basis(), crate::quantity::MaterialQuantityBasis::Mass);
    }

    #[test]
    fn present_zero_is_not_absence_or_unresolved() {
        let pool = ResourcePoolState::new(
            InternalResourceType::UsableCarbohydrates,
            ResourcePoolContents::Present(vec![entry(
                "material:glucose",
                1,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
            )]),
        )
        .unwrap();
        assert!(matches!(pool.contents(), ResourcePoolContents::Present(_)));
        assert!(ResourcePoolState::new(
            InternalResourceType::UsableCarbohydrates,
            ResourcePoolContents::ExplicitlyAbsent
        )
        .is_ok());
        assert!(ResourcePoolState::new(
            InternalResourceType::UsableCarbohydrates,
            ResourcePoolContents::Unresolved
        )
        .is_ok());
    }

    #[test]
    fn rejects_empty_present_pool_and_duplicate_material_version() {
        assert_eq!(
            ResourcePoolState::new(
                InternalResourceType::Water,
                ResourcePoolContents::Present(Vec::new())
            ),
            Err(ResourcePoolError::EmptyPresentPool)
        );

        let duplicate = entry(
            "material:water",
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        );
        assert_eq!(
            ResourcePoolState::new(
                InternalResourceType::Water,
                ResourcePoolContents::Present(vec![duplicate.clone(), duplicate])
            ),
            Err(ResourcePoolError::DuplicateMaterialEntry)
        );
    }


    fn empty_pool_set() -> Vec<ResourcePoolState> {
        InternalResourceType::ALL
            .into_iter()
            .map(|kind| {
                ResourcePoolState::new(kind, ResourcePoolContents::ExplicitlyAbsent).unwrap()
            })
            .collect()
    }

    #[test]
    fn organism_resource_state_requires_exactly_one_of_each_pool() {
        let atp = AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap());
        let state = OrganismResourceState::new(empty_pool_set(), atp).unwrap();
        assert_eq!(state.pools().len(), 10);
        assert_eq!(
            state.pool(InternalResourceType::HeritableInformationMaterial).resource_type(),
            InternalResourceType::HeritableInformationMaterial
        );

        let mut missing = empty_pool_set();
        missing.pop();
        assert_eq!(
            OrganismResourceState::new(missing, atp),
            Err(ResourcePoolError::IncompleteResourcePoolSet)
        );

        let mut duplicate = empty_pool_set();
        duplicate[9] = ResourcePoolState::new(
            InternalResourceType::Water,
            ResourcePoolContents::ExplicitlyAbsent,
        )
        .unwrap();
        assert_eq!(
            OrganismResourceState::new(duplicate, atp),
            Err(ResourcePoolError::DuplicateResourceCategory)
        );
    }

    #[test]
    fn organism_resource_state_prevents_cross_pool_material_double_ownership() {
        let mut pools = empty_pool_set();
        let water = entry(
            "material:shared",
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        );
        let amino = entry(
            "material:shared",
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        );
        pools[0] = ResourcePoolState::new(
            InternalResourceType::Water,
            ResourcePoolContents::Present(vec![water]),
        )
        .unwrap();
        pools[1] = ResourcePoolState::new(
            InternalResourceType::AminoAcidBuildingBlocks,
            ResourcePoolContents::Present(vec![amino]),
        )
        .unwrap();

        assert_eq!(
            OrganismResourceState::new(
                pools,
                AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap())
            ),
            Err(ResourcePoolError::DuplicateMaterialOwnership)
        );
    }

    #[test]
    fn atp_reserve_is_molar_and_accepts_an_explicit_zero() {
        let zero = AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap());
        let amount = AmountOfSubstanceMol::new(0.5).unwrap();
        assert_eq!(zero.amount().value(), 0.0);
        assert_eq!(zero.checked_add(amount).unwrap().amount().value(), 0.5);
        assert_eq!(
            zero.checked_sub(amount),
            Err(QuantityError::Negative)
        );
    }

    #[test]
    fn acquired_material_inventory_preserves_present_absent_and_unresolved() {
        assert!(
            AcquiredMaterialInventory::new(AcquiredMaterialContents::ExplicitlyAbsent).is_ok()
        );
        assert!(AcquiredMaterialInventory::new(AcquiredMaterialContents::Unresolved).is_ok());
        assert!(AcquiredMaterialInventory::new(AcquiredMaterialContents::Present(vec![entry(
            "material:composite-seed",
            1,
            MaterialQuantity::Mass(MassKg::new(0.25).unwrap()),
        )]))
        .is_ok());
        assert_eq!(
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Present(Vec::new())),
            Err(AcquiredMaterialError::EmptyPresentInventory)
        );
    }

    #[test]
    fn acquired_material_inventory_rejects_duplicate_material_version() {
        let item = entry(
            "material:composite-seed",
            1,
            MaterialQuantity::Mass(MassKg::new(0.25).unwrap()),
        );
        assert_eq!(
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Present(vec![
                item.clone(),
                item,
            ])),
            Err(AcquiredMaterialError::DuplicateMaterialEntry)
        );
    }


    #[test]
    fn organism_product_inventory_preserves_present_absent_and_unresolved_states() {
        assert!(OrganismProductInventory::new(OrganismProductInventoryContents::ExplicitlyAbsent).is_ok());
        assert!(OrganismProductInventory::new(OrganismProductInventoryContents::Unresolved).is_ok());
        assert!(OrganismProductInventory::new(OrganismProductInventoryContents::Present(vec![
            entry("material:lactate-equivalent", 1,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap())),
        ])).is_ok());
        assert_eq!(
            OrganismProductInventory::new(OrganismProductInventoryContents::Present(Vec::new())),
            Err(ResourcePoolError::EmptyPresentProductInventory)
        );
    }

    #[test]
    fn organism_product_inventory_rejects_duplicate_material_versions() {
        let item = entry("material:lactate-equivalent", 1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap()));
        assert_eq!(
            OrganismProductInventory::new(OrganismProductInventoryContents::Present(vec![
                item.clone(), item,
            ])),
            Err(ResourcePoolError::DuplicateProductMaterialEntry)
        );
    }

    #[test]
    fn organism_material_state_prevents_product_and_resource_double_ownership() {
        let mut pools = empty_pool_set();
        pools[5] = ResourcePoolState::new(
            InternalResourceType::UsableCarbohydrates,
            ResourcePoolContents::Present(vec![entry(
                "material:lactate-equivalent", 1,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            )]),
        ).unwrap();
        let resources = OrganismResourceState::new(
            pools, AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
        ).unwrap();
        let acquired = AcquiredMaterialInventory::new(AcquiredMaterialContents::ExplicitlyAbsent).unwrap();
        let base = OrganismMaterialState::new(resources, acquired).unwrap();
        let products = OrganismProductInventory::new(OrganismProductInventoryContents::Present(vec![
            entry("material:lactate-equivalent", 1,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap())),
        ])).unwrap();
        assert_eq!(
            base.with_product_inventory(products),
            Err(ResourcePoolError::DuplicateMaterialOwnership)
        );
    }

    #[test]
    fn organism_material_state_retains_product_inventory_when_resource_pool_changes() {
        let resources = OrganismResourceState::new(
            empty_pool_set(), AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
        ).unwrap();
        let acquired = AcquiredMaterialInventory::new(AcquiredMaterialContents::ExplicitlyAbsent).unwrap();
        let base = OrganismMaterialState::new(resources, acquired).unwrap();
        let products = OrganismProductInventory::new(OrganismProductInventoryContents::Present(vec![
            entry("material:lactate-equivalent", 1,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap())),
        ])).unwrap();
        let with_products = base.with_product_inventory(products).unwrap();
        let changed_resources = with_products.resources().with_atp_reserve(
            AtpReserve::new(AmountOfSubstanceMol::new(1.0).unwrap()),
        ).unwrap();
        let updated = with_products.with_resources(changed_resources).unwrap();
        assert!(matches!(
            updated.product_inventory().contents(),
            OrganismProductInventoryContents::Present(entries) if entries[0].quantity()
                == MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap())
        ));
    }

    #[test]
    fn organism_material_state_prevents_resource_and_acquired_double_ownership() {
        let mut pools = empty_pool_set();
        pools[5] = ResourcePoolState::new(
            InternalResourceType::UsableCarbohydrates,
            ResourcePoolContents::Present(vec![entry(
                "material:shared",
                1,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            )]),
        )
        .unwrap();
        let resources = OrganismResourceState::new(
            pools,
            AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
        )
        .unwrap();
        let acquired = AcquiredMaterialInventory::new(AcquiredMaterialContents::Present(vec![
            entry(
                "material:shared",
                1,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
            ),
        ]))
        .unwrap();
        assert_eq!(
            OrganismMaterialState::new(resources, acquired),
            Err(ResourcePoolError::DuplicateMaterialOwnership)
        );
    }

    #[test]
    fn organism_material_state_accepts_separate_composite_seed_stock() {
        let resources = OrganismResourceState::new(
            empty_pool_set(),
            AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
        )
        .unwrap();
        let acquired = AcquiredMaterialInventory::new(AcquiredMaterialContents::Present(vec![
            entry(
                "material:composite-seed",
                1,
                MaterialQuantity::Mass(MassKg::new(0.25).unwrap()),
            ),
        ]))
        .unwrap();
        let state = OrganismMaterialState::new(resources, acquired).unwrap();
        assert!(matches!(
            state.acquired_material().contents(),
            AcquiredMaterialContents::Present(_)
        ));
    }
    fn structure(
        id: &str,
        kind: StructureKind,
        composition: StructureComposition,
    ) -> StructureState {
        StructureState::new(
            StructureId::new(id).unwrap(),
            kind,
            1,
            composition,
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        )
        .unwrap()
    }

    #[test]
    fn structure_composition_requires_entries_and_rejects_duplicates() {
        assert_eq!(
            StructureState::new(
                StructureId::new("structure:membrane").unwrap(),
                StructureKind::CytoplasmicMembrane,
                1,
                StructureComposition::Present(Vec::new()),
                StructuralIntegrity::Intact,
                StructuralFunction::Functional,
            ),
            Err(StructureStateError::EmptyPresentComposition)
        );

        let item = entry(
            "material:lipid",
            1,
            MaterialQuantity::Mass(MassKg::new(0.1).unwrap()),
        );
        assert_eq!(
            StructureState::new(
                StructureId::new("structure:membrane").unwrap(),
                StructureKind::CytoplasmicMembrane,
                1,
                StructureComposition::Present(vec![item.clone(), item]),
                StructuralIntegrity::Intact,
                StructuralFunction::Functional,
            ),
            Err(StructureStateError::DuplicateStructureMaterial)
        );
    }

    #[test]
    fn pg_carrier_partitions_are_conserved_and_share_one_basis() {
        let carrier = PeptidoglycanCarrierPool::new(
            MaterialDefinitionId::new("material:pg-carrier").unwrap(),
            1,
            MaterialQuantity::Count(3),
            MaterialQuantity::Count(2),
            MaterialQuantity::Count(4),
        )
        .unwrap();
        assert_eq!(carrier.total().unwrap(), MaterialQuantity::Count(9));
        assert_eq!(
            PeptidoglycanCarrierPool::new(
                MaterialDefinitionId::new("material:pg-carrier").unwrap(),
                1,
                MaterialQuantity::Count(1),
                MaterialQuantity::Mass(MassKg::new(0.1).unwrap()),
                MaterialQuantity::Count(1),
            ),
            Err(StructureStateError::IncompatibleCarrierBasis)
        );
    }

    #[test]
    fn structure_material_cannot_be_double_owned_by_resource_pool() {
        let mut pools = empty_pool_set();
        pools[4] = ResourcePoolState::new(
            InternalResourceType::FunctionalLipids,
            ResourcePoolContents::Present(vec![entry(
                "material:lipid",
                1,
                MaterialQuantity::Mass(MassKg::new(0.1).unwrap()),
            )]),
        )
        .unwrap();
        let resources = OrganismResourceState::new(
            pools,
            AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
        )
        .unwrap();
        let acquired = AcquiredMaterialInventory::new(AcquiredMaterialContents::Unresolved)
            .unwrap();
        let materials = OrganismMaterialState::new(resources, acquired).unwrap();
        let structures = OrganismStructureContents::Present(vec![structure(
            "structure:membrane",
            StructureKind::CytoplasmicMembrane,
            StructureComposition::Present(vec![entry(
                "material:lipid",
                1,
                MaterialQuantity::Mass(MassKg::new(0.1).unwrap()),
            )]),
        )]);
        assert_eq!(
            OrganismStructureState::new(
                structures,
                PeptidoglycanCarrierContents::Unresolved,
                &materials,
            ),
            Err(StructureStateError::DuplicateMaterialOwnership)
        );
    }

    #[test]
    fn structure_state_rejects_duplicate_structure_ids() {
        let materials = OrganismMaterialState::new(
            OrganismResourceState::new(
                empty_pool_set(),
                AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
            )
            .unwrap(),
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Unresolved).unwrap(),
        )
        .unwrap();
        let structures = OrganismStructureContents::Present(vec![
            structure(
                "structure:membrane",
                StructureKind::CytoplasmicMembrane,
                StructureComposition::Unresolved,
            ),
            structure(
                "structure:membrane",
                StructureKind::PeptidoglycanSacculus,
                StructureComposition::Unresolved,
            ),
        ]);
        assert_eq!(
            OrganismStructureState::new(
                structures,
                PeptidoglycanCarrierContents::Unresolved,
                &materials,
            ),
            Err(StructureStateError::DuplicateStructureId)
        );
    }

    #[test]
    fn functional_machinery_requires_existing_host_and_dependency_references() {
        let materials = OrganismMaterialState::new(
            OrganismResourceState::new(
                empty_pool_set(),
                AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
            )
            .unwrap(),
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Unresolved).unwrap(),
        )
        .unwrap();
        let structures = OrganismStructureState::new(
            OrganismStructureContents::Present(vec![structure(
                "structure:membrane",
                StructureKind::CytoplasmicMembrane,
                StructureComposition::Unresolved,
            )]),
            PeptidoglycanCarrierContents::Unresolved,
            &materials,
        )
        .unwrap();
        let missing_host = FunctionalMachineryContents::Present(vec![FunctionalRealizerState::new(
            CapabilityId::new("capability:glucose-uptake").unwrap(),
            FunctionalMachineryClass::Fm02GlucoseAcquisition,
            StructureId::new("structure:missing").unwrap(),
            FunctionalRealizerCondition::Functional,
            Vec::new(),
        )]);
        assert_eq!(
            OrganismMachineryState::new(missing_host, &structures),
            Err(FunctionalMachineryError::MissingHostStructure)
        );
    }



    #[test]
    fn functional_realizer_cofactor_dependency_requires_exact_bound_material_version() {
        let materials = OrganismMaterialState::new(
            OrganismResourceState::new(
                empty_pool_set(),
                AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
            ).unwrap(),
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Unresolved).unwrap(),
        ).unwrap();
        let host_id = StructureId::new("structure:plp-bound-enzyme").unwrap();
        let host = structure(
            host_id.as_str(),
            StructureKind::InternalAssembly,
            StructureComposition::Present(vec![
                entry("material:enzyme-complex", 1, MaterialQuantity::Mass(MassKg::new(0.01).unwrap())),
                entry("material:plp", 1, MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.001).unwrap())),
            ]),
        );
        let structures = OrganismStructureState::new(
            OrganismStructureContents::Present(vec![host]),
            PeptidoglycanCarrierContents::Unresolved,
            &materials,
        ).unwrap();
        let realizer = FunctionalRealizerState::new(
            CapabilityId::new("capability:alanine-racemization").unwrap(),
            FunctionalMachineryClass::Fm06ConstituentProcessing,
            host_id.clone(),
            FunctionalRealizerCondition::Functional,
            vec![RealizerDependency::Cofactor(
                MaterialDefinitionReference::new(MaterialDefinitionId::new("material:plp").unwrap(), 2).unwrap(),
            )],
        );
        assert_eq!(
            OrganismMachineryState::new(
                FunctionalMachineryContents::Present(vec![realizer.clone()]),
                &structures,
            ),
            Err(FunctionalMachineryError::MissingCofactorMaterial),
        );
        let exact_realizer = FunctionalRealizerState::new(
            realizer.capability_id().clone(),
            realizer.class(),
            host_id,
            FunctionalRealizerCondition::Functional,
            vec![RealizerDependency::Cofactor(
                MaterialDefinitionReference::new(MaterialDefinitionId::new("material:plp").unwrap(), 1).unwrap(),
            )],
        );
        assert!(OrganismMachineryState::new(
            FunctionalMachineryContents::Present(vec![exact_realizer]),
            &structures,
        ).is_ok());
    }

    #[test]
    fn genome_profile_binding_must_match_the_opaque_heritable_genome_identity() {
        let mut pools = empty_pool_set();
        pools[9] = ResourcePoolState::new(
            InternalResourceType::HeritableInformationMaterial,
            ResourcePoolContents::Present(vec![entry(
                "material:r10-carrier", 1, MaterialQuantity::Count(1),
            )]),
        ).unwrap();
        let materials = OrganismMaterialState::new(
            OrganismResourceState::new(
                pools, AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
            ).unwrap(),
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Unresolved).unwrap(),
        ).unwrap();
        let information = OrganismInformationState::new(
            OrganismInformationContents::Present(HeritableInformationState::new(
                GenomeId::new("genome:founder").unwrap(),
                GenomeVersionId::new("genome-version:1").unwrap(),
                InformationIntegrity::Intact,
                vec![MaterialDefinitionReference::new(
                    MaterialDefinitionId::new("material:r10-carrier").unwrap(), 1,
                ).unwrap()],
            ).unwrap()),
            &materials,
        ).unwrap();
        let binding = GenomeProfileBinding::new(
            GenomeId::new("genome:founder").unwrap(),
            GenomeVersionId::new("genome-version:1").unwrap(),
            ProfileId::new("profile:m1-reference").unwrap(),
        );
        let bound = information.clone().with_profile_binding(binding).unwrap();
        assert_eq!(
            bound.profile_binding().unwrap().profile_id().as_str(),
            "profile:m1-reference"
        );
        assert_eq!(
            information.with_profile_binding(GenomeProfileBinding::new(
                GenomeId::new("genome:other").unwrap(),
                GenomeVersionId::new("genome-version:1").unwrap(),
                ProfileId::new("profile:m1-reference").unwrap(),
            )),
            Err(InformationStateError::GenomeProfileIdentityMismatch)
        );
    }

    #[test]
    fn typed_capability_instances_bind_to_existing_realizers_and_survive_revalidation() {
        use crate::{
            capability::{
                CapabilityExpressionState, CapabilityRealizerDefinition, EvidenceValue,
            },
            configuration::{ParameterProvenance, ParameterStatus},
            identity::ProfileId,
        };

        let materials = OrganismMaterialState::new(
            OrganismResourceState::new(
                empty_pool_set(),
                AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
            )
            .unwrap(),
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Unresolved).unwrap(),
        )
        .unwrap();
        let structures = OrganismStructureState::new(
            OrganismStructureContents::Present(vec![structure(
                "structure:membrane",
                StructureKind::CytoplasmicMembrane,
                StructureComposition::Unresolved,
            )]),
            PeptidoglycanCarrierContents::Unresolved,
            &materials,
        )
        .unwrap();
        let capability_id = CapabilityId::new("capability:glucose-uptake").unwrap();
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let substrate_provenance = ParameterProvenance::new(
            "material identity", "test evidence", "test only", profile.clone(),
        ).unwrap();
        let law_provenance = ParameterProvenance::new(
            "law reference", "test evidence", "test only", profile.clone(),
        ).unwrap();
        let expression_provenance = ParameterProvenance::new(
            "1", "test evidence", "test only", profile.clone(),
        ).unwrap();
        let definition = CapabilityRealizerDefinition::new(
            capability_id.clone(),
            1,
            profile.clone(),
            FunctionalMachineryClass::Fm02GlucoseAcquisition,
            EvidenceValue::new(ParameterStatus::Unresolved, None, substrate_provenance, &profile).unwrap(),
            EvidenceValue::new(ParameterStatus::Unresolved, None, law_provenance, &profile).unwrap(),
        ).unwrap();
        let expression = CapabilityExpressionState::new(
            ParameterStatus::Unresolved, None, expression_provenance, &profile,
        ).unwrap();
        let instance = CapabilityInstanceState::new(
            &definition, StructureId::new("structure:membrane").unwrap(), expression,
        ).unwrap();
        let realizer = FunctionalRealizerState::new(
            capability_id.clone(),
            FunctionalMachineryClass::Fm02GlucoseAcquisition,
            StructureId::new("structure:membrane").unwrap(),
            FunctionalRealizerCondition::Functional,
            Vec::new(),
        );
        let machinery = OrganismMachineryState::new(
            FunctionalMachineryContents::Present(vec![realizer]),
            &structures,
        ).unwrap().with_capability_instances(vec![instance]).unwrap();

        assert_eq!(machinery.capability_instances().len(), 1);
        assert_eq!(machinery.capability_instances()[0].capability_id(), &capability_id);
        assert_eq!(machinery.revalidate(&structures).unwrap().capability_instances().len(), 1);
        assert_eq!(machinery.revalidate_for_profile(&structures, Some(&profile)).unwrap().capability_instances().len(), 1);
        assert_eq!(
            machinery.revalidate_for_profile(&structures, None),
            Err(FunctionalMachineryError::MissingGenomeProfileBinding)
        );

        let wrong_host = CapabilityInstanceState::new(
            &definition, StructureId::new("structure:other").unwrap(),
            CapabilityExpressionState::new(
                ParameterStatus::Unresolved, None,
                ParameterProvenance::new("1", "test evidence", "test only", profile.clone()).unwrap(),
                &profile,
            ).unwrap(),
        ).unwrap();
        assert_eq!(
            machinery.clone().with_capability_instances(vec![wrong_host]),
            Err(FunctionalMachineryError::CapabilityInstanceHostMismatch)
        );
    }

    #[test]
    fn heritable_information_reference_must_resolve_in_r10_without_duplicating_quantity() {
        let mut pools = empty_pool_set();
        pools[9] = ResourcePoolState::new(
            InternalResourceType::HeritableInformationMaterial,
            ResourcePoolContents::Present(vec![entry(
                "material:r10-carrier",
                1,
                MaterialQuantity::Count(1),
            )]),
        )
        .unwrap();
        let materials = OrganismMaterialState::new(
            OrganismResourceState::new(
                pools,
                AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
            )
            .unwrap(),
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Unresolved).unwrap(),
        )
        .unwrap();
        let information = HeritableInformationState::new(
            GenomeId::new("genome:opaque").unwrap(),
            GenomeVersionId::new("genome-version:1").unwrap(),
            InformationIntegrity::Intact,
            vec![MaterialDefinitionReference::new(
                MaterialDefinitionId::new("material:r10-carrier").unwrap(),
                1,
            )
            .unwrap()],
        )
        .unwrap();
        assert!(OrganismInformationState::new(
            OrganismInformationContents::Present(information),
            &materials,
        )
        .is_ok());
    }

    #[test]
    fn heritable_information_rejects_zero_quantity_r10_carrier() {
        let mut pools = empty_pool_set();
        pools[9] = ResourcePoolState::new(
            InternalResourceType::HeritableInformationMaterial,
            ResourcePoolContents::Present(vec![entry(
                "material:r10-carrier",
                1,
                MaterialQuantity::Count(0),
            )]),
        )
        .unwrap();
        let materials = OrganismMaterialState::new(
            OrganismResourceState::new(
                pools,
                AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
            )
            .unwrap(),
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Unresolved).unwrap(),
        )
        .unwrap();
        let information = HeritableInformationState::new(
            GenomeId::new("genome:opaque").unwrap(),
            GenomeVersionId::new("genome-version:1").unwrap(),
            InformationIntegrity::Intact,
            vec![MaterialDefinitionReference::new(
                MaterialDefinitionId::new("material:r10-carrier").unwrap(),
                1,
            )
            .unwrap()],
        )
        .unwrap();
        assert_eq!(
            OrganismInformationState::new(
                OrganismInformationContents::Present(information),
                &materials,
            ),
            Err(InformationStateError::R10CarrierQuantityNotPositive)
        );
    }

    #[test]
    fn organism_state_aggregate_revalidates_cross_domain_material_ownership() {
        let mut empty_pools = empty_pool_set();
        let empty_materials = OrganismMaterialState::new(
            OrganismResourceState::new(
                empty_pools.clone(),
                AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
            )
            .unwrap(),
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Unresolved).unwrap(),
        )
        .unwrap();

        let structures = OrganismStructureState::new(
            OrganismStructureContents::Present(vec![structure(
                "structure:membrane",
                StructureKind::CytoplasmicMembrane,
                StructureComposition::Present(vec![entry(
                    "material:lipid",
                    1,
                    MaterialQuantity::Mass(MassKg::new(0.1).unwrap()),
                )]),
            )]),
            PeptidoglycanCarrierContents::Unresolved,
            &empty_materials,
        )
        .unwrap();
        let machinery = OrganismMachineryState::new(
            FunctionalMachineryContents::Unresolved,
            &structures,
        )
        .unwrap();

        empty_pools[4] = ResourcePoolState::new(
            InternalResourceType::FunctionalLipids,
            ResourcePoolContents::Present(vec![entry(
                "material:lipid",
                1,
                MaterialQuantity::Mass(MassKg::new(0.1).unwrap()),
            )]),
        )
        .unwrap();
        let materials_with_duplicate = OrganismMaterialState::new(
            OrganismResourceState::new(
                empty_pools,
                AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
            )
            .unwrap(),
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Unresolved).unwrap(),
        )
        .unwrap();
        let information = OrganismInformationState::new(
            OrganismInformationContents::Unresolved,
            &materials_with_duplicate,
        )
        .unwrap();
        let spatial = OrganismSpatialState::new(
            WorldPosition::new(0.0, 0.0).unwrap(),
            OrganismHeading::H0,
            SpatialFootprint::new(vec![PatchCoordinate::new(0, 0)]).unwrap(),
        );
        let result = OrganismStateAggregate::new(
            OrganismId::new("organism:founder").unwrap(),
            spatial,
            materials_with_duplicate,
            structures,
            machinery,
            information,
            OrganismConditionState::new(OrganismConditionContents::Unresolved),
        );
        assert_eq!(
            result,
            Err(OrganismStateAggregateError::InvalidStructureState(
                StructureStateError::DuplicateMaterialOwnership
            ))
        );
    }

    #[test]
    fn lifecycle_state_requires_death_event_only_when_dead() {
        assert_eq!(
            BiologicalConditionState::new(OrganismLifecycleState::Dead, None),
            Err(BiologicalConditionError::DeathRecordRequired)
        );
        assert_eq!(
            BiologicalConditionState::new(
                OrganismLifecycleState::Living,
                Some(EventId::new("event:death").unwrap()),
            ),
            Err(BiologicalConditionError::DeathRecordNotAllowed)
        );
        assert!(BiologicalConditionState::new(OrganismLifecycleState::Living, None).is_ok());
        assert!(BiologicalConditionState::new(
            OrganismLifecycleState::Dead,
            Some(EventId::new("event:death").unwrap()),
        )
        .is_ok());
    }


    #[test]
    fn product_capacity_assesses_interval_stock_as_guaranteed_or_uncertain() {
        let profile = ProfileId::new("profile:interval-product-capacity").unwrap();
        let material = MaterialDefinitionId::new("material:bounded-product").unwrap();
        let capacity = ProductInventoryCapacity::new(
            material, 1,
            evidence(&profile, "mol", ParameterStatus::Approved, AmountOfSubstanceMol::new(1.0).unwrap()),
            &profile,
        ).unwrap();
        let interval = |minimum, maximum| MaterialQuantityInterval::new(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(minimum).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(maximum).unwrap()),
        ).unwrap();
        assert_eq!(
            capacity.assess_available_amount(interval(0.5, 0.8)).unwrap().unwrap().status(),
            AvailabilityCapacityStatus::GuaranteedWithinCapacity,
        );
        assert_eq!(
            capacity.assess_available_amount(interval(0.5, 1.2)).unwrap().unwrap().status(),
            AvailabilityCapacityStatus::PotentiallyWithinCapacity,
        );
        assert_eq!(
            capacity.assess_available_amount(interval(1.1, 1.2)),
            Err(ResourcePoolError::ProductStockExceedsCapacity),
        );
    }

    #[test]
    fn organism_material_rebuilds_preserve_the_d3_gradient_energy_reserve() {
        let profile = ProfileId::new("profile:d3-reserve-preservation").unwrap();
        let organism = OrganismId::new("organism:d3-reserve-preservation").unwrap();
        let proton = crate::capability::CapabilitySubstrateReference::new(
            MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1,
        ).unwrap();
        let snapshot = crate::identity::SnapshotId::new("snapshot:d3-reserve-preservation").unwrap();
        let reserve = D3GradientEnergyReserve::new(
            organism, profile, proton, snapshot, crate::quantity::EnergyJoule::new(50.0).unwrap(),
        ).unwrap();
        let base = OrganismMaterialState::new(
            OrganismResourceState::new(
                empty_pool_set(), AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
            ).unwrap(),
            AcquiredMaterialInventory::new(AcquiredMaterialContents::ExplicitlyAbsent).unwrap(),
        ).unwrap().with_d3_gradient_energy_reserve(reserve.clone()).unwrap();

        let products = OrganismProductInventory::new(OrganismProductInventoryContents::Present(vec![
            entry("material:lactate-equivalent", 1,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap())),
        ])).unwrap();
        let with_products = base.with_product_inventory(products).unwrap();
        let cytosol = OrganismCytosolicSoluteInventory::new(OrganismProductInventoryContents::Present(vec![
            entry("material:proton-equivalent", 1,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap())),
        ])).unwrap();
        let with_cytosol = with_products.with_cytosolic_solutes(cytosol).unwrap();
        let acquired = AcquiredMaterialInventory::new(AcquiredMaterialContents::Present(vec![
            entry("material:source", 1, MaterialQuantity::Mass(MassKg::new(0.1).unwrap())),
        ])).unwrap();
        let with_acquired = with_cytosol.with_acquired_material(acquired).unwrap();
        let resources = with_acquired.resources().with_atp_reserve(
            AtpReserve::new(AmountOfSubstanceMol::new(0.25).unwrap()),
        ).unwrap();
        let updated = with_acquired.with_resources(resources).unwrap();
        assert_eq!(updated.d3_gradient_energy_reserve(), Some(&reserve));
    }


#[cfg(test)]
mod body_geometry_aggregate_acceptance_tests {
    use super::*;
    use crate::body_geometry::{BodyShape, GeometryStatus, OrganismBodyGeometry, SurfaceCoordinateRegion};

    fn geometry(profile: ProfileId, region_id: &str) -> OrganismBodyGeometry {
        OrganismBodyGeometry::new(
            profile,
            3,
            GeometryStatus::Approved,
            BodyShape::Capsule {
                total_length_metres: 2.0e-6,
                diameter_metres: 0.8e-6,
            },
            vec![SurfaceCoordinateRegion::new(region_id, 0.0, 1.0, 0.0, 1.0).unwrap()],
        ).unwrap()
    }

    fn aggregate(region_id: &str) -> OrganismStateAggregate {
        let profile = ProfileId::new("profile:m1-founder").unwrap();
        let mut pools = empty_pool_set();
        pools[9] = ResourcePoolState::new(
            InternalResourceType::HeritableInformationMaterial,
            ResourcePoolContents::Present(vec![entry(
                "material:r10-carrier", 1, MaterialQuantity::Count(1),
            )]),
        ).unwrap();
        let materials = OrganismMaterialState::new(
            OrganismResourceState::new(
                pools, AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
            ).unwrap(),
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Unresolved).unwrap(),
        ).unwrap();
        let information = OrganismInformationState::new(
            OrganismInformationContents::Present(HeritableInformationState::new(
                GenomeId::new("genome:m1-founder").unwrap(),
                GenomeVersionId::new("genome-version:1").unwrap(),
                InformationIntegrity::Intact,
                vec![MaterialDefinitionReference::new(
                    MaterialDefinitionId::new("material:r10-carrier").unwrap(), 1,
                ).unwrap()],
            ).unwrap()),
            &materials,
        ).unwrap().with_profile_binding(GenomeProfileBinding::new(
            GenomeId::new("genome:m1-founder").unwrap(),
            GenomeVersionId::new("genome-version:1").unwrap(),
            profile.clone(),
        )).unwrap();

        let membrane = structure(
            "structure:membrane", StructureKind::CytoplasmicMembrane, StructureComposition::Unresolved,
        ).with_surface_regions(vec![
            StructureSurfaceRegionState::new(region_id, StructuralIntegrity::Intact, StructuralFunction::Functional).unwrap(),
        ]).unwrap();
        let pg = structure(
            "structure:pg", StructureKind::PeptidoglycanSacculus, StructureComposition::Unresolved,
        ).with_surface_regions(vec![
            StructureSurfaceRegionState::new(region_id, StructuralIntegrity::Intact, StructuralFunction::Functional).unwrap(),
        ]).unwrap();
        let structures = OrganismStructureState::new(
            OrganismStructureContents::Present(vec![membrane, pg]),
            PeptidoglycanCarrierContents::Unresolved,
            &materials,
        ).unwrap();
        let machinery = OrganismMachineryState::new(
            FunctionalMachineryContents::Unresolved, &structures,
        ).unwrap();
        let spatial = OrganismSpatialState::new(
            WorldPosition::new(0.0, 0.0).unwrap(),
            OrganismHeading::H0,
            SpatialFootprint::new(vec![PatchCoordinate::new(0, 0)]).unwrap(),
        );
        OrganismStateAggregate::new(
            OrganismId::new("organism:m1-founder").unwrap(),
            spatial,
            materials,
            structures,
            machinery,
            information,
            OrganismConditionState::new(OrganismConditionContents::Unresolved),
        ).unwrap()
    }

    #[test]
    fn body_geometry_requires_exact_profile_binding_and_known_membrane_and_pg_regions() {
        let profile = ProfileId::new("profile:m1-founder").unwrap();
        let base = aggregate("region:body");
        assert_eq!(
            base.clone().with_body_geometry(geometry(profile.clone(), "region:unknown"), 3),
            Err(OrganismStateAggregateError::UnknownStructureSurfaceRegion("region:body".to_owned())),
        );
        let attached = base.with_body_geometry(geometry(profile.clone(), "region:body"), 3).unwrap();
        assert_eq!(attached.body_geometry().unwrap().profile_id(), &profile);
        assert_eq!(
            attached.clone().with_body_geometry(geometry(profile.clone(), "region:body"), 2),
            Err(OrganismStateAggregateError::BodyGeometryProfileVersionMismatch),
        );
        let wrong_profile = geometry(ProfileId::new("profile:other").unwrap(), "region:body");
        assert_eq!(
            aggregate("region:body").with_body_geometry(wrong_profile, 3),
            Err(OrganismStateAggregateError::BodyGeometryProfileMismatch),
        );
    }

    #[test]
    fn aggregate_clone_and_structure_rebuild_preserve_profile_geometry_and_regions() {
        let profile = ProfileId::new("profile:m1-founder").unwrap();
        let attached = aggregate("region:body")
            .with_body_geometry(geometry(profile, "region:body"), 3).unwrap();

        // VersionedState's in-memory snapshot/restore boundary is clone-based.
        // This regression deliberately asserts exact value preservation, not
        // durable serialization or cross-process persistence.
        let snapshot = attached.clone();
        let restored = snapshot.clone();
        assert_eq!(restored, attached);
        assert_eq!(restored.body_geometry(), attached.body_geometry());

        let rebuilt = restored.with_structure_state(restored.structures().clone()).unwrap();
        assert_eq!(rebuilt.body_geometry(), attached.body_geometry());
        let OrganismStructureContents::Present(regions) = rebuilt.structures().structures() else {
            panic!("structure state remains present");
        };
        assert!(regions.iter().all(|structure| {
            structure.surface_regions().unwrap().iter().any(|region| region.region_id() == "region:body")
        }));
    }
}
