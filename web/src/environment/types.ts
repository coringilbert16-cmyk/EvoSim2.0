export type EvidenceStatus = "known" | "explicitly-absent" | "unresolved";

export interface EnvironmentValue {
  value: number | null;
  unit: string;
  status: EvidenceStatus;
}

export interface PatchConditionState {
  temperature?: EnvironmentValue;
  pH?: EnvironmentValue;
  pressure?: EnvironmentValue;
}

export type EnvironmentPhase = "aqueous" | "mineral-solid" | "organic-particles" | "other";

export interface PhaseAllocation {
  phase: EnvironmentPhase;
  quantity: number;
}

export interface PatchMaterialState {
  materialId: string;
  materialVersion: number;
  /** Display name only when the exact material ID/version resolves in the retained catalog. */
  name?: string;
  quantity: number;
  unit: string;
  quantityBasis: string;
  /** null means the Rust patch has no phase-partition ledger; [] means an explicit empty partition. */
  allocations: PhaseAllocation[] | null;
}

export interface PatchPhaseVolumes {
  aqueousM3: number;
  mineralSolidM3: number;
  organicParticlesM3: number;
  otherOccupiedM3: number;
  unoccupiedNonLiquidM3: number | null;
}

export interface EnvironmentPatchState {
  patchId: string;
  q: number;
  r: number;
  conditions: PatchConditionState;
  /** Explicit physical phase-volume ledger; null means not supplied. */
  phaseVolumes?: PatchPhaseVolumes | null;
  materials: PatchMaterialState[];
}

export interface EnvironmentViewModel {
  schemaVersion: number;
  worldId: string;
  /** Opaque SnapshotId from the authoritative runtime state. */
  revision: string;
  patches: EnvironmentPatchState[];
  provenance: {
    source: "simulation" | "renderer-fixture";
    description: string;
  };
}
