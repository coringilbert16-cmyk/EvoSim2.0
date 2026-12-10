# BCC189 — M1 finite-world topology reconciliation

**Date:** 2026-12-10  
**Status:** Audit/reconciliation; no new world-size decision is made.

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

- finite horizontal patch count and shape/radius;
- exact axial-coordinate set and neighbor topology;
- which patches are background versus localized L-aspartate hotspots, including hotspot count and location;
- whether the first reference profile contains only one vertical patch layer (the single-cell MVS precedent is one patch depth, but world column membership must be explicit).

No patch count, radius, 40×40 interpretation, hotspot count, or spatial layout is inferred in this audit. The world remains a finite explicit axial-hex set, not a rectangle.

## Next gate

Choose an explicit finite axial-coordinate patch set for the first M1 reference world, then assign the BCC185 2 nM background and 12–18 nM localized hotspot values only to the selected patches. Calculate total L-aspartate as the sum of each patch's concentration multiplied by its aqueous volume. Preserve the distinction between a reference-world configuration and the engine's ability to accept other finite user-authored worlds.

Until that layout and hotspot assignment are explicit, keep the world-total L-aspartate stock open and do not execute D6 reactions on an invented global stock.