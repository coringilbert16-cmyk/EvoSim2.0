# BCC186 — first-profile M1 physical patch geometry calibration

Date: 2026-12-10  
Status: APPROVED — numerical reference geometry pinned  
Scope: first-profile M1 environment geometry; does not select aqueous phase occupancy or source concentrations beyond BCC185

## Decision

The first M1 reference environment adopts:
- Hexagonal patch centre-to-centre spacing: `d = 100 µm = 1.0 × 10^-4 m`.
- Effective accounting depth: `h = 100 µm = 1.0 × 10^-4 m`.

These are the first-profile M1 calibration values, not universal constants or claims that all microbial habitats have this scale. The environment remains a 2D hexagonal tessellation with six-neighbour topology; effective depth supplies volumetric accounting and does not add vertical patch layers. The existing MVS aqueous-volume policy remains in force: water-dominant initial conditions with modest solid/particle displacement. That qualitative policy is approved, but no numeric aqueous fraction or per-patch phase allocation is selected by this geometry decision.

## Derived geometry

Using the approved regular-hex contract:
- Side length: `s = d/√3 = 57.735 µm`.
- Flat-to-flat diameter: `d = 100 µm`.
- Point-to-point diameter: `2d/√3 = 115.470 µm`.
- Planar area: `A = (√3/2)d² = 8.660254037844386 × 10^-9 m²`.
- Geometric patch volume: `V = A·h = 8.660254037844386 × 10^-13 m³ = 0.8660254037844386 nL`.

## L-aspartate source implications

Using the BCC185 Lake Zurich evidence as the selected first-profile calibration range:
- Background: 2 nM dissolved free L-aspartate.
- Localized hotspots: 12–18 nM.

If the entire geometric patch volume were aqueous, the corresponding amounts would be:
- Background: `1.732050807568877 × 10^-18 mol`.
- 12 nM hotspot: `1.039230484541326 × 10^-17 mol`.
- 18 nM hotspot: `1.558845726811958 × 10^-17 mol`.

These are geometric upper-bound calculations for the fully aqueous case, not source inventories to seed blindly. Actual finite stock remains `n = C × V_aqueous`, using each patch's explicit aqueous phase volume. Solid and particle occupancy must be represented separately; aqueous volume must never be inferred equal to geometric volume.

## Implementation

- `WorldGeometry::m1_reference(origin)` constructs the approved 100 µm × 100 µm geometry.
- Named constants expose the two calibrated dimensions.
- A regression verifies centre spacing, depth, area and volume.
- The generic `WorldGeometry::new` remains available for other calibrated environments.
- No aqueous phase volume, patch count/world extent, hotspot allocation, source amount, transporter, uptake rate or kinetic parameter is silently defaulted.

## Remaining gates

1. Convert the approved qualitative water-dominant policy into explicit per-patch aqueous and occupied phase volumes, using actual mineral/particle masses, densities, porosity/accessibility and spatial distributions. Do not guess a numeric aqueous fraction.
2. Decide which patches are background and which contain L-aspartate hotspots.
3. Convert each concentration using its actual aqueous volume and seed finite stocks.
4. Implement and validate environmental acquisition/transport as a real state transition.
5. Close pyruvate, succinyl-CoA, ATP/NADPH and PLP/Zn2+ pool budgets before D6 execution.

M1 remains NOT DEMONSTRATED. This decision closes numerical d/h calibration only.


## BCC193 supersession — 2026-12-10

The earlier BCC186 centre-spacing choice is superseded for the first M1 reference profile by BCC193. The 100 µm depth remains unchanged; the user standardized geometric volume at 1.0 nL per patch. This requires a 10,000 µm² regular-hex area and centre-to-centre spacing d = 107.4569931823542 µm. The earlier 100 µm spacing, 8.660254e-9 m² area and 0.8660254 nL geometric volume are historical only. The radius-15 world, one-layer T0 topology and future vertical stacking capability are unchanged.
