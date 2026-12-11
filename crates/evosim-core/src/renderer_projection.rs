//! Read-only, renderer-oriented projection of authoritative simulation state.
//!
//! The projection exports explicit material owners and physical structure
//! declarations without creating a second simulation authority. Knowledge
//! states remain explicit: unresolved or aggregate-only pools are not rendered
//! as empty inventories or silently expanded into guessed constituents.

use crate::{
    body_geometry::BodyShape,
    environment::PatchMaterialPhase,
    material::MaterialInventoryEntry,
    organism::{
        AcquiredMaterialContents, FunctionalMachineryContents,
        OrganismConditionContents, OrganismInformationContents,
        OrganismProductInventoryContents, OrganismStructureContents,
        PeptidoglycanCarrierContents, ResourcePoolContents, StructureComposition,
    },
    quantity::{MaterialQuantity, MaterialQuantityInterval},
    SimulationSnapshot,
};
use serde::Serialize;

/// Version of the renderer projection contract, independent of engine snapshot schema.
pub const RENDERER_PROJECTION_SCHEMA_VERSION: u32 = 3;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererProjection {
    pub projection_schema_version: u32,
    pub engine_version: String,
    pub engine_snapshot_schema_version: u32,
    pub tick: u64,
    pub state_revision: String,
    pub world_id: String,
    pub patches: Vec<RendererPatch>,
    pub organisms: Vec<RendererOrganism>,
    pub committed_transactions: Vec<RendererTransaction>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererMaterial {
    pub material_id: String,
    pub material_version: u32,
    /// Exact quantity as a decimal string. This preserves integer counts
    /// without lossy conversion through an IEEE-754 JSON number.
    pub quantity_value: String,
    pub quantity_basis: String,
}

fn project_material(entry: &MaterialInventoryEntry) -> RendererMaterial {
    let (quantity_value, quantity_basis) = match entry.quantity() {
        MaterialQuantity::Amount(value) => (value.value().to_string(), "mol"),
        MaterialQuantity::Mass(value) => (value.value().to_string(), "kg"),
        MaterialQuantity::Count(value) => (value.to_string(), "count"),
    };
    RendererMaterial {
        material_id: entry.material_id().as_str().to_owned(),
        material_version: entry.material_version(),
        quantity_value,
        quantity_basis: quantity_basis.to_owned(),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererPhaseMaterial {
    pub material: RendererMaterial,
    pub phase: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererPatch {
    pub id: String,
    pub q: i32,
    pub r: i32,
    pub temperature_kelvin: f64,
    pub ph: f64,
    pub pressure_pascal: Option<f64>,
    pub material_inventory: Vec<RendererMaterial>,
    /// None means phase allocation is not represented, not that the patch has
    /// no material in any phase.
    pub phase_material_inventory: Option<Vec<RendererPhaseMaterial>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererBodyGeometry {
    pub profile_id: String,
    pub profile_version: u32,
    pub status: String,
    pub shape: String,
    pub total_length_metres: f64,
    pub diameter_metres: f64,
    pub volume_cubic_metres: f64,
    pub surface_area_square_metres: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererSurfaceRegion {
    pub region_id: String,
    pub integrity: String,
    pub function: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererStructure {
    pub id: String,
    pub kind: String,
    pub definition_version: u32,
    pub architecture: Option<String>,
    pub integrity: String,
    pub function: String,
    pub composition_status: String,
    pub materials: Vec<RendererMaterial>,
    pub surface_regions: Option<Vec<RendererSurfaceRegion>>,
    pub regional_material_allocations: Option<Vec<RendererRegionAllocation>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererRegionAllocation {
    pub region_id: String,
    pub materials: Vec<RendererMaterial>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererQuantityInterval {
    pub minimum: RendererMaterialQuantity,
    pub maximum: RendererMaterialQuantity,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererMaterialInterval {
    pub material_id: String,
    pub material_version: u32,
    pub quantity: RendererQuantityInterval,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererResourcePool {
    pub resource_type: String,
    pub contents_status: String,
    /// Exact identified constituents. Mixed pools retain these entries.
    pub materials: Vec<RendererMaterial>,
    /// Total or unresolved quantity when the engine exposes it without
    /// converting between unlike quantity bases.
    pub total_quantity: Option<RendererQuantityInterval>,
    pub unresolved_remainder: Option<RendererQuantityInterval>,
    /// Jointly bounded allocations are not point quantities and must not be
    /// treated as independently spendable material.
    pub bounded_allocations: Vec<RendererMaterialInterval>,
    pub resolution_level: Option<String>,
    pub composition_evidence: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererPgCarrier {
    pub contents_status: String,
    pub material_id: Option<String>,
    pub material_version: Option<u32>,
    pub available: Option<RendererMaterialQuantity>,
    pub engaged: Option<RendererMaterialQuantity>,
    pub recovery_recycling: Option<RendererMaterialQuantity>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererMaterialQuantity {
    pub value: String,
    pub basis: String,
}

fn project_quantity(quantity: MaterialQuantity) -> RendererMaterialQuantity {
    let (value, basis) = match quantity {
        MaterialQuantity::Amount(value) => (value.value().to_string(), "mol"),
        MaterialQuantity::Mass(value) => (value.value().to_string(), "kg"),
        MaterialQuantity::Count(value) => (value.to_string(), "count"),
    };
    RendererMaterialQuantity { value, basis: basis.to_owned() }
}

fn project_interval(interval: MaterialQuantityInterval) -> RendererQuantityInterval {
    RendererQuantityInterval {
        minimum: project_quantity(interval.minimum()),
        maximum: project_quantity(interval.maximum()),
    }
}

fn exact_interval(quantity: MaterialQuantity) -> RendererQuantityInterval {
    project_interval(MaterialQuantityInterval::new(quantity, quantity)
        .expect("one valid material quantity forms an exact interval"))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererMachineryRealizer {
    pub capability_id: String,
    pub machinery_class: String,
    pub host_structure_id: String,
    pub condition: String,
    pub dependencies: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererCapabilityInstance {
    pub capability_id: String,
    pub definition_version: u32,
    pub profile_id: String,
    pub machinery_class: String,
    pub host_structure_id: String,
    pub expression_state: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RendererOrganism {
    pub id: String,
    pub x_metres: f64,
    pub y_metres: f64,
    pub heading: String,
    pub footprint: Vec<(i32, i32)>,
    pub body_geometry: Option<RendererBodyGeometry>,
    pub structures_status: String,
    pub structures: Vec<RendererStructure>,
    pub pg_carrier: RendererPgCarrier,
    pub resource_pools: Vec<RendererResourcePool>,
    pub atp_reserve_mol: f64,
    pub acquired_material_status: String,
    pub acquired_material: Vec<RendererMaterial>,
    pub product_inventory_status: String,
    pub product_inventory: Vec<RendererMaterial>,
    pub cytosolic_solutes_status: String,
    pub cytosolic_solutes: Vec<RendererMaterial>,
    pub machinery_status: String,
    pub machinery_realizers: Vec<RendererMachineryRealizer>,
    pub capability_instances: Vec<RendererCapabilityInstance>,
    pub information_status: String,
    pub genome_id: Option<String>,
    pub genome_version: Option<String>,
    pub genome_integrity: Option<String>,
    pub genome_profile_id: Option<String>,
    pub lifecycle_status: String,
    pub lifecycle_state: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RendererTransaction {
    pub id: String,
    pub request_id: String,
    pub definition_id: String,
    pub definition_version: String,
    pub state_change_count: usize,
    pub state_change_domains: Vec<String>,
}

fn project_body_geometry(
    geometry: &crate::body_geometry::OrganismBodyGeometry,
) -> RendererBodyGeometry {
    let (shape, total_length_metres, diameter_metres) = match geometry.shape() {
        BodyShape::Capsule { total_length_metres, diameter_metres } =>
            ("capsule", total_length_metres, diameter_metres),
    };
    RendererBodyGeometry {
        profile_id: geometry.profile_id().as_str().to_owned(),
        profile_version: geometry.profile_version(),
        status: format!("{:?}", geometry.status()),
        shape: shape.to_owned(),
        total_length_metres,
        diameter_metres,
        volume_cubic_metres: geometry.volume_cubic_metres(),
        surface_area_square_metres: geometry.surface_area_square_metres(),
    }
}

fn project_structure(structure: &crate::organism::StructureState) -> RendererStructure {
    let (composition_status, materials) = match structure.composition() {
        StructureComposition::Present(entries) =>
            ("present".to_owned(), entries.iter().map(project_material).collect()),
        StructureComposition::Unresolved => ("unresolved".to_owned(), Vec::new()),
    };
    let surface_regions = structure.surface_regions().map(|regions| regions.iter().map(|region|
        RendererSurfaceRegion {
            region_id: region.region_id().to_owned(),
            integrity: format!("{:?}", region.integrity()),
            function: format!("{:?}", region.function()),
        }
    ).collect());
    let regional_material_allocations = structure.regional_material_allocations().map(|allocations|
        allocations.iter().map(|allocation| RendererRegionAllocation {
            region_id: allocation.region_id().to_owned(),
            materials: allocation.materials().iter().map(project_material).collect(),
        }).collect()
    );
    RendererStructure {
        id: structure.id().as_str().to_owned(),
        kind: format!("{:?}", structure.kind()),
        definition_version: structure.definition_version(),
        architecture: structure.architecture().map(|value| format!("{value:?}")),
        integrity: format!("{:?}", structure.integrity()),
        function: format!("{:?}", structure.function()),
        composition_status,
        materials,
        surface_regions,
        regional_material_allocations,
    }
}

fn project_resource_pool(pool: &crate::organism::ResourcePoolState) -> RendererResourcePool {
    let mut total_quantity = None;
    let mut unresolved_remainder = None;
    let mut bounded_allocations = Vec::new();
    let mut resolution_level = None;
    let mut composition_evidence = None;
    let (contents_status, materials) = match pool.contents() {
        ResourcePoolContents::Present(entries) =>
            ("present".to_owned(), entries.iter().map(project_material).collect()),
        ResourcePoolContents::Adaptive(adaptive) => {
            total_quantity = Some(exact_interval(adaptive.total_quantity()));
            resolution_level = Some(format!("{:?}", adaptive.resolution()));
            if let Some(information) = adaptive.information() {
                unresolved_remainder = Some(project_interval(information.unresolved_remainder()));
            }
            composition_evidence = adaptive.composition()
                .map(|composition| composition.evidence().source_reference().to_owned())
                .or_else(|| adaptive.quantity_composition()
                    .map(|composition| composition.evidence().source_reference().to_owned()));
            ("adaptive".to_owned(), Vec::new())
        }
        ResourcePoolContents::Mixed(mixed) => {
            total_quantity = mixed.total_quantity().ok().map(exact_interval);
            unresolved_remainder = Some(exact_interval(mixed.unresolved_remainder()));
            composition_evidence = Some(mixed.evidence().source_reference().to_owned());
            ("mixed".to_owned(), mixed.identified().iter().map(project_material).collect())
        }
        ResourcePoolContents::Bounded(bounded) => {
            total_quantity = Some(project_interval(bounded.source_total()));
            unresolved_remainder = Some(project_interval(bounded.unresolved_remainder()));
            bounded_allocations = bounded.allocations().iter().map(|allocation|
                RendererMaterialInterval {
                    material_id: allocation.material_id().as_str().to_owned(),
                    material_version: allocation.material_version(),
                    quantity: project_interval(allocation.quantity()),
                }
            ).collect();
            resolution_level = Some(format!("{:?}", bounded.information().target_resolution()));
            composition_evidence = Some(bounded.evidence().source_reference().to_owned());
            ("bounded".to_owned(), Vec::new())
        }
        ResourcePoolContents::ExplicitlyAbsent => ("explicitly_absent".to_owned(), Vec::new()),
        ResourcePoolContents::Unresolved => ("unresolved".to_owned(), Vec::new()),
    };
    RendererResourcePool {
        resource_type: format!("{:?}", pool.resource_type()),
        contents_status,
        materials,
        total_quantity,
        unresolved_remainder,
        bounded_allocations,
        resolution_level,
        composition_evidence,
    }
}

fn project_organism(organism: &crate::organism::OrganismStateAggregate) -> RendererOrganism {
    let spatial = organism.spatial_state();
    let position = spatial.position();
    let (structures_status, structures) = match organism.structures().structures() {
        OrganismStructureContents::Present(structures) =>
            ("present".to_owned(), structures.iter().map(project_structure).collect()),
        OrganismStructureContents::Unresolved => ("unresolved".to_owned(), Vec::new()),
    };
    let pg_carrier = match organism.structures().pg_carrier() {
        PeptidoglycanCarrierContents::Present(carrier) => RendererPgCarrier {
            contents_status: "present".to_owned(),
            material_id: Some(carrier.material_id().as_str().to_owned()),
            material_version: Some(carrier.material_version()),
            available: Some(project_quantity(carrier.available())),
            engaged: Some(project_quantity(carrier.engaged())),
            recovery_recycling: Some(project_quantity(carrier.recovery_recycling())),
        },
        PeptidoglycanCarrierContents::ExplicitlyAbsent => RendererPgCarrier {
            contents_status: "explicitly_absent".to_owned(),
            material_id: None, material_version: None, available: None, engaged: None,
            recovery_recycling: None,
        },
        PeptidoglycanCarrierContents::Unresolved => RendererPgCarrier {
            contents_status: "unresolved".to_owned(),
            material_id: None, material_version: None, available: None, engaged: None,
            recovery_recycling: None,
        },
    };
    let resources = organism.materials().resources();
    let acquired = organism.materials().acquired_material().contents();
    let (acquired_material_status, acquired_material) = match acquired {
        AcquiredMaterialContents::Present(entries) =>
            ("present".to_owned(), entries.iter().map(project_material).collect()),
        AcquiredMaterialContents::ExplicitlyAbsent => ("explicitly_absent".to_owned(), Vec::new()),
        AcquiredMaterialContents::Unresolved => ("unresolved".to_owned(), Vec::new()),
    };
    let products = organism.materials().product_inventory().contents();
    let (product_inventory_status, product_inventory) = match products {
        OrganismProductInventoryContents::Present(entries) =>
            ("present".to_owned(), entries.iter().map(project_material).collect()),
        OrganismProductInventoryContents::ExplicitlyAbsent => ("explicitly_absent".to_owned(), Vec::new()),
        OrganismProductInventoryContents::Unresolved => ("unresolved".to_owned(), Vec::new()),
    };
    let solutes = organism.materials().cytosolic_solutes().contents();
    let (cytosolic_solutes_status, cytosolic_solutes) = match solutes {
        OrganismProductInventoryContents::Present(entries) =>
            ("present".to_owned(), entries.iter().map(project_material).collect()),
        OrganismProductInventoryContents::ExplicitlyAbsent => ("explicitly_absent".to_owned(), Vec::new()),
        OrganismProductInventoryContents::Unresolved => ("unresolved".to_owned(), Vec::new()),
    };
    let (machinery_status, machinery_realizers) = match organism.machinery().contents() {
        FunctionalMachineryContents::Present(realizers) => (
            "present".to_owned(),
            realizers.iter().map(|realizer| RendererMachineryRealizer {
                capability_id: realizer.capability_id().as_str().to_owned(),
                machinery_class: format!("{:?}", realizer.class()),
                host_structure_id: realizer.host_structure().as_str().to_owned(),
                condition: format!("{:?}", realizer.condition()),
                dependencies: realizer.dependencies().iter().map(|dependency|
                    format!("{dependency:?}")
                ).collect(),
            }).collect(),
        ),
        FunctionalMachineryContents::Unresolved => ("unresolved".to_owned(), Vec::new()),
    };
    let capability_instances = organism.machinery().capability_instances().iter()
        .map(|instance| RendererCapabilityInstance {
            capability_id: instance.capability_id().as_str().to_owned(),
            definition_version: instance.definition_version(),
            profile_id: instance.profile_id().as_str().to_owned(),
            machinery_class: format!("{:?}", instance.machinery_class()),
            host_structure_id: instance.host_structure().as_str().to_owned(),
            expression_state: format!("{:?}", instance.expression()),
        }).collect();
    let (information_status, genome_id, genome_version, genome_integrity) =
        match organism.information().contents() {
            OrganismInformationContents::Present(information) => (
                "present".to_owned(),
                Some(information.genome_id().as_str().to_owned()),
                Some(information.genome_version().as_str().to_owned()),
                Some(format!("{:?}", information.integrity())),
            ),
            OrganismInformationContents::Unresolved =>
                ("unresolved".to_owned(), None, None, None),
        };
    let genome_profile_id = organism.information().profile_binding()
        .map(|binding| binding.profile_id().as_str().to_owned());
    let (lifecycle_status, lifecycle_state) = match organism.condition().contents() {
        OrganismConditionContents::Present(condition) =>
            ("present".to_owned(), Some(format!("{:?}", condition.lifecycle()))),
        OrganismConditionContents::Unresolved => ("unresolved".to_owned(), None),
    };
    RendererOrganism {
        id: organism.organism_id().as_str().to_owned(),
        x_metres: position.x_metres(),
        y_metres: position.y_metres(),
        heading: format!("{:?}", spatial.heading()),
        footprint: spatial.footprint().patches().iter()
            .map(|coordinate| (coordinate.q(), coordinate.r())).collect(),
        body_geometry: organism.body_geometry().map(project_body_geometry),
        structures_status,
        structures,
        pg_carrier,
        resource_pools: resources.pools().iter().map(project_resource_pool).collect(),
        atp_reserve_mol: resources.atp_reserve().amount().value(),
        acquired_material_status,
        acquired_material,
        product_inventory_status,
        product_inventory,
        cytosolic_solutes_status,
        cytosolic_solutes,
        machinery_status,
        machinery_realizers,
        capability_instances,
        information_status,
        genome_id,
        genome_version,
        genome_integrity,
        genome_profile_id,
        lifecycle_status,
        lifecycle_state,
    }
}

/// Project the supplied immutable engine snapshot without mutating it or
/// creating a second copy of simulation state as an authority.
pub fn project_snapshot<P>(snapshot: &SimulationSnapshot<P>) -> RendererProjection {
    let world = snapshot.world();
    let patches = world.patches().iter().map(|patch| {
        let conditions = patch.conditions();
        let phase_material_inventory = patch.phase_material_inventories().map(|entries| entries.iter()
            .map(|entry| RendererPhaseMaterial {
                material: {
                    let quantity = project_quantity(entry.quantity());
                    RendererMaterial {
                        material_id: entry.material_id().as_str().to_owned(),
                        material_version: entry.material_version(),
                        quantity_value: quantity.value,
                        quantity_basis: quantity.basis,
                    }
                },
                phase: match entry.phase() {
                    PatchMaterialPhase::Aqueous => "aqueous",
                    PatchMaterialPhase::MineralSolid => "mineral_solid",
                    PatchMaterialPhase::OrganicParticles => "organic_particles",
                    PatchMaterialPhase::OtherOccupied => "other_occupied",
                }.to_owned(),
            }).collect());
        RendererPatch {
            id: patch.id().as_str().to_owned(),
            q: patch.coordinate().q(),
            r: patch.coordinate().r(),
            temperature_kelvin: conditions.temperature().value(),
            ph: conditions.ph().value(),
            pressure_pascal: conditions.pressure().map(|value| value.value()),
            material_inventory: patch.material_inventories().iter().map(project_material).collect(),
            phase_material_inventory,
        }
    }).collect();

    let organisms = snapshot.runtime_state().organisms().iter()
        .map(project_organism).collect();

    let committed_transactions = snapshot.committed_transactions().iter().map(|transaction| {
        RendererTransaction {
            id: format!("{:?}", transaction.id()),
            request_id: format!("{:?}", transaction.request_id()),
            definition_id: format!("{:?}", transaction.definition_id()),
            definition_version: transaction.definition_version().to_owned(),
            state_change_count: transaction.state_changes().len(),
            state_change_domains: transaction.state_changes().iter()
                .map(|change| format!("{:?}", change.domain())).collect(),
        }
    }).collect();

    RendererProjection {
        projection_schema_version: RENDERER_PROJECTION_SCHEMA_VERSION,
        engine_version: snapshot.engine_version().to_owned(),
        engine_snapshot_schema_version: snapshot.schema_version(),
        tick: snapshot.tick(),
        state_revision: format!("{:?}", snapshot.state_revision()),
        world_id: format!("{:?}", world.id()),
        patches,
        organisms,
        committed_transactions,
    }
}

impl RendererProjection {
    /// Serialize this immutable projection using the versioned renderer JSON contract.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

#[cfg(test)]
mod serialization_tests {
    use super::*;

    fn empty_organism() -> RendererOrganism {
        RendererOrganism {
            id: "founder-0".to_owned(),
            x_metres: 0.0,
            y_metres: 0.0,
            heading: "East".to_owned(),
            footprint: vec![(0, 0), (1, 0)],
            body_geometry: None,
            structures_status: "unresolved".to_owned(),
            structures: Vec::new(),
            pg_carrier: RendererPgCarrier {
                contents_status: "unresolved".to_owned(),
                material_id: None, material_version: None, available: None,
                engaged: None, recovery_recycling: None,
            },
            resource_pools: Vec::new(),
            atp_reserve_mol: 0.0,
            acquired_material_status: "unresolved".to_owned(),
            acquired_material: Vec::new(),
            product_inventory_status: "explicitly_absent".to_owned(),
            product_inventory: Vec::new(),
            cytosolic_solutes_status: "explicitly_absent".to_owned(),
            cytosolic_solutes: Vec::new(),
            machinery_status: "unresolved".to_owned(),
            machinery_realizers: Vec::new(),
            capability_instances: Vec::new(),
            information_status: "unresolved".to_owned(),
            genome_id: None,
            genome_version: None,
            genome_integrity: None,
            genome_profile_id: None,
            lifecycle_status: "unresolved".to_owned(),
            lifecycle_state: None,
        }
    }

    #[test]
    fn renderer_projection_serializes_exact_patch_material_and_founder_geometry() {
        let projection = RendererProjection {
            projection_schema_version: RENDERER_PROJECTION_SCHEMA_VERSION,
            engine_version: "0.1.0".to_owned(),
            engine_snapshot_schema_version: 4,
            tick: 12,
            state_revision: "revision-12".to_owned(),
            world_id: "world-a".to_owned(),
            patches: vec![RendererPatch {
                id: "patch-0".to_owned(),
                q: 0,
                r: 0,
                temperature_kelvin: 293.15,
                ph: 7.2,
                pressure_pascal: Some(101_325.0),
                material_inventory: vec![RendererMaterial {
                    material_id: "material:aspartate".to_owned(),
                    material_version: 1,
                    quantity_value: "0.000000000000001".to_owned(),
                    quantity_basis: "mol".to_owned(),
                }],
                phase_material_inventory: Some(vec![RendererPhaseMaterial {
                    material: RendererMaterial {
                        material_id: "material:aspartate".to_owned(),
                        material_version: 1,
                        quantity_value: "0.000000000000001".to_owned(),
                        quantity_basis: "mol".to_owned(),
                    },
                    phase: "aqueous".to_owned(),
                }]),
            }],
            organisms: vec![empty_organism()],
            committed_transactions: vec![RendererTransaction {
                id: "transaction-1".to_owned(),
                request_id: "request-1".to_owned(),
                definition_id: "definition-1".to_owned(),
                definition_version: "1".to_owned(),
                state_change_count: 2,
                state_change_domains: vec!["MaterialInventory".to_owned()],
            }],
        };

        let json = projection.to_json().expect("projection should serialize");
        let decoded: serde_json::Value =
            serde_json::from_str(&json).expect("serialized projection should be valid JSON");

        assert_eq!(decoded["projection_schema_version"], 3);
        assert_eq!(decoded["tick"], 12);
        assert_eq!(decoded["patches"][0]["ph"], 7.2);
        assert_eq!(decoded["patches"][0]["material_inventory"][0]["material_id"], "material:aspartate");
        assert_eq!(decoded["patches"][0]["material_inventory"][0]["quantity_basis"], "mol");
        assert_eq!(decoded["patches"][0]["phase_material_inventory"][0]["phase"], "aqueous");
        assert_eq!(decoded["organisms"][0]["id"], "founder-0");
        assert_eq!(decoded["organisms"][0]["footprint"][1][0], 1);
        assert_eq!(decoded["committed_transactions"][0]["id"], "transaction-1");
    }

    #[test]
    fn renderer_projection_preserves_identified_material_inside_mixed_resource_pool() {
        use crate::{
            identity::MaterialDefinitionId,
            material::MaterialInventoryEntry,
            organism::{InternalResourceType, ResourcePoolContents, ResourcePoolState},
            quantity::{AmountOfSubstanceMol, MassKg},
            resolution::{CompositionEvidence, MixedResolutionPool},
        };

        let identified = MaterialInventoryEntry::new(
            MaterialDefinitionId::new("material:glucose").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap()),
        ).unwrap();
        let mixed = MixedResolutionPool::new_with_quantity_remainder(
            vec![identified],
            MaterialQuantity::Mass(MassKg::new(0.5).unwrap()),
            CompositionEvidence::new(
                "evidence:renderer-mixed-pool",
                "identified glucose plus unresolved mass remainder",
            ).unwrap(),
        ).unwrap();
        let pool = ResourcePoolState::new(
            InternalResourceType::UsableCarbohydrates,
            ResourcePoolContents::Mixed(mixed),
        ).unwrap();

        let projected = project_resource_pool(&pool);
        assert_eq!(projected.contents_status, "mixed");
        assert_eq!(projected.materials.len(), 1);
        assert_eq!(projected.materials[0].material_id, "material:glucose");
        assert_eq!(projected.materials[0].quantity_value, "0.25");
        assert_eq!(projected.materials[0].quantity_basis, "mol");
        assert_eq!(
            projected.unresolved_remainder.as_ref().unwrap().minimum.quantity_basis,
            "kg",
        );
        assert_eq!(
            projected.unresolved_remainder.as_ref().unwrap().maximum.quantity_value,
            "0.5",
        );
        // The total is intentionally unavailable because mol and kg are unlike bases.
        assert!(projected.total_quantity.is_none());
        assert_eq!(
            projected.composition_evidence.as_deref(),
            Some("evidence:renderer-mixed-pool"),
        );
    }

    #[test]
    fn renderer_projection_preserves_absent_pressure_and_unresolved_material_owners() {
        let projection = RendererProjection {
            projection_schema_version: RENDERER_PROJECTION_SCHEMA_VERSION,
            engine_version: "0.1.0".to_owned(),
            engine_snapshot_schema_version: 4,
            tick: 0,
            state_revision: "revision-0".to_owned(),
            world_id: "world-a".to_owned(),
            patches: vec![RendererPatch {
                id: "patch-0".to_owned(),
                q: 0,
                r: 0,
                temperature_kelvin: 293.15,
                ph: 7.2,
                pressure_pascal: None,
                material_inventory: Vec::new(),
                phase_material_inventory: None,
            }],
            organisms: vec![empty_organism()],
            committed_transactions: Vec::new(),
        };

        let decoded: serde_json::Value = serde_json::from_str(
            &projection.to_json().expect("projection should serialize"),
        ).expect("serialized projection should be valid JSON");
        assert!(decoded["patches"][0]["pressure_pascal"].is_null());
        assert!(decoded["patches"][0]["phase_material_inventory"].is_null());
        assert_eq!(decoded["organisms"][0]["structures_status"], "unresolved");
        assert_eq!(decoded["organisms"][0]["pg_carrier"]["contents_status"], "unresolved");
    }
}
