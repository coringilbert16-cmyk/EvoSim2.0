# BCC190 — M1 radius-15 finite hex world approval

**Date:** 2026-12-10  
**Status:** Horizontal reference-world footprint approved by user; vertical stack and spatial material allocation remain open.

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

That total is explicitly conditional on one vertical patch layer per horizontal coordinate. The user approved the horizontal footprint, not the per-column vertical stack counts. Additional layers must be explicitly included and accounted; do not silently assume them.

## Still open

- per-column vertical stack membership/counts and any bathymetric/bed-elevation assignments;
- explicit L-aspartate background/hotspot allocation, including hotspot count and coordinates;
- total world L-aspartate stock, which follows only after concentration assignment and aqueous volume are known for every occupied patch;
- remaining finite D6 substrates, energy, redox, cofactor and coproduct budgets.

## Next action

Keep the 721-coordinate horizontal footprint fixed. Resolve whether the first M1 reference world is one layer or a specified layered column set, then assign BCC185's 2 nM background and 12–18 nM localized peaks to explicit coordinates. Calculate the finite stock as the sum over patches of `Cᵢ × Vaq,ᵢ`. Do not invent hotspot locations or run D6 against incomplete budgets.