//! Read-only, renderer-oriented projection of authoritative simulation state.
//!
//! This DTO intentionally contains presentation-safe primitives rather than
//! exposing the engine's mutable/domain object graph. It is not yet a wire
//! format; transport/serialization belongs to the later browser bridge.

use crate::SimulationSnapshot;

/// Version of the renderer projection contract, independent of engine snapshot schema.
pub const RENDERER_PROJECTION_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq)]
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

#[derive(Debug, Clone, PartialEq)]
pub struct RendererPatch {
    pub id: String,
    pub q: i32,
    pub r: i32,
    pub temperature_kelvin: f64,
    pub ph: f64,
    pub pressure_pascal: Option<f64>,
    pub material_inventory_count: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RendererOrganism {
    pub id: String,
    pub x_metres: f64,
    pub y_metres: f64,
    pub heading: String,
    pub footprint: Vec<(i32, i32)>,
    pub has_profile_bound_body_geometry: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererTransaction {
    pub id: String,
    pub request_id: String,
    pub definition_id: String,
    pub definition_version: String,
    pub state_change_count: usize,
    pub state_change_domains: Vec<String>,
}

/// Project the supplied immutable engine snapshot without mutating it or
/// creating a second copy of simulation state as an authority.
pub fn project_snapshot<P>(snapshot: &SimulationSnapshot<P>) -> RendererProjection {
    let world = snapshot.world();
    let patches = world.patches().iter().map(|patch| {
        let conditions = patch.conditions();
        RendererPatch {
            id: patch.id().as_str().to_owned(),
            q: patch.coordinate().q(),
            r: patch.coordinate().r(),
            temperature_kelvin: conditions.temperature().value(),
            ph: conditions.ph().value(),
            pressure_pascal: conditions.pressure().map(|value| value.value()),
            material_inventory_count: patch.material_inventories().len(),
        }
    }).collect();

    let organisms = snapshot.runtime_state().organisms().iter().map(|organism| {
        let spatial = organism.spatial_state();
        let position = spatial.position();
        RendererOrganism {
            id: organism.organism_id().as_str().to_owned(),
            x_metres: position.x_metres(),
            y_metres: position.y_metres(),
            heading: format!("{:?}", spatial.heading()),
            footprint: spatial.footprint().patches().iter()
                .map(|coordinate| (coordinate.q(), coordinate.r()))
                .collect(),
            has_profile_bound_body_geometry: organism.body_geometry().is_some(),
        }
    }).collect();

    let committed_transactions = snapshot.committed_transactions().iter().map(|transaction| {
        RendererTransaction {
            id: format!("{:?}", transaction.id()),
            request_id: format!("{:?}", transaction.request_id()),
            definition_id: format!("{:?}", transaction.definition_id()),
            definition_version: transaction.definition_version().to_owned(),
            state_change_count: transaction.state_changes().len(),
            state_change_domains: transaction.state_changes().iter()
                .map(|change| format!("{:?}", change.domain()))
                .collect(),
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
