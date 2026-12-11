export interface RendererMaterial {
  material_id: string;
  material_version: number;
  quantity_value: string;
  quantity_basis: string;
}

export interface RendererPatch {
  id: string;
  q: number;
  r: number;
  temperature_kelvin: number;
  ph: number;
  pressure_pascal: number | null;
  material_inventory: RendererMaterial[];
  phase_material_inventory: Array<{ material: RendererMaterial; phase: string }> | null;
}

export interface RendererOrganism {
  id: string;
  x_metres: number;
  y_metres: number;
  heading: string;
  footprint: Array<[number, number]>;
  body_geometry: {
    shape: string;
    total_length_metres: number;
    diameter_metres: number;
    volume_cubic_metres: number;
    surface_area_square_metres: number;
  } | null;
  structures_status: string;
  structures: Array<{
    id: string;
    kind: string;
    integrity: string;
    function: string;
    materials: RendererMaterial[];
  }>;
  lifecycle_status: string;
  lifecycle_state: string | null;
}

export interface RendererProjection {
  projection_schema_version: number;
  engine_version: string;
  engine_snapshot_schema_version: number;
  tick: number;
  state_revision: string;
  world_id: string;
  patches: RendererPatch[];
  organisms: RendererOrganism[];
  committed_transactions: Array<{
    id: string;
    request_id: string;
    definition_id: string;
    definition_version: string;
    state_change_count: number;
    state_change_domains: string[];
  }>;
}
