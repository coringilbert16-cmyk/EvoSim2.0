# Balanced Closure Cycle 22 — M1 Authoritative State to Rust Implementation Map

**Date:** 2026-12-04  
**Status:** DEFAULT-BRANCH SOURCE MAP RECORDED; IMPLEMENTATION RECONCILIATION OPEN  
**Governing decisions:** AUD-078–AUD-089, AUD-096–AUD-103, AUD-127–AUD-131, BCC1–BCC21  
**Scope:** Map the approved coarse-grained M1 state/operation requirements to the inspected Rust implementation. This is an evidence map, not an implementation plan approval or viability claim.

## 1. Source baseline and traceability warning

Inspected repository: `coringilbert16-cmyk/EvoSim-`  
Inspected default branch: `main`  
Exact head: `182028dfbca430494ab0eff0c772b63856fd52bb` (2026-11-28)

The source map below is limited to this exact default-branch head. It must not be generalized to uninspected branches or later commits.

**Traceability mismatch:** the live BCC1 route-feasibility card reports that `PatchPhaseVolumes` exists and that source implementation was verified, while the inspected default-branch tree contains no `PatchPhaseVolumes` symbol. Repository code search on the same default branch returned no matches for `PatchPhaseVolumes`, `SimulationState`, `OperationRequest`, or `OperationExecution`. The card's referenced CI identifiers (#1244, #1248, #1255) could not be resolved as workflow-run IDs in this repository. The exact branch/commit/repository used for that earlier source audit therefore remains unverified.

Do not erase the earlier audit. Preserve it as a recorded source check with its own evidence boundary, and reconcile the source commit/branch before treating its implementation claims as current-main facts.

## 2. Nine-workstream implementation map

| Workstream | Existing main-branch evidence | M1 requirement not yet represented by this evidence | Status |
|---|---|---|---|
| 1. Environment/world | `Environment`, `ActiveMaterialField`, `FieldCell`; local material/physical-material holders; environmental transport and chemistry; world dimensions and grid revisions | Approved finite hex patch ownership and configuration mapping; M1 source/access/depletion contract; dynamic patch phase-volume ownership; explicit stacked-layer identity/relations (single-layer M1 remains sufficient) | PARTIAL |
| 2. Material/constituent economy | `Material` composition and internal bonds; `BaseResource` catalog; `MaterialStorage`; physical-material identity and transfer/rollback | One aggregate organism-owned acquired-material inventory; typed R1–R10 pools and D4/D5/D6/D7 handoffs; T0 composite aggregate manifest; constituent and residual disposition under the approved M1 abstraction | PARTIAL |
| 3. Energy | `EnergyLedger`, `EnergyTransaction`, `EnergyLedgerAuthority`; organism scalar `usable_energy`; environmental chemistry energy holders and world inventory snapshots | Distinct authoritative ATP balance; operation-level M1 ATP generation/debit/other-energy effects; shared ATP feasibility across metabolism and maintenance | PARTIAL |
| 4. Structures/interfaces | `PhysicalConstituentGraph` / `OrganismStructure`, structural units, bonds, stable constituent IDs, geometry and cavity validation | Coarse-grained structure-owned membrane, PG sacculus and functional machinery composition/condition/capacity; target-specific assembly and maintenance effects without molecule-level agents | PARTIAL |
| 5. Information/genetics | `Genome` with behavioral/developmental traits and developmental blueprint; genome-cavity identity | Opaque finite R10 payload and ownership; template-copy/maintenance transaction; explicit connection from information/expression to functioning aggregate realizers | PARTIAL |
| 6. Transformations/processes | Environmental and stored-material BREAK/COMBINE; chemical reaction discovery/scheduling; energy-specific staged settlement and rollback | M1 D1–D10 definitions/equations and supporting operations connected to one generic AUD-089 request/execution/transaction coordinator; complete typed effect plans | PARTIAL |
| 7. Evolution/lifecycle | Legacy decision, movement, stress, damage/death, reproduction and construction functions exist in source | These biological functions are detached from the active production tick; M1 post-T0 maintenance/repair/renewal and heritable capability execution are not demonstrated. Reproduction remains M2 | PARTIAL |
| 8. Spatial representation | 2D environmental material field; organism position, occupied cells and movement-related code; physical geometry and local movement helpers | Approved finite hex-world mapping, M1 local access/occupancy/interaction connection, uniform-depth stacked-layer schema; organism movement is not active in the current tick | PARTIAL |
| 9. Executable architecture/validation | `RuntimeState`, `Simulation`, serialization/history, extensive chemistry/geometry tests, energy/material conservation tests | M1 aggregate state owners, ATP/material ledgers, generic operation coordinator, active biological tick phase, M1 acceptance tests and finite-horizon viability evidence | MISSING at M1 integration level |

## 3. Exact semantic boundaries — do not conflate legacy state

### Environment and material

- `FieldCell` stores unstructured `Material` entries and realized `PhysicalMaterial` objects. The field is a physical/chemical simulation representation, not the approved M1 set of typed aggregate resource pools.
- `MaterialStorage` stores `StoredMaterial::Physical(PhysicalMaterial)` entries. It is not the M1 aggregate acquired-material inventory.
- `Material` carries named composition parts and internal bonds. Composition metadata is useful evidence, but does not itself implement the M1 D4 whole-source acquisition or D5 conditional processing boundary.

### Energy

- `EnergyLedger` records physical usable, resonant, structural, world input/output, work and heat terms.
- `EnergyTransaction` is an energy-settlement record for those physical/structural operations.
- `Organism.usable_energy` is a legacy scalar holder used by existing organism mechanics.
- None of these is an M1 ATP ledger. No conversion from world energy, structural potential, PEP, redox carriers or other energy-bearing state into ATP may be inferred without an explicit approved operation and balance.

### Structure and information

- `OrganismStructure` is backed by a physical constituent graph of units and bonds. It can support geometry/identity research, but is not the default M1 representation for aggregate membrane, PG and machinery state.
- `Genome` stores legacy traits and a developmental blueprint. It is not the approved opaque R10 information payload, and existing reproduction/mutation does not by itself implement the approved M1 information-copying contract.
- `validate_realized_organism` checks a sealed genome cavity and extra physical structure. It is not a metabolic or self-maintenance viability validator.

### Operations and tick execution

- `ActiveTransformation` and BREAK/COMBINE are legacy multi-tick physical/chemical operations, not the generic AUD-089 operation record hierarchy.
- `EnergyLedgerAuthority` is a reusable energy-settlement interface, not the shared biological transaction coordinator.
- `Simulation::step_with_transport_reuse()` explicitly detaches organism and in-flight biological holders during the active environmental tick, then restores them. The environmental world continues to advance; biological organism behavior does not.
- The current `Simulation` and `ActiveMaterialField` are 2D. The inspected default branch has no explicit stacked-layer patch identity. This does not block the approved single-layer M1 starting scenario, but it is a later world-integration gap.

## 4. Reuse / adapt / build disposition

**Reuse where semantics match:** stable identities and ownership patterns; physical geometry/collision primitives where M1 needs them; local environmental field access; material composition validation; energy validation and conservation patterns; deterministic scheduling patterns; serialization/history; staged preflight/rollback techniques; existing contract-test conventions.

**Adapt behind M1-specific interfaces:** world/patch state; aggregate material pools; energy ownership; structure and machinery state; information state; operation evaluation and lifecycle. Keep the M1 representation coarse-grained even where research and legacy simulation code are molecular/physical.

**Build because no matching M1 contract was found in inspected main:** authoritative aggregate R1–R10 organism inventory; distinct ATP ledger; opaque R10 state and copy/maintenance effect; aggregate membrane/PG/machinery owner state; generic AUD-089 request/execution/commit records and atomic effect coordinator; biological tick execution path; M1 end-to-end acceptance suite.

This does not require a second physics engine, a second environmental chemistry engine, or a new ledger for each subsystem.

## 5. Minimum dependency-ordered implementation slice

The source map does not justify starting with biochemical route code. The highest-leverage implementation order is:

1. Reconcile the exact code branch/commit behind the BCC1 `PatchPhaseVolumes` and CI evidence; establish one verified source baseline.
2. Define the M1 authoritative state schema and owner mapping for world/patch, organism material pools, ATP, structures/machinery, information, condition and spatial state.
3. Implement the generic AUD-089 operation record and atomic coordinator against that state basis, reusing existing preflight/rollback patterns where valid.
4. Add contract tests for ownership, stale state, idempotency, conservation, ATP separation, atomic failure and history.
5. Connect a minimal biological tick phase to finite local environment state and the coordinator.
6. Only then connect the smallest essential M1 operations and their complete material/energy effects, continuing all nine workstreams in balanced passes.

No exact type names, serialization format, scheduling order, biological route, coefficient or kinetic law is selected by this record.

## 6. Disposition

**Closed:** default-branch source map for the inspected head; reuse/adapt/build boundaries; corrected distinction between active environmental simulation and dormant biological execution.

**Open:** reconcile the BCC1 source-evidence mismatch; map approved state owners to final Rust schemas; implement and test the M1 state/operation interface; connect biological execution; close operation-specific routes and prove finite-horizon maintenance.

**No claim:** this map does not establish that the current main branch is the only relevant implementation branch, that legacy code is unusable, that the M1 runtime exists, or that an organism is viable.
