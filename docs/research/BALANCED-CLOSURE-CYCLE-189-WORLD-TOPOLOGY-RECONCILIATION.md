# BCC189 — M1 finite-world topology reconciliation

**Date:** 2026-12-10  
**Status:** Horizontal reference-world size approved by user; vertical column membership and material allocation remain open.

## Finding

The authoritative environmental specification does not define a reference-world patch count, radius, or explicit horizontal patch set. It explicitly rejects interpreting the historical “40×40” notation as 1,600 patches, a rectangular grid, or a radius. The world contract is a finite explicit set of pointy-top axial-hex patches with edge adjacency and no implicit wraparound.

The approved first-profile M1 geometry is already established by BCC186:
- centre spacing: d = 100 µm;
- nominal effective geometry depth: h = 100 µm;
- hex area: A = (√3/2)d² = 8.660254… × 10⁻⁹ m²;
- geometric patch volume: Vg = Ah = 0.8660254… nL.

The 100 µm geometry is profile-scoped. It does not determine the number of horizontal patches, the axial-coordinate membership, or the number of vertically stacked patches in each column. The initial single-cell MVS uses one patch depth; that does not establish a one-patch horizontal world.

## Reconciliation

1. STEP-0.1 previously retained stale statements that numerical d and h were unresolved and that 5 µm was a provisional calibration anchor. Those statements conflicted with BCC186. They are corrected to record d = 100 µm and h = 100 µm for the first M1 profile.
2. ENVIRONMENT-FIRST-BLUEPRINT is corrected to the same geometry status.
3. ENV-SPEC-004 is narrowed to the actual remaining gate: select the reference world's finite patch count/radius and explicit axial patch membership. The 40×40 notation remains non-authoritative.
4. The BCC188 T0 aqueous-volume convention remains valid per patch: Vaq(T0) = Vg = 0.8660254… nL. The total L-aspartate stock still cannot be calculated until patch membership and the background/hotspot allocation are explicit.

## What remains undecided

- ~~finite horizontal patch count and shape/radius~~ — resolved by the 2026-12-10 user approval: regular axial-hex radius 15, 721 patches;
- exact axial-coordinate set is now defined by max(|q|, |r|, |q+r|) ≤ 15; edge-neighbor topology follows axial hex adjacency with no wraparound;
- which patches are background versus localized L-aspartate hotspots, including hotspot count and location;
- whether the first reference profile contains only one vertical patch layer (the single-cell MVS precedent is one patch depth, but world column membership must be explicit).

The user-approved horizontal reference layout is a regular pointy-top axial-hex disk of radius 15 patches. The centre patch is ring 0 and the outer boundary is ring 15, yielding 721 patches. This is not a reinterpretation of 40×40. The vertical stack count per horizontal column remains open.

## Next gate

The horizontal patch set is now fixed for the first M1 reference world: all integer axial coordinates (q,r) satisfying max(|q|, |r|, |q+r|) ≤ 15. This gives 721 patches. Under BCC188, the summed T0 aqueous volume is 624.4043 nL if all 721 horizontal patches have one aqueous layer; additional vertical layers must be counted explicitly and are not assumed here. Next assign BCC185's 2 nM background and 12–18 nM localized hotspot values only to explicitly selected patches. Calculate total L-aspartate as the sum of each patch's concentration multiplied by its aqueous volume. Preserve the distinction between a reference-world configuration and the engine's ability to accept other finite user-authored worlds.

The horizontal layout is now explicit, but the hotspot count/locations and vertical stack membership remain open. Therefore the global L-aspartate stock remains open; do not execute D6 reactions until the remaining finite inputs are closed.

## BCC193 supersession — geometry and T0 volume

This record's BCC186 geometry figures are historical and superseded for the first M1 reference profile. BCC193 fixes h = 100 µm, V_g = 1.0 nL per patch, A = 10,000 µm², and d = 107.4569931823542 µm. BCC188's T0 occupancy convention is unchanged, so V_aq = 1.0 nL per patch. The 721-patch one-layer world totals 721 nL, not 624.4043 nL. The radius-15 topology and one-layer decision are unchanged.
