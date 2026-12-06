/**
 * Read-only presentation contract for environment state supplied by the simulation.
 *
 * This is a GUI projection, not a second source of simulation truth. Values retain
 * their engine units and are nullable when the engine has not supplied them.
 */
export interface PatchCoordinate {
  q: number;
  r: number;
}

export interface EnvironmentalConditionsView {
  /** Absolute temperature in kelvin. */
  temperatureK: number | null;
  /** Acidity on the engine's pH scale. */
  ph: number | null;
  /** Absolute pressure in pascals. */
  pressurePa: number | null;
}

export interface MaterialAmountView {
  materialId: string;
  label: string;
  amount: number;
  unit: string;
  phase?: string;
}

export interface EnvironmentPatchView {
  patchId: string;
  coordinate: PatchCoordinate;
  conditions: EnvironmentalConditionsView;
  /** Explicit patch-level material inventory. */
  materials: readonly MaterialAmountView[];
  /** Optional phase-resolved volume, in cubic metres. */
  phaseVolumeM3: number | null;
  /** Explicit phase-resolved inventory; absent means not supplied, not zero. */
  phaseMaterials: readonly MaterialAmountView[] | null;
}

export interface EnvironmentViewModel {
  /** Identifies the authoritative run represented by this view. */
  runId: string;
  /** Snapshot tick from which this projection was built. */
  tick: number;
  /** Only patches present in this list exist in the supplied view. */
  patches: readonly EnvironmentPatchView[];
}
