# EVO-WORLD-002 — Uniform Patch Depth and Stacked Spatial Layers

**Status:** APPROVED  
**Approval date:** 2026-12-04  
**Authority:** User approval in the EvoSim2.0 project conversation. The authoritative planning board remains the scientific source of truth.

## Decision

Every individual environmental patch has the same uniform, invariant physical depth, h, shared by the World configuration. A patch may not have an independently variable geometric depth.

Three-dimensional space is represented by stacking uniform-depth patches vertically. The existing finite pointy-top axial-hex tessellation remains the horizontal spatial basis. Patch identity extends from (q,r) to (q,r,k), where k is the discrete vertical layer index. A vertical column at horizontal coordinate (q,r) consists of the explicitly present patches at successive layer indices. The number of patches in a column may vary, allowing different local vertical extents without changing the depth of any individual patch.

For regular pointy-top hex patches with centre-to-centre spacing d: side length s=d/√3; planar area A=(√3/2)d²; volume of each patch V=A·h; vertical extent of a column containing N(q,r) stacked patches D(q,r)=N(q,r)h. Numerical d and h remain unresolved. World configuration owns d, uniform h, finite 3D patch membership and layer/column configuration. Patch volume and physical coordinates are derived.

## Initial MVS

The initial single-cell ecosystem uses one patch depth in each configured horizontal column. One patch depth is sufficient for the first single-cell ecosystem to evolve. This initial one-layer profile is not a permanent one-layer ceiling.

## Spatial relationships

- Six existing axial-hex edge-sharing neighbors remain lateral neighbors within the same layer.
- An explicitly present patch at the same (q,r) in the immediately adjacent layer is a vertical neighbor.
- Vertical columns may contain different numbers of uniform-depth patches. No missing patch is implicitly created; no wraparound.
- Whether columns may contain gaps, overhangs, disconnected vertical segments or different horizontal footprints by layer remains open.
- Organism footprints may span one or more layers only through explicit full-3D footprint validation and existing exclusive-occupancy/atomic-commit rules.
- Vertical adjacency does not imply automatic material pooling, diffusion, water transfer, energy transfer or organism movement. Cross-layer movement, transport, diffusion, barriers, collision, boundary behavior and inter-layer interfaces require explicit physically valid contracts and conservation/accounting.

## Water-depth and bathymetry reconciliation

This decision supersedes the earlier representation of independently variable continuous geometric/bathymetric depth values assigned to individual patches. Local vertical extent is represented by the number of uniform-depth patches stacked in the relevant column, not by changing the depth of a patch.

The previously approved high-level goal of connected-water equalization by water-surface elevation is retained as an environmental behavior to reconcile with the discrete layered representation. Its discretization, flow paths, rates, wetting/drying, top-patch occupancy/partial fill, bed datum and numerical method remain open. This decision does not authorize runtime hydrodynamic implementation or automatic water movement during initial configuration.

## Evolutionary and configuration boundaries

Uniform patch depth is a world-geometry invariant, not a per-patch trait or independently evolvable parameter. The architecture does not impose a permanent one-layer ceiling. Additional stacked patches may be present in configured worlds, and later world-changing mechanisms may be considered where scientifically and physically justified. This approval does not establish that organisms can directly create layers, that layer count is genome-controlled, or any mechanism/rate for adding or removing patches.

## Compatibility and supersession

The decision retains finite axial-hex horizontal topology, six lateral neighbors, twelve organism headings, continuous Cartesian position, explicit footprints, exclusive occupancy, local material inventories, and all conservation/transaction invariants.

It supersedes wording that treats the world as permanently two-dimensional, assigns a distinct geometric depth to each patch, requires a continuous nonuniform per-patch bathymetric depth field to represent local vertical extent, or assumes there are no explicit vertical patch layers. The earlier nonuniform water-depth decision is preserved as historical approval context, but its depth representation is superseded. Connected-water surface-elevation equalization remains an approved high-level target pending reconciliation to stacked patches.

## Required reconciliation

Update Environment/World schema, patch identity and geometry, finite-world membership, spatial adjacency, organism footprints/movement, environmental transport and water-column/bathymetry contracts, initial-world configuration and checkpoint schemas, and visualization/inspection. Do not implement cross-layer mechanics or choose numerical depth values until their contracts and parameters are separately specified.

## Explicitly unresolved

- Numerical values/calibration of uniform h and centre spacing d.
- Layer/column footprint rules; gaps, overhangs and disconnected columns.
- Vertical datum, bed elevation and water-surface mapping to the uppermost water-bearing patch.
- Whether/how partial occupancy of a top patch is represented.
- Connected-water equalization and vertical/horizontal transport laws, rates, capacity, energy coupling and time integration.
- Cross-layer movement, path interpolation, collision, orientation and footprint mapping.
- Barrier and boundary semantics at lateral edges and top/bottom surfaces.
- Whether, when and by what mechanism the world may gain or lose patches/layers during a run.
- Persistence/version migration, spatial indexing and computational scaling.

No implementation, test, numerical calibration or empirical biological viability is claimed by this documentation decision.
