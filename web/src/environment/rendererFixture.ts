import type { EnvironmentViewModel } from "./types";

// Explicitly synthetic renderer data. This exercises display and inspection only;
// it is not an initialized world, a scientific recipe, or simulation output.
const coordinates: Array<[number, number]> = [];
for (let q = -2; q <= 2; q++) {
  for (let r = -2; r <= 2; r++) {
    if (Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)) <= 2) coordinates.push([q, r]);
  }
}

export const rendererFixture: EnvironmentViewModel = {
  schemaVersion: 1,
  worldId: "renderer-fixture",
  revision: "renderer-fixture:revision:0",
  provenance: {
    source: "renderer-fixture",
    description: "Illustrative renderer fixture — not simulation data",
  },
  patches: coordinates.map(([q, r], index) => {
    const water = 12 + ((index * 7) % 9);
    const glucose = 0.4 + ((index * 13) % 17) / 10;
    const phosphate = 0.08 + ((index * 3) % 8) / 100;
    return {
      patchId: `patch-${q}-${r}`,
      q,
      r,
      conditions: {
        temperature: { value: 296 + ((index * 11) % 70) / 10, unit: "K", status: "known" },
        pH: { value: 6.2 + ((index * 7) % 19) / 10, unit: "", status: "known" },
        pressure: { value: 100800 + ((index * 137) % 900), unit: "Pa", status: "known" },
      },
      materials: [
        {
          materialId: "water", materialVersion: 1, name: "Water",
          quantity: water, unit: "mol", quantityBasis: "amount of substance",
          allocations: [{ phase: "aqueous", quantity: water }],
        },
        {
          materialId: "glucose", materialVersion: 1, name: "Glucose",
          quantity: glucose, unit: "mol", quantityBasis: "amount of substance",
          allocations: [
            { phase: "aqueous", quantity: glucose * 0.7 },
            { phase: "organic-particles", quantity: glucose * 0.3 },
          ],
        },
        {
          materialId: "orthophosphate", materialVersion: 1, name: "Orthophosphate",
          quantity: phosphate, unit: "mol", quantityBasis: "amount of substance",
          allocations: [
            { phase: "aqueous", quantity: phosphate * 0.6 },
            { phase: "mineral-solid", quantity: phosphate * 0.4 },
          ],
        },
      ],
    };
  }),
};
