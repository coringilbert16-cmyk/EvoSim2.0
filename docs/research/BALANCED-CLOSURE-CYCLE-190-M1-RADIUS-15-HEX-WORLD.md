# BCC190 — M1 radius-15 finite hex world approval

**Date:** 2026-12-10  
**Status:** Horizontal reference-world footprint and one-layer initial M1 profile approved by user; future vertical stacking remains an engine capability; spatial material allocation remains open.

## Approved horizontal footprint

The first M1 reference world uses a regular pointy-top hexagonal patch footprint with axial-grid radius 15.

Convention: the centre patch is ring 0; the outermost ring is ring 15. The exact horizontal patch set is all integer axial coordinates `(q,r)` satisfying:

`max(|q|, |r|, |q+r|) ≤ 15`

The patch count is:

`N = 1 + 3r(r+1) = 1 + 3(15)(16) = 721 horizontal patches`

This is a finite hexagonal disk, not a rectangle and not an interpretation of the historical “40×40” notation. Interior adjacency uses the six axial hex directions; there is no wraparound. This is a reference-profile choice, not a universal engine limit.

## Geometry and conditional aqueous-volume total

BCC186 establishes first-profile geometry `d = 100 µm` and `h = 100 µm`. Therefore each patch has hex area `A = (√3/2)d² = 8.660254… × 10⁻⁹ m²` and geometric capacity `Vg = Ah = 0.8660254… nL`.

Under BCC188, the T0 convention makes aqueous volume equal to geometric capacity for the initialized patch. If each of the 721 horizontal coordinates contains exactly one initialized aqueous patch, the summed T0 aqueous volume is `721 × 0.8660254… = 624.4043 nL`.

The initial M1 reference world is now explicitly approved as **one patch thick**: exactly one aqueous patch at each of the 721 horizontal coordinates. Its T0 aqueous volume is therefore 624.4043 nL. This is an initial-profile choice, not an engine limitation. The world representation and engine must retain the ability to support vertically stacked patches in future profiles; additional layers must be explicit and fully accounted.

## Still open

- future stacked-column membership/counts and any bathymetric/bed-elevation assignments; these are not part of the one-layer initial M1 profile;
- explicit L-aspartate background/hotspot allocation, including hotspot count and coordinates;
- total world L-aspartate stock, which follows only after concentration assignment and aqueous volume are known for every occupied patch;
- remaining finite D6 substrates, energy, redox, cofactor and coproduct budgets.

## Next action

Keep the 721-coordinate horizontal footprint and one-layer initial M1 profile fixed. Preserve engine support for future vertical stacks. Then assign BCC185's 2 nM background and 12–18 nM localized peaks to explicit coordinates. Calculate the finite stock as the sum over patches of `Cᵢ × Vaq,ᵢ`. Do not invent hotspot locations or run D6 against incomplete budgets.

## BCC193 supersession — updated patch geometry and total volume

BCC193 supersedes the BCC186 geometry values in this record. The approved first M1 profile retains h = 100 µm but sets V_g = 1.0 nL per patch; therefore A = 10,000 µm² and d = 107.4569931823542 µm. With the BCC188 T0 occupancy convention, V_aq = 1.0 nL per patch. The one-layer 721-patch world therefore totals 721 nL aqueous volume, superseding the historical 624.4043 nL calculation. Radius, coordinates, no-wrap topology and future vertical-stacking capability are unchanged.

BCC192's synthetic concentration field is unchanged. Finite L-aspartate inventory is now 2.0e-18 mol per 2 nM background patch and 1.5e-17 mol per 15 nM hotspot patch, totalling 2.196e-15 mol across 721 patches.
