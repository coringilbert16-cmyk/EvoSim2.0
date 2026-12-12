//! Founder seed envelopes and non-publishing initialization assessment.
//!
//! This module composes the available aggregate founder-state domains and
//! validates identity/spatial staging before publication. The integrated
//! assessment resolves profile and source-evidence gates only from explicit
//! exact-version checks; the baseline-only assessment intentionally leaves
//! those gates unresolved.

use std::collections::{HashMap, HashSet};

use crate::{
    configuration::RunConfiguration,
    environment::{EnvironmentError, SpatialOccupancy, World},
    identity::{CatalogVersionId, OrganismId, ProfileId, RunId},
    material::MaterialCatalog,
    organism::{
        AcquiredMaterialContents, FunctionalMachineryClass, FunctionalMachineryContents,
        FunctionalRealizerCondition,
        InformationIntegrity, MaterialDefinitionReference, OrganismConditionContents,
        OrganismInformationContents,
        OrganismLifecycleState, OrganismStateAggregate, OrganismStructureContents,
        PeptidoglycanCarrierContents, StructuralFunction, StructuralIntegrity,
        StructureArchitecture, StructureComposition, StructureKind,
    },
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        environment::{
            BoundaryCondition, EnvironmentalConditions, OrganismHeading, OrganismSpatialState,
            Patch, PatchCoordinate, SpatialFootprint, WorldGeometry, WorldOrigin, WorldPosition, World,
        },
        identity::{CapabilityId, MaterialDefinitionId, OrganismId, PatchId, SnapshotId, StructureId, WorldId},
        material::{MaterialDefinition, MaterialInventoryEntry},
        organism::{
            AcquiredMaterialContents, AcquiredMaterialInventory, AtpReserve,
            BiologicalConditionState, FunctionalRealizerState, InternalResourceType,
            HeritableInformationState, InformationIntegrity, MaterialDefinitionReference,
            OrganismConditionState, OrganismInformationContents, OrganismInformationState, OrganismMachineryState,
            OrganismMaterialState, OrganismResourceState, OrganismStructureState,
            PeptidoglycanCarrierContents, ResourcePoolContents, ResourcePoolState,
            StructureComposition, StructureRegionMaterialAllocation, StructureState,
            StructureSurfaceRegionState, StructuralFunction, StructuralIntegrity,
        },
        quantity::{AmountOfSubstanceMol, LengthMetre, MassKg, MaterialQuantity, PhValue, PressurePascal, TemperatureKelvin},
        runtime::SimulationRuntimeState,
        transaction::VersionedState,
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
        partial_m1_organism_with_atp(0.0)
    }

    fn partial_m1_organism_with_atp(atp_mol: f64) -> OrganismStateAggregate {
        let pools = InternalResourceType::ALL
            .into_iter()
            .map(|kind| {
                ResourcePoolState::new(kind, ResourcePoolContents::ExplicitlyAbsent).unwrap()
            })
            .collect();
        let materials = OrganismMaterialState::new(
            OrganismResourceState::new(
                pools,
                AtpReserve::new(AmountOfSubstanceMol::new(atp_mol).unwrap()),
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

    fn geometry_bound_organism() -> OrganismStateAggregate {
        use crate::{
            body_geometry::{BodyShape, GeometryStatus, OrganismBodyGeometry, SurfaceCoordinateRegion},
            organism::OrganismStructureContents,
        };
        let (envelope, _, _, _) = profile_bound_founder_with_expression(0.5, true);
        let base = envelope.organism();
        let profile_id = base.information().profile_binding().unwrap().profile_id().clone();
        let OrganismStructureContents::Present(existing) = base.structures().structures() else {
            panic!("founder fixture has resolved structures");
        };
        let original_membrane = &existing[0];
        let membrane_region = StructureSurfaceRegionState::new(
            "surface:whole", StructuralIntegrity::Intact, StructuralFunction::Functional,
        ).unwrap();
        let membrane = StructureState::new(
            original_membrane.id().clone(), original_membrane.kind(),
            original_membrane.definition_version(), original_membrane.composition().clone(),
            original_membrane.integrity(), original_membrane.function(),
        ).unwrap().with_surface_regions(vec![membrane_region]).unwrap();

        let pg_material = material_entry(
            "material:pg-sacculus-test",
            MaterialQuantity::Mass(MassKg::new(0.25).unwrap()),
        );
        let pg_region = StructureSurfaceRegionState::new(
            "surface:whole", StructuralIntegrity::Intact, StructuralFunction::Functional,
        ).unwrap();
        let pg = StructureState::new(
            StructureId::new("structure:pg").unwrap(),
            StructureKind::PeptidoglycanSacculus,
            1,
            StructureComposition::Present(vec![pg_material.clone()]),
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap()
            .with_surface_regions(vec![pg_region]).unwrap()
            .with_regional_material_allocations(vec![
                StructureRegionMaterialAllocation::new("surface:whole", vec![pg_material]).unwrap(),
            ]).unwrap();
        let structures = OrganismStructureState::new(
            OrganismStructureContents::Present(vec![membrane, pg]),
            base.structures().pg_carrier().clone(),
            base.materials(),
        ).unwrap();
        let organism = OrganismStateAggregate::new(
            base.organism_id().clone(),
            base.spatial_state().clone(),
            base.materials().clone(),
            structures,
            base.machinery().clone(),
            base.information().clone(),
            base.condition().clone(),
        ).unwrap();
        // This fixture deliberately includes one explicit surface region shared
        // by membrane and PG so the aggregate's cross-structure binding is tested.
        let _geometry = OrganismBodyGeometry::new(
            profile_id,
            1,
            GeometryStatus::Approved,
            BodyShape::Capsule {
                total_length_metres: 2.0e-6,
                diameter_metres: 0.8e-6,
            },
            vec![SurfaceCoordinateRegion::new("surface:whole", 0.0, 1.0, 0.0, 1.0).unwrap()],
        ).unwrap();
        organism
    }

    fn m1_test_geometry(
        profile_id: ProfileId,
        region_id: &str,
    ) -> crate::body_geometry::OrganismBodyGeometry {
        use crate::body_geometry::{BodyShape, GeometryStatus, OrganismBodyGeometry, SurfaceCoordinateRegion};
        OrganismBodyGeometry::new(
            profile_id,
            1,
            GeometryStatus::Approved,
            BodyShape::Capsule {
                total_length_metres: 2.0e-6,
                diameter_metres: 0.8e-6,
            },
            vec![SurfaceCoordinateRegion::new(region_id, 0.0, 1.0, 0.0, 1.0).unwrap()],
        ).unwrap()
    }

    fn profile_bound_founder_with_expression(
        relative_abundance: f64,
        definition_evidence_ready: bool,
    ) -> (FounderSeedEnvelope, crate::profile::ProfileCatalog, CatalogVersionId, u32) {
        use crate::{
            capability::{CapabilityExpressionState, CapabilityRealizerDefinition, CapabilitySubstrateReference, TransportResponseLawReference, EvidenceValue},
            configuration::{ParameterProvenance, ParameterStatus},
            identity::{GenomeId, GenomeVersionId},
            organism::{GenomeProfileBinding, OrganismInformationContents},
            profile::{CapabilityRequirement, ProfileCatalog, ProfileDefinition},
        };
        let profile_id = ProfileId::new("profile:t0-machinery-readiness").unwrap();
        let capability_id = CapabilityId::new("capability:glucose-uptake").unwrap();
        let provenance = |unit: &str| ParameterProvenance::new(
            unit, "test evidence", "fixture evidence for T0 gate", profile_id.clone(),
        ).unwrap();
        let definition = CapabilityRealizerDefinition::new(
            capability_id.clone(), 1, profile_id.clone(),
            FunctionalMachineryClass::Fm02GlucoseAcquisition,
            EvidenceValue::new(
                if definition_evidence_ready { ParameterStatus::Approved } else { ParameterStatus::Unresolved },
                if definition_evidence_ready {
                    Some(vec![CapabilitySubstrateReference::new(
                        MaterialDefinitionId::new("material:glucose").unwrap(), 1,
                    ).unwrap()])
                } else { None },
                provenance("material identity"), &profile_id,
            ).unwrap(),
            EvidenceValue::new(
                if definition_evidence_ready { ParameterStatus::Approved } else { ParameterStatus::Unresolved },
                if definition_evidence_ready {
                    Some(TransportResponseLawReference::new("law:glucose-uptake", 1, "passive membrane transport").unwrap())
                } else { None },
                provenance("law reference"), &profile_id,
            ).unwrap(),
        ).unwrap();

        let original = partial_m1_organism();
        let carrier_reference = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:heritable-carrier").unwrap(), 1,
        ).unwrap();
        let resources = original.materials().resources().with_pool_contents(
            InternalResourceType::HeritableInformationMaterial,
            ResourcePoolContents::Present(vec![material_entry(
                "material:heritable-carrier", MaterialQuantity::Mass(MassKg::new(0.1).unwrap()),
            )]),
        ).unwrap();
        let materials = OrganismMaterialState::new(
            resources, original.materials().acquired_material().clone(),
        ).unwrap();
        let structures = OrganismStructureState::new(
            original.structures().structures().clone(),
            original.structures().pg_carrier().clone(),
            &materials,
        ).unwrap();
        let instance = crate::capability::CapabilityInstanceState::new(
            &definition,
            StructureId::new("structure:membrane").unwrap(),
            CapabilityExpressionState::new(
                ParameterStatus::Approved, Some(relative_abundance), provenance("1"), &profile_id,
            ).unwrap(),
        ).unwrap();
        let machinery = original.machinery().clone()
            .with_capability_instances(vec![instance]).unwrap();
        let genome_id = GenomeId::new("genome:t0-readiness").unwrap();
        let genome_version = GenomeVersionId::new("genome-version:t0-readiness").unwrap();
        let heritable = HeritableInformationState::new(
            genome_id.clone(), genome_version.clone(), InformationIntegrity::Intact,
            vec![carrier_reference.clone()],
        ).unwrap();
        let information = OrganismInformationState::new(
            OrganismInformationContents::Present(heritable), &materials,
        ).unwrap().with_profile_binding(GenomeProfileBinding::new(
            genome_id, genome_version, profile_id.clone(),
        )).unwrap();
        let organism = OrganismStateAggregate::new(
            original.organism_id().clone(), original.spatial_state().clone(),
            materials, structures, machinery, information, original.condition().clone(),
        ).unwrap();
        let provenance = FounderSeedProvenance::new(FounderSeedProvenanceContents::Present(vec![
            FounderMaterialProvenance::new(
                MaterialDefinitionReference::new(MaterialDefinitionId::new("material:composite-seed").unwrap(), 1).unwrap(),
                FounderMaterialOrigin::AbioticCompositeStock,
            ),
            FounderMaterialProvenance::new(
                MaterialDefinitionReference::new(MaterialDefinitionId::new("material:membrane-composition").unwrap(), 1).unwrap(),
                FounderMaterialOrigin::BiologicalFounderSeed,
            ),
            FounderMaterialProvenance::new(
                carrier_reference,
                FounderMaterialOrigin::BiologicalFounderSeed,
            ),
        ])).unwrap();
        let envelope = FounderSeedEnvelope::new(
            RunId::new("run:t0-machinery-readiness").unwrap(), profile_id.clone(),
            organism, provenance,
        ).unwrap();
        let profile = ProfileDefinition::new(profile_id, 1, vec![definition]).unwrap()
            .with_required_capabilities(vec![CapabilityRequirement::new(capability_id, 1).unwrap()]).unwrap()
            .with_required_machinery_classes(vec![FunctionalMachineryClass::Fm02GlucoseAcquisition]).unwrap();
        let catalog_version = CatalogVersionId::new("catalog:t0-machinery-readiness").unwrap();
        let catalog = ProfileCatalog::new(catalog_version.clone(), vec![profile]).unwrap();
        (envelope, catalog, catalog_version, 1)
    }

    #[test]
    fn provisional_material_source_evidence_is_explicit_and_requires_rationale_and_uncertainty() {
        let reference = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:estimated-stock").unwrap(), 1,
        ).unwrap();
        let unspecified = FounderMaterialProvenance::new(
            reference.clone(), FounderMaterialOrigin::AbioticCompositeStock,
        );
        assert!(!unspecified.has_usable_source_evidence());

        let estimated = FounderMaterialProvenance::new(
            reference, FounderMaterialOrigin::AbioticCompositeStock,
        ).with_source_evidence(FounderMaterialSourceEvidence::ProvisionalEstimate {
            rationale: "Initial configurable T0 estimate pending calibration".to_owned(),
            uncertainty: "Broad provisional range; not an experimental measurement".to_owned(),
        });
        assert!(estimated.has_usable_source_evidence());
        assert!(matches!(
            estimated.source_evidence(),
            Some(FounderMaterialSourceEvidence::ProvisionalEstimate { .. })
        ));
    }

    #[test]
    fn complete_provisional_source_evidence_resolves_source_gate_only_after_profile_validation() {
        let reference = MaterialDefinitionReference::new(
            MaterialDefinitionId::new("material:estimated-stock").unwrap(), 1,
        ).unwrap();
        let record = FounderMaterialProvenance::new(
            reference, FounderMaterialOrigin::AbioticCompositeStock,
        ).with_source_evidence(FounderMaterialSourceEvidence::ProvisionalEstimate {
            rationale: "Configurable initial T0 estimate".to_owned(),
            uncertainty: "Uncalibrated provisional range".to_owned(),
        });
        let provenance = FounderSeedProvenance::new(
            FounderSeedProvenanceContents::Present(vec![record]),
        ).unwrap();
        let mut report = FounderReadinessReport {
            organism_id: OrganismId::new("organism:founder").unwrap(),
            unresolved_domains: vec![
                FounderStateDomain::FounderMaterialSourceProvenanceAndProfileCompatibility,
            ],
            blocked_requirements: Vec::new(),
        };

        resolve_source_provenance_gate(
            &mut report, &provenance,
            &Ok::<(), crate::founder_profile::FounderProfileError>(()),
        );
        assert_eq!(
            report.status(FounderStateDomain::FounderMaterialSourceProvenanceAndProfileCompatibility),
            FounderDomainStatus::Resolved,
        );

        report.unresolved_domains.push(
            FounderStateDomain::FounderMaterialSourceProvenanceAndProfileCompatibility,
        );
        resolve_source_provenance_gate(
            &mut report, &provenance,
            &Err(crate::founder_profile::FounderProfileError::ProfileVersionNotPinned),
        );
        assert_eq!(
            report.status(FounderStateDomain::FounderMaterialSourceProvenanceAndProfileCompatibility),
            FounderDomainStatus::Unresolved,
        );
    }

    #[test]
    fn aggregate_body_geometry_requires_exact_profile_version_and_known_membrane_pg_regions() {
        let organism = geometry_bound_organism();
        let profile_id = organism.information().profile_binding().unwrap().profile_id().clone();
        let geometry = m1_test_geometry(profile_id.clone(), "surface:whole");
        assert!(organism.clone().with_body_geometry(geometry.clone(), 1).is_ok());

        let wrong_profile = m1_test_geometry(ProfileId::new("profile:wrong").unwrap(), "surface:whole");
        assert_eq!(
            organism.clone().with_body_geometry(wrong_profile, 1).unwrap_err(),
            crate::organism::OrganismStateAggregateError::BodyGeometryProfileMismatch,
        );
        assert_eq!(
            organism.clone().with_body_geometry(geometry.clone(), 2).unwrap_err(),
            crate::organism::OrganismStateAggregateError::BodyGeometryProfileVersionMismatch,
        );
        let unknown_region = m1_test_geometry(profile_id, "surface:unknown");
        assert_eq!(
            organism.with_body_geometry(unknown_region, 1).unwrap_err(),
            crate::organism::OrganismStateAggregateError::UnknownStructureSurfaceRegion("surface:whole".to_owned()),
        );
    }

    #[test]
    fn geometry_and_localized_pg_state_survive_aggregate_rebuild_and_clone() {
        let organism = geometry_bound_organism();
        let profile_id = organism.information().profile_binding().unwrap().profile_id().clone();
        let geometry = m1_test_geometry(profile_id, "surface:whole");
        let attached = organism.with_body_geometry(geometry.clone(), 1).unwrap();

        // with_materials is a common aggregate rebuild path used by runtime
        // staging. It must preserve the profile-pinned geometry and PG region.
        let rebuilt = attached.with_materials(attached.materials().clone()).unwrap();
        assert_eq!(rebuilt.body_geometry(), Some(&geometry));
        assert_eq!(rebuilt.spatial_state(), attached.spatial_state());
        assert_eq!(rebuilt.structures(), attached.structures());

        let crate::organism::OrganismStructureContents::Present(structures) =
            rebuilt.structures().structures() else {
                panic!("localized structures remain present");
            };
        let pg = structures.iter().find(|s| s.kind() == StructureKind::PeptidoglycanSacculus).unwrap();
        assert_eq!(pg.surface_regions().unwrap()[0].region_id(), "surface:whole");
        assert_eq!(pg.regional_material_allocations().unwrap()[0].region_id(), "surface:whole");

        // Exercise the actual in-memory versioned snapshot owner, not just an
        // isolated aggregate clone. The explicit footprint and localized PG
        // state must round-trip together with the profile-pinned body geometry.
        let world_geometry = WorldGeometry::new(
            LengthMetre::new(1.0).unwrap(),
            LengthMetre::new(1.0).unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
        ).unwrap();
        let patch = Patch::new(
            PatchId::new("patch:geometry").unwrap(),
            PatchCoordinate::new(0, 0),
            Vec::new(),
            EnvironmentalConditions::new(
                TemperatureKelvin::new(293.15).unwrap(),
                PhValue::new(7.0).unwrap(),
                Some(PressurePascal::new(101_325.0).unwrap()),
            ),
        ).unwrap();
        let world = World::new(
            WorldId::new("world:geometry-snapshot").unwrap(),
            world_geometry,
            BoundaryCondition::Closed,
            vec![patch],
        ).unwrap();
        rebuilt.validate_body_footprint(&world).unwrap();
        let spatially_validated = rebuilt.with_validated_spatial_state(
            rebuilt.spatial_state().clone(), &world,
        ).unwrap();
        let mut runtime = SimulationRuntimeState::new(world);
        runtime.register_organism(spatially_validated).unwrap();
        let snapshot = VersionedState::new(
            SnapshotId::new("snapshot:geometry-roundtrip").unwrap(), runtime,
        );
        let restored = snapshot.clone();
        let restored_organism = &restored.value().organisms()[0];
        assert_eq!(restored_organism.body_geometry(), Some(&geometry));
        assert_eq!(restored_organism.spatial_state(), rebuilt.spatial_state());
        assert_eq!(restored_organism.structures(), rebuilt.structures());
    }

    #[test]
    fn founder_profile_rejects_required_capabilities_without_execution_ready_definition_evidence() {
        let (envelope, catalog, catalog_version, version) =
            profile_bound_founder_with_expression(0.5, false);
        assert_eq!(
            crate::founder_profile::validate_founder_profile(
                &envelope, &catalog, &catalog_version, version,
            ),
            Err(crate::founder_profile::FounderProfileError::RequiredCapabilityDefinitionNotExecutionReady),
        );
    }

    #[test]
    fn founder_profile_requires_positive_execution_ready_capability_expression() {
        let (envelope, catalog, catalog_version, version) = profile_bound_founder_with_expression(0.0, true);
        assert_eq!(
            crate::founder_profile::validate_founder_profile(
                &envelope, &catalog, &catalog_version, version,
            ),
            Err(crate::founder_profile::FounderProfileError::RequiredCapabilityNotExpressed),
        );
        let (envelope, catalog, catalog_version, version) = profile_bound_founder_with_expression(0.5, true);
        assert_eq!(
            crate::founder_profile::validate_founder_profile(
                &envelope, &catalog, &catalog_version, version,
            ),
            Ok(()),
        );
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
    fn m1_founder_requires_a_positive_explicit_t0_atp_reserve() {
        let blockers = M1BaselineRequirements::new(ProfileId::new("profile:m1").unwrap())
            .evaluate(&partial_m1_organism());
        assert!(blockers.contains(&FounderRequirementBlocker::AtpReserveNotPositive));
        assert_eq!(FounderRequirementBlocker::AtpReserveNotPositive.domain(), FounderStateDomain::EnergyReserve);
    }

    #[test]
    fn positive_t0_atp_reserve_satisfies_the_energy_presence_gate() {
        let organism = partial_m1_organism_with_atp(0.25);
        let blockers = M1BaselineRequirements::new(ProfileId::new("profile:m1").unwrap())
            .evaluate(&organism);
        assert!(!blockers.contains(&FounderRequirementBlocker::AtpReserveNotPositive));
    }

    #[test]
    fn founder_provenance_distinguishes_biological_seed_from_abiotic_stock() {
        let organism = partial_m1_organism();
        let provenance = FounderSeedProvenance::new(
            FounderSeedProvenanceContents::Present(vec![
                FounderMaterialProvenance::new(
                    MaterialDefinitionReference::new(
                        MaterialDefinitionId::new("material:composite-seed").unwrap(),
                        1,
                    )
                    .unwrap(),
                    FounderMaterialOrigin::AbioticCompositeStock,
                ),
                FounderMaterialProvenance::new(
                    MaterialDefinitionReference::new(
                        MaterialDefinitionId::new("material:membrane-composition").unwrap(),
                        1,
                    )
                    .unwrap(),
                    FounderMaterialOrigin::BiologicalFounderSeed,
                ),
            ]),
        )
        .unwrap();
        assert_eq!(provenance.validate_against(&organism), Ok(()));
    }

    #[test]
    fn founder_provenance_rejects_abiotic_stock_mislabeled_as_biological_seed() {
        let organism = partial_m1_organism();
        let provenance = FounderSeedProvenance::new(
            FounderSeedProvenanceContents::Present(vec![
                FounderMaterialProvenance::new(
                    MaterialDefinitionReference::new(
                        MaterialDefinitionId::new("material:composite-seed").unwrap(),
                        1,
                    )
                    .unwrap(),
                    FounderMaterialOrigin::BiologicalFounderSeed,
                ),
                FounderMaterialProvenance::new(
                    MaterialDefinitionReference::new(
                        MaterialDefinitionId::new("material:membrane-composition").unwrap(),
                        1,
                    )
                    .unwrap(),
                    FounderMaterialOrigin::BiologicalFounderSeed,
                ),
            ]),
        )
        .unwrap();
        assert_eq!(
            provenance.validate_against(&organism),
            Err(FounderProvenanceError::MaterialOriginMismatch)
        );
    }

    #[test]
    fn founder_provenance_resolves_every_owned_material_in_the_pinned_catalog() {
        let organism = partial_m1_organism();
        let provenance = FounderSeedProvenance::new(
            FounderSeedProvenanceContents::Present(vec![
                FounderMaterialProvenance::new(
                    MaterialDefinitionReference::new(
                        MaterialDefinitionId::new("material:composite-seed").unwrap(),
                        1,
                    )
                    .unwrap(),
                    FounderMaterialOrigin::AbioticCompositeStock,
                ),
                FounderMaterialProvenance::new(
                    MaterialDefinitionReference::new(
                        MaterialDefinitionId::new("material:membrane-composition").unwrap(),
                        1,
                    )
                    .unwrap(),
                    FounderMaterialOrigin::BiologicalFounderSeed,
                ),
            ]),
        )
        .unwrap();
        provenance.validate_against(&organism).unwrap();

        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:m1-test").unwrap(),
            vec![
                MaterialDefinition::new(
                    MaterialDefinitionId::new("material:composite-seed").unwrap(),
                    1,
                    "Composite founder stock",
                )
                .unwrap(),
                MaterialDefinition::new(
                    MaterialDefinitionId::new("material:membrane-composition").unwrap(),
                    1,
                    "Membrane composition",
                )
                .unwrap(),
            ],
            Vec::new(),
        )
        .unwrap();
        assert_eq!(provenance.validate_catalog(&catalog), Ok(()));
    }

    #[test]
    fn founder_provenance_rejects_a_missing_pinned_catalog_definition() {
        let provenance = FounderSeedProvenance::new(
            FounderSeedProvenanceContents::Present(vec![
                FounderMaterialProvenance::new(
                    MaterialDefinitionReference::new(
                        MaterialDefinitionId::new("material:missing").unwrap(),
                        2,
                    )
                    .unwrap(),
                    FounderMaterialOrigin::AbioticCompositeStock,
                ),
            ]),
        )
        .unwrap();
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:m1-test").unwrap(),
            Vec::new(),
            Vec::new(),
        )
        .unwrap();
        assert_eq!(
            provenance.validate_catalog(&catalog),
            Err(FounderProvenanceError::UnknownCatalogDefinition {
                material_id: MaterialDefinitionId::new("material:missing").unwrap(),
                material_version: 2,
            })
        );
    }

    #[test]
    fn unresolved_founder_provenance_remains_unresolved_during_catalog_validation() {
        let provenance =
            FounderSeedProvenance::new(FounderSeedProvenanceContents::Unresolved).unwrap();
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:m1-test").unwrap(),
            Vec::new(),
            Vec::new(),
        )
        .unwrap();
        assert_eq!(provenance.validate_catalog(&catalog), Ok(()));
        assert!(!provenance.is_locally_resolved());
    }

    #[test]
    fn organism_can_retain_a_profile_neutral_compartment_topology() {
        use crate::compartment::{CompartmentState, CompartmentTopology};
        let organism = partial_m1_organism();
        let cytosol = CompartmentState::new(
            crate::identity::CompartmentId::new("compartment:cytosol").unwrap(),
            "cytosol",
            None,
            Some(crate::identity::StructureId::new("structure:membrane").unwrap()),
        ).unwrap();
        let topology = CompartmentTopology::new(
            vec![cytosol], organism.structures().structures(),
        ).unwrap();
        let organism = organism.with_compartment_topology(topology).unwrap();
        assert_eq!(organism.compartment_topology().unwrap().compartments().len(), 1);
    }

    #[test]
    fn m1_requirements_are_bound_to_a_profile_id() {
        let profile_id = ProfileId::new("profile:m1").unwrap();
        let requirements = M1BaselineRequirements::new(profile_id.clone());
        assert_eq!(requirements.profile_id(), &profile_id);
        assert_eq!(M1BaselineRequirements::required_structure_kinds().len(), 3);
        assert_eq!(M1BaselineRequirements::required_machinery_classes().len(), 12);
        assert!(!M1BaselineRequirements::required_machinery_classes().contains(
            &FunctionalMachineryClass::Fm12IonPhOsmoticHomeostasis
        ));
    }


    #[test]
    fn founder_target_demand_seed_stock_route_requires_abiotic_provenance_and_sufficient_inventory() {
        use crate::{
            configuration::{ParameterProvenance, ParameterStatus},
            identity::{CatalogVersionId, MaterialDefinitionId, ParameterId, RunId},
            material::{MaterialCatalog, MaterialDefinition},
            organism::MaterialDefinitionReference,
            profile::{ProfileCatalog, ProfileDefinition, TargetDemandSeedStockBinding},
            target_demand::{
                ProfileTargetDemandDeclaration, TargetDemandDomain, TargetDemandParameter,
                TargetDemandParameterKind, TargetDemandSlot, TargetDemandValue,
            },
        };
        let profile_id = ProfileId::new("profile:seed-stock-route").unwrap();
        let stock_id = MaterialDefinitionId::new("material:composite-seed").unwrap();
        let stock_reference = MaterialDefinitionReference::new(stock_id.clone(), 1).unwrap();
        let slot = TargetDemandSlot::new(
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::ConstituentMaterial,
            Some("FM-02|seed-stock-constituent".to_owned()),
        ).unwrap();
        let parameter = TargetDemandParameter::new(
            ParameterId::new("demand:r3:constituent:seed-stock").unwrap(),
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::ConstituentMaterial,
            Some("FM-02|seed-stock-constituent".to_owned()),
            ParameterStatus::Approved,
            Some(TargetDemandValue::MaterialReference(stock_reference.clone())),
            ParameterProvenance::new(
                "1", "approved profile target", "exact constituent identity", profile_id.clone(),
            ).unwrap(),
            &profile_id,
        ).unwrap();
        let amount_slot = TargetDemandSlot::new(
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::ConstituentRequiredAmount,
            Some("FM-02|seed-stock-constituent".to_owned()),
        ).unwrap();
        let amount_parameter = TargetDemandParameter::new(
            ParameterId::new("demand:r3:constituent:seed-stock:required-amount").unwrap(),
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::ConstituentRequiredAmount,
            Some("FM-02|seed-stock-constituent".to_owned()),
            ParameterStatus::Approved,
            Some(TargetDemandValue::MaterialQuantity(
                MaterialQuantity::Mass(MassKg::new(0.25).unwrap()),
            )),
            ParameterProvenance::new(
                "kg", "approved profile target", "independently evidenced constituent requirement", profile_id.clone(),
            ).unwrap(),
            &profile_id,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(
            profile_id.clone(), 1, vec![parameter, amount_parameter],
        ).unwrap();
        let binding = TargetDemandSeedStockBinding::new(
            slot.clone(), stock_reference.clone(),
            MaterialQuantity::Mass(MassKg::new(0.5).unwrap()),
            "evidence:approved-t0-stock-composition",
        ).unwrap();
        let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
            .with_target_demand_declaration(declaration).unwrap()
            .with_required_target_demand_slots(vec![slot.clone(), amount_slot]).unwrap()
            .with_target_demand_seed_stock_bindings(vec![binding]).unwrap();
        let catalog_version = CatalogVersionId::new("catalog:seed-stock-test").unwrap();
        let profile_catalog = ProfileCatalog::new(catalog_version.clone(), vec![profile.clone()]).unwrap();
        let material_catalog = MaterialCatalog::new(
            catalog_version,
            vec![
                MaterialDefinition::new(stock_id, 1, "Composite T0 stock").unwrap(),
                MaterialDefinition::new(
                    MaterialDefinitionId::new("material:membrane-composition").unwrap(),
                    1, "Membrane composition",
                ).unwrap(),
            ],
            Vec::new(),
        ).unwrap();
        let provenance = FounderSeedProvenance::new(FounderSeedProvenanceContents::Present(vec![
            FounderMaterialProvenance::new(
                stock_reference.clone(),
                FounderMaterialOrigin::AbioticCompositeStock,
            ),
            FounderMaterialProvenance::new(
                MaterialDefinitionReference::new(
                    MaterialDefinitionId::new("material:membrane-composition").unwrap(), 1,
                ).unwrap(),
                FounderMaterialOrigin::BiologicalFounderSeed,
            ),
        ])).unwrap();
        let seed = FounderSeedEnvelope::new(
            RunId::new("run:seed-stock-route").unwrap(),
            profile_id.clone(),
            partial_m1_organism(),
            provenance,
        ).unwrap();
        assert_eq!(
            validate_profile_target_demand_material_references(
                &profile_id, 1, &profile_catalog, &material_catalog, std::slice::from_ref(&seed),
            ),
            Ok(()),
        );

        let underallocated = TargetDemandSeedStockBinding::new(
            slot.clone(), stock_reference.clone(),
            MaterialQuantity::Mass(MassKg::new(0.1).unwrap()),
            "evidence:approved-t0-stock-composition",
        ).unwrap();
        assert!(matches!(
            profile.clone().with_target_demand_seed_stock_bindings(vec![underallocated]),
            Err(crate::profile::ProfileCatalogError::InvalidTargetDemandSeedStockBinding(
                crate::profile::TargetDemandSeedStockBindingError::AllocationBelowRequiredQuantityOrBasisMismatch
            )),
        ));

        let wrong_basis = TargetDemandSeedStockBinding::new(
            slot.clone(), stock_reference.clone(),
            MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(0.1).unwrap()),
            "evidence:approved-t0-stock-composition",
        ).unwrap();
        assert!(matches!(
            profile.clone().with_target_demand_seed_stock_bindings(vec![wrong_basis]),
            Err(crate::profile::ProfileCatalogError::InvalidTargetDemandSeedStockBinding(
                crate::profile::TargetDemandSeedStockBindingError::AllocationBelowRequiredQuantityOrBasisMismatch
            )),
        ));

        let overallocated = TargetDemandSeedStockBinding::new(
            TargetDemandSlot::new(
                TargetDemandDomain::R3FunctionalMachinery,
                TargetDemandParameterKind::ConstituentMaterial,
                Some("FM-02|seed-stock-constituent".to_owned()),
            ).unwrap(),
            MaterialDefinitionReference::new(
                MaterialDefinitionId::new("material:composite-seed").unwrap(), 1,
            ).unwrap(),
            MaterialQuantity::Mass(MassKg::new(2.0).unwrap()),
            "evidence:approved-t0-stock-composition",
        ).unwrap();
        let overallocated_profile = profile.with_target_demand_seed_stock_bindings(vec![overallocated]).unwrap();
        let overallocated_catalog = ProfileCatalog::new(
            CatalogVersionId::new("catalog:seed-stock-test").unwrap(), vec![overallocated_profile],
        ).unwrap();
        assert_eq!(
            validate_profile_target_demand_material_references(
                &profile_id, 1, &overallocated_catalog, &material_catalog, &[seed],
            ),
            Err(FounderAssessmentError::TargetDemandSeedStockUnavailable),
        );
    }

    #[test]
    fn integrated_founder_assessment_validates_target_materials_against_run_catalog() {
        use crate::{
            configuration::{ParameterProvenance, ParameterStatus},
            identity::CatalogVersionId,
            material::{MaterialCatalog, MaterialDefinition},
            organism::MaterialDefinitionReference,
            profile::{ProfileCatalog, ProfileDefinition},
            target_demand::{
                ProfileTargetDemandDeclaration, TargetDemandDomain,
                TargetDemandParameter, TargetDemandParameterKind, TargetDemandValue,
            },
        };

        let profile_id = ProfileId::new("profile:m1").unwrap();
        let material_id = MaterialDefinitionId::new("material:l-alanine").unwrap();
        let parameter = TargetDemandParameter::new(
            crate::identity::ParameterId::new("demand:r3:constituent:l-alanine").unwrap(),
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::ConstituentMaterial,
            Some("FM-02|L-alanine".to_owned()),
            ParameterStatus::Approved,
            Some(TargetDemandValue::MaterialReference(
                MaterialDefinitionReference::new(material_id.clone(), 1).unwrap(),
            )),
            ParameterProvenance::new(
                "1",
                "profile target evidence",
                "exact material reference for selected component",
                profile_id.clone(),
            ).unwrap(),
            &profile_id,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(
            profile_id.clone(), 1, vec![parameter],
        ).unwrap();
        let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new())
            .unwrap()
            .with_target_demand_declaration(declaration)
            .unwrap();
        let catalog_version = CatalogVersionId::new("catalog:m1:v1").unwrap();
        let profile_catalog = ProfileCatalog::new(
            catalog_version.clone(), vec![profile],
        ).unwrap();
        let exact_material_catalog = MaterialCatalog::new(
            catalog_version.clone(),
            vec![MaterialDefinition::new(material_id.clone(), 1, "L-alanine").unwrap()],
            Vec::new(),
        ).unwrap();
        assert_eq!(
            validate_profile_target_demand_material_references(
                &profile_id, 1, &profile_catalog, &exact_material_catalog,
                &[],
            ),
            Ok(()),
        );

        let wrong_material_catalog = MaterialCatalog::new(
            catalog_version,
            vec![MaterialDefinition::new(material_id, 2, "L-alanine v2").unwrap()],
            Vec::new(),
        ).unwrap();
        assert_eq!(
            validate_profile_target_demand_material_references(
                &profile_id, 1, &profile_catalog, &wrong_material_catalog,
                &[],
            ),
            Err(FounderAssessmentError::TargetDemandMaterialReferenceNotFound),
        );
    }

    #[test]
    fn founder_target_demand_preflight_rejects_missing_required_slots() {
        use crate::{
            configuration::{ParameterProvenance, ParameterStatus},
            identity::{CatalogVersionId, ParameterId},
            material::MaterialCatalog,
            profile::{ProfileCatalog, ProfileDefinition},
            target_demand::{
                ProfileTargetDemandDeclaration, TargetDemandDomain, TargetDemandParameter,
                TargetDemandParameterKind, TargetDemandSlot,
            },
        };
        let profile_id = ProfileId::new("profile:incomplete-target").unwrap();
        let present = TargetDemandParameter::new(
            ParameterId::new("demand:membrane:target-amount").unwrap(),
            TargetDemandDomain::Membrane, TargetDemandParameterKind::TargetAmount, None,
            ParameterStatus::Unresolved, None,
            ParameterProvenance::new("kg", "profile target evidence", "unresolved", profile_id.clone()).unwrap(),
            &profile_id,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(profile_id.clone(), 1, vec![present]).unwrap();
        let required = vec![
            TargetDemandSlot::new(TargetDemandDomain::Membrane, TargetDemandParameterKind::TargetAmount, None).unwrap(),
            TargetDemandSlot::new(TargetDemandDomain::Membrane, TargetDemandParameterKind::LipidClass, Some("phospholipid-class-A".to_owned())).unwrap(),
        ];
        let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
            .with_target_demand_declaration(declaration).unwrap()
            .with_required_target_demand_slots(required).unwrap();
        let catalog_version = CatalogVersionId::new("catalog:target-demand").unwrap();
        let profile_catalog = ProfileCatalog::new(catalog_version.clone(), vec![profile]).unwrap();
        let material_catalog = MaterialCatalog::new(catalog_version, Vec::new(), Vec::new()).unwrap();
        assert_eq!(
            validate_profile_target_demand_material_references(&profile_id, 1, &profile_catalog, &material_catalog, &[]),
            Err(FounderAssessmentError::TargetDemandIncomplete),
        );
    }

    #[test]
    fn founder_target_demand_preflight_rejects_unrouted_required_constituent_material() {
        use crate::{
            configuration::{ParameterProvenance, ParameterStatus},
            identity::{CatalogVersionId, ParameterId},
            material::MaterialCatalog,
            profile::{ProfileCatalog, ProfileDefinition},
            organism::MaterialDefinitionReference,
            target_demand::{
                ProfileTargetDemandDeclaration, TargetDemandDomain, TargetDemandParameter,
                TargetDemandParameterKind, TargetDemandSlot, TargetDemandValue,
            },
        };
        let profile_id = ProfileId::new("profile:unrouted-constituent").unwrap();
        let material_id = MaterialDefinitionId::new("material:l-alanine").unwrap();
        let slot = TargetDemandSlot::new(
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::ConstituentMaterial,
            Some("FM-02|L-alanine".to_owned()),
        ).unwrap();
        let parameter = TargetDemandParameter::new(
            ParameterId::new("demand:r3:constituent:l-alanine").unwrap(),
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::ConstituentMaterial,
            Some("FM-02|L-alanine".to_owned()),
            ParameterStatus::Approved,
            Some(TargetDemandValue::MaterialReference(
                MaterialDefinitionReference::new(material_id.clone(), 1).unwrap(),
            )),
            ParameterProvenance::new(
                "1", "profile target evidence", "exact material identity", profile_id.clone(),
            ).unwrap(),
            &profile_id,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(profile_id.clone(), 1, vec![parameter]).unwrap();
        let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
            .with_target_demand_declaration(declaration).unwrap()
            .with_required_target_demand_slots(vec![slot]).unwrap();
        let catalog_version = CatalogVersionId::new("catalog:unrouted-constituent").unwrap();
        let profile_catalog = ProfileCatalog::new(catalog_version.clone(), vec![profile]).unwrap();
        let material_catalog = MaterialCatalog::new(
            catalog_version,
            vec![crate::material::MaterialDefinition::new(material_id, 1, "L-alanine").unwrap()],
            Vec::new(),
        ).unwrap();
        assert_eq!(
            validate_profile_target_demand_material_references(
                &profile_id, 1, &profile_catalog, &material_catalog,
                &[],
            ),
            Err(FounderAssessmentError::TargetDemandRouteCoverageIncomplete),
        );
    }

    #[test]
    fn founder_target_demand_preflight_rejects_requirement_manifest_without_declaration() {
        use crate::{
            identity::CatalogVersionId,
            material::MaterialCatalog,
            profile::{ProfileCatalog, ProfileDefinition},
            target_demand::{TargetDemandDomain, TargetDemandParameterKind, TargetDemandSlot},
        };
        let profile_id = ProfileId::new("profile:missing-target-declaration").unwrap();
        let required = TargetDemandSlot::new(
            TargetDemandDomain::PeptidoglycanSupport,
            TargetDemandParameterKind::PeptidoglycanChemotype,
            None,
        ).unwrap();
        let profile = ProfileDefinition::new(profile_id.clone(), 1, Vec::new()).unwrap()
            .with_required_target_demand_slots(vec![required]).unwrap();
        let catalog_version = CatalogVersionId::new("catalog:missing-target-declaration").unwrap();
        let profile_catalog = ProfileCatalog::new(catalog_version.clone(), vec![profile]).unwrap();
        let material_catalog = MaterialCatalog::new(catalog_version, Vec::new(), Vec::new()).unwrap();
        assert_eq!(
            validate_profile_target_demand_material_references(&profile_id, 1, &profile_catalog, &material_catalog, &[]),
            Err(FounderAssessmentError::TargetDemandDeclarationMissing),
        );
    }

    #[test]
    fn successful_profile_validation_resolves_bootstrap_gate_but_not_source_evidence() {
        let mut report = FounderReadinessReport {
            organism_id: OrganismId::new("organism:founder").unwrap(),
            unresolved_domains: vec![
                FounderStateDomain::FounderMaterialSourceProvenanceAndProfileCompatibility,
                FounderStateDomain::ProfileRequirednessAndBootstrapFeasibility,
            ],
            blocked_requirements: Vec::new(),
        };

        resolve_profile_bootstrap_gate(&mut report, &Ok(()));

        assert_eq!(
            report.status(FounderStateDomain::ProfileRequirednessAndBootstrapFeasibility),
            FounderDomainStatus::Resolved,
        );
        assert_eq!(
            report.status(FounderStateDomain::FounderMaterialSourceProvenanceAndProfileCompatibility),
            FounderDomainStatus::Unresolved,
        );
        assert!(!report.is_publishable());
    }

    #[test]
    fn failed_profile_validation_keeps_bootstrap_gate_unresolved() {
        let mut report = FounderReadinessReport {
            organism_id: OrganismId::new("organism:founder").unwrap(),
            unresolved_domains: vec![
                FounderStateDomain::ProfileRequirednessAndBootstrapFeasibility,
            ],
            blocked_requirements: Vec::new(),
        };
        let failure = Err(crate::founder_profile::FounderProfileError::ProfileVersionNotPinned);

        resolve_profile_bootstrap_gate(&mut report, &failure);

        assert_eq!(
            report.status(FounderStateDomain::ProfileRequirednessAndBootstrapFeasibility),
            FounderDomainStatus::Unresolved,
        );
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
    EnergyReserve,
    FounderSeedProvenance,
    FounderMaterialSourceProvenanceAndProfileCompatibility,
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
    const REQUIRED_STRUCTURES: [StructureKind; 3] = [
        StructureKind::CytoplasmicMembrane,
        StructureKind::PeptidoglycanSacculus,
        StructureKind::InternalAssembly,
    ];

    const REQUIRED_MACHINERY: [FunctionalMachineryClass; 12] = [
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
                    let expected_architecture = match required {
                        StructureKind::CytoplasmicMembrane => Some(StructureArchitecture::CytoplasmicMembraneBilayer),
                        StructureKind::PeptidoglycanSacculus => Some(StructureArchitecture::PeptidoglycanSacculusShell),
                        StructureKind::InternalAssembly => Some(StructureArchitecture::MreBLikeCorticalFilamentNetwork),
                        StructureKind::Accessory => None,
                    };
                    if expected_architecture.is_some_and(|expected| structure.architecture() != Some(expected)) {
                        blockers.push(FounderRequirementBlocker::StructureArchitectureMismatch(required));
                    }
                    if required == StructureKind::InternalAssembly && matches!(structure.composition(), StructureComposition::Unresolved) {
                        blockers.push(FounderRequirementBlocker::StructureCompositionUnresolved(required));
                    }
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

        if organism.materials().resources().atp_reserve().amount().value() <= 0.0 {
            blockers.push(FounderRequirementBlocker::AtpReserveNotPositive);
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
    StructureCompositionUnresolved(StructureKind),
    StructureArchitectureMismatch(StructureKind),
    StructureNotIntactAndFunctional(StructureKind),
    PgCarrierAbsent,
    PgCarrierNotPositive,
    MissingMachineryClass(FunctionalMachineryClass),
    NoFunctionalRealizerForClass(FunctionalMachineryClass),
    AcquiredMaterialStockAbsent,
    AcquiredMaterialStockNotPositive,
    AtpReserveNotPositive,
    InformationCompromised,
    FounderNotLiving,
}

impl FounderRequirementBlocker {
    fn domain(&self) -> FounderStateDomain {
        match self {
            Self::StructureCardinalityMismatch { .. }
            | Self::StructureCompositionNotPositive(_)
            | Self::StructureCompositionUnresolved(_)
            | Self::StructureArchitectureMismatch(_)
            | Self::StructureNotIntactAndFunctional(_)
            | Self::PgCarrierAbsent
            | Self::PgCarrierNotPositive => FounderStateDomain::Structures,
            Self::MissingMachineryClass(_) | Self::NoFunctionalRealizerForClass(_) => {
                FounderStateDomain::EssentialMachinery
            }
            Self::AcquiredMaterialStockAbsent | Self::AcquiredMaterialStockNotPositive => {
                FounderStateDomain::AcquiredMaterialInventory
            }
            Self::AtpReserveNotPositive => FounderStateDomain::EnergyReserve,
            Self::InformationCompromised => FounderStateDomain::HeritableInformationAndCarrier,
            Self::FounderNotLiving => FounderStateDomain::BiologicalCondition,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FounderMaterialOrigin {
    /// Material belongs to the preassembled biological founder state at T0.
    BiologicalFounderSeed,
    /// Material belongs to the separately owned abiotic heterogeneous T0 stock.
    AbioticCompositeStock,
}

/// Explicit basis for a material's source classification. Provisional estimates
/// are acceptable for an initial founder, but remain visibly distinguishable
/// from established source records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FounderMaterialSourceEvidence {
    Established { basis: String },
    ProvisionalEstimate { rationale: String, uncertainty: String },
}

impl FounderMaterialSourceEvidence {
    fn is_usable(&self) -> bool {
        match self {
            Self::Established { basis } => !basis.trim().is_empty(),
            Self::ProvisionalEstimate { rationale, uncertainty } =>
                !rationale.trim().is_empty() && !uncertainty.trim().is_empty(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FounderMaterialProvenance {
    reference: MaterialDefinitionReference,
    origin: FounderMaterialOrigin,
    source_evidence: Option<FounderMaterialSourceEvidence>,
}

impl FounderMaterialProvenance {
    pub fn new(
        reference: MaterialDefinitionReference,
        origin: FounderMaterialOrigin,
    ) -> Self {
        Self { reference, origin, source_evidence: None }
    }

    pub fn with_source_evidence(
        mut self,
        evidence: FounderMaterialSourceEvidence,
    ) -> Self {
        self.source_evidence = Some(evidence);
        self
    }

    pub fn has_usable_source_evidence(&self) -> bool {
        self.source_evidence.as_ref().is_some_and(FounderMaterialSourceEvidence::is_usable)
    }

    pub fn source_evidence(&self) -> Option<&FounderMaterialSourceEvidence> {
        self.source_evidence.as_ref()
    }

    pub fn reference(&self) -> &MaterialDefinitionReference {
        &self.reference
    }

    pub const fn origin(&self) -> FounderMaterialOrigin {
        self.origin
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FounderSeedProvenanceContents {
    Present(Vec<FounderMaterialProvenance>),
    Unresolved,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FounderProvenanceError {
    EmptyPresentProvenance,
    InvalidMaterialVersion,
    DuplicateMaterialReference,
    OwnerStateUnresolved,
    DuplicateOwnedMaterialReference,
    MissingMaterialProvenance,
    UnknownMaterialProvenance,
    MaterialOriginMismatch,
    UnknownCatalogDefinition {
        material_id: crate::identity::MaterialDefinitionId,
        material_version: u32,
    },
}

impl std::fmt::Display for FounderProvenanceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPresentProvenance => {
                f.write_str("present founder provenance must contain at least one material record")
            }
            Self::InvalidMaterialVersion => {
                f.write_str("founder provenance material version must be greater than zero")
            }
            Self::DuplicateMaterialReference => {
                f.write_str("founder provenance cannot repeat a material ID/version")
            }
            Self::OwnerStateUnresolved => {
                f.write_str("founder material owners must be resolved before provenance can be complete")
            }
            Self::DuplicateOwnedMaterialReference => {
                f.write_str("one material ID/version is listed under multiple founder owners")
            }
            Self::MissingMaterialProvenance => {
                f.write_str("a founder-owned material has no provenance record")
            }
            Self::UnknownMaterialProvenance => {
                f.write_str("founder provenance contains a material not owned by the organism")
            }
            Self::MaterialOriginMismatch => {
                f.write_str("founder material origin does not match its authoritative owner")
            }
            Self::UnknownCatalogDefinition { material_id, material_version } => write!(
                f,
                "founder material {material_id} version {material_version} is absent from the pinned catalog"
            ),
        }
    }
}

impl std::error::Error for FounderProvenanceError {}

/// T0 material-origin manifest. It classifies the preassembled organism state
/// separately from the abiotic composite stock; exact source identities and
/// catalog composition remain profile-level obligations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FounderSeedProvenance {
    contents: FounderSeedProvenanceContents,
}

impl FounderSeedProvenance {
    pub fn new(
        contents: FounderSeedProvenanceContents,
    ) -> Result<Self, FounderProvenanceError> {
        if let FounderSeedProvenanceContents::Present(records) = &contents {
            if records.is_empty() {
                return Err(FounderProvenanceError::EmptyPresentProvenance);
            }
            let mut seen = HashSet::new();
            for record in records {
                if !seen.insert(record.reference().clone()) {
                    return Err(FounderProvenanceError::DuplicateMaterialReference);
                }
            }
        }
        Ok(Self { contents })
    }

    pub fn contents(&self) -> &FounderSeedProvenanceContents {
        &self.contents
    }

    pub fn is_locally_resolved(&self) -> bool {
        matches!(&self.contents, FounderSeedProvenanceContents::Present(_))
    }

    /// Resolve every founder-owned material against the exact immutable
    /// catalog supplied by the active run. This checks identity/version
    /// existence only; profile compatibility and scientific source evidence
    /// remain separate requirements.
    pub fn validate_catalog(
        &self,
        catalog: &MaterialCatalog,
    ) -> Result<(), FounderProvenanceError> {
        let FounderSeedProvenanceContents::Present(records) = &self.contents else {
            return Ok(());
        };
        for record in records {
            if catalog
                .resolve_definition(
                    record.reference().material_id(),
                    record.reference().material_version(),
                )
                .is_none()
            {
                return Err(FounderProvenanceError::UnknownCatalogDefinition {
                    material_id: record.reference().material_id().clone(),
                    material_version: record.reference().material_version(),
                });
            }
        }
        Ok(())
    }

    pub fn validate_against(
        &self,
        organism: &OrganismStateAggregate,
    ) -> Result<(), FounderProvenanceError> {
        let FounderSeedProvenanceContents::Present(records) = &self.contents else {
            return Ok(());
        };
        let mut expected = HashMap::new();

        for pool in organism.materials().resources().pools() {
            match pool.contents() {
                crate::organism::ResourcePoolContents::Present(entries) => {
                    for entry in entries {
                        let reference = MaterialDefinitionReference::new(
                            entry.material_id().clone(),
                            entry.material_version(),
                        )
                        .map_err(|_| FounderProvenanceError::InvalidMaterialVersion)?;
                        if expected
                            .insert(reference, FounderMaterialOrigin::BiologicalFounderSeed)
                            .is_some()
                        {
                            return Err(FounderProvenanceError::DuplicateOwnedMaterialReference);
                        }
                    }
                }
                crate::organism::ResourcePoolContents::Adaptive(adaptive) => {
                    let evidenced = adaptive.composition()
                        .ok_or(FounderProvenanceError::OwnerStateUnresolved)?;
                    if evidenced.composition().characterization()
                        != crate::material::CompositionCharacterization::Complete
                    {
                        return Err(FounderProvenanceError::OwnerStateUnresolved);
                    }
                    for constituent in evidenced.composition().constituents() {
                        let reference = MaterialDefinitionReference::new(
                            constituent.material_id().clone(),
                            constituent.material_version(),
                        ).map_err(|_| FounderProvenanceError::InvalidMaterialVersion)?;
                        if expected.insert(
                            reference,
                            FounderMaterialOrigin::BiologicalFounderSeed,
                        ).is_some() {
                            return Err(FounderProvenanceError::DuplicateOwnedMaterialReference);
                        }
                    }
                }
                crate::organism::ResourcePoolContents::Mixed(mixed) => {
                    if mixed.unresolved_remainder().is_positive() {
                        return Err(FounderProvenanceError::OwnerStateUnresolved);
                    }
                    for entry in mixed.identified() {
                        let reference = MaterialDefinitionReference::new(
                            entry.material_id().clone(),
                            entry.material_version(),
                        ).map_err(|_| FounderProvenanceError::InvalidMaterialVersion)?;
                        if expected.insert(
                            reference,
                            FounderMaterialOrigin::BiologicalFounderSeed,
                        ).is_some() {
                            return Err(FounderProvenanceError::DuplicateOwnedMaterialReference);
                        }
                    }
                }
                crate::organism::ResourcePoolContents::Bounded(bounded) => {
                    if bounded.characterization()
                        != crate::material::CompositionCharacterization::Complete
                    {
                        return Err(FounderProvenanceError::OwnerStateUnresolved);
                    }
                    for constituent in bounded.joint_composition().constituents() {
                        let reference = MaterialDefinitionReference::new(
                            constituent.material_id().clone(),
                            constituent.material_version(),
                        ).map_err(|_| FounderProvenanceError::InvalidMaterialVersion)?;
                        if expected.insert(
                            reference,
                            FounderMaterialOrigin::BiologicalFounderSeed,
                        ).is_some() {
                            return Err(FounderProvenanceError::DuplicateOwnedMaterialReference);
                        }
                    }
                }
                crate::organism::ResourcePoolContents::ExplicitlyAbsent => {}
                crate::organism::ResourcePoolContents::Unresolved => {
                    return Err(FounderProvenanceError::OwnerStateUnresolved);
                }
            }
        }

        match organism.materials().acquired_material().contents() {
            AcquiredMaterialContents::Present(entries) => {
                for entry in entries {
                    let reference = MaterialDefinitionReference::new(
                        entry.material_id().clone(),
                        entry.material_version(),
                    )
                    .map_err(|_| FounderProvenanceError::InvalidMaterialVersion)?;
                    if expected
                        .insert(reference, FounderMaterialOrigin::AbioticCompositeStock)
                        .is_some()
                    {
                        return Err(FounderProvenanceError::DuplicateOwnedMaterialReference);
                    }
                }
            }
            AcquiredMaterialContents::ExplicitlyAbsent => {}
            AcquiredMaterialContents::Unresolved => {
                return Err(FounderProvenanceError::OwnerStateUnresolved);
            }
        }

        let crate::organism::OrganismStructureContents::Present(structures) =
            organism.structures().structures()
        else {
            return Err(FounderProvenanceError::OwnerStateUnresolved);
        };
        for structure in structures {
            let crate::organism::StructureComposition::Present(entries) =
                structure.composition()
            else {
                return Err(FounderProvenanceError::OwnerStateUnresolved);
            };
            for entry in entries {
                let reference = MaterialDefinitionReference::new(
                    entry.material_id().clone(),
                    entry.material_version(),
                )
                .map_err(|_| FounderProvenanceError::InvalidMaterialVersion)?;
                if expected
                    .insert(reference, FounderMaterialOrigin::BiologicalFounderSeed)
                    .is_some()
                {
                    return Err(FounderProvenanceError::DuplicateOwnedMaterialReference);
                }
            }
        }

        match organism.structures().pg_carrier() {
            PeptidoglycanCarrierContents::Present(carrier) => {
                let reference = MaterialDefinitionReference::new(
                    carrier.material_id().clone(),
                    carrier.material_version(),
                )
                .map_err(|_| FounderProvenanceError::InvalidMaterialVersion)?;
                if expected
                    .insert(reference, FounderMaterialOrigin::BiologicalFounderSeed)
                    .is_some()
                {
                    return Err(FounderProvenanceError::DuplicateOwnedMaterialReference);
                }
            }
            PeptidoglycanCarrierContents::ExplicitlyAbsent => {}
            PeptidoglycanCarrierContents::Unresolved => {
                return Err(FounderProvenanceError::OwnerStateUnresolved);
            }
        }

        let mut supplied = HashMap::new();
        for record in records {
            supplied.insert(record.reference().clone(), record.origin());
        }
        for (reference, expected_origin) in expected {
            match supplied.remove(&reference) {
                Some(origin) if origin == expected_origin => {}
                Some(_) => return Err(FounderProvenanceError::MaterialOriginMismatch),
                None => return Err(FounderProvenanceError::MissingMaterialProvenance),
            }
        }
        if !supplied.is_empty() {
            return Err(FounderProvenanceError::UnknownMaterialProvenance);
        }
        Ok(())
    }
}

/// A profile/run-pinned founder candidate. This is a seed envelope, not a
/// materialized organism state root.
#[derive(Debug, Clone, PartialEq)]
pub struct FounderSeedEnvelope {
    run_id: RunId,
    profile_id: ProfileId,
    organism: OrganismStateAggregate,
    provenance: FounderSeedProvenance,
}

impl FounderSeedEnvelope {
    pub fn new(
        run_id: RunId,
        profile_id: ProfileId,
        organism: OrganismStateAggregate,
        provenance: FounderSeedProvenance,
    ) -> Result<Self, FounderProvenanceError> {
        provenance.validate_against(&organism)?;
        Ok(Self {
            run_id,
            profile_id,
            organism,
            provenance,
        })
    }

    pub fn run_id(&self) -> &RunId { &self.run_id }
    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub fn organism(&self) -> &OrganismStateAggregate { &self.organism }
    pub fn provenance(&self) -> &FounderSeedProvenance { &self.provenance }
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
    /// founder domain resolved. Scientific source provenance, profile
    /// compatibility, profile-requiredness and bootstrap feasibility remain open.
    pub fn is_publishable(&self) -> bool {
        !self.reports.is_empty() && self.reports.iter().all(FounderReadinessReport::is_publishable)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FounderAssessmentError {
    EmptyFounderBatch,
    ProfileCatalogNotRetained,
    DuplicateOrganismId,
    RunIdMismatch,
    ProfileIdMismatch,
    RequirementsProfileIdMismatch,
    CatalogVersionMismatch {
        expected: CatalogVersionId,
        actual: CatalogVersionId,
    },
    FounderProvenance(FounderProvenanceError),
    TargetDemandMaterialReferenceNotFound,
    TargetDemandDeclarationMissing,
    TargetDemandIncomplete,
    TargetDemandRouteCoverageIncomplete,
    TargetDemandSeedStockUnavailable,
    InvalidSpatialState(EnvironmentError),
}

impl std::fmt::Display for FounderAssessmentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyFounderBatch => f.write_str("founder batch must contain at least one candidate"),
            Self::ProfileCatalogNotRetained => f.write_str("active run does not retain its pinned profile catalog"),
            Self::DuplicateOrganismId => f.write_str("founder batch contains a duplicate organism ID"),
            Self::RunIdMismatch => f.write_str("founder seed run ID does not match the active run"),
            Self::ProfileIdMismatch => f.write_str("founder seed profile ID does not match the active profile"),
            Self::RequirementsProfileIdMismatch => f.write_str("M1 founder requirements do not match the active profile"),
            Self::CatalogVersionMismatch { expected, actual } => write!(
                f,
                "founder assessment requires catalog {expected}, but received {actual}"
            ),
            Self::FounderProvenance(error) => write!(f, "founder provenance validation failed: {error}"),
            Self::TargetDemandMaterialReferenceNotFound => f.write_str("profile target-demand constituent material is absent from the run-pinned material catalog"),
            Self::TargetDemandDeclarationMissing => f.write_str("profile requires target-demand slots but has no target-demand declaration"),
            Self::TargetDemandIncomplete => f.write_str("profile target-demand declaration is missing required slots or contains unresolved required slots"),
            Self::TargetDemandRouteCoverageIncomplete => f.write_str("one or more required constituent-material target slots have no exact transformation-output or T0 seed-stock supply binding"),
            Self::TargetDemandSeedStockUnavailable => f.write_str("a declared T0 seed-stock allocation is not backed by matching abiotic acquired inventory, provenance, and quantity basis/amount"),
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
    catalog: &MaterialCatalog,
    seeds: &[FounderSeedEnvelope],
) -> Result<FounderBatchAssessment, FounderAssessmentError> {
    if seeds.is_empty() {
        return Err(FounderAssessmentError::EmptyFounderBatch);
    }
    if requirements.profile_id() != run.profile_id() {
        return Err(FounderAssessmentError::RequirementsProfileIdMismatch);
    }
    if run.catalog_version_id() != catalog.version_id() {
        return Err(FounderAssessmentError::CatalogVersionMismatch {
            expected: run.catalog_version_id().clone(),
            actual: catalog.version_id().clone(),
        });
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
        seed.provenance()
            .validate_catalog(catalog)
            .map_err(FounderAssessmentError::FounderProvenance)?;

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
        if !seed.provenance().is_locally_resolved() {
            unresolved_domains.push(FounderStateDomain::FounderSeedProvenance);
        }
        unresolved_domains.push(
            FounderStateDomain::FounderMaterialSourceProvenanceAndProfileCompatibility,
        );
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


fn validate_profile_target_demand_material_references(
    profile_id: &ProfileId,
    profile_version: u32,
    profile_catalog: &crate::profile::ProfileCatalog,
    material_catalog: &MaterialCatalog,
    seeds: &[FounderSeedEnvelope],
) -> Result<(), FounderAssessmentError> {
    let Some(profile) = profile_catalog.resolve_profile(profile_id, profile_version) else {
        return Ok(());
    };
    if let Some(declaration) = profile.target_demand_declaration() {
        declaration.validate_against_material_catalog(material_catalog)
            .map_err(|_| FounderAssessmentError::TargetDemandMaterialReferenceNotFound)?;
        let completeness = declaration.assess_completeness_against(
            profile.required_target_demand_slots(),
        );
        if !completeness.is_complete_and_execution_ready() {
            return Err(FounderAssessmentError::TargetDemandIncomplete);
        }
        let uncovered_constituents = profile.required_target_demand_slots().iter()
            .filter(|slot| slot.kind() == crate::target_demand::TargetDemandParameterKind::ConstituentMaterial)
            .any(|slot| !profile.target_demand_route_bindings().iter().any(|binding| binding.target_slot() == slot)
                && !profile.target_demand_seed_stock_bindings().iter().any(|binding| binding.target_slot() == slot));
        if uncovered_constituents {
            return Err(FounderAssessmentError::TargetDemandRouteCoverageIncomplete);
        }
        // Every required constituent identity must have its own independently
        // required, evidence-bearing quantity parameter on the same target subject.
        // Aggregate domain TargetAmount values are not a substitute.
        for slot in profile.required_target_demand_slots().iter()
            .filter(|slot| slot.kind() == crate::target_demand::TargetDemandParameterKind::ConstituentMaterial)
        {
            let amount_required = profile.required_target_demand_slots().iter().any(|required|
                required.domain() == slot.domain()
                    && required.kind() == crate::target_demand::TargetDemandParameterKind::ConstituentRequiredAmount
                    && required.subject() == slot.subject()
            );
            let amount_parameter = declaration.parameters().iter().find(|parameter|
                parameter.domain() == slot.domain()
                    && parameter.kind() == crate::target_demand::TargetDemandParameterKind::ConstituentRequiredAmount
                    && parameter.subject() == slot.subject()
            );
            if !amount_required || !amount_parameter.is_some_and(|parameter|
                parameter.is_execution_ready()
                    && matches!(parameter.value(), Some(crate::target_demand::TargetDemandValue::MaterialQuantity(_)))
            ) {
                return Err(FounderAssessmentError::TargetDemandIncomplete);
            }
        }
        for seed in seeds {
            let mut allocations: Vec<(MaterialDefinitionReference, crate::quantity::MaterialQuantity)> = Vec::new();
            for binding in profile.target_demand_seed_stock_bindings() {
                let required = declaration.parameters().iter().find(|parameter|
                    parameter.domain() == binding.target_slot().domain()
                        && parameter.kind() == crate::target_demand::TargetDemandParameterKind::ConstituentRequiredAmount
                        && parameter.subject() == binding.target_slot().subject()
                ).and_then(|parameter| match parameter.value() {
                    Some(crate::target_demand::TargetDemandValue::MaterialQuantity(quantity))
                        if parameter.is_execution_ready() => Some(*quantity),
                    _ => None,
                }).ok_or(FounderAssessmentError::TargetDemandIncomplete)?;
                // checked_sub fails closed for both under-allocation and basis mismatch.
                if binding.allocated_quantity().checked_sub(required).is_err() {
                    return Err(FounderAssessmentError::TargetDemandSeedStockUnavailable);
                }
                let Some((_, total)) = allocations.iter_mut().find(|(reference, _)| reference == binding.material()) else {
                    allocations.push((binding.material().clone(), binding.allocated_quantity()));
                    continue;
                };
                *total = total.checked_add(binding.allocated_quantity())
                    .map_err(|_| FounderAssessmentError::TargetDemandSeedStockUnavailable)?;
            }
            for (reference, allocated) in allocations {
                let provenance_matches = matches!(
                    seed.provenance().contents(),
                    FounderSeedProvenanceContents::Present(records)
                        if records.iter().any(|record| record.reference() == &reference
                            && record.origin() == FounderMaterialOrigin::AbioticCompositeStock)
                );
                if !provenance_matches {
                    return Err(FounderAssessmentError::TargetDemandSeedStockUnavailable);
                }
                let available = match seed.organism().materials().acquired_material().contents() {
                    AcquiredMaterialContents::Present(entries) => entries.iter()
                        .find(|entry| entry.material_id() == reference.material_id()
                            && entry.material_version() == reference.material_version())
                        .map(|entry| entry.quantity()),
                    _ => None,
                }.ok_or(FounderAssessmentError::TargetDemandSeedStockUnavailable)?;
                if available.checked_sub(allocated).is_err() {
                    return Err(FounderAssessmentError::TargetDemandSeedStockUnavailable);
                }
            }
        }
    } else if !profile.required_target_demand_slots().is_empty() {
        return Err(FounderAssessmentError::TargetDemandDeclarationMissing);
    }
    Ok(())
}

/// Integrated pre-publication assessment that evaluates the M1 baseline,
/// exact run-pinned genome/profile/capability compatibility, and explicit
/// material-source evidence for the same founder batch. Provisional source
/// estimates may satisfy the evidence gate when their rationale and
/// uncertainty are recorded; this assessment still does not publish founders.
#[derive(Debug, Clone, PartialEq)]
pub struct IntegratedFounderBatchAssessment {
    baseline: FounderBatchAssessment,
    profile_results: Vec<Result<(), crate::founder_profile::FounderProfileError>>,
}

impl IntegratedFounderBatchAssessment {
    pub fn baseline(&self) -> &FounderBatchAssessment { &self.baseline }

    pub fn profile_results(&self) -> &[Result<(), crate::founder_profile::FounderProfileError>] {
        &self.profile_results
    }

    /// Publication remains prohibited until both the baseline assessment and
    /// every profile check pass. Baseline unresolved domains are intentionally
    /// preserved; profile compatibility cannot silently resolve them.
    pub fn is_publishable(&self) -> bool {
        self.baseline.is_publishable()
            && self.profile_results.iter().all(Result::is_ok)
    }
}

/// Run the existing spatial/material/baseline founder assessment together
/// with exact-version profile validation. The profile catalog is supplied by
/// the active SimulationState, not selected or defaulted by this function.
/// Results preserve one-to-one seed ordering. This remains a read-only
/// preflight: it does not register organisms or mutate runtime state.
pub fn assess_founder_batch_integrated(
    run: &RunConfiguration,
    world: &World,
    existing_occupancy: &SpatialOccupancy,
    requirements: &M1BaselineRequirements,
    material_catalog: &MaterialCatalog,
    profile_catalog: &crate::profile::ProfileCatalog,
    seeds: &[FounderSeedEnvelope],
) -> Result<IntegratedFounderBatchAssessment, FounderAssessmentError> {
    let mut baseline = assess_founder_batch(
        run,
        world,
        existing_occupancy,
        requirements,
        material_catalog,
        seeds,
    )?;
    let profile_version = run.profile_version();
    if let Some(version) = profile_version {
        validate_profile_target_demand_material_references(
            run.profile_id(),
            version,
            profile_catalog,
            material_catalog,
            seeds,
        )?;
    }
    let profile_results: Vec<_> = seeds.iter().map(|seed| {
        match profile_version {
            Some(version) => crate::founder_profile::validate_founder_profile(
                seed,
                profile_catalog,
                run.catalog_version_id(),
                version,
            ).and_then(|()| crate::founder_profile::validate_required_capability_material_references(
                seed, profile_catalog, version, material_catalog,
            )),
            None => Err(crate::founder_profile::FounderProfileError::ProfileVersionNotPinned),
        }
    }).collect();

    // Resolve each gate only from its own evidence: exact profile validation
    // for bootstrap compatibility, and complete source records plus that same
    // validation for source/profile compatibility.
    for ((report, profile_result), seed) in baseline.reports.iter_mut()
        .zip(&profile_results)
        .zip(seeds)
    {
        resolve_profile_bootstrap_gate(report, profile_result);
        resolve_source_provenance_gate(report, seed.provenance(), profile_result);
    }

    Ok(IntegratedFounderBatchAssessment { baseline, profile_results })
}

/// A successful exact-version profile check establishes requiredness and
/// bootstrap compatibility for this seed.
fn resolve_profile_bootstrap_gate(
    report: &mut FounderReadinessReport,
    profile_result: &Result<(), crate::founder_profile::FounderProfileError>,
) {
    if profile_result.is_ok() {
        report.unresolved_domains.retain(|domain| {
            *domain != FounderStateDomain::ProfileRequirednessAndBootstrapFeasibility
        });
    }
}

/// Resolve the material-source gate only when every owned material has an
/// explicit, non-empty evidence basis. A provisional estimate is sufficient
/// for this bootstrap stage, but its uncertainty remains recorded on the
/// individual material provenance entry.
fn resolve_source_provenance_gate(
    report: &mut FounderReadinessReport,
    provenance: &FounderSeedProvenance,
    profile_result: &Result<(), crate::founder_profile::FounderProfileError>,
) {
    let has_complete_evidence = profile_result.is_ok() && matches!(
        provenance.contents(),
        FounderSeedProvenanceContents::Present(records)
            if !records.is_empty() && records.iter().all(FounderMaterialProvenance::has_usable_source_evidence)
    );
    if has_complete_evidence {
        report.unresolved_domains.retain(|domain| {
            *domain != FounderStateDomain::FounderMaterialSourceProvenanceAndProfileCompatibility
        });
    }
}
