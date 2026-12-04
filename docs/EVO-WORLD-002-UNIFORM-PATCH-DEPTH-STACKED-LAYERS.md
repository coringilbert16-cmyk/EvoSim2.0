# EVO-WORLD-002 — Uniform Patch Depth and Stacked Spatial Layers

**Status:** APPROVED  
**Approval date:** 2026-12-04  
**Authority:** User approval in the EvoSim2.0 project conversation; recorded on the authoritative EvoSim2.0 planning board and in the repository.

## Decision

Every environmental patch has one uniform, invariant physical depth, (h), shared by all patches. A patch is not assigned an independently variable depth.

Three-dimensional world geometry is represented by stacking patches in discrete spatial layers. Each horizontal (q,r) column may contain a different number of explicitly present uniform-depth patches; the vertical extent is therefore D(q,r)=N(q,r)h. Each layer uses the already approved pointy-top axial-hex geometry and six lateral edge-sharing neighbors where those neighbors are present. The layer index adds the vertical coordinate to the existing axial coordinates; patch identity therefore distinguishes (q,r,k), where k is the layer index.

The initial single-cell ecosystem uses one patch depth in each configured horizontal column. One patch's uniform depth is sufficient for the initial environment; additional vertical patches are not required to start the simulation.

For a regular pointy-top hex patch with centre-to-centre spacing (d):

- side length: (s=d/\sqrt{3})
- planar area: (A=(\sqrt{3}/2)d^2)
- volume of each patch: (V=A h)
- vertical extent of a column: D(q,r)=N(q,r)h; total world depth is the maximum configured column extent.

The shared world configuration owns d, the single uniform h, explicit finite patch membership and each column's layer membership. Stack count may vary by (q,r); patch depth may not. These are not independently mutable per-patch dimensions. Each patch's volume and 3D position are derived.

## Spatial relationships

- The six existing axial-hex neighbors remain the lateral neighbors within a layer.
- Where a patch exists directly above or below at the same (q,r), it is a vertical neighbor in the adjacent layer. Vertical columns may have different explicit stack counts; gaps, overhangs and disconnected vertical segments remain open.
- A vertical neighbor exists only when that patch is explicitly present; no implicit patch or layer creation and no wraparound.
- Patch identity and occupancy remain stable and explicit across layers.
- Organism footprints may refer to patches in one or more layers, subject to the same exclusive-occupancy and full-footprint validation rules.
- Cross-layer movement, transport, diffusion, barriers, boundary handling, collision, and environmental redistribution must use explicit physically valid operations and preserve material/energy accounting. Vertical adjacency does not imply automatic pooling or free transfer.

## Evolutionary and configuration boundaries

Uniform patch depth is a world-geometry invariant, not a per-patch trait and not an independently evolvable patch parameter. The spatial model must not impose a permanent one-layer ceiling: configurations may define additional stacked layers, and later world-changing processes may be considered where biologically and physically justified. This approval does not assert that organisms can directly create layers, that layer count is genome-controlled, or that any particular mechanism/rate for layer creation or extension has been selected.

The one-layer initial MVS profile is a starting condition, not a universal architectural limit. More layers are optional and are not required for initial single-cell viability.

## Compatibility and supersession

This decision retains the approved finite axial-hex tessellation, six lateral neighbors, continuous Cartesian organism positions, twelve organism headings, explicit multi-patch footprints, occupancy validation, and conservation rules.

It supersedes any prior wording or interpretation that allows each patch to have an independently variable depth or treats a single two-dimensional patch tessellation as the permanent maximum world geometry. A layer remains a two-dimensional axial-hex tessellation; the complete stacked world is three-dimensional.

## Required reconciliation

Update the Environment/World schema, MVS initial-world scope, world geometry and patch identity contracts, spatial adjacency and movement/transport contracts, world configuration and checkpoint schemas, and visualization/inspection requirements. Do not implement cross-layer mechanics or choose numerical depth values until their contracts and parameters are separately specified.

## Explicitly unresolved

- Numerical value and calibration of uniform patch depth (h).
- Whether all layers must share an identical finite ((q,r)) footprint or may have different finite footprints.
- Exact physical mapping and tolerances for inter-layer interfaces.
- Vertical transport/diffusion laws, rates, and energy coupling.
- Cross-layer movement mechanics, path interpolation, collision and organism orientation.
- Barrier and boundary semantics at layer edges and top/bottom surfaces.
- Whether, when, and by what mechanism the world may gain or lose layers during a run.
- Persistence/version migration for layered worlds.
- Computational limits and spatial indexing/performance strategy.

No implementation, test, numerical calibration, or empirical biological viability is claimed by this documentation decision.


## Water-depth reconciliation

The 2026-12-02 continuous nonuniform per-patch bathymetric-depth representation and 2D-only aggregated-column representation are superseded. Local vertical extent is represented by the number of uniform-depth patches stacked in each (q,r) column. The previously approved connected-water equalization target by water-surface elevation remains a high-level behavior pending reconciliation to discrete columns. Bed/base datum, surface derivation, partial top-patch fill, flow paths/rates and wetting/drying remain open. No hydrodynamic runtime implementation is authorized by this decision alone.
