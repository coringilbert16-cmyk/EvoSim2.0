import type { EnvironmentViewModel } from "./types";

export function validateEnvironmentViewModel(model: EnvironmentViewModel): string[] {
  const errors: string[] = [];
  const patchIds = new Set<string>();
  const coordinates = new Set<string>();

  if (!model.worldId.trim()) errors.push("World identifier must not be empty.");
  if (!Number.isInteger(model.schemaVersion) || model.schemaVersion < 1) errors.push("Schema version must be a positive integer.");

  for (const patch of model.patches) {
    if (patchIds.has(patch.patchId)) errors.push(`Duplicate patch identifier: ${patch.patchId}`);
    patchIds.add(patch.patchId);
    const coordinate = `${patch.q},${patch.r}`;
    if (coordinates.has(coordinate)) errors.push(`Duplicate axial coordinate: ${coordinate}`);
    coordinates.add(coordinate);
    if (!Number.isInteger(patch.q) || !Number.isInteger(patch.r)) errors.push(`Patch ${patch.patchId} has non-integer axial coordinates.`);

    for (const [name, condition] of Object.entries(patch.conditions)) {
      if (!condition) continue;
      if (condition.status === "known" && (condition.value === null || !Number.isFinite(condition.value))) {
        errors.push(`Patch ${patch.patchId} condition ${name} is marked known without a finite value.`);
      }
      if (condition.status !== "known" && condition.value !== null) {
        errors.push(`Patch ${patch.patchId} condition ${name} has a value despite status ${condition.status}.`);
      }
    }

    const materialIds = new Set<string>();
    for (const material of patch.materials) {
      if (materialIds.has(material.materialId)) errors.push(`Patch ${patch.patchId} repeats material ${material.materialId}.`);
      materialIds.add(material.materialId);
      if (!Number.isInteger(material.materialVersion) || material.materialVersion < 1) errors.push(`Material ${material.materialId} has an invalid version.`);
      if (!Number.isFinite(material.quantity) || material.quantity < 0) errors.push(`Material ${material.materialId} has an invalid quantity.`);
      if (material.allocations === null) continue;
      const phases = new Set<string>();
      let allocated = 0;
      for (const allocation of material.allocations) {
        if (phases.has(allocation.phase)) errors.push(`Material ${material.materialId} repeats phase ${allocation.phase}.`);
        phases.add(allocation.phase);
        if (!Number.isFinite(allocation.quantity) || allocation.quantity < 0) errors.push(`Material ${material.materialId} has an invalid phase allocation.`);
        allocated += allocation.quantity;
      }
      const tolerance = 1e-9 * Math.max(1, Math.abs(material.quantity));
      if (Math.abs(allocated - material.quantity) > tolerance) {
        errors.push(`Material ${material.materialId} phase allocations do not reconcile to its patch total.`);
      }
    }
  }
  return errors;
}
