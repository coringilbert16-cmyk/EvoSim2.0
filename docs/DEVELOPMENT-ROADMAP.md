# EvoSim2.0 — Development Roadmap and Master Checklist

> **Traceability protocol:** Follow [TRACEABILITY-AND-SYNCHRONIZATION.md](TRACEABILITY-AND-SYNCHRONIZATION.md) for every change. See the [Decision Status Register](DECISION-STATUS-REGISTER.md). This document distinguishes **ESTABLISHED** requirements, **PROVISIONAL** implementation abstractions and **UNDECIDED** scientific mechanisms. Implementation status is not scientific approval.

**Roadmap status rule:** Checklist completion means implementation evidence exists; it does not by itself approve a scientific mechanism. Each item inherits the status in the [Decision Status Register](DECISION-STATUS-REGISTER.md) unless explicitly marked.


**Status:** Living implementation checklist  
**Current implementation branch:** `implementation/step-0-foundation`  
**Specification authority:** [EvoSim2.0 developmental board](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW?d=v-28739.-19869.8229.16130.page)  
**Implementation authority:** This repository, with `crates/evosim-core` authoritative for simulation behavior.

This document is the project-level source of truth for development progress. Update it whenever a task is completed, reopened, split, or moved. Each task must cross-reference stable decision ID(s), its exact board page/card through the register crosswalk, repository contract, implementation path and verification evidence. Do not mark an implementation item complete because it has merely been discussed, approved, documented, or partially scaffolded. A task is synchronized when every affected artifact agrees; this does not mean its scientific specification or implementation is complete.

## Mandatory task traceability

Every non-trivial checklist item must identify: **Decision ID(s)**, **board page/card**, **repository contract**, **implementation path**, and **test/acceptance evidence**. If implementation or verification is not yet due, say so explicitly. Scientific status (ESTABLISHED / PROVISIONAL / UNDECIDED / SUPERSEDED) is separate from implementation status. See the [full synchronization protocol](TRACEABILITY-AND-SYNCHRONIZATION.md).

## How to use this checklist

- `[x]` Complete: implementation exists where required, tests/evidence pass, and the linked contract is satisfied.
- `[ ]` Not complete: not implemented, only partially implemented, or not yet verified.
- `[~]` In progress: active work exists but the completion condition is not met.
- `[?]` Decision required: the scientific or product decision is unresolved. Do not invent a default to unblock coding.
- Each task links to its principal repository location. Links identify the expected home of the work; they do not imply the work is already present.
- Additional files may be added as a system grows. Keep the task's primary link current.
- Every completed implementation task must have relevant automated tests and a passing CI run. Scientific acceptance additionally requires evidence appropriate to the claim.
- A milestone closes only when its exit criteria are satisfied. Do not expand a milestone silently; propose a new milestone or explicitly revise this roadmap.
- Keep work on the existing implementation branch unless the user explicitly approves a different branch strategy. Avoid unnecessary branches and PRs; group related changes into coherent commits.
- The scientific model does not prescribe which valid transformation, movement strategy, structure, or evolutionary outcome is beneficial. Do not add hidden optimization targets, preferred pathways, or assumed defaults.

## Project map — primary repository locations

| Area | Primary location |
|---|---|
| Scientific-to-software traceability | [Traceability and synchronization protocol](TRACEABILITY-AND-SYNCHRONIZATION.md) · [Complete Step 0.1 cross-artifact audit](STEP-0.1-CROSS-ARTIFACT-AUDIT.md) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md) · [Decision Status Register](DECISION-STATUS-REGISTER.md) |
| Architecture and ownership boundaries | [Architecture](ARCHITECTURE.md) |
| Project-level principles | [Master charter](EVOSIM-2.0-MASTER-CHARTER.md) |
| Executable foundation contract | [Step 0.1 contract design](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md) |
| Reconciliation history | [Step 0.1 reconciliation record](STEP-0.1-RECONCILIATION-RECORD.md) |
| Rust simulation kernel | [crates/evosim-core](../crates/evosim-core/) |
| Rust core modules | [src](../crates/evosim-core/src/) |
| GUI | [web](../web/) |
| GUI simulation boundary | [web/src/simulation](../web/src/simulation/) |
| Scientific analysis | [analysis](../analysis/) |
| CI | [CI workflow](../.github/workflows/ci.yml) |

---

# Step 0 — Scientific and architectural readiness

**Purpose:** Establish an approved, internally consistent scientific specification and a traceable software architecture. This step defines what the simulator must represent; it does not require all systems to be implemented.

**Current status:** Substantially complete; maintain as a controlled specification/change-management activity.

### 0.A Scientific specification integrity

- [x] Establish the developmental board as the scientific decision authority. **[EVO-ARCH-001]** [Board](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW?d=v-28739.-19869.8229.16130.page)
- [x] Establish ten canonical internal functional resource types R1–R10 and distinguish them from environmental substances. **[EVO-MAT-001]** [Board: 02 — Shared Material System](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Master charter](EVOSIM-2.0-MASTER-CHARTER.md)
- [x] Establish ATP as the single abstract intracellular spendable energy currency, distinct from material inventories and energy measured in physical units. **[EVO-ENER-001]** [Board: 00 — Overview & Integrated Model](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [x] Establish five integrated biological foundations: Materials, Reactions, Structures, Energy and Information. **[EVO-ARCH-001]** [Board: 01 — Project Charter & Core Principles](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [x] Establish seven transformation categories as classifications executed by one shared transformation engine, not seven independent engines. **[EVO-TRANS-001]** [Board: 03 — Reactions Foundation](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [x] Establish that transformation definitions/equations are mutable through evolution and that validity does not imply benefit. **[EVO-EVOL-001]** [Board: 03 — Reactions Foundation](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Master charter](EVOSIM-2.0-MASTER-CHARTER.md)
- [x] Establish finite heritable information as a model concept. **[EVO-INFO-001; initial-MVS functional/opaque abstraction ESTABLISHED; future-profile resolution UNDECIDED]** Do not require decoded DNA/RNA sequence simulation for the initial MVS; any higher-resolution future profile needs separate approval. [Board: 04 — Structures & Information](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Master charter](EVOSIM-2.0-MASTER-CHARTER.md)
- [x] Establish the initial minimum-viable-system profile separately from universal engine constraints. [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [x] Reconcile energy-source accounting so chemical energy is not duplicated as an independently spendable environmental reserve. [Reconciliation record](STEP-0.1-RECONCILIATION-RECORD.md)
- [x] Reconcile the architecture ownership model: Environment and Organism own state; Transformation Engine evaluates; Simulation Engine coordinates. [Architecture](ARCHITECTURE.md)
- [x] Reconcile scheduler phase order, snapshot evaluation, explicit conflict resolution and atomic commit requirements. [Executable foundation contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [x] Record the approved twelve-heading / hex-grid spatial change on the authoritative board and verify its primary contract. **[EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001]** [Board: 05 — Environment](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Reconciliation record](STEP-0.1-RECONCILIATION-RECORD.md). The approved amendment is the current spatial authority.
- [x] Mark retained square/rectangular and eight-neighbor cards on the Environment and MVS pages as partially SUPERSEDED for geometry only, preserving compatible historical content and linking to the approved hex amendment. **[EVO-WORLD-001]** [Board: 05 — Environment](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Traceability protocol](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [x] Keep unresolved scientific calibrations explicitly listed with their source decision, owner (or explicitly undecided owner) and affected milestone; never silently turn unknowns into defaults. **[ALL APPLICABLE DECISION IDs]** [Decision register](DECISION-STATUS-REGISTER.md) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md)

- [~] Establish and apply the project-wide board → decision register → roadmap → implementation-contract → source/test-reference protocol; complete the fresh board status/content pass before marking synchronization closed. **[ALL DECISION IDs]** [Traceability protocol](TRACEABILITY-AND-SYNCHRONIZATION.md) · [Decision Status Register](DECISION-STATUS-REGISTER.md) · [Synchronization audit](STEP-0.1-CROSS-ARTIFACT-AUDIT.md)
- [x] Create a dedicated board governance/navigation page explaining the board → register → checklist → code → tests/CI chain. [Board: 00 — Governance & Traceability](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Traceability protocol](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [x] Assign stable decision IDs and cross-reference them to exact board cards, repository contracts, implementation modules and verification homes. [Decision Status Register](DECISION-STATUS-REGISTER.md)
- [x] Add decision-ID references to the current Rust foundation modules and a mandatory pull-request traceability template. [Rust core](../crates/evosim-core/src/) · [PR template](../.github/PULL_REQUEST_TEMPLATE.md)


### 0.B Architecture and verification strategy

- [x] Map major systems to responsibilities, governing requirements, inputs/outputs, invariants and correctness tests. [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [x] Define Rust as the sole authority for simulation state and behavior. [Architecture](ARCHITECTURE.md)
- [x] Define GUI and analysis as non-authoritative clients/observers. [Architecture](ARCHITECTURE.md)
- [x] Define change-control expectations when an approved board decision changes. [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [~] Reconcile every current implementation contract's wording/status and governing-source links against the latest board; record unsupported assumptions as provisional implementation choices or undecided gaps rather than silently promoting them. **[ALL DECISION IDs]** [Traceability protocol](TRACEABILITY-AND-SYNCHRONIZATION.md) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [~] Maintain explicit traceability from every implemented scientific behavior to its approved requirement and test reference; this is a traceability check, not a scientific/code-correctness certification. **[ALL IMPLEMENTED DECISION IDs]** [Traceability protocol](TRACEABILITY-AND-SYNCHRONIZATION.md) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md)

**Exit criteria:** The approved model, system ownership, major interfaces, invariants and verification obligations are traceable. Unresolved numerical or mechanistic decisions are explicitly recorded and are not guessed. This step can remain under controlled revision without reopening completed implementation milestones.

---

# Step 0.1 — Executable software foundation

**Purpose:** Build the smallest reliable, tested software foundation on which later systems can be implemented. This is deliberately limited to repository/toolchain foundations, canonical types/identity, world representation, initial spatial state representation, and immutable configuration/run identity contracts.

**Not included:** Full deterministic scheduling, durable checkpoint/recovery, material ledgers, transaction execution, environmental redistribution, physical movement execution/interpolation, complete biological state, transformation mechanics, or a production GUI. Those have their own milestones below.

**Current status:** In progress. Several foundational slices exist; do not call the milestone complete yet. The exact Rust test names and their governing decision families are mapped in [the Step 0.1 audit test matrix](STEP-0.1-CROSS-ARTIFACT-AUDIT.md#step-01-requirement-to-test-name-matrix). Latest interim full CI: [run 46739711126](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46739711126), commit `2441a896c8a880d39795961113601b955965c38c` (77 Rust tests, formatting, Clippy and GUI build passed). This is not the final Step 0.1 closing revision.

### 0.1.A Repository and build foundation

- [x] Establish Rust workspace and authoritative simulation crate. **[EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [crates/evosim-core](../crates/evosim-core/) · [Cargo workspace](../Cargo.toml)
- [x] Establish typed TypeScript/React GUI workspace. **[EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [web](../web/) · [package manifest](../web/package.json)
- [x] Establish separate scientific analysis workspace. **[EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [analysis](../analysis/)
- [x] Establish CI for Rust formatting, Clippy, Rust tests and GUI build. **[EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [CI workflow](../.github/workflows/ci.yml)
- [x] Verify the audited foundation changes with passing CI: commit `2b478cb94131c22a27e0886ab451e1c522c8e9d4`, run [46707760854](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46707760854) (53 Rust tests passed; Clippy, formatting and GUI build passed).
- [ ] Add CI coverage for Python analysis checks when the analysis package has executable tests. **[EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [analysis](../analysis/) · [CI workflow](../.github/workflows/ci.yml)

### 0.1.B Canonical identity and quantities

- [x] Establish strongly typed, non-interchangeable entity identifiers. **[EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [identity.rs](../crates/evosim-core/src/identity.rs)
- [x] Audit all persistent identifier domains for blank-value rejection and opaque-value preservation. **[EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [identity.rs](../crates/evosim-core/src/identity.rs)
- [x] Establish canonical SI quantity types and validation for the currently represented quantities. **[EVO-MAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [quantity.rs](../crates/evosim-core/src/quantity.rs)
- [x] Audit dimensional operations, conversions, overflow/underflow and invalid-value handling across every quantity type. **[EVO-MAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [quantity.rs](../crates/evosim-core/src/quantity.rs)
- [ ] Add explicit types for any additional compound quantities before they are admitted into configuration schemas. **[EVO-MAT-001, EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [quantity.rs](../crates/evosim-core/src/quantity.rs) · [Configuration contract](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md)
- [ ] Complete a Step 7.2 quantity-coverage matrix for every field required by the initial-world schema (length, area, volume, mass, amount, molar/mass concentration, temperature, pressure, pH, salinity basis, water availability). Map each to an existing typed quantity or explicit derivation, and identify missing types before schema admission. Keep scheduler time/rates and transport kinetics in their later milestones unless the Step 0.1 schema actually requires them. **[EVO-MAT-001, EVO-ENV-001, EVO-CONFIG-001]** [Canonical units contract](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Quantity implementation](../crates/evosim-core/src/quantity.rs) · [Audit register](STEP-0.1-CROSS-ARTIFACT-AUDIT.md)

### 0.1.C Material identity and local world representation

- [x] Establish versioned material identity and typed inventory-entry foundations. **[EVO-MAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [material.rs](../crates/evosim-core/src/material.rs)
- [x] Establish finite explicit world patch membership and stable axial patch coordinates. **[EVO-WORLD-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)
- [x] Establish finite hexagonal patch adjacency with six edge-sharing neighbors and no wraparound. **[EVO-WORLD-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)
- [x] Correct and test pointy-top hex physical geometry so all six adjacent patch centres are separated by the declared centre spacing. **[EVO-WORLD-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)
- [x] Establish twelve distinct organism headings separated by 30 degrees, independent of the six patch-neighbor directions. **[EVO-MOVE-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)
- [x] Establish signed continuous Cartesian world positions in metres, independently from axial patch coordinates. **[EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)
- [x] Establish explicit non-empty, unique multi-patch organism footprints without assuming a footprint shape.
- [x] Add a direct regression test proving continuous position, heading and explicit footprint can each vary independently without deriving one from another. **[EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · `organism_position_heading_and_explicit_footprint_are_independent` **[EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)
- [x] Establish occupancy registration and collision checks for explicit footprint samples. **[EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)
- [x] Establish revalidation and atomic occupancy replacement for caller-supplied movement path samples. **[EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)
- [x] Bind spatial occupancy to its originating world identity and reject cross-world registration/movement. **[EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)
- [x] Add regression coverage proving failed movement commits preserve every organism state and occupancy index. **[EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)
- [x] Add regression coverage for partial footprint overlap during successful movement. **[EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)
- [x] Add regression coverage proving organism removal clears only that organism's occupancy. **[EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)
- [x] Audit material definition and inventory-entry invariants, including preservation of versioned identity and quantity basis. **[EVO-MAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [material.rs](../crates/evosim-core/src/material.rs)
- [x] Add regression coverage rejecting geometries whose positive inputs underflow derived area, depth-volume or side-length dimensions to zero. **[EVO-WORLD-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)
- [x] Test that failed registration does not bind or mutate occupancy, and that a later invalid movement sample leaves the index unchanged. **[EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)
- [x] Audit occupancy-index consistency across registration, movement, removal and failed operations using adversarial operation-sequence tests. **[EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)
- [x] Define and test the contract for explicit footprint path samples, including temporal ordering and repeated samples, without inventing interpolation. **[EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs)

### 0.1.D Immutable configuration and run identity

- [x] Establish typed configuration parameter values, provenance and status foundations. **[EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs)
- [x] Establish immutable/versioned environment configuration records and compatibility checks for currently represented values. **[EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs)
- [x] Establish run records that pin configuration/model/catalog/schema/profile versions and seed. **[EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs)
- [x] Retain the exact environment configuration and provenance in in-memory simulation state/snapshots, with pin consistency validation. **[EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [lib.rs](../crates/evosim-core/src/lib.rs)
- [x] Represent the initial world as an explicit finite axial-hex patch set, stored in the immutable environment configuration; preserve the 40×40 phrase only as a historical reference until patch-count/radius migration is explicitly approved. No rectangular grid or inferred 1,600-patch count is encoded. **[EVO-WORLD-001, EVO-CONFIG-001]** [Spatial Contract 03 and MVS Step 6.2](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [environment.rs](../crates/evosim-core/src/environment.rs) · [configuration.rs](../crates/evosim-core/src/configuration.rs) · tests: `finite_world_returns_only_present_neighbors_and_never_wraps`, `arbitrary_finite_sets_allow_holes_and_disconnected_components`, `environment_configuration_pins_immutable_versions_and_world`.
- [?] Decide ownership of initial organism placement records (environment/run configuration versus organism-profile instantiation) before adding the field to the executable schema. Preserve the current undecided status; no implementation owner or default is selected. **[EVO-CONFIG-001]** [Initial world–organism integration](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Decision register](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)
- [?] Specification-completion item: recover the missing Step 7.8 — Configuration & Parameters authority or obtain an explicit retirement/re-homing decision. Do not infer its rules from Step 7.3.2. This source gap is consistently recorded and is not a synchronization blocker. **[EVO-CONFIG-001]** [Canonical contract index](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Audit finding AUD-022](STEP-0.1-CROSS-ARTIFACT-AUDIT.md)
- [ ] Represent environmental energy-source definitions and initial local availability/gradients with typed, versioned configuration fields, distinct from material inventories and ATP. **[EVO-CONFIG-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [Configuration implementation record](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Represent per-patch environmental condition status/provenance and only the approved operating-range/consistency rules. **[EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [Configuration implementation record](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md)
- [x] Represent explicit patch-local material inventory entries with material identity, definition version and typed quantity basis; each patch's initial inventory is retained inside the configured World. **[EVO-CONFIG-001, EVO-MAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [material.rs](../crates/evosim-core/src/material.rs) · tests: `patch_inventory_keeps_material_identity_and_quantity_basis`, `duplicate_material_inventory_identity_is_rejected`.
- [ ] Complete the profile-specific initial material/distribution schema, including approved per-patch initialization parameters, provenance and catalog resolution; do not infer numerical quantities or distribution rules. **[EVO-CONFIG-001, EVO-MAT-001, EVO-ENV-001]** [Configuration implementation record](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md) · [Initial quantities contract](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW)
- [x] Preserve explicit unresolved/provisional status and block run initialization when a represented required parameter is unresolved; no default is substituted. **[EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs) · tests: `unresolved_parameters_remain_explicitly_without_values`, `unresolved_required_parameter_blocks_run_initialization`.
- [ ] Apply the status/provenance contract to every field admitted by the final initial-world schema; this remains open until the Step 7.8 authority and complete field list are reconciled. **[EVO-CONFIG-001]** [Configuration implementation record](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md)
- [ ] Complete typed schema coverage for every approved initial-world configuration field, preserving explicit unresolved/missing values. **[EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs) · [Configuration implementation record](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md)
- [x] Reject duplicate parameter identifiers within a configuration parameter set. **[EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs)
- [x] Verify that a parameter vector cannot mix provenance scopes from different profiles. **[EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs)
- [x] Enforce exact canonical unit/value compatibility, non-empty source/rationale/unit provenance, profile-scope consistency and unique parameter IDs for represented fields. **[EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs) · tests: `parameter_value_type_must_match_declared_unit`, `provenance_requires_units_source_rationale_and_profile_scope`, `selected_profile_must_match_every_parameter_provenance_scope`, `parameter_sets_reject_duplicate_parameter_ids`.
- [ ] Complete approved range validation and cross-field physical-consistency checks for every field in the final initial-world schema; do not invent ranges or constraints. **[EVO-CONFIG-001]** [Configuration implementation record](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md)
- [ ] Define configuration/model/catalog/schema version evolution and migration policy, including a compatibility matrix. Current foundation pins exact version IDs and rejects mismatches; it does not provide migration or a version registry. **[EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs) · [lib.rs](../crates/evosim-core/src/lib.rs)

### 0.1.E Foundation audit and closure

- [~] Complete the mandatory board → decision register → roadmap → contract → source → tests → CI consistency audit; resolve every contradiction and untraceable Step 0.1 item before milestone closure. **[ALL STEP 0.1 DECISION IDs](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [Audit register](STEP-0.1-CROSS-ARTIFACT-AUDIT.md) · [Traceability protocol](TRACEABILITY-AND-SYNCHRONIZATION.md) · [Board governance page](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW)
- [ ] Perform adversarial correctness audit of quantity, material, identity, configuration and spatial foundation implementations. **[EVO-SW-001, EVO-MAT-001, EVO-CONFIG-001, EVO-WORLD-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [Rust core](../crates/evosim-core/src/)
- [ ] Verify all public foundation APIs preserve invariants and reject invalid states without partial mutation. **[EVO-SW-001, EVO-CONFIG-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [Rust core](../crates/evosim-core/src/)
- [ ] Verify test coverage maps to approved contracts, including negative tests and boundary cases. **[ALL STEP 0.1 DECISION IDs](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Remove or explicitly justify unused, duplicated, stale or prematurely introduced foundation abstractions. **[ALL STEP 0.1 DECISION IDs](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [Rust core](../crates/evosim-core/src/)
- [ ] Update implementation records and this checklist to reflect audited facts. **[ALL STEP 0.1 DECISION IDs](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [docs](./)
- [ ] Run full CI on the exact final Step 0.1 commit and record the run. **[EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [CI workflow](../.github/workflows/ci.yml)

**Step 0.1 exit criteria:** The foundational types and world/spatial/configuration contracts are coherent, adversarially tested, traceable to approved requirements, and pass CI. The [Complete Cross-Artifact Audit](STEP-0.1-CROSS-ARTIFACT-AUDIT.md) must be closed on the exact final commit with no unresolved contradiction or untraceable Step 0.1 requirement. No scheduler, durable checkpoint system, ledger, transaction engine, biological mechanisms or full GUI is required to close this step.

---

# Step 0.2 — Deterministic simulation infrastructure

**Purpose:** Implement the execution coordinator and reproducibility machinery. This milestone owns time and process coordination, not biological state or transformation definitions.

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Architecture](ARCHITECTURE.md) · [Executable foundation contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)

### 0.2.A Simulation clock and scheduler

- [ ] Define the versioned simulation clock and cycle/phase representation.
- [ ] Implement deterministic phase progression using the approved phase order.
- [ ] Implement process activation, durations, triggers and scheduling contracts without assuming every process runs every cycle.
- [ ] Represent active process instances and their progress explicitly.
- [ ] Define deterministic event ordering and stable tie-breaking.
- [ ] Define concurrency and arbitration only from approved policy; leave unresolved policy explicit.
- [ ] Ensure rendering frequency and wall-clock speed cannot change biological outcomes.

### 0.2.B Request/evaluation/commit coordination

- [ ] Define typed process/action/movement requests and causal identifiers.
- [ ] Provide a consistent immutable snapshot for evaluation.
- [ ] Ensure request generation, evaluation and inspection do not mutate or reserve state.
- [ ] Implement explicit conflict resolution between competing requests.
- [ ] Coordinate state-owner commits atomically across all affected owners.
- [ ] Ensure biological rejection is a normal outcome, not an engine fault.
- [ ] Ensure invariant violations block commit and integrity failures fail closed.
- [ ] Test that rejected or failed operations leave all state unchanged.

### 0.2.C Randomness and reproducibility

- [ ] Define explicit RNG ownership and versioned generator identity.
- [ ] Eliminate ambient/unseeded randomness from simulation behavior.
- [ ] Capture and restore complete internal RNG state.
- [ ] Verify identical inputs, engine/schema versions and seed produce identical state/event sequences.
- [ ] Verify independent runs do not accidentally share mutable RNG state.

### 0.2.D Events and execution provenance

- [ ] Define append-only typed event records with stable IDs and causal references.
- [ ] Record requests, evaluations, rejections, conflicts, commits and lifecycle events as appropriate.
- [ ] Preserve origin process/request/transaction and relevant configuration/version provenance.
- [ ] Ensure event history cannot silently rewrite committed past events.
- [ ] Define event ordering and integrity checks.

### 0.2.E Durable checkpoints and continuation

- [ ] Define a versioned canonical serialization format for the complete committed state.
- [ ] Capture world, patches, materials, organisms, populations and lineage references as their owning systems are implemented.
- [ ] Capture clock, cycle, phase, scheduler queues and active process progress.
- [ ] Capture complete RNG state.
- [ ] Capture event and transaction/ledger positions plus integrity metadata.
- [ ] Capture all configuration/model/schema/catalog versions.
- [ ] Save only at a coherent committed boundary.
- [ ] Finalize checkpoint writes atomically.
- [ ] Validate complete packages and cross-domain references before publishing restored state.
- [ ] Reject corrupt, incomplete or incompatible checkpoints without silently repairing biology.
- [ ] Ensure loading never advances a process or triggers biological activity.
- [ ] Prove restore-and-continue matches uninterrupted execution under identical versions, inputs and RNG state.

**Step 0.2 exit criteria:** Deterministic phase scheduling, conflict coordination, event provenance, complete RNG capture and durable restore-and-continue all pass integration and reproducibility tests.

---

# Step 0.3 — Material transport, ledgers and transaction infrastructure

**Purpose:** Implement auditable accounting and the shared transaction execution substrate. This milestone implements generic execution/accounting mechanics, not prescribed biological equations or preferred pathways.

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md) · [Architecture](ARCHITECTURE.md)

### 0.3.A Material and constituent accounting

- [ ] Define canonical material quantities and constituent-composition contracts.
- [ ] Implement versioned material catalog lookup and reject unresolved or mismatched material ID/version references at inventory admission. [material.rs](../crates/evosim-core/src/material.rs)
- [ ] Represent finite inventories with explicit ownership/location.
- [ ] Define constituent coefficients and tolerances only from approved specification/calibration.
- [ ] Implement append-only material ledger entries for every creation-by-boundary-input, transfer, conversion, loss and removal.
- [ ] Reconcile global and local material balances.
- [ ] Reject negative inventories and unaccounted creation/disappearance.
- [ ] Keep environmental substances distinct from internal R1–R10 functional pools.

### 0.3.B Energy and ATP accounting

- [ ] Represent physical energy quantities separately from ATP quantity.
- [ ] Associate chemical energy with the finite substrate/material inventory that carries it.
- [ ] Represent other environmental energy sources/gradients only when explicitly configured and scientifically approved.
- [ ] Implement ATP changes only through explicit valid transformations.
- [ ] Account for energy yields, costs, dissipation and coupling without duplicate spendable reserves.
- [ ] Test energy balance and reject unaccounted ATP creation or expenditure.

### 0.3.C Environmental transport, physical movement and local access

**Decision status:** Adjacent-patch-only redistribution and its high-level drivers (material-specific transport properties, local gradients/availability, conditions, barriers and capacity/rate) are established. Exact per-material transport laws/equations and numerical calibration remain undecided. Twelve headings and explicit footprints are established; movement rates/costs, interpolation, position-to-footprint mapping and detailed collision/boundary mechanics remain undecided.

- [ ] Implement local patch inventory access and transfer constraints.
- [ ] Build a material/source-by-material transport specification matrix: approved properties and drivers, barrier/condition effects, candidate law family, equation/coefficients, time dependence, calibration evidence and acceptance tests; keep unresolved fields explicit. **[EVO-ENV-001]** [Board: 05 — Environment / Step 2](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Decision Status Register](DECISION-STATUS-REGISTER.md)
- [ ] Implement the approved configurable redistribution contract between adjacent hex patches. **[EVO-ENV-001; HIGH-LEVEL DRIVERS ESTABLISHED, EXACT PER-MATERIAL LAWS/EQUATIONS/CALIBRATION UNDECIDED]** Do not choose a particular law, coefficient or rate without definition-specific approval.
- [ ] Ensure no non-adjacent environmental redistribution bypass. **[ESTABLISHED]**
- [ ] Specify geometric position-to-footprint mapping and its tolerances from an approved spatial rule. [Executable foundation contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Specify movement path interpolation and swept-volume collision semantics from an approved physical model. [Executable foundation contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Specify movement distance, rate, capability variation and costs only when supported by approved scientific decisions. [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Specify barriers, obstructions and detailed world-boundary interaction semantics. [environment.rs](../crates/evosim-core/src/environment.rs) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Implement boundary semantics for closed, open and reservoir cases as approved.
- [ ] Record all boundary exchange and explicit replenishment.
- [ ] Implement environmental energy/material gradients and abiotic dynamics only as approved processes.
- [ ] Ensure local transport conserves matter and records every transfer.
- [ ] Test finite-edge behavior, no wraparound and transport conservation.

### 0.3.D Shared transaction model

**Decision status:** One shared engine, mutable transformation definitions, the Universal Transformation Specification and the Step 7.11.2 kinetic framework are established. The initial D1–D10 catalogue exists, but definition-level completion varies; audit each definition for its executable equation, stoichiometry, coefficients, selected rate-law family, calibrated parameters and acceptance criteria. Exact simultaneous-request arbitration and conflict policies also require reconciliation.

- [ ] Audit D1–D10 definition by definition, linking each board definition to its approved inputs/outputs, equation/stoichiometry, rate-law family, parameters, conditions, ATP consequences and acceptance tests; mark missing decisions explicitly rather than treating the catalogue as uniformly complete. **[EVO-TRANS-001, EVO-EVOL-001]** [Board: 03 — Reactions Foundation; 14.4–14.5 — Transformations & Processes](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Decision Status Register](DECISION-STATUS-REGISTER.md)
- [ ] Define typed transaction definitions separately from execution engine mechanics.
- [ ] Define transaction requests, immutable-snapshot evaluation results and commit records.
- [ ] Represent required inputs, outputs, coproducts, intermediates and losses.
- [ ] Implement the approved Universal Transformation Specification and Step 7.11.2 kinetic framework without hard-coding preferred equations; bind each D1–D10 definition only to its individually approved rule and parameters. **[EVO-TRANS-001; GENERIC CONTRACT ESTABLISHED, PER-DEFINITION COMPLETION VARIES]**
- [ ] Represent ATP coupling and energetic outcomes explicitly.
- [ ] Validate all affected owner states before commit.
- [ ] Commit multi-owner changes atomically or apply no changes.
- [ ] Record complete causal provenance and ledger entries for every committed transaction.
- [ ] Prove conservation and ATP accounting for generic transaction execution.
- [ ] Prove a valid transaction can be neutral or harmful; validity must not imply fitness or benefit.

**Step 0.3 exit criteria:** Generic transfers and transactions preserve matter/energy invariants, commit atomically across owners, reject insufficient resources without side effects, and provide complete causal ledgers.

---

# Step 0.4 — Production GUI and experiment workspace

**Purpose:** Replace preview-only interaction with a typed, production connection to the authoritative Rust engine. The GUI visualizes and controls; it never implements independent biology.

**Primary locations:** [GUI](../web/) · [GUI simulation boundary](../web/src/simulation/) · [Rust core](../crates/evosim-core/) · [Architecture](ARCHITECTURE.md)

### 0.4.A Engine bridge and typed client

- [ ] Define and version the production Rust/WASM or equivalent engine bridge.
- [ ] Generate or maintain typed request/response contracts shared with the GUI.
- [ ] Ensure all commands pass through engine validation.
- [ ] Ensure GUI state cannot mutate authoritative biological state directly.
- [ ] Keep preview adapter clearly labelled and separate from production mode.
- [ ] Add contract tests between engine and GUI.

### 0.4.B Environment and run authoring

- [ ] Build environment creation, editing, validation, save, duplicate and load workflows.
- [ ] Expose only approved configurable environmental fields and parameter status/provenance.
- [ ] Clearly distinguish unresolved values from zero, null and default values.
- [ ] Build run setup for environment, seed, engine/schema/catalog version and supported options.
- [ ] Display the exact initial configuration before a run begins.
- [ ] Support reproducible experiment naming and metadata.

### 0.4.C Live simulation control

- [ ] Implement start, pause, resume, step and stop controls.
- [ ] Expose supported speed/rendering controls without affecting simulation outcomes.
- [ ] Apply interventions only through explicit engine-supported commands.
- [ ] Record every intervention in causal event history.
- [ ] Surface invalid commands and engine errors without silently rewriting user input.

### 0.4.D Inspection and visualization

- [ ] Visualize finite hex world geometry and patch-local state.
- [ ] Inspect environmental materials, conditions, gradients and transfers.
- [ ] Visualize organism Cartesian positions, headings and explicit footprints.
- [ ] Inspect organism structures, R1–R10 pools, ATP and opaque information state.
- [ ] Inspect active processes, transformation definitions and transaction history.
- [ ] Inspect material/energy ledgers and event history.
- [ ] Visualize population, lineage, inheritance and mutation history.
- [ ] Ensure every displayed value is derived from engine snapshots/events.
- [ ] Ensure rendering/inspection frequency cannot advance or alter simulation state.

### 0.4.E Experiment management and usability

- [ ] Save and load versioned run checkpoints through the engine.
- [ ] Compare runs and configurations without mutating source runs.
- [ ] Reproduce a run from its recorded configuration and seed.
- [ ] Add accessibility, responsive layout and error-state tests.
- [ ] Add end-to-end tests for create/configure/save/load/run/inspect workflows.

**Step 0.4 exit criteria:** A user can author an approved environment, configure and run the authoritative engine, inspect all required state and causal history, and reproduce an experiment without GUI-side simulation logic.

---

# Step 1 — Biological model implementation

**Purpose:** Implement the approved biological system on top of the completed foundations and infrastructure. The five biological foundations are integrated and genome-governed; they are not five isolated mini-simulators.

**Gate:** Do not begin full biological transformation mechanics until Steps 0.1–0.3 provide the necessary contracts and accounting guarantees. GUI work may proceed in parallel only against stable typed contracts.

## Step 1.1 — Organism identity, compartments and structures

**Decision status:** The reference MVS membrane/support profile is established for that profile only. A single organizational boundary is provisional; multilayer structures remain permitted in the general model. Detailed permeability and membrane-transport mechanisms are undecided.

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md) · [Architecture](ARCHITECTURE.md)

- [ ] Define initial organism placement records using explicit Cartesian position, twelve-way heading and footprint, without inferring organism shape or position-to-footprint mapping. **[REPRESENTATION ESTABLISHED; CONFIGURATION OWNERSHIP UNDECIDED]** [environment.rs](../crates/evosim-core/src/environment.rs) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Define organism-owned state and stable identity lifecycle.
- [ ] Implement the approved initial organism profile without turning profile constraints into universal engine limits.
- [ ] Implement one internal aqueous compartment for the initial profile.
- [ ] Implement the reference MVS selective membrane and external support layer as specified. **[ESTABLISHED FOR REFERENCE PROFILE; ONE-BOUNDARY SOFTWARE ABSTRACTION PROVISIONAL]**
- [ ] Keep the general Structures foundation capable of approved ordered/multilayer structures; do not hard-code a universal one-layer limit.
- [ ] Represent structural materials, construction, maintenance, damage and failure through explicit accounted processes.
- [ ] Enforce inside/outside transfer through approved boundary mechanisms.
- [ ] Test structural integrity, boundary selectivity, construction cost, maintenance cost and failure.

## Step 1.2 — Five integrated biological foundations

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md)

- [ ] Implement Materials foundation and typed internal R1–R10 pools.
- [ ] Preserve distinction between external compounds/materials and internal functional resources.
- [ ] Implement Reactions foundation as mutable data interpreted by the shared engine.
- [ ] Implement Structures foundation and organism architecture.
- [ ] Implement Energy foundation with ATP as the single abstract intracellular currency.
- [ ] Implement the Information foundation as finite heritable information associated with its R10 carrier. **[INITIAL MVS FUNCTIONAL/OPAQUE ABSTRACTION ESTABLISHED; FUTURE-PROFILE RESOLUTION UNDECIDED; MUTATION/EXPRESSION MECHANICS UNDECIDED]**
- [ ] Connect the five foundations through shared transactions and causal state ownership.
- [ ] Verify that no foundation bypasses material/energy accounting or transaction validation.

## Step 1.3 — Shared transformation engine and approved catalogue

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md) · [Executable foundation contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)

- [ ] Implement the single shared Transformation Engine over the generic transaction infrastructure.
- [ ] Implement the seven approved functional transformation categories as classifications, not separate engines.
- [ ] Represent the initial D1–D10 definitions as versioned mutable data.
- [ ] Implement required inputs, outputs, coproducts, intermediates, losses and material constituents.
- [ ] Implement condition, catalyst, machinery, capacity and rate constraints.
- [ ] Implement ATP coupling, yield, expenditure and dissipation.
- [ ] Ensure definitions can evolve to accept different inputs and produce different outputs without breaking generic execution.
- [ ] Ensure no preferred substrate, product, pathway, equation or complexity level is built into the engine.
- [ ] Test all D1–D10 against their approved definition-specific acceptance criteria.
- [ ] Test invalid-input, insufficient-resource, insufficient-ATP, catalyst, condition and capacity rejection.
- [ ] Test valid but neutral and valid but harmful mutations; do not equate validity with benefit.

## Step 1.4 — Information, inheritance and expression

**Decision status:** Finite heritable information and its causal role are established. The functional/opaque representation is established for the initial MVS; resolution beyond that profile is undecided. Mutation operators, copying fidelity and expression/interpretation algorithms remain undecided.

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md)

- [ ] Implement finite heritable information-bearing state with explicit R10 material-carrier accounting. **[INITIAL MVS FUNCTIONAL/OPAQUE ABSTRACTION ESTABLISHED; FUTURE-PROFILE RESOLUTION UNDECIDED]**
- [ ] Implement copying/replication of information through valid resource-consuming processes.
- [ ] Implement heritable variation through an extensible information representation. **[UNDECIDED]** Specify mutation operators, encoding, copying fidelity and expression semantics before implementation; do not require sequence-level simulation as an initial prerequisite.
- [ ] Implement causal expression from inherited information into foundation/transaction definitions and capabilities.
- [ ] Preserve versioning and integrity of information state.
- [ ] Test inheritance fidelity, variation, copying costs, causal expression and persistence.

## Step 1.5 — Regulation, maintenance and viability

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md)

- [ ] Implement regulation and environmental response through available information, structures and transformations.
- [ ] Implement maintenance, repair, turnover and damage processes with finite resource/ATP costs.
- [ ] Implement viability-relevant state and approved observation rules.
- [ ] Keep viability distinct from growth and reproduction.
- [ ] Allow resource limitation and environmental perturbation to cause dysfunction or failure.
- [ ] Avoid a scripted survival guarantee or hidden viability bonus.
- [ ] Test starvation, damage, repair, perturbation, homeostasis limits and failure conditions.

## Step 1.6 — Growth, replication, reproduction and division

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md)

- [ ] Implement the approved minimum viable starting-system acceptance profile.
- [ ] Implement growth as a distinct, optional process rather than a prerequisite for viability.
- [ ] Implement reproduction as distinct from viability and growth.
- [ ] Implement information copying, material acquisition and ATP requirements for division.
- [ ] Implement daughter-state construction and identity creation only at the approved establishment point.
- [ ] Implement inheritance and lineage links.
- [ ] Preserve approved post-death behavior for remains, material pools, ATP and occupancy.
- [ ] Test resource-limited growth, successful/failed reproduction, daughter accounting and viability/reproduction independence.

## Step 1.7 — Mutation, selection and evolution

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md)

- [ ] Implement heritable mutation of approved information and transformation definitions.
- [ ] Ensure mutation uses explicit, reproducible randomness and records provenance.
- [ ] Allow variants to be neutral, harmful or beneficial according to modeled consequences.
- [ ] Implement differential persistence/reproduction through actual modeled outcomes.
- [ ] Preserve population, ancestry and lineage histories.
- [ ] Ensure selection is not driven by hard-coded fitness scores, complexity rewards or preferred pathways.
- [ ] Test neutral/beneficial/deleterious variants and repeatability under fixed seeds.
- [ ] Audit for hidden evolutionary oracles and unintended preference in engine defaults.

**Step 1 exit criteria:** The initial approved minimum viable system operates through explicit accounted processes, can maintain viability under its defined conditions, and can reproduce with causal inheritance. The engine permits variation without scripting improvement. Passing software tests is not, by itself, evidence of biological validity.

---

# Step 2 — Integrated minimum viable simulation and scientific validation

**Purpose:** Demonstrate the complete initial scenario and establish independent evidence that the implementation behaves as specified.

**Primary locations:** [Analysis workspace](../analysis/) · [Rust core](../crates/evosim-core/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md)

### 2.A End-to-end acceptance

- [ ] Build the finite initial freshwater environment from the approved profile and calibrated values.
- [ ] Initialize the approved single-cell heterotrophic prokaryote profile.
- [ ] Demonstrate all required initial MVS acceptance conditions.
- [ ] Demonstrate baseline viability without requiring growth or reproduction.
- [ ] Demonstrate reproduction as a separate conditional process.
- [ ] Demonstrate resource/ATP limitation and valid failure outcomes.
- [ ] Demonstrate all ten D1–D10 definitions against their acceptance tests.
- [ ] Demonstrate environmental transport, organism movement and local patch access.
- [ ] Demonstrate checkpoint/restore continuation identical to uninterrupted execution.
- [ ] Demonstrate GUI inspection of world, organisms, processes, ledgers, events and lineage.

### 2.B Independent scientific verification

- [ ] Recompute material and energy balances independently from event/ledger outputs.
- [ ] Compare model assumptions and outcomes against relevant biological evidence.
- [ ] Run sensitivity analysis for calibrated parameters and unresolved uncertainties.
- [ ] Verify that model behavior is not an artifact of numerical defaults or hidden preferences.
- [ ] Record falsification tests and known limitations.
- [ ] Separate established biological evidence, explicit model assumptions and implementation choices in reports.
- [ ] Ensure analysis outputs cannot mutate simulation state or become hidden selection objectives.

### 2.C Reproducibility and release readiness

- [ ] Produce versioned experiment records with engine, schema, catalog, configuration and seed metadata.
- [ ] Verify repeatability across clean environments and supported platforms.
- [ ] Document installation, experiment authoring, execution, inspection and recovery.
- [ ] Document known limitations and unsupported scientific claims.
- [ ] Complete regression, integration, acceptance and scientific validation suites.
- [ ] Approve a tagged release only after the acceptance evidence is reviewed.

**Step 2 exit criteria:** The approved initial scenario completes its defined acceptance tests, independent accounting and scientific validation are available, and experiments can be reproduced from recorded inputs and versions.

---

## Ongoing project-wide controls

These apply to every milestone and remain active after earlier steps close.

- [ ] Every new scientific behavior links to an approved board decision and an implementation contract.
- [ ] Every state mutation has an explicit owner, cause and transaction/event record.
- [ ] Every material/energy change is accounted for; no implicit replenishment or free work.
- [ ] Every random choice is seeded, owned and reproducible.
- [ ] Every failed/rejected operation has defined no-partial-effect behavior.
- [ ] GUI and analysis remain non-authoritative.
- [ ] No hidden fitness, complexity, novelty, pathway or preferred-outcome objective is introduced.
- [ ] Unknown scientific values remain explicitly unresolved until approved.
- [ ] Completed checklist items are reopened if later changes invalidate their evidence.
- [ ] Update this checklist in the same coherent implementation change that completes the work.

## Current project position

The active implementation branch is `implementation/step-0-foundation`. The latest interim full CI run is [run 46739711126](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46739711126) on source commit `2441a896c8a880d39795961113601b955965c38c`; formatting, Clippy with warnings denied, all 77 Rust tests, and GUI build passed. Subsequent commits have continued documentation/audit reconciliation; the final Step 0.1 close requires another full CI run on the exact closing commit.

Focused audits have verified canonical quantity primitives (including typed area), typed identifier domains, material definition/inventory-entry identity and quantity basis, finite hex geometry, and supplied-footprint occupancy/path-sample invariants. Configuration tests cover represented-field unit compatibility, provenance/profile scope, unique parameter IDs, explicit unresolved values, required-unresolved blocking and exact run-version pin mismatch rejection. The full adversarial public-API audit remains open. The full approved initial-world schema is also incomplete: environmental energy-source fields, per-patch condition provenance/ranges, profile-specific initial material/distribution parameters and catalog resolution, full-schema status coverage, and range/cross-field physical consistency remain open. Initial organism-placement ownership remains undecided; the detailed Step 7.8 configuration contract is missing; quantity-to-schema coverage remains open. Do not supply unapproved numerical defaults or physical rules to fill these gaps.

Physical movement execution/interpolation, environmental redistribution, material catalog lookup, scheduler/runtime state, persistence, ledgers and transactions have been kept in their later milestones rather than being used to expand Step 0.1.

**Current milestone:** Step 0.1 — Executable software foundation.  
**Immediate next task:** Resolve the missing Step 7.8 authority and initial organism-placement ownership, complete the Step 7.2 quantity-to-schema matrix and remaining initial-world fields, then finish the adversarial public-API and cross-artifact audits. The exact final CI run must follow those corrections. Do not start scheduler, persistence, ledger or biological-mechanics work under Step 0.1.
