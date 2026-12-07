# Balanced Closure Cycle 88 — D1 physical-volume fail-closed boundary and occupancy audit

**Record:** BCC88-D1-VOLUME-OCCUPANCY-01  
**Date:** 2026-12-07  
**Scope:** Close a specialized D1 commit-path validation hole without inventing a physical volume law; document the exact boundary between spatial membership and volumetric occupancy.

## D1 specialized commit hardening

The specialized D1 path stages the aqueous environmental material debit, R6 credit and cytosolic free-substrate increment, then publishes through AUD-089. It does not yet have an approved physical-volume effect contract for selective glucose uptake. A molar substrate debit is not itself a supported aqueous-volume delta.

Previously, the specialized entry point could receive a transaction carrying phase-volume effect records even though its staging path did not apply those effects. The path now rejects any non-empty phase-volume effect record set with `UnsupportedPhaseVolumeEffect` before profile resolution, staging or commit. It neither silently drops the supplied effect nor infers volume from molar uptake.

A regression supplies a synthetic phase-volume effect to D1 and verifies rejection leaves simulation state, request and execution unchanged. This is a fail-closed guard, not a declaration that D1 has zero physical-volume effect. D1's physical-volume relationship remains unresolved and must be established from an approved physical model before it can be represented as supported or explicit no-effect.

## Spatial occupancy audit

The existing `SpatialOccupancy` is explicitly a patch-membership/collision index. It records organism position, heading and patch footprint and prevents two organisms from claiming the same patch. It is not a volumetric owner or a structure-geometry ledger.

The existing `PatchPhaseVolumes` tracks mutually exclusive phase volumes (aqueous, mineral solid, organic particles, other occupied, and optionally unoccupied/non-liquid) and checks their represented total against patch geometry. However, the current model does not map organism or structure geometry/volume into the patch's `other_occupied` category. `StructureState` carries composition, integrity and function, not a spatial volume/occupancy allocation. Therefore the runtime cannot yet prove that organism/structure occupancy is disjoint from environmental phase volume or that it avoids double-counting.

No new occupancy ledger was added: doing so without an approved ownership and geometry contract would duplicate authority. The correct next step is to define the authoritative owner and physical meaning for structure/organism occupied volume, how it relates to patch `other_occupied`, and how movement/assembly/dismantling changes those values under AUD-089.

## Verification

CI run **#2233** passed on commit `99ec2e8a9a49be4d88cec20e653201896675fc96`:

- Formatting — passed
- Clippy with warnings denied — passed
- Workspace tests — **282 passed, 0 failed**
- GUI typecheck and build — passed

## Remaining

- D1 physical-volume relationship: unresolved; do not infer from molar transfer.
- Organism/structure-to-patch volumetric occupancy ownership and non-overlap: unresolved.
- Actual D1 biological feasibility and route evidence remain open independently of this validation hardening.
