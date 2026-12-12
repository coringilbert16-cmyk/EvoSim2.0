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
| Executable foundation contract | [Step 0.1 contract design](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md) · [Environmental model and generation specification](STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md) |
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

- [x] Establish the developmental board as the scientific decision authority. **[EVO-ARCH-001]** [Governing source: Board](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW?d=v-28739.-19869.8229.16130.page) **[Governing decisions: EVO-ARCH-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Establish ten canonical internal functional resource types R1–R10 and distinguish them from environmental substances. **[EVO-MAT-001]** [Governing source: Board: 02 — Shared Material System](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Master charter](EVOSIM-2.0-MASTER-CHARTER.md) **[Governing decisions: EVO-MAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Establish ATP as the single abstract intracellular spendable energy currency, distinct from material inventories and energy measured in physical units. **[EVO-ENER-001]** [Governing source: Board: 00 — Overview & Integrated Model](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md) **[Governing decisions: EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Establish five integrated biological foundations: Materials, Reactions, Structures, Energy and Information. **[EVO-ARCH-001]** [Governing source: Board: 01 — Project Charter & Core Principles](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md) **[Governing decisions: EVO-ARCH-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Establish seven transformation categories as classifications executed by one shared transformation engine, not seven independent engines. **[EVO-TRANS-001]** [Governing source: Board: 03 — Reactions Foundation](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md) **[Governing decisions: EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Establish that transformation definitions/equations are mutable through evolution and that validity does not imply benefit. **[EVO-EVOL-001]** [Governing source: Board: 03 — Reactions Foundation](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Master charter](EVOSIM-2.0-MASTER-CHARTER.md) **[Governing decisions: EVO-EVOL-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Establish finite heritable information as a model concept. **[EVO-INFO-001; initial-MVS functional/opaque abstraction ESTABLISHED; future-profile resolution UNDECIDED]** Do not require decoded DNA/RNA sequence simulation for the initial MVS; any higher-resolution future profile needs separate approval. [Governing source: Board: 04 — Structures & Information](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Master charter](EVOSIM-2.0-MASTER-CHARTER.md) **[Governing decisions: EVO-INFO-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Establish the initial minimum-viable-system profile separately from universal engine constraints. [Governing contract: Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md) **[Governing decisions: EVO-ARCH-001, EVO-STRUCT-001, EVO-INFO-001, EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Reconcile energy-source accounting so chemical energy is not duplicated as an independently spendable environmental reserve. [Governing contract: Reconciliation record](STEP-0.1-RECONCILIATION-RECORD.md) **[Governing decisions: EVO-ENER-001, EVO-MAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Reconcile the architecture ownership model: Environment and Organism own state; Transformation Engine evaluates; Simulation Engine coordinates. [Governing contract: Architecture](ARCHITECTURE.md) **[Governing decisions: EVO-ARCH-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Reconcile scheduler phase order, snapshot evaluation, explicit conflict resolution and atomic commit requirements. [Governing contract: Executable foundation contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md) **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Record the approved twelve-heading / hex-grid spatial change on the authoritative board and verify its primary contract. **[EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001]** [Governing source: Board: 05 — Environment](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Reconciliation record](STEP-0.1-RECONCILIATION-RECORD.md). The approved amendment is the current spatial authority. **[Governing decisions: EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Mark retained square/rectangular and eight-neighbor cards on the Environment and MVS pages as partially SUPERSEDED for geometry only, preserving compatible historical content and linking to the approved hex amendment. **[EVO-WORLD-001]** [Governing source: Board: 05 — Environment](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Traceability protocol](TRACEABILITY-AND-SYNCHRONIZATION.md) **[Governing decisions: EVO-WORLD-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Keep unresolved scientific calibrations explicitly listed with their source decision, owner (or explicitly undecided owner) and affected milestone; never silently turn unknowns into defaults. **[EVO-CONFIG-001, EVO-ENV-001, EVO-TRANS-001, EVO-EVOL-001]** [Decision register: Decision register](DECISION-STATUS-REGISTER.md) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md) · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [~] Complete the lake-like freshwater reference evidence base without collapsing waterbody classes or inventing a universal average. Partial AWQDFGL pH/physical extraction is documented; PHALK, SWatCh v2 and EPA NLA 2022 source structure and limitations are verified. NLA raw sample extraction, PHALK site-summary extraction/license resolution, SWatCh chunked extraction, lineage deduplication and constituent-level joint analysis remain outstanding; no numerical profile is approved. [Research register](REFERENCE-FRESHWATER-DATASET-RESEARCH.md) · [Coverage assessment](research/LAKE-REFERENCE-DATA-COVERAGE-ASSESSMENT.md) · [Raw extraction log](research/LAKE-RAW-DATA-EXTRACTION-LOG.md) **[Governing decisions: EVO-ENV-001, EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**

- [x] Establish and apply the project-wide board → decision register → roadmap → implementation-contract → source/test-reference protocol; complete the live board status/content pass and cross-artifact read-back. Verified 2026-12-01 under AUD-006: 20 pages, 318 shapes, 260 geo cards, 163 status-bearing cards, 36 decision-bearing cards and 37 live register-crosswalk references. **[EVO-ARCH-001, EVO-SW-001]** [Governing contract: Traceability protocol](TRACEABILITY-AND-SYNCHRONIZATION.md) · [Decision Status Register](DECISION-STATUS-REGISTER.md) · [Synchronization audit](STEP-0.1-CROSS-ARTIFACT-AUDIT.md)
- [x] Create a dedicated board governance/navigation page explaining the board → register → checklist → code → tests/CI chain. [Governing source: Board: 00 — Governance & Traceability](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Traceability protocol](TRACEABILITY-AND-SYNCHRONIZATION.md) **[Governing decisions: EVO-ARCH-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Assign stable decision IDs and cross-reference them to exact board cards, repository contracts, implementation modules and verification homes. [Decision Status Register](DECISION-STATUS-REGISTER.md) · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [x] Add decision-ID references to the current Rust foundation modules and a mandatory pull-request traceability template. [Implementation location: Rust core](../crates/evosim-core/src/) · [PR template](../.github/PULL_REQUEST_TEMPLATE.md) **[Governing decisions: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)


### 0.B Architecture and verification strategy

- [x] Map major systems to responsibilities, governing requirements, inputs/outputs, invariants and correctness tests. [Governing contract: Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md) **[Governing decisions: EVO-ARCH-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Define Rust as the sole authority for simulation state and behavior. [Governing contract: Architecture](ARCHITECTURE.md) **[Governing decisions: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Define GUI and analysis as non-authoritative clients/observers. [Governing contract: Architecture](ARCHITECTURE.md) **[Governing decisions: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Define change-control expectations when an approved board decision changes. [Governing contract: Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md) **[Governing decisions: EVO-ARCH-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Reconcile current implementation-contract wording/status and governing-source links against the live board; unsupported assumptions remain PROVISIONAL or UNDECIDED rather than silently promoted. Verified 2026-12-01 under AUD-006/AUD-041. **[EVO-ARCH-001, EVO-SW-001]** [Governing contract: Traceability protocol](TRACEABILITY-AND-SYNCHRONIZATION.md) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md) **[Governing decisions: EVO-ARCH-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Verify explicit traceability from each currently implemented foundation behavior to its governing requirement and test reference; this is a reference-alignment check, not a scientific/code-correctness certification. Verified 2026-12-01 against Rust module headers and the Step 0.1 requirement-to-test matrix. **[EVO-ARCH-001, EVO-SW-001]** [Governing contract: Traceability protocol](TRACEABILITY-AND-SYNCHRONIZATION.md) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md) **[Governing decisions: EVO-ARCH-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**

**Exit criteria:** The approved model, system ownership, major interfaces, invariants and verification obligations are traceable. Unresolved numerical or mechanistic decisions are explicitly recorded and are not guessed. This step can remain under controlled revision without reopening completed implementation milestones.

---

# Step 0.1 — Executable software foundation

**Purpose:** Build the smallest reliable, tested software foundation on which later systems can be implemented. This is deliberately limited to repository/toolchain foundations, canonical types/identity, world representation, initial spatial state representation, and immutable configuration/run identity contracts.

**Not included:** Full deterministic scheduling, durable checkpoint/recovery, material ledgers, transaction execution, environmental redistribution, physical movement execution/interpolation, complete biological state, transformation mechanics, or a production GUI. Those have their own milestones below.

**Current status:** In progress. Several foundational slices exist; do not call the milestone complete yet. The exact Rust test names and their governing decision families are mapped in [the Step 0.1 audit test matrix](STEP-0.1-CROSS-ARTIFACT-AUDIT.md#step-01-requirement-to-test-name-matrix). Latest full CI on the current code commit `f3e89700b5cda004d7964decff86bed178280dca` passed: [run 46780649870](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46780649870), including formatting, Clippy, all 100 Rust tests and GUI build. This is interim verification, not the final Step 0.1 closing revision.

### 0.1.A Repository and build foundation

- [x] Establish Rust workspace and authoritative simulation crate. **[Decision register: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [crates/evosim-core](../crates/evosim-core/) · [Cargo workspace](../Cargo.toml) · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [x] Establish typed TypeScript/React GUI workspace. **[Decision register: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [web](../web/) · [package manifest](../web/package.json) · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [x] Establish separate scientific analysis workspace. **[Decision register: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [analysis](../analysis/) · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [x] Establish CI for Rust formatting, Clippy, Rust tests and GUI build. **[Decision register: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [CI workflow](../.github/workflows/ci.yml) · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [x] Verify the audited foundation changes with passing CI: commit `2b478cb94131c22a27e0886ab451e1c522c8e9d4`, run [Verification evidence: 46707760854](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46707760854) (53 Rust tests passed; Clippy, formatting and GUI build passed). **[Governing decisions: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Add CI coverage for Python analysis checks when the analysis package has executable tests. **[Decision register: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [analysis](../analysis/) · [CI workflow](../.github/workflows/ci.yml) · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)

### 0.1.B Canonical identity and quantities

- [x] Establish strongly typed, non-interchangeable entity identifiers. **[Decision register: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [identity.rs](../crates/evosim-core/src/identity.rs) · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [x] Audit all persistent identifier domains for blank-value rejection and opaque-value preservation. **[Decision register: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [identity.rs](../crates/evosim-core/src/identity.rs) · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [x] Establish canonical SI quantity types and validation for the currently represented quantities. **[Decision register: EVO-MAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [quantity.rs](../crates/evosim-core/src/quantity.rs) · [Governing contract](STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md)
- [x] Audit dimensional operations, conversions, overflow/underflow and invalid-value handling across every quantity type. **[Decision register: EVO-MAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [quantity.rs](../crates/evosim-core/src/quantity.rs) · [Governing contract](STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md)
- [ ] Add explicit types for any additional compound quantities before they are admitted into configuration schemas. **[Decision register: EVO-MAT-001, EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [quantity.rs](../crates/evosim-core/src/quantity.rs) · [Configuration contract](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md) · [Governing contract](STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md)
- [x] Represent version-pinned material density metadata with explicit pure-substance/particulate-bulk/effective-aggregate/mixture-or-solution basis, phase, reference temperature/pressure, source and uncertainty/range. The property is integrated into the version-pinned `MaterialCatalog`; this does not supply composition status/provenance, profile admission, or a mass-to-volume conversion rule. **[EVO-MAT-001, EVO-CONFIG-001, EVO-ENV-001]** [material.rs](../crates/evosim-core/src/material.rs) · tests: `density_property_retains_material_version_basis_phase_conditions_and_source`, `density_basis_categories_remain_distinct`, `density_property_requires_nonzero_version_and_nonempty_source`, `density_uncertainty_must_contain_the_stated_density_or_explain_absence` · [Governing source: Step 7.11.1A and 7.11B.2E](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW)
- [x] Add a positive finite `MassDensityKgPerCubicMetre` primitive, distinct from mass concentration despite shared kg/m³ dimensions. Its identity, phase, basis, reference conditions, source and uncertainty are carried by the version-pinned `MaterialDensityProperty` in `MaterialCatalog`; profile admission and mass-to-volume conversion remain open. **[EVO-MAT-001, EVO-CONFIG-001, EVO-ENV-001]** [quantity.rs](../crates/evosim-core/src/quantity.rs) · test: `material_density_is_positive_finite_and_distinctly_typed` · [Material-property requirements](STEP-0.1-CROSS-ARTIFACT-AUDIT.md#step-72-quantity-to-schema-matrix--initial-world-profile)
- [x] Complete the Step 7.2 initial-MVS quantity-to-schema matrix: map every currently approved initial-world field domain to its canonical quantity/basis or explicit derivation, identify implemented primitives and conditional missing types, and separate Step 0.1 fields from later scheduler/transport dimensions. Remaining unresolved schema choices are explicitly retained rather than treated as matrix omissions. **[EVO-MAT-001, EVO-ENV-001, EVO-ENER-001, EVO-WORLD-001, EVO-CONFIG-001]** [Governing source: Canonical units contract](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Recovered configuration contract](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md) · [Completed matrix and audit](STEP-0.1-CROSS-ARTIFACT-AUDIT.md#step-72-quantity-to-schema-matrix--initial-world-profile) · [Quantity implementation](../crates/evosim-core/src/quantity.rs) · [Decision register](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)

### 0.1.C Material identity and local world representation

- [x] Establish versioned material identity and typed inventory-entry foundations. **[Decision register: EVO-MAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [material.rs](../crates/evosim-core/src/material.rs) · [Governing contract](STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md)
- [x] Establish finite explicit world patch membership and stable axial patch coordinates. **[Decision register: EVO-WORLD-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Establish finite hexagonal patch adjacency with six edge-sharing neighbors and no wraparound. **[Decision register: EVO-WORLD-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Correct and test pointy-top hex physical geometry so all six adjacent patch centres are separated by the declared centre spacing. **[Decision register: EVO-WORLD-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Establish twelve distinct organism headings separated by 30 degrees, independent of the six patch-neighbor directions. **[Decision register: EVO-MOVE-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Establish signed continuous Cartesian world positions in metres, independently from axial patch coordinates. **[Decision register: EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Establish explicit non-empty, unique multi-patch organism footprints without assuming a footprint shape. **[Governing decisions: EVO-MAT-001, EVO-WORLD-001, EVO-SPAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Add a direct regression test proving continuous position, heading and explicit footprint can each vary independently without deriving one from another. **[Decision register: EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · `organism_position_heading_and_explicit_footprint_are_independent` **[EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Establish occupancy registration and multi-organism footprint indexing for explicit 2D footprint samples; overlap is permitted. **[Decision register: EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Establish revalidation and atomic occupancy replacement for caller-supplied movement path samples. **[Decision register: EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Bind spatial occupancy to its originating world identity and reject cross-world registration/movement. **[Decision register: EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Add regression coverage proving failed movement commits preserve every organism state and occupancy index. **[Decision register: EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Add regression coverage for partial footprint overlap during successful movement. **[Decision register: EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Add regression coverage proving organism removal clears only that organism's occupancy. **[Decision register: EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Audit material definition and inventory-entry invariants, including preservation of versioned identity and quantity basis. **[Decision register: EVO-MAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [material.rs](../crates/evosim-core/src/material.rs) · [Governing contract](STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md)
- [x] Add regression coverage rejecting geometries whose positive inputs underflow derived area, depth-volume or side-length dimensions to zero. **[Decision register: EVO-WORLD-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Test that failed registration does not bind or mutate occupancy, and that a later invalid movement sample leaves the index unchanged. **[Decision register: EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Audit occupancy-index consistency across registration, movement, removal and failed operations using adversarial operation-sequence tests. **[Decision register: EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Define and test the contract for explicit footprint path samples, including temporal ordering and repeated samples, without inventing interpolation. **[Decision register: EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)

### 0.1.D Immutable configuration and run identity

- [x] Establish typed configuration parameter values, provenance and status foundations. **[Decision register: EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs) · [Governing contract](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md)
- [x] Establish immutable/versioned environment configuration records and compatibility checks for currently represented values. **[Decision register: EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Establish run records that pin configuration/model/catalog/schema/profile versions and seed. **[Decision register: EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs) · [Governing contract](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md)
- [x] Retain the exact environment configuration and provenance in in-memory simulation state/snapshots, with pin consistency validation. **[Decision register: EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [lib.rs](../crates/evosim-core/src/lib.rs) · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [x] Represent the initial world as an explicit finite axial-hex patch set, stored in the immutable environment configuration; preserve the 40×40 phrase only as a historical reference until patch-count/radius migration is explicitly approved. No rectangular grid or inferred 1,600-patch count is encoded. **[EVO-WORLD-001, EVO-CONFIG-001]** [Governing source: Spatial Contract 03 and MVS Step 6.2](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [environment.rs](../crates/evosim-core/src/environment.rs) · [configuration.rs](../crates/evosim-core/src/configuration.rs) · tests: `finite_world_returns_only_present_neighbors_and_never_wraps`, `arbitrary_finite_sets_allow_holes_and_disconnected_components`, `environment_configuration_pins_immutable_versions_and_world`. **[Governing decisions: EVO-CONFIG-001, EVO-WORLD-001, EVO-ENV-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Establish initial organism-placement record ownership: immutable run configuration owns initial placement inputs (world location, initial position, heading and explicit footprint); organism initialization consumes the record; live state belongs to the organism and Environment maintains a non-exclusive 2D footprint index (overlap permitted). **[EVO-CONFIG-001, EVO-SPAT-001]** [Governing source: Initial world–organism integration](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Decision register](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)
- [x] Reconstruct and re-home Step 7.8 from surviving approved sources, with general configuration requirements separated from the initial-MVS profile overlay; preserve the unrecovered-original boundary and all unresolved items. **[EVO-CONFIG-001]** [Board: 14.6–14.8 · `shape:step-7-8-configuration-and-parameters`](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Governing contract](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md) · [Recovery record](STEP-7.8-RECOVERY-RECORD.md) · [Audit finding AUD-022](STEP-0.1-CROSS-ARTIFACT-AUDIT.md) **[Governing decisions: EVO-CONFIG-001, EVO-WORLD-001, EVO-ENV-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [~] Complete the remaining Step 7.8 field-level schema and profile coverage. Initial placement ownership, salinity meaning and physical-water-only availability semantics are ESTABLISHED; exact salinity metric/derivation, energy-source schema, per-patch condition/profile requiredness, material inventory/composition provenance and recipe parameters remain incomplete or UNDECIDED. Per-patch condition and phase-volume status/provenance for currently represented fields, plus exact initial-world material-catalog reference validation, are implemented; these slices do not complete profile coverage. **[EVO-CONFIG-001, EVO-ENV-001, EVO-MAT-001, EVO-ENER-001]** [Environmental model and generation specification](STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md) · [Step 7.8 contract](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md) · [Configuration implementation record](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md) **[Governing decisions: EVO-CONFIG-001, EVO-WORLD-001, EVO-ENV-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Consolidate the environmental model and initial-world generation contract, preserving established requirements and explicitly listing unresolved profile values, derivations, recipe algorithms and runtime dynamics. Consolidated draft and document-level cross-artifact reconciliation completed 2026-12-02; unresolved items remain explicitly open. The separate developmental-board read-back remains open as AUD-042 and does not imply specification or Step 0.1 completion. **[EVO-ENV-001, EVO-WORLD-001, EVO-MAT-001, EVO-ENER-001, EVO-CONFIG-001]** [Environmental model and generation specification](STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md) · [Decision Status Register](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk) · [Cross-artifact audit](STEP-0.1-CROSS-ARTIFACT-AUDIT.md)
- [ ] Represent environmental energy-source definitions and initial local availability/gradients with typed, versioned configuration fields, distinct from material inventories and ATP. **[Decision register: EVO-CONFIG-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [Configuration implementation record](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md) · [Governing contract](STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md)
- [x] Represent status/provenance for each currently represented per-patch temperature, pH and pressure field without duplicating its value: exact patch/field coverage, unit and profile-scope checks, status/value-presence consistency, and required-unresolved run gating. This does not add numeric ranges or imply those rules are scientifically approved. **[Decision register: EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs) · tests: `run_configuration_requires_status_and_provenance_for_each_patch_condition`, `patch_condition_metadata_rejects_duplicate_patch_field_records`, `patch_condition_metadata_must_match_configuration_profile`, `optional_unresolved_patch_condition_is_allowed_when_value_is_absent`, `required_unresolved_patch_condition_blocks_run_configuration`, `patch_condition_status_must_match_value_presence`, `patch_condition_metadata_rejects_wrong_units` · [Governing contract](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md)
- [x] Represent patch/field-keyed status and provenance for all five optional phase-volume categories (aqueous, mineral-solid, organic-particle, other occupied, unoccupied/non-liquid), preserving absent ledger versus explicit zero and optional unoccupied-space absence. Validate exact patch/field coverage, m³ unit, profile scope, status/value consistency and required-unresolved run gating; requiredness remains explicitly supplied by the selected profile and is not inferred. **[EVO-CONFIG-001, EVO-ENV-001]** [configuration.rs](../crates/evosim-core/src/configuration.rs) · tests: `absent_phase_volume_ledger_is_distinct_from_explicit_zero_ledger`, `explicit_zero_unoccupied_volume_is_not_treated_as_absent`, `required_unresolved_phase_volume_blocks_run_configuration`, `phase_volume_metadata_rejects_missing_and_duplicate_patch_fields`, `phase_volume_metadata_rejects_wrong_unit_and_profile_scope`, `phase_volume_status_must_match_value_presence`. **[Governing contract](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md)
- [ ] Add per-patch environmental operating-range and cross-field physical-consistency validation only where an approved source supplies the rules; unknown ranges remain unresolved. **[Decision register: EVO-CONFIG-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [Configuration implementation record](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md) · [Governing contract](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md)
- [x] Implement an immutable version-pinned `MaterialCatalog`: resolve exact material ID/version pairs, reject duplicate definition versions, require density properties to reference an exact catalog definition, and validate the environment configuration's pinned catalog version and every patch-local inventory reference. No latest-version fallback is permitted. **[EVO-MAT-001, EVO-CONFIG-001]** [material.rs](../crates/evosim-core/src/material.rs) · [configuration.rs](../crates/evosim-core/src/configuration.rs) · tests: `material_catalog_resolves_exact_versioned_definitions_and_density_properties`, `material_catalog_rejects_duplicate_definition_versions`, `material_catalog_rejects_density_properties_without_exact_definitions`, `material_catalog_inventory_resolution_requires_exact_version`, `configuration_validates_material_references_against_exact_catalog_version`, `configuration_rejects_a_catalog_version_mismatch`, `configuration_rejects_unknown_patch_material_references`
- [x] Represent optional per-patch phase-volume ledgers for aqueous, mineral-solid, organic-particle, other occupied and explicitly modeled unoccupied/non-liquid volume; validate represented volume against the hex patch's nominal geometric capacity without deriving values from unapproved densities or inventing fractions. This is a resolved-state representation; separate patch/field status and provenance now records all five categories without duplicating values. An absent ledger is represented by five UNRESOLVED optional metadata records, while explicit zero values are resolved values. Initial-MVS requiredness remains profile-supplied and undecided. **[EVO-CONFIG-001, EVO-ENV-001, EVO-WORLD-001]** [environment.rs](../crates/evosim-core/src/environment.rs) · tests: `patch_phase_volume_ledger_preserves_explicit_categories_and_validates_capacity`, `world_rejects_phase_volumes_that_exceed_patch_capacity`, `world_counts_explicit_unoccupied_space_against_patch_capacity`, `phase_volume_ledger_is_not_inferred_or_required_for_other_world_profiles`. **[Governing contract](STEP-0.1-CROSS-ARTIFACT-AUDIT.md#step-72-quantity-to-schema-matrix--initial-world-profile)**
- [x] Represent explicit patch-local material inventory entries with material identity, definition version and typed quantity basis; each patch's initial inventory is retained inside the configured World. **[Decision register: EVO-CONFIG-001, EVO-MAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [environment.rs](../crates/evosim-core/src/environment.rs) · [material.rs](../crates/evosim-core/src/material.rs) · tests: `patch_inventory_keeps_material_identity_and_quantity_basis`, `duplicate_material_inventory_identity_is_rejected`. · [Governing contract](STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md)
- [ ] Complete the profile-specific initial material/distribution schema, including approved composition fields, per-patch initialization parameters and provenance. The five initial distribution recipe families (uniform, spatial gradient, localized deposit, explicit patch-by-patch allocation, seeded stochastic) are established and enumerated in `configuration.rs`; multiple families may be combined through additive layering, with contributions accumulating rather than replacing or taking precedence over earlier contributions. Exact contribution formulas, quantity reconciliation, total constraints, blending details, family-specific parameters, allocation algorithms, stochastic semantics and field provenance remain open. Do not infer numerical quantities or distribution rules. Exact catalog reference resolution is implemented. **[EVO-CONFIG-001, EVO-MAT-001, EVO-ENV-001]** [Governing contract: Configuration implementation record](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md) · [Initial quantities contract](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) **[Governing decisions: EVO-CONFIG-001, EVO-WORLD-001, EVO-ENV-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [x] Preserve explicit unresolved/provisional status and block run initialization when a represented required parameter is unresolved; no default is substituted. **[Decision register: EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs) · tests: `unresolved_parameters_remain_explicitly_without_values`, `unresolved_required_parameter_blocks_run_initialization`. · [Governing contract](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md)
- [ ] Apply the status/provenance contract to every field admitted by the final initial-world schema; this remains open until the Step 7.8 authority and complete field list are reconciled. **[EVO-CONFIG-001]** [Governing contract: Configuration implementation record](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md) **[Governing decisions: EVO-CONFIG-001, EVO-WORLD-001, EVO-ENV-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [ ] Complete typed schema coverage for every approved initial-world configuration field, preserving explicit unresolved/missing values. **[Decision register: EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs) · [Configuration implementation record](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md) · [Governing contract](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md)
- [x] Reject duplicate parameter identifiers within a configuration parameter set. **[Decision register: EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs) · [Governing contract](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md)
- [x] Verify that a parameter vector cannot mix provenance scopes from different profiles. **[Decision register: EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs) · [Governing contract](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md)
- [x] Enforce exact canonical unit/value compatibility, non-empty source/rationale/unit provenance, profile-scope consistency and unique parameter IDs for represented fields. **[Decision register: EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs) · tests: `parameter_value_type_must_match_declared_unit`, `provenance_requires_units_source_rationale_and_profile_scope`, `selected_profile_must_match_every_parameter_provenance_scope`, `parameter_sets_reject_duplicate_parameter_ids`. · [Governing contract](STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md)
- [ ] Complete approved range validation and cross-field physical-consistency checks for every field in the final initial-world schema; do not invent ranges or constraints. **[EVO-CONFIG-001]** [Governing contract: Configuration implementation record](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md) **[Governing decisions: EVO-CONFIG-001, EVO-WORLD-001, EVO-ENV-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [ ] Define configuration/model/catalog/schema version evolution and migration policy, including a compatibility matrix. Current foundation pins exact version IDs and rejects mismatches; it does not provide migration or a version registry. **[Decision register: EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [configuration.rs](../crates/evosim-core/src/configuration.rs) · [lib.rs](../crates/evosim-core/src/lib.rs) · [Governing contract](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md)


- [~] Add configuration-owned status/provenance and profile coverage for each admitted patch-local material inventory entry and composition characterization, preserving exact catalog references and absent/zero/unresolved distinctions. **PARTIAL:** `PatchMaterialInventoryMetadata` and `MaterialInventoryState::{Present, ExplicitlyAbsent, Unresolved}` are implemented in `configuration.rs`, including quantity-basis/unit matching, patch/profile coverage, required-unresolved gating and exact catalog reference checks. Composition characterization status/provenance and full validation remain open. Reuse the existing material composition hierarchy; do not add accessibility flags or guessed composition values. **[EVO-CONFIG-001, EVO-MAT-001, EVO-ENV-001]** [Material inventory/composition schema closure](STEP-0.1-ENVIRONMENT-SCHEMA-CLOSURE.md#3-material-inventory-and-composition) · [Implementation](../crates/evosim-core/src/material.rs) · [Configuration](../crates/evosim-core/src/configuration.rs)
- [ ] Represent identified dissolved species as explicit profile-scoped inventory records with typed quantity/concentration basis and status/provenance; bind concentration to actual local aqueous volume when used. Include approved major-ion, inorganic-carbon and dissolved-nutrient scope without selecting species values or trace constituents. **[EVO-CONFIG-001, EVO-ENV-001, EVO-MAT-001]** [Dissolved chemistry schema](STEP-0.1-ENVIRONMENT-SCHEMA-CLOSURE.md#4-dissolved-chemistry-and-analytical-observations) · [Step 7.8](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md)
- [ ] Represent bulk analytical observations separately from species inventory, retaining measurement/derivation method, source lineage, sampling context, uncertainty and status/provenance; prohibit double counting. **[EVO-CONFIG-001, EVO-ENV-001]** [Measurement schema](STEP-0.1-ENVIRONMENT-SCHEMA-CLOSURE.md#42-analytical-measurements) · [Reference research](REFERENCE-FRESHWATER-DATASET-RESEARCH.md)
- [ ] Represent derived aggregates and speciation-validation results with explicit input references and derivation/version provenance; keep derived inorganic-carbon aggregate out of inventory. Do not implement an equilibrium solver or choose salinity metric/derivation. **[EVO-CONFIG-001, EVO-ENV-001]** [Derived chemistry schema](STEP-0.1-ENVIRONMENT-SCHEMA-CLOSURE.md#43-derived-aggregates-and-validation-results)
- [ ] Represent optional profile-defined environmental energy sources with typed static availability, spatial scope, optional temporal profile, provenance and distinct external-input versus consumption semantics. Do not invent source categories, identities, values or universal presence; keep substrate energy and intracellular ATP distinct. **[EVO-CONFIG-001, EVO-ENER-001]** [Energy-source schema](STEP-0.1-ENVIRONMENT-SCHEMA-CLOSURE.md#5-environmental-energy-source-records)
- [ ] Represent reusable initial-condition spatial assignments separately from resulting patch values, preserving uniform defaults, explicit patch overrides and per-field/per-patch provenance. Leave overlapping reusable-assignment conflict rules unresolved. **[EVO-CONFIG-001, EVO-ENV-001]** [Spatial assignment schema](STEP-0.1-ENVIRONMENT-SCHEMA-CLOSURE.md#6-initial-spatial-assignment-and-material-recipe-representation)
- [ ] Extend recipe-layer records with approved typed parameter/provenance and target references while preserving the five families, additive contributions and seed/generator identity. Do not implement unapproved equations, target-selection, stochastic distribution or normalization. **[EVO-CONFIG-001, EVO-MAT-001, EVO-ENV-001]** [Recipe schema](STEP-0.1-ENVIRONMENT-SCHEMA-CLOSURE.md#6-initial-spatial-assignment-and-material-recipe-representation)
- [ ] Integrate all newly admitted fields into immutable configuration validation: required coverage, profile scope, exact references, unit/basis, status/provenance and absent/zero/unresolved semantics; test non-double-counting and atomic initialization failure. **[EVO-CONFIG-001, EVO-ENV-001, EVO-MAT-001, EVO-ENER-001]** [Validation contract](STEP-0.1-ENVIRONMENT-SCHEMA-CLOSURE.md#7-validation-obligations)

### 0.1.E Foundation implementation audit and closure


- [ ] Perform adversarial correctness audit of quantity, material, identity, configuration and spatial foundation implementations. **[Decision register: EVO-SW-001, EVO-MAT-001, EVO-CONFIG-001, EVO-WORLD-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [Rust core](../crates/evosim-core/src/) · [Governing contract](STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md)
- [ ] Verify all public foundation APIs preserve invariants and reject invalid states without partial mutation. **[Decision register: EVO-SW-001, EVO-CONFIG-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [Rust core](../crates/evosim-core/src/) · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Verify test coverage maps to approved contracts, including negative tests and boundary cases. **[Decision register: EVO-ARCH-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md) · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Remove or explicitly justify unused, duplicated, stale or prematurely introduced foundation abstractions. **[Decision register: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [Rust core](../crates/evosim-core/src/) · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Update implementation records and this checklist to reflect audited facts. **[Decision register: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [docs](./) · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Run full CI on the exact final Step 0.1 commit and record the run. **[Decision register: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** [CI workflow](../.github/workflows/ci.yml) · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)

**Step 0.1 exit criteria:** The foundational types and world/spatial/configuration contracts are coherent, adversarially tested, traceable to approved requirements, and pass CI. No scheduler, durable checkpoint system, ledger, transaction engine, biological mechanisms or full GUI is required to close this step.

---

# Step 0.2 — Deterministic simulation infrastructure

**Purpose:** Implement the execution coordinator and reproducibility machinery. This milestone owns time and process coordination, not biological state or transformation definitions.

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Architecture](ARCHITECTURE.md) · [Executable foundation contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)

### 0.2.A Simulation clock and scheduler

- [ ] Define the versioned simulation clock and cycle/phase representation. **[Governing decisions: EVO-SW-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Implement deterministic phase progression using the approved phase order. **[Governing decisions: EVO-SW-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Implement process activation, durations, triggers and scheduling contracts without assuming every process runs every cycle. **[Governing decisions: EVO-SW-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Represent active process instances and their progress explicitly. **[Governing decisions: EVO-SW-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Define deterministic event ordering and stable tie-breaking. **[Governing decisions: EVO-SW-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Define concurrency and arbitration only from approved policy; leave unresolved policy explicit. **[Governing decisions: EVO-SW-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Ensure rendering frequency and wall-clock speed cannot change biological outcomes. **[Governing decisions: EVO-SW-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)

### 0.2.B Request/evaluation/commit coordination

- [ ] Define typed process/action/movement requests and causal identifiers. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Provide a consistent immutable snapshot for evaluation. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Ensure request generation, evaluation and inspection do not mutate or reserve state. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Implement explicit conflict resolution between competing requests. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Coordinate state-owner commits atomically across all affected owners. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Ensure biological rejection is a normal outcome, not an engine fault. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Ensure invariant violations block commit and integrity failures fail closed. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Test that rejected or failed operations leave all state unchanged. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)

### 0.2.C Randomness and reproducibility

- [ ] Define explicit RNG ownership and versioned generator identity. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Eliminate ambient/unseeded randomness from simulation behavior. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Capture and restore complete internal RNG state. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Verify identical inputs, engine/schema versions and seed produce identical state/event sequences. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Verify independent runs do not accidentally share mutable RNG state. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)

### 0.2.D Events and execution provenance

- [ ] Define append-only typed event records with stable IDs and causal references. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Record requests, evaluations, rejections, conflicts, commits and lifecycle events as appropriate. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Preserve origin process/request/transaction and relevant configuration/version provenance. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Ensure event history cannot silently rewrite committed past events. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Define event ordering and integrity checks. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)

### 0.2.E Durable checkpoints and continuation

- [ ] Define a versioned canonical serialization format for the complete committed state. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Capture world, patches, materials, organisms, populations and lineage references as their owning systems are implemented. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Capture clock, cycle, phase, scheduler queues and active process progress. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Capture complete RNG state. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Capture event and transaction/ledger positions plus integrity metadata. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Capture all configuration/model/schema/catalog versions. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Save only at a coherent committed boundary. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Finalize checkpoint writes atomically. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Validate complete packages and cross-domain references before publishing restored state. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Reject corrupt, incomplete or incompatible checkpoints without silently repairing biology. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Ensure loading never advances a process or triggers biological activity. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Prove restore-and-continue matches uninterrupted execution under identical versions, inputs and RNG state. **[Governing decisions: EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)

**Step 0.2 exit criteria:** Deterministic phase scheduling, conflict coordination, event provenance, complete RNG capture and durable restore-and-continue all pass integration and reproducibility tests.

---

# Step 0.3 — Material transport, ledgers and transaction infrastructure

**Purpose:** Implement auditable accounting and the shared transaction execution substrate. This milestone implements generic execution/accounting mechanics, not prescribed biological equations or preferred pathways.

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md) · [Architecture](ARCHITECTURE.md)

### 0.3.A Material and constituent accounting

- [x] Define canonical material quantity bases and the general composition representation: minimal chemical identity with optional elemental stoichiometry; heterogeneous constituent materials with mass fractions and explicit complete/partial characterization; nested heterogeneous composition with hierarchy preserved and cycles rejected. This does not define reaction stoichiometry, profile-specific composition values, composition provenance or biological accessibility rules. **[Governing decisions: EVO-MAT-001, EVO-ENV-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Implementation](../crates/evosim-core/src/material.rs) · [Governing contract](STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md)
- [ ] Implement runtime versioned material-catalog lookup and reject unresolved or mismatched material ID/version references at live inventory admission/transaction boundaries. Initial-world configuration pin and patch-inventory reference validation is already implemented in Step 0.1; runtime ledger/admission behavior remains Step 0.3. [Implementation location: material.rs](../crates/evosim-core/src/material.rs) **[Governing decisions: EVO-MAT-001, EVO-ENV-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md)
- [ ] Represent finite inventories with explicit ownership/location. **[Governing decisions: EVO-MAT-001, EVO-ENV-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Define constituent coefficients and tolerances only from approved specification/calibration. **[Governing decisions: EVO-MAT-001, EVO-ENV-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Implement append-only material ledger entries for every creation-by-boundary-input, transfer, conversion, loss and removal. **[Governing decisions: EVO-MAT-001, EVO-ENV-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Reconcile global and local material balances. **[Governing decisions: EVO-MAT-001, EVO-ENV-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Reject negative inventories and unaccounted creation/disappearance. **[Governing decisions: EVO-MAT-001, EVO-ENV-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Keep environmental substances distinct from internal R1–R10 functional pools. **[Governing decisions: EVO-MAT-001, EVO-ENV-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)

### 0.3.B Energy and ATP accounting

- [ ] Represent physical energy quantities separately from ATP quantity. **[Governing decisions: EVO-ENER-001, EVO-MAT-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Associate chemical energy with the finite substrate/material inventory that carries it. **[Governing decisions: EVO-ENER-001, EVO-MAT-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Represent other environmental energy sources/gradients only when explicitly configured and scientifically approved. **[Governing decisions: EVO-ENER-001, EVO-MAT-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [~] Non-neutral ATP effects now require an explicit canonical organism ATP owner and stage with the material effects before the AUD-089 commit. Full public-dispatcher enforcement and energy-ledger reconciliation remain open. **[Governing decisions: EVO-ENER-001, EVO-MAT-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Account for energy yields, costs, dissipation and coupling without duplicate spendable reserves. **[Governing decisions: EVO-ENER-001, EVO-MAT-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Test energy balance and reject unaccounted ATP creation or expenditure. **[Governing decisions: EVO-ENER-001, EVO-MAT-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)

### 0.3.C Environmental transport, physical movement and local access

**Decision status:** Adjacent-patch-only redistribution and its high-level drivers (material-specific transport properties, local gradients/availability, conditions, barriers and capacity/rate) are established. Exact per-material transport laws/equations and numerical calibration remain undecided. Twelve headings and explicit footprints are established; profile-body-to-hex projection is implemented. Multiple organisms may occupy overlapping 2D patch footprints without conflict. Movement rates/costs, interpolation/sampling policy and boundary behavior remain separate questions; collision rejection is not part of patch-footprint occupancy.

- [ ] Implement local patch inventory access and transfer constraints. **[Governing decisions: EVO-ENV-001, EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Build a material/source-by-material transport specification matrix: approved properties and drivers, barrier/condition effects, candidate law family, equation/coefficients, time dependence, calibration evidence and acceptance tests; keep unresolved fields explicit. **[EVO-ENV-001]** [Governing source: Board: 05 — Environment / Step 2](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Decision Status Register](DECISION-STATUS-REGISTER.md)
- [ ] Implement the approved configurable redistribution contract between adjacent hex patches. **[EVO-ENV-001; HIGH-LEVEL DRIVERS ESTABLISHED, EXACT PER-MATERIAL LAWS/EQUATIONS/CALIBRATION UNDECIDED]** Do not choose a particular law, coefficient or rate without definition-specific approval. **[Governing decisions: EVO-ENV-001, EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Ensure no non-adjacent environmental redistribution bypass. **[ESTABLISHED]** **[Governing decisions: EVO-ENV-001, EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Specify geometric position-to-footprint mapping and its tolerances from an approved spatial rule. [Governing contract: Executable foundation contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md) **[Governing decisions: EVO-ENV-001, EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [ ] Specify movement path interpolation/sampling only if required by a selected operation; swept-volume collision semantics are out of scope for 2D patch-footprint occupancy. [Governing contract: Executable foundation contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md) **[Governing decisions: EVO-ENV-001, EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [ ] Specify movement distance, rate, capability variation and costs only when supported by approved scientific decisions. [Governing contract: Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md) **[Governing decisions: EVO-ENV-001, EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)**
- [ ] Specify barriers, obstructions and detailed world-boundary interaction semantics. [Implementation location: environment.rs](../crates/evosim-core/src/environment.rs) · [Specification map](SPECIFICATION-IMPLEMENTATION-MAP.md) **[Governing decisions: EVO-ENV-001, EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [ ] Implement boundary semantics for closed, open and reservoir cases as approved. **[Governing decisions: EVO-ENV-001, EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Record all boundary exchange and explicit replenishment. **[Governing decisions: EVO-ENV-001, EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Implement environmental energy/material gradients and abiotic dynamics only as approved processes. **[Governing decisions: EVO-ENV-001, EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Ensure local transport conserves matter and records every transfer. **[Governing decisions: EVO-ENV-001, EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Test finite-edge behavior, no wraparound and transport conservation. **[Governing decisions: EVO-ENV-001, EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)

### 0.3.D Shared transaction model

**Decision status:** One shared engine, mutable transformation definitions, the Universal Transformation Specification and the Step 7.11.2 kinetic framework are established. The seven functional categories and the ten initial-profile definitions D1–D10 are established; each D-number maps to a canonical versioned mvs.* definition. This is not a universal fixed count. Audit each definition against the common contract and preserve extensibility for future profiles and evolved variants. Exact simultaneous-request arbitration and conflict policies also require reconciliation.

- [ ] Inventory the actual named individual transformation definitions from the authoritative specification and audit each against its approved inputs/outputs, equation/stoichiometry, rate-law family, parameters, conditions, ATP consequences and acceptance tests; do not assume a fixed count or invent identifiers. **[EVO-TRANS-001, EVO-EVOL-001]** [Governing source: Board: 03 — Reactions Foundation; 14.4–14.5 — Transformations & Processes](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Decision Status Register](DECISION-STATUS-REGISTER.md)
- [ ] Define typed transaction definitions separately from execution engine mechanics. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Define transaction requests, immutable-snapshot evaluation results and commit records. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [~] Typed input/output ports and independent product/coproduct/residual/waste effects are represented and validated by the shared Transformation Engine; runtime staging now applies the supported material-owner effects. Complete loss/ledger provenance and public D1–D8 dispatch integration remain open. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Implement the approved Universal Transformation Specification and Step 7.11.2 kinetic framework without hard-coding preferred equations; bind each actual individual definition only to its approved rule and parameters. **[EVO-TRANS-001; GENERIC CONTRACT ESTABLISHED, PER-DEFINITION COMPLETION VARIES]** **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [~] ATP effects are typed in the shared transformation contract and can now be staged against an explicit organism ATP owner in the isolated candidate. Complete run-pinned evaluation, causal energy ledger and generic conservation proof remain open. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [~] Each staged owner is rebuilt and its typed invariants revalidated before candidate publication; product credits require exact-version execution-ready capacity evidence. Run-pinned catalog checks, complete global/local conservation and specialized sub-ledger reconciliation remain open. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [x] Resolve every independent proposal effect through its exact definition port to an authoritative typed owner and stage the supported material effects against that owner. Canonical organism sublocations are /acquired, /R1–/R10 and /products; environmental patches and uniquely owned structures are resolved explicitly. Phase-ambiguous environmental debits and environmental outputs requiring an undeclared phase reject rather than infer a destination. **[EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-SW-001]** [Board: 14.4–14.5 — Transformations & Processes](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) · [Implementation](../crates/evosim-core/src/runtime.rs) · [BCC80](research/BALANCED-CLOSURE-CYCLE-80-TYPED-TRANSFORMATION-OWNER-RESOLUTION.md) · [BCC81](research/BALANCED-CLOSURE-CYCLE-81-SHARED-TRANSFORMATION-EFFECT-STAGING.md)
- [~] A shared transformation entry point now stages material and ATP effects on an isolated candidate and publishes state, request outcome, execution history and transaction through AUD-089, or publishes nothing. Full D1–D8 dispatcher integration and public-path conflict/rollback coverage remain open. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Record complete causal provenance and ledger entries for every committed transaction. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Prove conservation and ATP accounting for generic transaction execution. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Prove a valid transaction can be neutral or harmful; validity must not imply fitness or benefit. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)

**Step 0.3 exit criteria:** Generic transfers and transactions preserve matter/energy invariants, commit atomically across owners, reject insufficient resources without side effects, and provide complete causal ledgers.

---

# Step 0.4 — Production GUI and experiment workspace

**Purpose:** Replace preview-only interaction with a typed, production connection to the authoritative Rust engine. The GUI visualizes and controls; it never implements independent biology.

**Primary locations:** [GUI](../web/) · [GUI simulation boundary](../web/src/simulation/) · [Rust core](../crates/evosim-core/) · [Architecture](ARCHITECTURE.md)

### 0.4.A Engine bridge and typed client

- [ ] Define and version the production Rust/WASM or equivalent engine bridge. **[Governing decisions: EVO-SW-001, EVO-ARCH-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Generate or maintain typed request/response contracts shared with the GUI. **[Governing decisions: EVO-SW-001, EVO-ARCH-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Ensure all commands pass through engine validation. **[Governing decisions: EVO-SW-001, EVO-ARCH-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Ensure GUI state cannot mutate authoritative biological state directly. **[Governing decisions: EVO-SW-001, EVO-ARCH-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Keep preview adapter clearly labelled and separate from production mode. **[Governing decisions: EVO-SW-001, EVO-ARCH-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Add contract tests between engine and GUI. **[Governing decisions: EVO-SW-001, EVO-ARCH-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)

### 0.4.B Environment and run authoring

- [ ] Build environment creation, editing, validation, save, duplicate and load workflows. **[Governing decisions: EVO-CONFIG-001, EVO-WORLD-001, EVO-ENV-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Expose only approved configurable environmental fields and parameter status/provenance. **[Governing decisions: EVO-CONFIG-001, EVO-WORLD-001, EVO-ENV-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Clearly distinguish unresolved values from zero, null and default values. **[Governing decisions: EVO-CONFIG-001, EVO-WORLD-001, EVO-ENV-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Build run setup for environment, seed, engine/schema/catalog version and supported options. **[Governing decisions: EVO-CONFIG-001, EVO-WORLD-001, EVO-ENV-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Display the exact initial configuration before a run begins. **[Governing decisions: EVO-CONFIG-001, EVO-WORLD-001, EVO-ENV-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Support reproducible experiment naming and metadata. **[Governing decisions: EVO-CONFIG-001, EVO-WORLD-001, EVO-ENV-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)

### 0.4.C Live simulation control

- [ ] Implement start, pause, resume, step and stop controls. **[Governing decisions: EVO-SW-001, EVO-ARCH-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Expose supported speed/rendering controls without affecting simulation outcomes. **[Governing decisions: EVO-SW-001, EVO-ARCH-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Apply interventions only through explicit engine-supported commands. **[Governing decisions: EVO-SW-001, EVO-ARCH-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Record every intervention in causal event history. **[Governing decisions: EVO-SW-001, EVO-ARCH-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Surface invalid commands and engine errors without silently rewriting user input. **[Governing decisions: EVO-SW-001, EVO-ARCH-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)

### 0.4.D Inspection and visualization

- [ ] Visualize finite hex world geometry and patch-local state. **[Governing decisions: EVO-SW-001, EVO-WORLD-001, EVO-SPAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Inspect environmental materials, conditions, gradients and transfers. **[Governing decisions: EVO-SW-001, EVO-WORLD-001, EVO-SPAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Visualize organism Cartesian positions, headings and explicit footprints. **[Governing decisions: EVO-SW-001, EVO-WORLD-001, EVO-SPAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Inspect organism structures, R1–R10 pools, ATP and opaque information state. **[Governing decisions: EVO-SW-001, EVO-WORLD-001, EVO-SPAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Inspect active processes, transformation definitions and transaction history. **[Governing decisions: EVO-SW-001, EVO-WORLD-001, EVO-SPAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Inspect material/energy ledgers and event history. **[Governing decisions: EVO-SW-001, EVO-WORLD-001, EVO-SPAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Visualize population, lineage, inheritance and mutation history. **[Governing decisions: EVO-SW-001, EVO-WORLD-001, EVO-SPAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Ensure every displayed value is derived from engine snapshots/events. **[Governing decisions: EVO-SW-001, EVO-WORLD-001, EVO-SPAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Ensure rendering/inspection frequency cannot advance or alter simulation state. **[Governing decisions: EVO-SW-001, EVO-WORLD-001, EVO-SPAT-001, EVO-ENV-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)

### 0.4.E Experiment management and usability

- [ ] Save and load versioned run checkpoints through the engine. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Compare runs and configurations without mutating source runs. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Reproduce a run from its recorded configuration and seed. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Add accessibility, responsive layout and error-state tests. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)
- [ ] Add end-to-end tests for create/configure/save/load/run/inspect workflows. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](ARCHITECTURE.md)

**Step 0.4 exit criteria:** A user can author an approved environment, configure and run the authoritative engine, inspect all required state and causal history, and reproduce an experiment without GUI-side simulation logic.

---

# Step 1 — Biological model implementation

**Purpose:** Implement the approved biological system on top of the completed foundations and infrastructure. The five biological foundations are integrated and genome-governed; they are not five isolated mini-simulators.

**Gate:** Do not begin full biological transformation mechanics until Steps 0.1–0.3 provide the necessary contracts and accounting guarantees. GUI work may proceed in parallel only against stable typed contracts.

## Step 1.1 — Organism identity, compartments and structures

**Decision status:** The reference MVS membrane/support profile is established for that profile only. A single organizational boundary is provisional; multilayer structures remain permitted in the general model. Detailed permeability and membrane-transport mechanisms are undecided.

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md) · [Architecture](ARCHITECTURE.md)

- [ ] Define and implement initial organism placement records using explicit Cartesian position, twelve-way heading and footprint, without inferring organism shape or position-to-footprint mapping. **[REPRESENTATION AND OWNERSHIP ESTABLISHED; IMPLEMENTATION PENDING]** [Implementation location: environment.rs](../crates/evosim-core/src/environment.rs) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md) **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-STRUCT-001, EVO-INFO-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [ ] Define organism-owned state and stable identity lifecycle. **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-STRUCT-001, EVO-INFO-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement the approved initial organism profile without turning profile constraints into universal engine limits. **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-STRUCT-001, EVO-INFO-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement one internal aqueous compartment for the initial profile. **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-STRUCT-001, EVO-INFO-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement the reference MVS selective membrane and external support layer as specified. **[ESTABLISHED FOR REFERENCE PROFILE; ONE-BOUNDARY SOFTWARE ABSTRACTION PROVISIONAL]** **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-STRUCT-001, EVO-INFO-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Keep the general Structures foundation capable of approved ordered/multilayer structures; do not hard-code a universal one-layer limit. **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-STRUCT-001, EVO-INFO-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Represent structural materials, construction, maintenance, damage and failure through explicit accounted processes. **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-STRUCT-001, EVO-INFO-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Enforce inside/outside transfer through approved boundary mechanisms. **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-STRUCT-001, EVO-INFO-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Test structural integrity, boundary selectivity, construction cost, maintenance cost and failure. **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-STRUCT-001, EVO-INFO-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)

## Step 1.2 — Five integrated biological foundations

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md)

- [ ] Implement Materials foundation and typed internal R1–R10 pools. **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-TRANS-001, EVO-STRUCT-001, EVO-ENER-001, EVO-INFO-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Preserve distinction between external compounds/materials and internal functional resources. **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-TRANS-001, EVO-STRUCT-001, EVO-ENER-001, EVO-INFO-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement Reactions foundation as mutable data interpreted by the shared engine. **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-TRANS-001, EVO-STRUCT-001, EVO-ENER-001, EVO-INFO-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement Structures foundation and organism architecture. **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-TRANS-001, EVO-STRUCT-001, EVO-ENER-001, EVO-INFO-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement Energy foundation with ATP as the single abstract intracellular currency. **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-TRANS-001, EVO-STRUCT-001, EVO-ENER-001, EVO-INFO-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement the Information foundation as finite heritable information associated with its R10 carrier. **[INITIAL MVS FUNCTIONAL/OPAQUE ABSTRACTION ESTABLISHED; FUTURE-PROFILE RESOLUTION UNDECIDED; MUTATION/EXPRESSION MECHANICS UNDECIDED]** **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-TRANS-001, EVO-STRUCT-001, EVO-ENER-001, EVO-INFO-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Connect the five foundations through shared transactions and causal state ownership. **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-TRANS-001, EVO-STRUCT-001, EVO-ENER-001, EVO-INFO-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Verify that no foundation bypasses material/energy accounting or transaction validation. **[Governing decisions: EVO-ARCH-001, EVO-MAT-001, EVO-TRANS-001, EVO-STRUCT-001, EVO-ENER-001, EVO-INFO-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)

## Step 1.3 — Shared transformation engine and approved functional categories

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md) · [Executable foundation contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)

- [ ] Implement the single shared Transformation Engine over the generic transaction infrastructure. **[Governing decisions: EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Implement the seven approved functional transformation categories as classifications, not separate engines. **[Governing decisions: EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Represent each actual approved individual transformation definition as versioned mutable data; do not assume a fixed catalogue size. **[Governing decisions: EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Implement required inputs, outputs, coproducts, intermediates, losses and material constituents. **[Governing decisions: EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Implement condition, catalyst, machinery, capacity and rate constraints. **[Governing decisions: EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Implement ATP coupling, yield, expenditure and dissipation. **[Governing decisions: EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Ensure definitions can evolve to accept different inputs and produce different outputs without breaking generic execution. **[Governing decisions: EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Ensure no preferred substrate, product, pathway, equation or complexity level is built into the engine. **[Governing decisions: EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Test each inventoried individual transformation definition against its approved definition-specific acceptance criteria. **[Governing decisions: EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Test invalid-input, insufficient-resource, insufficient-ATP, catalyst, condition and capacity rejection. **[Governing decisions: EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [ ] Test valid but neutral and valid but harmful mutations; do not equate validity with benefit. **[Governing decisions: EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)

## Step 1.4 — Information, inheritance and expression

**Decision status:** Finite heritable information and its causal role are established. The functional/opaque representation is established for the initial MVS; resolution beyond that profile is undecided. Mutation operators, copying fidelity and expression/interpretation algorithms remain undecided.

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md)

- [ ] Implement finite heritable information-bearing state with explicit R10 material-carrier accounting. **[INITIAL MVS FUNCTIONAL/OPAQUE ABSTRACTION ESTABLISHED; FUTURE-PROFILE RESOLUTION UNDECIDED]** **[Governing decisions: EVO-INFO-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement copying/replication of information through valid resource-consuming processes. **[Governing decisions: EVO-INFO-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement heritable variation through an extensible information representation. **[UNDECIDED]** Specify mutation operators, encoding, copying fidelity and expression semantics before implementation; do not require sequence-level simulation as an initial prerequisite. **[Governing decisions: EVO-INFO-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement causal expression from inherited information into foundation/transaction definitions and capabilities. **[Governing decisions: EVO-INFO-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Preserve versioning and integrity of information state. **[Governing decisions: EVO-INFO-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Test inheritance fidelity, variation, copying costs, causal expression and persistence. **[Governing decisions: EVO-INFO-001, EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)

## Step 1.5 — Regulation, maintenance and viability

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md)

- [ ] Implement regulation and environmental response through available information, structures and transformations. **[Governing decisions: EVO-STRUCT-001, EVO-ENER-001, EVO-MAT-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement maintenance, repair, turnover and damage processes with finite resource/ATP costs. **[Governing decisions: EVO-STRUCT-001, EVO-ENER-001, EVO-MAT-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement viability-relevant state and approved observation rules. **[Governing decisions: EVO-STRUCT-001, EVO-ENER-001, EVO-MAT-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Keep viability distinct from growth and reproduction. **[Governing decisions: EVO-STRUCT-001, EVO-ENER-001, EVO-MAT-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Allow resource limitation and environmental perturbation to cause dysfunction or failure. **[Governing decisions: EVO-STRUCT-001, EVO-ENER-001, EVO-MAT-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Avoid a scripted survival guarantee or hidden viability bonus. **[Governing decisions: EVO-STRUCT-001, EVO-ENER-001, EVO-MAT-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Test starvation, damage, repair, perturbation, homeostasis limits and failure conditions. **[Governing decisions: EVO-STRUCT-001, EVO-ENER-001, EVO-MAT-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)

## Step 1.6 — Growth, replication, reproduction and division

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md)

- [ ] Implement the approved minimum viable starting-system acceptance profile. **[Governing decisions: EVO-ARCH-001, EVO-INFO-001, EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-STRUCT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement growth as a distinct, optional process rather than a prerequisite for viability. **[Governing decisions: EVO-ARCH-001, EVO-INFO-001, EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-STRUCT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement reproduction as distinct from viability and growth. **[Governing decisions: EVO-ARCH-001, EVO-INFO-001, EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-STRUCT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement information copying, material acquisition and ATP requirements for division. **[Governing decisions: EVO-ARCH-001, EVO-INFO-001, EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-STRUCT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement daughter-state construction and identity creation only at the approved establishment point. **[Governing decisions: EVO-ARCH-001, EVO-INFO-001, EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-STRUCT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement inheritance and lineage links. **[Governing decisions: EVO-ARCH-001, EVO-INFO-001, EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-STRUCT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Preserve approved post-death behavior for remains, material pools, ATP and occupancy. **[Governing decisions: EVO-ARCH-001, EVO-INFO-001, EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-STRUCT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Test resource-limited growth, successful/failed reproduction, daughter accounting and viability/reproduction independence. **[Governing decisions: EVO-ARCH-001, EVO-INFO-001, EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-STRUCT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)

## Step 1.7 — Mutation, selection and evolution

**Primary locations:** [Rust core](../crates/evosim-core/src/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md)

- [ ] Implement heritable mutation of approved information and transformation definitions. **[Governing decisions: EVO-EVOL-001, EVO-INFO-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Ensure mutation uses explicit, reproducible randomness and records provenance. **[Governing decisions: EVO-EVOL-001, EVO-INFO-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Allow variants to be neutral, harmful or beneficial according to modeled consequences. **[Governing decisions: EVO-EVOL-001, EVO-INFO-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Implement differential persistence/reproduction through actual modeled outcomes. **[Governing decisions: EVO-EVOL-001, EVO-INFO-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Preserve population, ancestry and lineage histories. **[Governing decisions: EVO-EVOL-001, EVO-INFO-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Ensure selection is not driven by hard-coded fitness scores, complexity rewards or preferred pathways. **[Governing decisions: EVO-EVOL-001, EVO-INFO-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Test neutral/beneficial/deleterious variants and repeatability under fixed seeds. **[Governing decisions: EVO-EVOL-001, EVO-INFO-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)
- [ ] Audit for hidden evolutionary oracles and unintended preference in engine defaults. **[Governing decisions: EVO-EVOL-001, EVO-INFO-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](EVOSIM-2.0-MASTER-CHARTER.md)

**Step 1 exit criteria:** The initial approved minimum viable system operates through explicit accounted processes, can maintain viability under its defined conditions, and can reproduce with causal inheritance. The engine permits variation without scripting improvement. Passing software tests is not, by itself, evidence of biological validity.

---

# Step 2 — Integrated minimum viable simulation and scientific validation

**Purpose:** Demonstrate the complete initial scenario and establish independent evidence that the implementation behaves as specified.

**Primary locations:** [Analysis workspace](../analysis/) · [Rust core](../crates/evosim-core/) · [Specification implementation map](SPECIFICATION-IMPLEMENTATION-MAP.md)

### 2.A End-to-end acceptance

- [ ] Build the finite initial freshwater environment from the approved profile and calibrated values. **[Governing decisions: EVO-WORLD-001, EVO-ENV-001, EVO-CONFIG-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Initialize the approved single-cell heterotrophic prokaryote profile. **[Governing decisions: EVO-ARCH-001, EVO-STRUCT-001, EVO-INFO-001, EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Demonstrate all required initial MVS acceptance conditions. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-STRUCT-001, EVO-INFO-001, EVO-ENV-001, EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Demonstrate baseline viability without requiring growth or reproduction. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-STRUCT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Demonstrate reproduction as a separate conditional process. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001, EVO-INFO-001, EVO-STRUCT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Demonstrate resource/ATP limitation and valid failure outcomes. **[Governing decisions: EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Demonstrate each inventoried individual transformation definition against its acceptance tests. **[Governing decisions: EVO-TRANS-001, EVO-EVOL-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Demonstrate environmental transport, organism movement and local patch access. **[Governing decisions: EVO-ENV-001, EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Demonstrate checkpoint/restore continuation identical to uninterrupted execution. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Demonstrate GUI inspection of world, organisms, processes, ledgers, events and lineage. **[Governing decisions: EVO-SW-001, EVO-ARCH-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)

### 2.B Independent scientific verification

- [ ] Recompute material and energy balances independently from event/ledger outputs. **[Governing decisions: EVO-MAT-001, EVO-ENER-001, EVO-ENV-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Compare model assumptions and outcomes against relevant biological evidence. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-INFO-001, EVO-STRUCT-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Run sensitivity analysis for calibrated parameters and unresolved uncertainties. **[Governing decisions: EVO-CONFIG-001, EVO-ENV-001, EVO-TRANS-001, EVO-MAT-001, EVO-ENER-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Verify that model behavior is not an artifact of numerical defaults or hidden preferences. **[Governing decisions: EVO-EVOL-001, EVO-CONFIG-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Record falsification tests and known limitations. **[Governing decisions: EVO-ARCH-001, EVO-EVOL-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Separate established biological evidence, explicit model assumptions and implementation choices in reports. **[Governing decisions: EVO-ARCH-001, EVO-EVOL-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)
- [ ] Ensure analysis outputs cannot mutate simulation state or become hidden selection objectives. **[Governing decisions: EVO-SW-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](SPECIFICATION-IMPLEMENTATION-MAP.md)

### 2.C Reproducibility and release readiness

- [ ] Produce versioned experiment records with engine, schema, catalog, configuration and seed metadata. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Verify repeatability across clean environments and supported platforms. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Document installation, experiment authoring, execution, inspection and recovery. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Document known limitations and unsupported scientific claims. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Complete regression, integration, acceptance and scientific validation suites. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Approve a tagged release only after the acceptance evidence is reviewed. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)

**Step 2 exit criteria:** The approved initial scenario completes its defined acceptance tests, independent accounting and scientific validation are available, and experiments can be reproduced from recorded inputs and versions.

---

## Ongoing project-wide controls

These apply to every milestone and remain active after earlier steps close.

- [ ] Every new scientific behavior links to an approved board decision and an implementation contract. **[Governing decisions: EVO-ARCH-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Every state mutation has an explicit owner, cause and transaction/event record. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Every material/energy change is accounted for; no implicit replenishment or free work. **[Governing decisions: EVO-MAT-001, EVO-ENER-001, EVO-ENV-001, EVO-TRANS-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Every random choice is seeded, owned and reproducible. **[Governing decisions: EVO-SW-001, EVO-CONFIG-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Every failed/rejected operation has defined no-partial-effect behavior. **[Governing decisions: EVO-ARCH-001, EVO-TRANS-001, EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] GUI and analysis remain non-authoritative. **[Governing decisions: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] No hidden fitness, complexity, novelty, pathway or preferred-outcome objective is introduced. **[Governing decisions: EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Unknown scientific values remain explicitly unresolved until approved. **[Governing decisions: EVO-CONFIG-001, EVO-ENV-001, EVO-TRANS-001, EVO-EVOL-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Completed checklist items are reopened if later changes invalidate their evidence. **[Governing decisions: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)
- [ ] Update this checklist in the same coherent implementation change that completes the work. **[Governing decisions: EVO-SW-001](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk)** · [Governing contract](TRACEABILITY-AND-SYNCHRONIZATION.md)

## Current project position

The active implementation branch is `implementation/step-0-foundation`. The latest full CI run currently recorded is on code commit `42ad5650b603794d2f9c2d1d93404cdcb31bda1d`, [run 46788551436](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46788551436); formatting, Clippy with warnings denied, all 117 workspace Rust tests, and GUI typecheck/build passed. Subsequent documentation-only commits have not yet been rerun through CI. This is interim evidence only; the final Step 0.1 close requires another full CI run on the exact closing commit.

Focused audits have verified canonical quantity primitives (including typed area), typed identifier domains, material definition/inventory-entry identity and quantity basis, finite hex geometry, and supplied-footprint occupancy/path-sample invariants. Configuration tests cover represented-field unit compatibility, provenance/profile scope, unique parameter IDs, explicit unresolved values, required-unresolved blocking, exact run-version pin mismatch rejection, per-patch condition metadata coverage/status/provenance for represented temperature, pH and pressure, and all five phase-volume categories with absent-versus-zero preservation. Exact material catalog-version and patch-inventory reference validation is also implemented. The full adversarial public-API audit remains open. The full approved initial-world schema is incomplete: environmental energy-source fields, per-patch condition ranges, material inventory/composition/distribution status coverage, profile-specific inventory/distribution fields, recipe composition/evaluation semantics, parameters/algorithms/stochastic semantics/provenance, full-schema status coverage, and range/cross-field physical consistency remain open. The general material composition representation is implemented; concrete composition values and profile coverage are not. Initial organism-placement ownership is ESTABLISHED: immutable run configuration owns the initial placement record, organism initialization materializes live state, and Environment owns occupancy indexing. The Step 7.8 contract has been reconstructed and re-homed, but its field-level schema/profile coverage remains incomplete; the Step 7.2 quantity-to-schema analysis is complete, but implementation/schema coverage remains incomplete. Do not supply unapproved numerical defaults or physical rules to fill these gaps.

Physical movement execution/interpolation, environmental redistribution, runtime inventory-admission/catalog operations, scheduler/runtime state, persistence, ledgers and transactions remain in their later milestones. Step 0.1 now validates the immutable catalog pinned by an initial-world configuration and its patch inventory references; this is configuration referential integrity, not the later runtime material-ledger/catalog workflow.

**Current milestone:** Step 0.1 — Executable software foundation.  
**Immediate next task:** Complete status/provenance/validation coverage for represented material composition and inventory fields; complete the profile-specific initial inventory schema and define parameter/algorithm contract boundaries for the five approved composable GUI-authored distribution recipe families; define combination evaluation semantics before generating allocations; identify any environmental energy-source fields required by the approved initial-MVS profile without inventing source types or values. Extend status/provenance/validation coverage to each admitted material and energy-source field. Preserve the established initial-placement ownership boundary, composition-derived salinity representation, physical-water-quantity representation and approved spatial-assignment precedence (patch override over uniform default). Their remaining numerical values, detailed derivations and capability mechanics are still open; do not invent defaults. Then complete the adversarial public-API audit. Step 7.8 recovery and the project-wide cross-artifact synchronization audit are complete; neither is an outstanding Step 0.1 recovery gate. Run the lake-like reference evidence work in parallel with schema completion: first extract the NLA 2022 sample-level chemistry and metadata, then PHALK site medians after resolving file-license terms, then SWatCh v2 with chunked processing; compare with AWQDFGL while preserving lake/reservoir class and source lineage. The exact final CI run must follow the remaining Step 0.1 implementation corrections. Do not start scheduler, persistence, ledger or biological-mechanics work under Step 0.1.


## 2026-12-01 approval reconciliation — Step 0.1 material/environment schema

The user approved separate material identity, composition and inventory allocation; organism-capability-dependent access rather than a universal material usability fraction; five initial distribution recipe families (uniform, spatial gradient, localized deposit, explicit patch-by-patch allocation, seeded stochastic), combinable within one material distribution, with GUI participation and explicit reproducible per-patch allocations preserving totals; and environmental energy-source records distinct from substrate inventories and ATP, with no implicit external energy input in the closed initial MVS.

The general composition representation is approved and implemented. The five initial recipe families and their composability within one material distribution are established; combination evaluation semantics, family-specific parameters/algorithms/randomization semantics, and source-specific fields for profiles that use environmental energy sources remain undecided. These are the next schema design gates; do not implement invented scientific details. Step 0.1 remains in progress.


## 2026-12-02 approval — environment-first definition

The user approved a **high-productivity** ecological character, **mixed** physical structure (water column, sediment and shoreline/nearshore variation), and **essential-only** research scope for the lake-like initial reference environment. These are environment-character decisions, not numerical profile values. The [Environment-First Blueprint](ENVIRONMENT-FIRST-BLUEPRINT.md) now defines the conceptual environment and records unresolved structural gates. Continue the organism-to-environment dependency map and remaining structural gates before finalizing the required/optional numerical variable list. Source-level evidence gathering may proceed in parallel and has begun; the partial AWQDFGL extraction is documented separately. No numerical resource values are approved by this decision.

The preliminary [Initial Organism–Environment Dependency Audit](research/INITIAL-ORGANISM-ENVIRONMENT-DEPENDENCY-AUDIT.md) now identifies the coarse required environmental inputs and separates them from internal R1–R10 resources. It is not a finalized species/pathway specification. The next audit pass is the genome/capability and actual-definition crosswalk; exact chemical forms, elemental ratios, rates and numerical values remain open.

The [Transformation-Category and R1–R10 Relationship and Equation Audit](research/TRANSFORMATION-CATEGORY-R1-R10-RELATIONSHIP-AND-EQUATION-AUDIT.md) now establishes the shared state domains, resource-balance equations, ATP accounting, material conservation, feasibility/atomicity constraints and the definition-by-definition mapping template. The next action is canonical read-back and population of that matrix; no D-number functions or per-definition equations have been invented.


## 2026-12-02 approval — per-patch water depth and connected-water equalization

The lake-like environment uses one aggregated water column per 2D hex patch, with nonuniform patch-specific water depth and bed elevation. Connected water-bearing patches exchange water across adjacent edges and tend toward equal water-surface elevation; local depths and volumes may differ. Bathymetry is model-configured rather than sourced from exact real-lake depth measurements. Internal transfers conserve total water in a closed world. The equalization target is approved; bathymetry schema and water-flow mechanics remain open. See [Environment-First Blueprint](ENVIRONMENT-FIRST-BLUEPRINT.md) and [Environmental Model and Generation Specification](STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md). Runtime water flow is not Step 0.1 implementation work.


## 2026-12-02 approval — environmental material catalogue and composition framework (Levels 1–11)

**Scientific status:** The conceptual decisions below are ESTABLISHED by explicit user approval. **Implementation status:** Documentation recorded; schema implementation and research-backed composition values are not thereby complete. The tldraw board update is pending access and is not claimed as synchronized.

- [x] Level 1 — Define environmental base material families, separate from internal R1–R10 resources. [Blueprint §10.1](ENVIRONMENT-FIRST-BLUEPRINT.md#10-approved-environmental-material-catalogue-and-composition-architecture--levels-111-2026-12-02) · [Specification §11](STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md#11-approved-environmental-material-catalogue-and-recipe-generation-framework--levels-111)
- [x] Level 2 — Define reusable basic environmental composite families.
- [x] Level 3 — Define higher-level environmental formations and distributions.
- [x] Level 4 — Define patch coexistence domains and prevent double-counting water/material inventories.
- [x] Level 5 — Establish patch material accounting descriptors: identity, composition, quantity, physical state, location and organism-relative usability.
- [x] Level 6 — Approve eight reusable environmental material recipe templates.
- [x] Level 7 — Approve patch-level, regional and procedural recipe assignment methods.
- [x] Level 8 — Approve six representative patch-profile templates.
- [x] Level 9 — Establish heterogeneous spatial transition principles, adjacent material-specific transfer and conservation constraints.
- [x] Level 10 — Establish the conceptual initial-environment generation order.
- [x] Level 11 — Distinguish core biological inputs, environmental structure/context materials and conditional materials.

**Checklist interpretation:** The boxes above record approval and documentary capture of conceptual decisions only. They do not indicate that field-level schemas, recipe allocation algorithms, numeric profiles, runtime environmental processes or tests have been implemented or verified. See the [Decision Status Register](DECISION-STATUS-REGISTER.md), [Environment-First Blueprint](ENVIRONMENT-FIRST-BLUEPRINT.md) and [Step 0.1 specification](STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md).

**Next research activity:** Begin numerical composition research and calibration for the eight approved recipes. Preserve lake/reservoir provenance, analytical comparability and uncertainty. No numerical baseline or recipe proportions are approved yet. Tldraw synchronization/read-back remains pending.


## Level 12 research checklist — approvals recorded (2026-12-02)

- [x] Recipe 1 — Typical lake water: conceptual background composition and accounting distinctions approved; numerical baseline remains open.
- [x] Recipe 2 — Nutrient-bearing water: additive nutrient-enrichment structure approved; availability and total-versus-dissolved distinctions retained.
- [x] Recipe 3 — Suspended particulate mixture: mineral, organic detrital, biological particulate and aggregate categories approved, subject to evolutionary-origin rule.
- [x] Recipe 4 — Mineral lakebed sediment: four mineral groups approved; particle size remains a descriptor.
- [x] Recipe 5 — Mixed lakebed sediment: mineral, coarse/fine organic and organomineral categories approved, subject to evolutionary-origin rule.
- [x] Recipe 6 — Organic-rich sediment: revised as an emergent formation, not a required/pre-populated initial recipe.
- [x] Governing rule: all biological organic matter must originate from organisms in the simulated evolutionary tree; external/pre-existing biological biomass and detritus are excluded from the initial environment.
- [x] Recipe 7 — Shoreline substrate: four mineral substrate components and shoreline-state/transfer rules approved.
- [x] Recipe 8 — Carbonate-rich sediment: conditional geological/abiotic carbonate components approved; biological carbonate remains subject to the evolutionary-origin rule.
- [x] Governing evolutionary-origin rule: biological carbonate (e.g. shells/skeletal material) may enter only through organisms in the simulated evolutionary tree; initial external biological material remains excluded.
- [ ] Numerical composition research and calibration for all eight approved recipes: pending.
- [ ] Tldraw board synchronization/read-back: pending.

All eight Level 12 recipe assessments are conceptually approved. These checkmarks record approval/documentation only, not numerical calibration, implementation, or runtime validation.



## 2026-12-02 session reconciliation — current research and synchronization position

**Review record:** See [AUD-054 in the cross-artifact audit](STEP-0.1-CROSS-ARTIFACT-AUDIT.md#aud-054--2026-12-02-session-wide-decision-and-documentation-reconciliation). The approvals below were already captured in the active-branch scientific documents; this entry consolidates their checklist interpretation and immediate next gate.

### Approved conceptual environmental specification — documentation recorded

- [x] Lake-like initial reference scenario; lake observations primary, reservoir observations a distinct traceable evidence stratum, river observations comparative only unless constituent-specific comparability supports use.
- [x] Deliberately selected scientifically plausible baseline as the meaning of typical; not a literal global mean or pooled median.
- [x] High-productivity reference character, mixed water-column/sediment/shoreline domains, and essential-only research/model scope.
- [x] One aggregated water column per 2D hex patch; nonuniform local water depth; bed elevation distinct from water depth; connected water-bearing patches tend toward equal water-surface elevation with conservation in a closed world.
- [x] Environmental material catalogue Levels 1–11 and conceptual Level 12 assessment of all eight recipes.
- [x] Biological organic matter must originate within the simulated evolutionary tree; no imported pre-existing biological biomass, detritus, biological waste or biological deposits in the initial environment. Abiotic organic compounds remain distinct and conditionally permitted. Recipe 6 is emergent rather than seeded.

**Interpretation:** These checkmarks mean explicit conceptual approval and documentary capture only. They do not mean numerical composition/calibration, complete initial-world field schema, transport equations/rates, water-flow implementation, material ledger, environmental runtime implementation or validation are complete.

### Transformation-definition and R1–R10 relationship audit — next research gate

- [x] Common accounting framework recorded in [Transformation-Category and R1–R10 Relationship and Equation Audit](research/TRANSFORMATION-CATEGORY-R1-R10-RELATIONSHIP-AND-EQUATION-AUDIT.md).
- [ ] Inventory actual individual transformation definitions from the authoritative specification and record their real identifiers/source locations and versions.
- [ ] Read back and verify canonical R1–R10 definitions and their accounting boundaries.
- [ ] Map each actually identified individual definition to the relevant R-types and state domains; do not assume a fixed count or one-to-one mapping.
- [ ] For each actual definition, record material inputs/outputs and source domains, constituent changes, R-pool deltas, structure/information effects, ATP effect, capabilities, conditions, capacity and lifecycle relevance.
- [ ] Distinguish balanced stoichiometry/state transitions from kinetic laws, rate parameters and calibration.
- [ ] Build the dependency graph and reconcile environmental input requirements only after the actual definitions have been inventoried and mapped.

**Source boundary:** The consolidated foundations page establishes the seven categories, shared contract and R1–R10 identities. The live board's Step 7.10.9 and Step 7.11B.3O separately establish the ten initial-profile definitions D1–D10, mapped to canonical mvs.* IDs. Do not infer a universal fixed count. The board remains the scientific authority.

### Remaining environment research and implementation work

- [ ] Research and calibrate the eight approved environmental recipes using traceable lake-primary/reservoir-distinct evidence; retain uncertainty and comparability limitations.
- [ ] Resolve recipe proportions, initial material quantities and patch distributions without treating templates as mandatory contents.
- [ ] Complete field-level environmental schema and provenance coverage; do not invent unresolved numerical defaults.
- [ ] Specify bathymetry representation, model-relative vertical datum, water-flow/equalization mechanics, wetting/drying and numerical stability separately from the approved high-level behavior.
- [ ] Keep environmental material redistribution, boundary exchange, physical movement and all associated conservation/ledger execution as unimplemented until their contracts and verification are complete.
- [ ] Complete board↔register↔roadmap↔specification read-back when board access is restored.

**Branch note:** The working documentation reviewed for this session is on `implementation/step-0-foundation`. The repository default branch `main` does not yet contain the active documentation set. This roadmap is not a claim that the two branches have been merged.


## Transformation architecture and matrix workstream — approved 2026-12-03

**Governing decisions:** EVO-TRANS-001, EVO-TRANS-HIER-001, EVO-MAT-001, EVO-MAT-002, EVO-ENER-001, EVO-EVOL-001. **Board locations:** 02 — Shared Material System (shape:evosim-material-provenance-002); 03 — Reactions Foundation (shape:evosim-transformation-hierarchy-001, shape:evosim-transformation-hierarchy-contract-001, shape:universal-transformation-specification-draft, shape:reaction-resource-matrix-draft); 14.4–14.5 — Transformations & Processes (Step 7.4 and Step 7.5 cards; ten named initial-MVS definitions). **Contracts:** [Shared Material and Transformation Architecture](research/SHARED-MATERIAL-AND-TRANSFORMATION-ARCHITECTURE.md), [Transformation Matrix Register](research/TRANSFORMATION-MATRIX-REGISTER.md), [Category × R1–R10 Audit](research/TRANSFORMATION-CATEGORY-R1-R10-RELATIONSHIP-AND-EQUATION-AUDIT.md). **Implementation:** scientific documentation only at this stage; no biological transformation engine implementation is claimed. **Verification:** board read-back and cross-artifact documentation check; no runtime/CI verification implied.

- [x] Record the approved three-level hierarchy: fundamental transformations → composite transformations → biological processes. Keep hierarchy levels distinct from the seven functional categories and preserve one shared Transformation Engine. **EVO-TRANS-HIER-001**
- [x] Record the evolutionary-tree provenance requirement for biological organic matter; exclude external/pre-existing biological biomass and detritus while preserving the conditional allowance for scientifically justified abiotic organic compounds. **EVO-MAT-002**
- [x] Reconcile the live board's ten named initial-MVS transformation definitions D1–D10 to their canonical mvs.* IDs; do not infer a universal fixed rule count.
- [x] Create a linked transformation matrix register with separate hierarchy levels, definition identity, category, inputs/outputs, R1–R10 links, dependencies/capabilities, ATP, conditions, kinetics, accounting and status fields.
- [x] Classify the initial-profile definitions against EVO-TRANS-HIER-001: D1–D7 are fundamental transformation definitions; D8–D10 are biological ProcessDefinitions. Preserve source IDs/version history; canonical ProcessDefinition identity migration remains a separate contract task.
- [~] Extract each definition's inputs, outputs, intermediates, residuals, ATP effects, capability/machinery requirements and operating conditions from its full board card. Initial high-level extraction is recorded in the Transformation Matrix Register; complete definition-by-definition detail and validation remain open.
- [~] Populate the named-definition × R1–R10 direct-effect matrix; a first-pass D1–D10 relationship table is now recorded. Distinguish consumed, produced, moved, assembled, recovered, unchanged and unknown; verify every entry against the complete definition cards.
- [~] Audit dependency/prerequisite relationships, machinery and structural dependencies. The board's workload-level dependency crosswalk (D1→D2→D3; D4→D5→D6→D7; D8; D9; D10) is recorded. Definition-level capabilities, machinery, structural dependencies and concurrency remain open. D1–D10 are transformation identifiers, not dependency-type labels.


- [x] **Classification decision approved:** D1–D7 are fundamental transformation definitions (D5–D7 require configured route/target instances); D8–D10 are biological ProcessDefinitions. D2 remains aggregate unless internal stages are explicitly modeled. Preserve source identifiers and versions; do not invent canonical ProcessDefinition IDs or perform schema migration without a separate Step 7.5 identity contract. See [Transformation Matrix Register §10](research/TRANSFORMATION-MATRIX-REGISTER.md#10-approved-initial-profile-hierarchy-classification--user-approval-2026-12-03). **[EVO-TRANS-HIER-001, EVO-TRANS-001]**
- [ ] Identify composite sequences and biological ProcessDefinitions; verify that all steps use the shared engine and that complete sequence accounting closes.
- [x] Resolve D8 process decomposition: approved as one ProcessDefinition with four configurable modes (baseline maintenance, condition-triggered repair, component replacement, turnover/dismantling). Each mode invokes underlying fundamental transformations; separate process identities are not created by default.
- [ ] Reconcile biological organic inventory candidates against EVO-MAT-002 provenance. No external/pre-existing biological biomass or detritus may enter the initial world; abiotic organic compounds require scientific justification and explicit distinction from biological material.
- [ ] Derive or validate definition-specific equations only where the source provides a sufficient accounting basis; leave unsupported stoichiometry, coefficients, ATP costs/yields, rates and capacities UNDECIDED.

**Current status:** hierarchy classification and provenance decisions recorded; D1–D10 hierarchy crosswalk synchronized; matrix structure and initial named-definition inventory recorded. Definition-level relationship population, concrete route/target recipes, typed dependency edges and canonical ProcessDefinition identity migration remain open. This is a scientific specification workstream, not proof of biological implementation or Step 0.1 completion.


### D5 — constituent-processing family structure (STRUCTURE APPROVED 2026-12-03)

D5 is structured into three independently configurable families: nitrogen (N), phosphorus (P) and sulfur (S). Each may contain multiple source-specific routes where supported by the organism's inherited capabilities. Sulfur is configured only where required by the organism's composition/functions. The next work is to establish compatible environmental source forms and route inputs/outputs, followed by intermediate mappings and constituent conservation. Specific pathways, chemical forms, equations, ATP costs/yields and kinetics are not yet approved.


### D1–D10 abstract transaction reconciliation — NEXT PRIORITY (APPROVED ORDER)

Before source-specific chemistry or material compatibility work, complete an abstract transaction pass across D1–D10. Establish for each definition/process request its abstract inputs and outputs, inventory ownership/debit-credit rules, conserved constituents, unchanged material, structural/information effects, energy-accounting interface, typed prerequisites, capacity/condition boundaries, failure/incomplete outcomes and dependencies/order. Then check the entire chain for consistent handoffs, no unexplained creation/loss, no double counting and no incompatible inventory ownership.

Only after the abstract flows agree should the project map candidate materials and source forms to transactions, beginning with compatibility assessment. The five candidate environmental nitrogen classes (ammonium/ammonia, nitrate, nitrite, dissolved organic nitrogen, particulate/bound nitrogen) are approved for later assessment, not presumed usable. Do not progress into detailed pathways, stoichiometry, coefficients, ATP costs/yields or kinetics simply to populate the matrix.

### D4 inventory representation — APPROVED

Use one authoritative acquired-material inventory for D4. Track constituent identity and quantities as accounting metadata/views, never as duplicate spendable stocks. D5 must explicitly account for selected and non-selected constituents across products, retained material and residuals. This decision resolves the D4 inventory representation question in the abstract transaction-flow draft.


### D2 product inventory — APPROVED 2026-12-03

D2 credits its product to an explicit organism-associated product inventory, separate from R1–R10. D3 debits that same inventory when releasing product to the environmental destination inventory. Product remains organism-associated between transactions; accumulated product is state and may constrain further D2 activity through validated prerequisites. No numerical capacity threshold or D3 energy-coupling rule is established. See the Transformation Matrix Register §10.5.2.


### D5 source-constituent conservation — APPROVED 2026-12-03

For every D5 processing transaction, account for all constituents in the debited acquired source material. Route-used constituents enter declared products/intermediates; unused constituents remain in retained material or explicitly accounted coproduct/residual inventories. Debit the source once and avoid duplicate constituent stocks. Specific chemistry and quantitative recovery remain open. See Transformation Matrix Register §10.5.3.



### D6 synthesis accounting — APPROVED 2026-12-03

For each successful D6 synthesis transaction, debit only the quantities actually consumed, credit the complete declared product, and explicitly account for coproducts/residuals. Unconsumed inputs remain in their original authoritative inventories. An incomplete or unsuccessful synthesis does not create a completed product. Enforce the shared atomic-commit boundary: no partial debit or credit. This does not establish target recipes, input identities, stoichiometry, ATP effects, kinetics or partial-progress semantics. See Transformation Matrix Register §10.5.4.



### D7 assembly accounting — APPROVED 2026-12-03

D7 evaluates completion feasibility before commit. Successful assembly debits required free-material inputs and credits the completed structure atomically. Failed, rejected or deferred assembly produces no partial authoritative changes; unused materials remain in their original inventories. A partially assembled structure is valid only if explicitly defined and independently accounted as an intermediate state. Later assembly must account for existing intermediate structure and incorporated material without double-counting. Specific recipes, identities, quantities, ATP effects and kinetics remain open. See Transformation Matrix Register §10.5.5.



### D8 multi-operation maintenance — APPROVED 2026-12-03

Each underlying D8 operation uses the shared atomic transaction contract; the whole maintenance episode is not automatically atomic. Previously committed operations remain valid after later failure. D8 re-evaluates current state before continuing and tracks succeeded, failed, deferred and outstanding operations. Reversal requires a separately valid transformation; implicit rollback is not assumed. Applies to all four D8 modes. See Transformation Matrix Register §10.5.6.



### Genome → D8–D10 → D1–D7 control architecture — APPROVED 2026-12-03

The genome encodes biological capabilities, D8–D10 ProcessDefinition configurations, regulatory logic and relevant parameters. D8–D10 respond to organism state and environmental conditions and coordinate requests for D1–D7. D1–D7 perform fundamental transformations through the shared mechanism. The Core Simulation Engine retains universal scheduling, validation, arbitration and atomic commitment. Genome evolution can change biological capabilities and process regulation without changing universal transaction mechanics. Detailed genome schema, gene-to-process mapping and algorithms remain open. See Transformation Matrix Register §10.5.7.



### D9 replication and offspring-establishment accounting — APPROVED 2026-12-03

Each D9 operation is atomic; the complete replication/establishment process is not automatically atomic. Committed work remains accounted for after later failure; no implicit rollback or silent discard. D9 tracks applicable copying, material allocation, assembly and establishment states. Offspring success is credited only after declared establishment requirements are satisfied. Incomplete attempts retain committed material and structure accounting; continuation re-evaluates current state. Specific mechanisms, ratios, order, viability criteria and retry policies remain open. See Transformation Matrix Register §10.5.8.



### D10 net-growth accounting — APPROVED 2026-12-03

Growth is credited only for a net increase in valid, functioning biological structure. Underlying operations are atomic, but the whole growth episode is not automatically atomic; committed operations remain valid after later failure. Incorporated material leaves free pools once. Maintenance, repair and replacement are not automatically growth. Incomplete construction is not completed growth and is represented only as an explicitly defined, independently accounted intermediate state. D10 re-evaluates actual state after each commit. Quantitative metrics, validity criteria, rates and detailed representations remain open. See Transformation Matrix Register §10.5.9.



### D1–D10 abstract transaction consistency audit — 2026-12-03

The approved abstract rules are consistent for inventory ownership, transfer/conversion boundaries, constituent conservation, process-versus-transaction responsibilities, per-operation atomicity and genome/engine separation. The operation architecture remains open because three lower-level capabilities are not mapped to explicit atomic operations: heritable-information copying/variation for D9, structural deconstruction/recovery for D8, and structural-loss/degradation accounting needed for D10 net growth. D9 parent/candidate-offspring ownership, process execution-state semantics, non-D1/D2 ATP effects and genome mapping also remain unresolved. Resolve operation coverage before material-specific equations. See Transformation Matrix Register §10.6.



### D9 heritable-information copying — APPROVED 2026-12-03

D9 must request an explicit atomic information-copying transformation. It reads a valid heritable template and produces a separately accounted copied heritable state. This information-state operation is distinct from synthesis of its physical carrier/material. Variation is allowed only through explicitly configured rules. The operation commits atomically through the shared transformation mechanism; D9 coordinates the request and does not directly mutate authoritative heritable state.

Do not assign a new operation identifier or presume copying chemistry, fidelity, mutation rules, physical carrier synthesis, allocation, operation order, ATP effects or runtime schema. See Transformation Matrix Register §10.7.


### AUD-078 — Expanded decision restatement (same approved copying contract)

D9 requests an explicit, independently defined atomic information-copying transformation. It reads a valid heritable template and produces a separately accounted copied heritable state. Information copying is distinct from synthesis of its physical carrier/material. Variation is allowed only through explicitly configured rules. The information-state change commits atomically; D9 does not directly mutate heritable state or bypass the shared transformation mechanism. No identifier, molecular mechanism, sequence representation, mutation model, error rate, physical-material requirements or parent/offspring allocation policy is implied. See Transformation Matrix Register §10.7.



### D8 structural deconstruction and recovery — APPROVED 2026-12-03

D8 requests a distinct atomic structural-deconstruction transformation. The operation removes an eligible incorporated structure/component from valid structural state, removes its material from structural accounting exactly once, and explicitly accounts for recovered material and unrecovered residuals. Structural-state and material-accounting changes commit atomically. D8 does not directly mutate state. Deconstruction is not assumed to be D7 in reverse.

No operation identifier, material identities, recovery fractions, chemistry, triggers, sequencing, ATP effects or kinetics are assigned. Whether this operation also covers spontaneous structural loss/degradation for D10 remains undecided. See Transformation Matrix Register §10.8.


### D10 structural-loss accounting — APPROVED 2026-12-03

Every reduction in valid, functioning biological structure requires an explicit, independently accounted atomic structural-loss operation. It identifies the affected structure/component, updates structural state atomically, accounts for resulting material disposition (including recovered material and residuals as applicable), and provides the loss information D10 needs to evaluate actual net structural change rather than gross additions alone. D8 deconstruction may serve where its semantics fit; deliberate deconstruction and spontaneous degradation/other loss are not presumed identical. Do not leave invalid structure counted as functioning biomass. Operation identity, chemistry, triggers, recovery fractions, material identities, sequence, ATP effects, kinetics and quantitative growth metrics remain open. See Transformation Matrix Register §10.9.


### D1–D10 operation-coverage re-audit — 2026-12-03

The D9 heritable-information-copying, D8 structural-deconstruction/recovery and D10 structural-loss operation-coverage gaps are closed at the abstract contract level. All three decisions retain the shared atomic transaction boundary; D8–D10 remain genome-configured coordinating ProcessDefinitions and do not directly mutate authoritative state. This does not complete Step 0.1 or the transformation matrix. Remaining work includes D9 parent/offspring ownership, Core Simulation Engine process execution-state/retry/resumption semantics, unresolved ATP effects, detailed genome mapping, operation identities, material-specific pathways and quantitative parameters. See Transformation Matrix Register §§10.7–10.10 and audit AUD-081.
### D9 parent/offspring state and inventory ownership — APPROVED 2026-12-03

The parent's heritable information, structures and material inventories remain authoritative. Copied heritable information and candidate-offspring structures/materials are separately accounted for. Information copying does not duplicate physical inventory; candidate material must be acquired or transferred through valid transactions, debiting the source and crediting the destination exactly once. An incomplete candidate is not an established organism. Establishment is an explicit transition after declared requirements are met, giving the offspring its own authoritative state and inventories. Failure preserves all previously committed transactions; no implicit rollback, disappearance or automatic return to the parent occurs.

This is an ownership/accounting contract, not a mechanism or quantitative specification. Copying/allocation mechanisms, quantities, ratios, sequence, viability criteria, schema, retry policy, physical carrier synthesis and ATP effects remain open. Each underlying operation remains atomic; D9 as a complete process is not automatically atomic. See Transformation Matrix Register §10.11 and audit AUD-082.
### Core Simulation Engine process execution lifecycle — APPROVED 2026-12-03

Track each D8–D10 ProcessDefinition independently from its underlying atomic operations using these abstract states: **Pending**, **Evaluating**, **In progress**, **Deferred**, **Interrupted**, **Completed** and **Failed**. Preserve committed operation history and effects regardless of later process deferral, interruption or failure. Process-state metadata does not mutate authoritative biological/material state or make a multi-operation process atomic. Resumption and retry must re-evaluate actual current state and must not repeat committed effects or assume uncommitted proposals occurred. Credit completion only when the declared process objective is satisfied.

The transition graph was subsequently approved in AUD-084 and Transformation Matrix Register §10.13. Triggers, scheduling, persistence, timeout behavior, retry limits/backoff, failure taxonomy, cancellation, concurrency and implementation algorithms remain open. See Transformation Matrix Register §10.12 and audit AUD-083.


### Approved — abstract process-state transition structure (2026-12-03)

**Recorded in:** Transformation Matrix Register §10.13; Decision Status Register; Step 0.1 Cross-Artifact Audit AUD-084; tldraw Transformations & Processes board.

The Core Simulation Engine process lifecycle now has an approved abstract transition graph: Pending → Evaluating; Evaluating → In progress, Deferred, Completed or Failed; In progress → Evaluating, Deferred, Interrupted, Completed or Failed; Deferred → Evaluating; Interrupted → Evaluating; Failed → a new execution attempt subject to re-evaluation; Completed is terminal for that execution record. A new attempt preserves the prior failed attempt and its committed history. A completed record does not prevent a later independent invocation.

The transition graph is orchestration metadata only. Underlying operations remain individually atomic through the shared transaction mechanism; D8–D10 processes are not process-wide atomic. Committed effects persist. Deferred/interrupted work and new attempts require re-evaluation against current authoritative state.

**Still open:** transition triggers, scheduling, persistence schema, timeout/cancellation semantics, retry limits/backoff, failure taxonomy, concurrency/locking and process-attempt identity. This documentation decision does not establish implementation or CI verification. Step 0.1 and the full matrix remain incomplete.


### Approved — ProcessDefinition, ProcessExecution and ExecutionAttempt identity (2026-12-03)

**Recorded in:** Transformation Matrix Register §10.14; Decision Status Register; Step 0.1 Cross-Artifact Audit AUD-085; tldraw Transformations & Processes board.

The identity model separates (1) a versioned, genome-configured **ProcessDefinition**, (2) a uniquely identified **ProcessExecution** representing one invocation and pinning the exact definition version/configuration used at its start, and (3) uniquely identified **ExecutionAttempts** representing individual efforts within that invocation. The seven approved lifecycle states apply to each ExecutionAttempt. Deferred/interrupted work resumes under the same attempt after re-evaluation. Failure preserves the attempt; retry creates a new attempt under the same ProcessExecution. Committed operations link to their originating attempt and authoritative transaction record. Completion closes that invocation; a later independent invocation receives a new ProcessExecution identity.

This is an abstract identity/traceability contract, not a database schema or implementation decision. It preserves operation-level atomicity, process-level non-atomicity and authoritative state ownership.

**Still open:** persistence representation, identity encoding, scheduling, triggers, cancellation/timeouts, retry limits/backoff, failure taxonomy, concurrency/locking and concrete schema. No implementation or CI verification is established. Step 0.1 and the full matrix remain incomplete.


### Approved — operation-request identity, transaction identity and idempotency (2026-12-03)

**Recorded in:** Transformation Matrix Register §10.15; Decision Status Register; Step 0.1 Cross-Artifact Audit AUD-086; tldraw Transformations & Processes board.

Every underlying operation request has a unique stable OperationRequest identity, distinct from the operation definition, originating process/attempt and transaction/commit. Each successful authoritative state change has its own transaction identity linked to exactly one request. Process-originated requests trace through ProcessExecution and ExecutionAttempt. Repeated delivery of the same request cannot produce a second committed effect; duplicate deliveries reference the existing outcome/transaction. Concurrent duplicates must not both commit, with duplicate detection and commit forming one atomic correctness boundary. Request semantic content is immutable; materially changed requests require new identities. Unchanged deferred/interrupted requests retain identity. New attempts inspect request/transaction history rather than replaying old requests automatically.

This is an abstract identity/idempotency contract, not an implementation or persistence-schema decision. It preserves the shared atomic transaction boundary and D8–D10 process-level non-atomicity.

**Still open:** ID generation/encoding, payload canonicalization/fingerprinting, deduplication horizon, concurrency mechanism/locking, transaction-log schema, crash recovery, indeterminate commit acknowledgements, external side effects and concrete retry policies. No implementation or CI verification is established. Step 0.1 and the full matrix remain incomplete.


### Approved — authoritative operation-request outcomes (AUD-087, 2026-12-03)

**Recorded in:** Transformation Matrix Register §10.16; Decision Status Register; Step 0.1 Cross-Artifact Audit AUD-087; shared material/transformation architecture §6.

The five request outcomes are Committed, Rejected, Deferred, Failed and Indeterminate. OperationRequest identity/disposition, OperationExecution history/diagnostics and Transaction/Commit existence are separate. Committed is terminal and references exactly one successful transaction. Rejected has no effect; a materially corrected operation is a new request. Deferred may be reevaluated under the same unchanged request identity. Failed is retryable under the same identity only after authoritative history confirms no commit. Indeterminate blocks blind retry until transaction history is reconciled. Evaluation errors are execution diagnostics, not a sixth request outcome; classify as Failed only when no commit is established, otherwise Indeterminate.

This preserves AUD-084 attempt lifecycle, AUD-085 process/attempt identity, AUD-086 request idempotency, the shared atomic operation boundary and D8–D10 process-level non-atomicity. No partial authoritative effects are permitted for noncommitted outcomes; earlier commits within a multi-operation process remain valid.

**Still open:** failure/diagnostic taxonomy, retry limits/backoff/scheduling, cancellation/timeouts, transaction-log schema, commit reconciliation and crash recovery, acknowledgement handling, concurrency/locking, persistence and implementation. No implementation or CI verification is established. Step 0.1 and the full transformation matrix remain incomplete.


**Newly identified follow-up:** Define the traceability relationship when a Failed OperationRequest retains its identity but a retry occurs under a new ExecutionAttempt; preserve originating-attempt provenance and do not invent reassignment semantics. Also define the request disposition after Indeterminate is reconciled and no commit is found. These belong with the authoritative transaction-reconciliation contract and remain undecided.


### Cross-artifact reconciliation — process and request contract scope (2026-12-03)

The later approved decisions AUD-084–AUD-087 supersede earlier roadmap statements that the process transition graph, process/attempt identity, operation-request identity or authoritative request outcomes were still undecided. The seven-state lifecycle and transition graph apply to ExecutionAttempt; ProcessDefinition → ProcessExecution → ExecutionAttempt is the identity hierarchy; OperationRequest identity/idempotency and the five request outcomes are established at the abstract contract level. Older Step 7.5.7 scheduler labels and Step 7.4.6 evaluation results remain subordinate layers, not competing lifecycle/outcome sets. See Transformation Matrix Register §10.17 and Step 0.1 Cross-Artifact Audit reconciliation record. Transaction reconciliation/recovery protocol and implementation details remain open.


## EVO-WORLD-002 — uniform patch depth and stacked 3D world (approved 2026-12-04)

The spatial architecture decision is approved and documented. This is a specification change, not completed code implementation.

- [ ] Reconcile the canonical World/Patch schema to patch identity (q,r,k), shared uniform depth h, explicit finite 3D patch membership, and variable stack count by horizontal column.
- [ ] Reconcile environmental water-depth/bathymetry: supersede continuous nonuniform per-patch depth; retain water-surface equalization only as a high-level target pending discrete-layer mechanics.
- [ ] Specify vertical adjacency, layer/column footprint rules, gaps/overhangs, top/bottom and lateral boundaries, and 3D organism footprint/movement contracts.
- [ ] Specify cross-layer transport/diffusion and water-flow rules with explicit conservation, capacity, rates, energy coupling and time integration before implementation.
- [ ] Extend immutable configuration, validation, event/ledger and checkpoint/persistence schemas for layered worlds and migration/versioning.
- [ ] Extend visualization/inspection to show vertical columns and layer-aware organism/environment state.
- [ ] Add geometry, adjacency, occupancy, movement, transport, conservation, determinism and persistence tests after the contracts are approved.

The initial single-cell MVS uses one patch depth. Additional layers are not required for initial viability. No numerical h/d, dynamic layer-creation mechanism, genome control of layer count or implementation completion is implied.


## BCC31 — T0 founder manifest field-to-gate audit (2026-12-04)

[BCC31](research/BALANCED-CLOSURE-CYCLE-31-T0-FOUNDER-MANIFEST-FIELD-AUDIT.md) maps the BCC3 founder checklist onto the Step 0.1 configuration implementation and BCC30's D1/D2 gates. The existing founder manifest is a requirements checklist, not a populated/executable profile. Immutable configuration already represents versioned run/profile provenance, finite world/patch inventories, material catalog/composition primitives, environmental conditions/phase-volume metadata and the initial-placement ownership contract; full profile inventory/composition provenance and end-to-end placement materialization remain partial. Organism-owned R1–R10/acquired-material pools, ATP reserve/ledger, aggregate structure/machinery state, information payload/carrier and biological runtime are not implemented.

**Disposition:** keep configuration, founder-owned runtime state and post-T0 operation effects separate. D1 still requires a seeded passive realizer, finite local glucose, supported gradient/capacity, R6 and atomic execution. D2 separately requires all co-inputs/cofactors, finite ATP reserve/ledger and explicit lactate disposition. At least one ordinary D8-coordinated maintenance action remains necessary for M1 continuity. No quantities, routes or checklist completions are added by BCC31.

## BCC32 — minimum aggregate founder-state ownership and initialization (2026-12-04)

[BCC32](research/BALANCED-CLOSURE-CYCLE-32-MINIMUM-FOUNDER-STATE-OWNERSHIP-AND-INITIALIZATION.md) defines the minimum organism-owned state root and its T0 initialization boundary. Organism owns aggregate biological state, pools, one ATP reserve and authoritative spatial state; Environment owns patch inventories/conditions/boundaries and occupancy projection. SimulationState aggregates both; only the BCC21/AUD-089 coordinator commits cross-owner effects. Initialization consumes existing configuration plus a founder seed declaration, validates/stages all founders and occupancy, and publishes all-or-none without hidden biological effects. D1 patch glucose transfers equally into R6 with ATP delta zero and no shadow acquired-material credit; D2 remains separately gated. Snapshot/restore and schema evolution must include organism roots and occupancy consistency. This is a specification, not implementation; no checklist item or M1 viability status changes.

## BCC33 — source-level founder-state implementation map (2026-12-04)

[BCC33](research/BALANCED-CLOSURE-CYCLE-33-SOURCE-LEVEL-FOUNDER-STATE-IMPLEMENTATION-MAP.md) identifies reusable Rust primitives and the missing organism-state/initializer boundary. Reuse existing typed IDs, run/profile pins, World/patch lookup, OrganismSpatialState, SpatialOccupancy, MaterialInventoryEntry and MaterialQuantity/SI wrappers. Add only a compact organism state module and staged all-or-none founder initialization after exact field contracts are traced. Before persisting organism state, resolve the current coupling between STATE_SCHEMA_VERSION and EnvironmentConfiguration/RunConfiguration schema; define distinct snapshot/environment schema compatibility. No Rust source changed and no checklist item completed.

## BCC34 — Version-domain and founder-manifest contract — 2026-12-04
See `docs/research/BALANCED-CLOSURE-CYCLE-34-INDEPENDENT-SCHEMA-DOMAINS-AND-FOUNDER-MANIFEST.md`. Environment-configuration and persisted-snapshot schemas have independent owners, support constants and validation; RunConfiguration retains the environment schema pin only. Founder declaration sections and no-duplicate ownership rules are reconciled. Exact R1–R10 type/basis trace, ATP semantics, founder values, Rust state/initializer and snapshot integration remain open. No checklist completion count changes; no Rust implementation or M1 viability claimed.


BCC34 SOURCE IMPLEMENTATION UPDATE — 2026-12-04
Canonical record: `docs/research/BALANCED-CLOSURE-CYCLE-34-INDEPENDENT-SCHEMA-DOMAINS-AND-FOUNDER-MANIFEST.md`. Initial Rust correction now separates `ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION` from `SIMULATION_SNAPSHOT_SCHEMA_VERSION`; `SimulationConfig` validates the former, snapshot initialization/restore validate the latter, and `RunConfiguration::environment_schema_version()` retains only the environment pin. Restore now checks run/environment pin agreement without equating it to snapshot schema. Regression test explicitly retains a supported snapshot schema while testing a mismatched environment pin. CI push run #47456169145 was queued for commit `6fd2f42ccc295ee17b8dfa741f6af9ee50986473`; outcome pending and no tests are claimed passed. Founder R1–R10 type/basis trace and biological state/initializer remain open. This supersedes any earlier BCC34 note saying no source changes; no checklist completion or M1 viability status changes.


CI VERIFICATION FOLLOW-UP — BCC34 SOURCE IMPLEMENTATION — 2026-12-04
Push run #47456169145 (code commit `6fd2f42ccc295ee17b8dfa741f6af9ee50986473`) and documentation sync run #47456246015 both completed with Rust engine and GUI typecheck/build jobs reporting failure. Both runs expose null step lists and null job-log URLs. The failing command, whether compilation/tests began, and the cause remain unknown. No test/build pass or specific source defect is established. CI observability remains blocked; retrying without diagnostics would not resolve the cause. Source changes are on `implementation/step-0-foundation`; PR #3 remains open/unmerged and its head is separate. No checklist completion or M1 viability status changes.


BCC34 RESOURCE IDENTITY CROSSWALK CORRECTION — 2026-12-04
Direct read-back of the authoritative Materials — Resource Families & Accounting board card closes the R1–R10 functional identity mapping. R1 water; R2 amino-acid building blocks; R3 functional proteins; R4 lipid precursors; R5 functional lipids; R6 usable carbohydrates; R7 stored carbohydrates; R8 structural carbohydrates; R9 information-material precursors; R10 heritable information-bearing material/state. ATP remains separate. BCC25's proteinogenic L-amino-acid demand is input demand for R3 machinery and is supplied by R2; it does not redefine R3. R6 and R7 are distinct; R8 is not automatically PG; R9 precursors and R10 physical carrier remain distinct from opaque heritable information content. Functional identities are closed; exact profile-specific quantity bases, typed representations and present/absent/unresolved field semantics remain open. Canonical detail: BCC34 §4.1. This corrects earlier BCC34 synchronization notes that said the remaining pool identities still required source tracing.


## BCC35 — Founder resource quantities and ATP reserve — 2026-12-04
Canonical: `docs/research/BALANCED-CLOSURE-CYCLE-35-FOUNDER-RESOURCE-QUANTITIES-AND-ATP-RESERVE.md`. Resource category is a functional accounting class; each present pool holds catalog-pinned MaterialInventoryEntry values with the material's own MaterialQuantity basis (mol/kg/count). No category-wide unit is assumed and unlike bases are never added. Present, explicit absence, unresolved and present-zero semantics are distinct. ATP is one AtpReserve in mol ATP, separate from R1–R10 and joule accounting; zero is a valid present reserve, not a default. Added `crates/evosim-core/src/organism.rs` with InternalResourceType, ResourcePoolContents, ResourcePoolState and AtpReserve; exported from lib.rs. Tests authored for vocabulary, per-entry bases, presence states, duplicate/empty entries and ATP checked arithmetic; no tests claimed passed because CI diagnostics remain unavailable. Cross-category ownership/material compatibility validation, founder seed wrapper/root/initializer, profile quantities, transaction execution and M1 viability remain open. No checklist completion changes.


BCC35 CI FOLLOW-UP — 2026-12-04: Push run #47457271047, triggered by the new organism resource/ATP module and lib export, completed with Rust engine and GUI typecheck/build jobs both failed. Both jobs expose null step lists and null log URLs. Failing command and whether compilation/tests began are unknown; no passing test/build or source defect is established. CI observability remains blocked. Canonical BCC35 record §9. No checklist completion or M1 viability status change.


## BCC36 — Organism resource aggregate and ownership validation — 2026-12-04
Canonical: `docs/research/BALANCED-CLOSURE-CYCLE-36-ORGANISM-RESOURCE-AGGREGATE-AND-OWNERSHIP.md`. Added `OrganismResourceState` with exactly ten `ResourcePoolState` records in canonical R1–R10 order and one required `AtpReserve`. Construction rejects incomplete/duplicate categories and duplicate material ID/version ownership across R-pools. This closes only internal pool-set completeness and cross-pool uniqueness. Material-to-category compatibility and uniqueness across structures/acquired material remain blocked until those state domains exist. Tests authored, not verified; CI logs unavailable. No complete organism root, founder initializer, checklist completion or M1 viability claim.


BCC36 CI FOLLOW-UP — 2026-12-04: Push run #47457612392, triggered by the OrganismResourceState aggregate/ownership implementation, completed with Rust engine and GUI typecheck/build jobs both failed. Both jobs expose null step lists and null log URLs. Failing command and whether compilation/tests began remain unknown; no passing test/build or source defect established. CI observability remains blocked. Canonical BCC36 §6. No checklist completion or M1 viability status change.




## BCC43 — founder provenance and pinned-catalog closure — 2026-12-05

See [BCC43](research/BALANCED-CLOSURE-CYCLE-43-FOUNDER-PROVENANCE-AND-PINNED-CATALOG-CLOSURE.md). The founder T0 ownership/origin manifest now covers all represented material owners and validates every present material ID/version against the exact run-pinned immutable catalog. Catalog membership is now distinguished from scientific source provenance and M1 profile compatibility. The latter, route/category compatibility, profile-specific T0 quantities, ATP reserve and bootstrap feasibility remain open. Focused tests are authored but unverified. This is later M1 founder scaffolding and does not change Step 0.1 checklist completion or claim a functioning organism.




## BCC44 — M1 founder material-demand and route-interface reconciliation — 2026-12-05

See [BCC44](research/BALANCED-CLOSURE-CYCLE-44-M1-FOUNDER-MATERIAL-DEMAND-AND-ROUTE-INTERFACE-RECONCILIATION.md). This reconciles existing source/target/transaction decisions across R3, PG/R8, membrane/R4–R5, R9/R10, energy and homeostasis. The remaining gap is specific target composition, source acceptance and balanced route instances, not a missing generic transaction category. No checklist completion or M1 viability status changes.




## BCC45 — M1 target-demand and bootstrap dependency closure — 2026-12-05

See [BCC45](research/BALANCED-CLOSURE-CYCLE-45-M1-TARGET-DEMAND-AND-BOOTSTRAP-DEPENDENCY-CLOSURE.md). The existing symbolic R3/PG demand contracts and D1/D2 bootstrap sequence are now reconciled with membrane carbon/redox coupling, source compatibility, FM-11 continuity and the D8 maintenance gate. FM-02/FM-03 remain unranked as first renewal targets. The next work is to resolve only evidence-backed aggregate target composition and source/route data, then close the D1/D2 effect ledger and maintenance child operation. No checklist completion or M1 viability claim is made.




## BCC46 — ExecutionAttempt lifecycle state-machine implementation — 2026-12-05

See [BCC46](research/BALANCED-CLOSURE-CYCLE-46-EXECUTION-ATTEMPT-LIFECYCLE-IMPLEMENTATION.md). The approved seven-state ExecutionAttempt transition relation is now implemented as a pure Rust state machine in `crates/evosim-core/src/execution.rs` and exported from `lib.rs`. Tests are authored but CI provides no inspectable steps/logs; no test pass is claimed. This is the first orchestration primitive only; ProcessExecution identity/history, OperationRequest/OperationExecution/Transaction records, atomic commits, D8 scheduling and biological execution remain open.


## BCC47 — Process execution and ordered attempt history — 2026-12-05

See [BCC47](research/BALANCED-CLOSURE-CYCLE-47-PROCESS-EXECUTION-AND-ORDERED-ATTEMPT-HISTORY.md). Added typed ProcessExecution/ExecutionAttempt identities and in-memory ProcessExecution history pinned to a ProcessDefinition version and owning organism. Attempts receive ordered ordinals; failed attempts remain in history and retries append a new attempt. The approved lifecycle remains metadata-only. Tests are authored but unverified; no checklist completion or M1 viability change.


## BCC48 — Operation request identity and outcome layer — 2026-12-05

See [BCC48](research/BALANCED-CLOSURE-CYCLE-48-OPERATION-REQUEST-IDENTITY-AND-OUTCOME-LAYER.md). Added the OperationRequest identity envelope, process/external origin distinction, five approved authoritative outcomes and conservative handling guards. Full canonical semantic payload, global deduplication, OperationExecution history, transaction reconciliation and atomic commit remain open. Tests are authored but unverified; no checklist completion or M1 viability change.


## BCC49 — OperationExecution append-only history — 2026-12-05

See [BCC49](research/BALANCED-CLOSURE-CYCLE-49-OPERATION-EXECUTION-APPEND-ONLY-HISTORY.md). Added a distinct OperationExecution record linked to one request, optional responsible attempt and required evaluation-context reference. Evaluation/proposal/arbitration/diagnostic/outcome references are retained as ordered append-only events; Committed requires a TransactionId reference. Tests are authored but unverified. Durable history, detailed schemas, transaction records, atomic commit and biological execution remain open.


## BCC50 — Transaction record and request uniqueness index — 2026-12-05

See [BCC50](research/BALANCED-CLOSURE-CYCLE-50-TRANSACTION-RECORD-AND-REQUEST-UNIQUENESS.md). Added a typed Transaction record linking one OperationRequest to its OperationExecution, exact definition version, commit scope, state basis/result, state-change references, conservation references, evidence and order. An in-memory registry rejects duplicate transaction IDs and a second transaction for the same request. This is not an atomic commit engine or durable/concurrency-safe uniqueness mechanism; it does not mutate state or prove evidence. Tests are authored but unverified.


## BCC51 — In-memory atomic commit coordinator — 2026-12-05

See [BCC51](research/BALANCED-CLOSURE-CYCLE-51-IN-MEMORY-ATOMIC-COMMIT-COORDINATOR.md). Added generic `VersionedState<S>` in `transaction.rs`. It validates state-basis/result references and request/execution links, stages the registry and outcome histories, then atomically replaces the in-memory value/revision and associated metadata. Stale-basis and unresolved Indeterminate requests leave state untouched. Tests are authored but unverified. This is not durable/concurrent, not integrated into `SimulationState`, and does not validate biological material/ATP deltas.


## BCC52 — SimulationState biological runtime root integration — 2026-12-05

See [BCC52](research/BALANCED-CLOSURE-CYCLE-52-SIMULATIONSTATE-BIOLOGICAL-RUNTIME-ROOT-INTEGRATION.md). Added `SimulationRuntimeState` owning the World, complete OrganismStateAggregate collection and validated SpatialOccupancy index; replaced SimulationState's separate World field with `VersionedState<SimulationRuntimeState>`; added SimulationState commit delegation; snapshots retain the versioned root. Snapshot schema advanced to 2. Source implemented; tests authored but unverified. Founder publication, movement/update API, domain conservation validation, durable recovery, D1 and M1 viability remain open.


## BCC53 — Exact patch-to-R6 transfer accounting primitive — 2026-12-05

See [BCC53](research/BALANCED-CLOSURE-CYCLE-53-EXACT-PATCH-TO-R6-MATERIAL-TRANSFER-ACCOUNTING.md). Added validated Patch/World inventory replacement, organism R-pool/material replacement, and `SimulationRuntimeState::stage_material_transfer_to_r6`. The candidate effect debits an exact patch material ID/version and typed quantity, credits the same amount directly to R6, records before/after balances, preserves ATP and acquired stock, and leaves the candidate unchanged on validation failure. This is an accounting primitive only: no catalog-semantic glucose check, realizer/gradient/capacity evaluation, request/transaction construction or authoritative commit. Tests authored but unverified; D1 and M1 viability remain open.


**BCC53 follow-up:** Added an end-to-end candidate/commit regression test covering the exact patch debit/R6 credit through VersionedState::commit, including revision, transaction registry and Committed request outcome. It is authored but unverified. Phase-volume reconciliation remains open. Latest CI run #47474650802 again has null steps/logs; no verification claim.


## BCC54 — D1 passive uptake physical-feasibility source audit — 2026-12-05

See [BCC54](research/BALANCED-CLOSURE-CYCLE-54-D1-PASSIVE-UPTAKE-PHYSICAL-FEASIBILITY-SOURCE-AUDIT.md). Source audit confirms current types can represent finite patch inventory, material ID/version/quantity, T/pH/pressure, phase volumes, structure integrity/function and FM realizer class/host/condition. They do not represent the glucose activity/gradient, phase accessibility, selective permeability, passive transport capacity/headroom or approved operating range required by D1. BCC53 closes accounting only. No values or mechanism are guessed; D1 remains blocked pending a minimal evidence-backed feasibility contract.


**BCC54 board-source refinement:** The authoritative D1 card further specifies that the gradient needs an internal *free-glucose* activity/concentration basis; total R6 cannot automatically represent this if it aggregates species. Realized capacity should emerge from expressed transporter abundance, affinity, turnover, selectivity, membrane area/condition and gradient, not an opaque independent cap. Step 7.11B.3's uniform dissolved-glucose concentration rule remains pending a numerical target and actual aqueous volumes. No transporter species or parameter selected.


## BCC55 — D1 passive-uptake evidence contract — 2026-12-05

See [BCC55](research/BALANCED-CLOSURE-CYCLE-55-D1-PASSIVE-UPTAKE-EVIDENCE-CONTRACT.md). Converted the BCC54 source audit into a minimum profile-pinned evidence contract and read-only evaluator specification. D1 remains the approved passive route. Physical uptake must be derived from external and internal free-glucose activity, accessible phases/volumes, membrane area/selectivity, FM-02 expression/abundance and sourced affinity/turnover/response under supported conditions. Total R6 is not internal free glucose; arbitrary capacity is prohibited. Evaluator outcomes are Eligible/Blocked/Unresolved and pin one state revision. No evaluator/runtime fields were added because profile values, source evidence and phase/kinetic semantics remain unresolved. D1 execution and M1 viability remain unproven; no checklist completion.

## BCC56 — Bacterial passive glucose-facilitator evidence screen — 2026-12-05

See [BCC56](research/BALANCED-CLOSURE-CYCLE-56-BACTERIAL-PASSIVE-GLUCOSE-FACILITATOR-EVIDENCE-SCREEN.md). Literature supports *Zymomonas mobilis* Glf as a bacterial facilitated-diffusion glucose-transport archetype, with transport separable from glucokinase. Cross-study substrate-selectivity findings differ and reported kinetic values are assay/system-specific. Glf is not selected for M1; no species, transporter, expression level, membrane area, rate law or numerical parameter is adopted. The evidence narrows the mechanism search but does not enable D1.

## BCC57 — M1 reference-profile and D1 realizer abstraction — 2026-12-05

See [BCC57](research/BALANCED-CLOSURE-CYCLE-57-M1-REFERENCE-PROFILE-AND-D1-REALIZER-ABSTRACTION.md). The Master Charter resolves M1 as a genome-configured heterotrophic-prokaryote reference profile, not a named species. Accordingly, Glf is retained as a mechanistic/calibration precedent only; the runtime realizer should be a generalized profile-configured passive facilitated-transport capability with aggregate expression, selectivity, response/turnover and membrane/gradient traits. No species or numeric parameter is selected. BCC55's evidence contract and read-only evaluator boundary remain in force.

## BCC58 — D1 realizer-trait ownership source map — 2026-12-05

See [BCC58](research/BALANCED-CLOSURE-CYCLE-58-D1-REALIZER-TRAIT-OWNERSHIP-SOURCE-MAP.md). Source inspection maps existing FM-02 class/host/condition/dependencies, generic profile-scoped configuration parameter provenance, opaque R10-linked information, and the unified runtime owner. It finds no separate versioned organism capability/realizer definition, dynamic expression state, distinct external/internal free-glucose state or D1 evaluation context/result. The next schema should add a reusable genome-configured capability/realizer definition rather than D1-specific fields to every FM class; mutable expression and free-glucose state remain organism/world-owned. No code or checklist completion claimed.

## BCC59 — Approved project direction and pre-evolution acceptance

The user approved generalized quantitative/coarse-grained biology, a finite explicit initial environment with no spontaneous material or implicit replenishment, a finite heterogeneous T0 bootstrap stock that cannot replace ongoing environmental acquisition, sustained essential-function maintenance, successful reproduction with viable descendants, and evolution only after reproduction is proven. See [BCC59](research/BALANCED-CLOSURE-CYCLE-59-APPROVED-PROJECT-DIRECTION-AND-PRE-EVOLUTION-ACCEPTANCE.md).

**Milestone interpretation:** preserve M1 = viable self-maintaining founder; M2 = successful reproduction and viable descendant establishment; M3 = evolution. The combined pre-evolution acceptance gate requires M1 and M2. Do not begin M3 before M2 evidence passes. Implementation details within these boundaries are delegated; scientific, biological or scope-changing decisions remain escalated. No existing checklist completion is inferred from this approval.


---

## Local developer tooling — Windows Control Center

**Scope:** Development infrastructure only. This does not change scientific requirements or count as M1 simulation progress. The intended handoff is a simple download-and-double-click workflow. A standalone installer is optional; do not let installer polish block first use.

- [x] Define and record Windows-first Control Center architecture on tldraw page **15 — Local Control Center**.
- [x] Add a PowerShell command runner for dependency setup, safe GitHub fast-forward sync, local verification, Rust executable launch and GUI launch. **Evidence:** `evosim.ps1`, `scripts/evosim.ps1`.
- [x] Add Windows first-use/developer workflow and document simulation/GUI limitations. **Evidence:** [LOCAL-DEVELOPMENT-WINDOWS.md](LOCAL-DEVELOPMENT-WINDOWS.md).
- [x] Add Electron desktop application source with one-time clone into Documents, repository status, canonical remote/branch checks, dirty-tree sync protection, local task controls and local logs. **Evidence:** [control-center](../control-center/).
- [x] Add local JavaScript syntax-check command for desktop source. **Evidence:** `control-center/package.json`; included in `evosim.ps1 verify`.
- [x] Harden desktop shell with context isolation, sandbox, restrictive Content Security Policy and blocked in-app navigation.
- [x] Add in-app prerequisite diagnostics for Git, PowerShell, Rust, Node/npm and Python; prevent overwriting an existing non-repository target folder.
- [x] Add `START-CONTROL-CENTER.bat` and a guided PowerShell bootstrap that checks/optionally installs Git and Node.js LTS, installs the desktop app dependencies, and launches the app.
- [x] Document the repository ZIP → double-click → clone working copy workflow as the preferred user path.
- [ ] Run the bootstrap on Windows from a freshly downloaded ZIP and fix any launch/setup issues.
- [ ] Generate a reproducible lockfile in a supported npm environment.
- [ ] Validate first clone, project dependency setup, update protections, full local verification, simulation launch, GUI launch, concurrent tasks, stop behavior and logs.
- [ ] Optionally build a standalone Windows installer after the simpler workflow works.

**Current status (2026-12-06):** Desktop source, one-click bootstrap, prerequisite diagnostics and repository safety guards are present. Main/preload/renderer syntax parsed in the available V8 environment; package JSON parsed; renderer DOM references matched the HTML. These are source-level checks only, not Node 24 test execution. The bootstrap and Windows acceptance remain untested on a real Windows machine; standalone installer is optional. No runtime/test/build pass is claimed. GitHub Actions are not required for user-side verification, but local build/acceptance evidence must be recorded before release.


## M1 implementation update — integrated founder preflight

**Status: source added; local compilation and tests not yet verified.**

The founder assessment now has an integrated read-only entry point,
`assess_founder_batch_integrated`, in
`crates/evosim-core/src/founder.rs`. It composes the existing spatial,
material-provenance and qualitative M1 baseline assessment with exact
run-pinned genome/profile/capability validation from the retained
`ProfileCatalog`.

`SimulationState::assess_founders` exposes this preflight using the active run's retained profile catalog, world and occupancy projection, reducing the chance that callers accidentally validate against a different profile catalog or spatial state. The integrated result preserves one profile-validation result per seed and
does not allow profile compatibility to erase unresolved bootstrap or
source-feasibility domains. Its publication predicate requires both the
baseline assessment and all profile checks to pass. The added regression test
asserts that successful profile validation alone cannot make a founder
publishable while bootstrap feasibility remains unresolved.

**Explicit boundary:** this is a preflight integration, not founder
publication, a complete T0 initializer, proof of bootstrap material
sufficiency, or M1 viability. The existing unresolved gates remain open.
Run local `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
and `cargo test --workspace` before treating this implementation as verified.


## BCC71 — D1 uptake bounded by evidenced free substrate

See [BCC71](research/BALANCED-CLOSURE-CYCLE-71-D1-UPTAKE-FREE-SUBSTRATE-BOUND.md). D1 proposal construction now rejects a proposed uptake amount greater than the independently evidenced free external substrate amount, even when the larger aqueous-phase inventory could cover it. This closes a proposal-level overdraw gap without equating aqueous stock with free substrate or inventing a flux law. A focused regression was added. Commit `dae2efe0e5adc4a2b0062141b93b580df353808e` passed GitHub Actions run [#47683720759](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47683720759), including Rust formatting, Clippy, workspace tests and GUI typecheck/build. D1 execution, rate/response-law evaluation, transaction integration and M1 viability remain open.

## BCC72 — D1 atomic SimulationState integration

See [BCC72](research/BALANCED-CLOSURE-CYCLE-72-D1-ATOMIC-SIMULATIONSTATE-INTEGRATION.md). Added `SimulationState::commit_d1_acquisition` to connect the existing revision-pinned D1 proposal and candidate-staging path to the shared AUD-089 atomic commit coordinator. It requires proposal profile identity to match the active run, resolves the exact run-pinned profile and capability definition/version from the retained catalog, then revalidates current source, free-substrate, cytosol and FM-02 capability/realizer state before staging; then publishes candidate state, request outcome, execution event and transaction together or not at all. Returns a transfer receipt only after successful commit. This is orchestration only: no flux/kinetic law or uptake amount is inferred, and no D1 feasibility or M1 gate is closed. Final source commit `0cb45565b1cba8fae6a617c477a17c8fb3ea035f` passed CI run [#47684987275](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47684987275): formatting, Clippy, all 221 workspace tests and GUI typecheck/build. A direct end-to-end test of the new SimulationState D1 entry point remains open; passing the existing suite does not demonstrate sustained D1 operation.

## BCC73 — D1 stale-proposal rejection regression

See [BCC73](research/BALANCED-CLOSURE-CYCLE-73-D1-STALE-PROPOSAL-REJECTION-REGRESSION.md). Added a regression using the existing eligible D1 proposal fixture to prove candidate staging rejects a proposal pinned to an older snapshot before inspecting or mutating owner state. The initial test fixture exceeded geometric phase-volume capacity; geometry was corrected in commit `c32c41ae360a67fbda86b3f93813dd355ae9def8`. The corrected test source and active-run profile guard passed CI run [#47685377338](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47685377338): formatting, Clippy, 221 workspace tests, and GUI typecheck/build. This is a stale-basis negative-path test, not an end-to-end D1 commit test or M1 evidence.

**Verification note:** A subsequent stale-proposal regression was added (BCC73); its first CI attempt exposed an undersized test-world geometry, which was corrected. A further D1 commit guard rejects proposal profile IDs that differ from the active run profile. The combined latest source state passed CI run [#47685377338](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47685377338): formatting, Clippy, 221 workspace tests, and GUI typecheck/build.

**Additional fail-closed validation added:** D1 commit now requires the retained run profile catalog, an exact run profile-version pin, a retained matching profile definition, and the proposal's exact capability definition/version within that profile. This closes a version-pinning gap not covered by merely comparing profile IDs or organism capability-instance versions. The new guard was subsequently verified in CI run [#47685645750](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47685645750), which passed Rust formatting, Clippy, all 221 workspace tests, and GUI typecheck/build.

**Further D1 definition-binding guard added:** Beyond resolving the exact run-pinned capability ID/version, the commit boundary now checks that the proposal's substrate identity/version and response-law identity/version match the retained capability definition, that the definition is evidence-complete, and that it is the FM-02 glucose-acquisition class. This prevents a caller-supplied same-ID/version alternate definition from authorizing a proposal. The source passed CI run [#47685645750](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47685645750): Rust formatting, Clippy, all 221 workspace tests, and GUI typecheck/build.


## BCC74 — D1 SimulationState end-to-end regression fixture contract

See [BCC74](research/BALANCED-CLOSURE-CYCLE-74-D1-SIMULATIONSTATE-END-TO-END-TEST-CONTRACT.md). The remaining BCC72 integration-test gap has been decomposed into the exact coherent fixture required: retained run-pinned profile/capability definitions; phase-consistent world source and free-substrate evidence; registered organism with genome/profile binding, host structure, FM-02 realizer and capability instance; R6-backed cytosolic substrate; snapshot-bound D1 evidence/proposal; and atomic request/execution/transaction records. The contract defines successful publication, stale-basis atomicity, and profile/definition mismatch regressions. The public-path fixture and seven integration regressions are implemented in `crates/evosim-core/src/d1_integration_tests.rs`; CI run [#47698577543](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47698577543) passed formatting, Clippy, all 229 workspace tests and GUI typecheck/build. BCC74 is complete as a test-integration item only; no D1 physical-feasibility or M1 gate is closed.

## BCC75 — D1 membrane-host functionality guard

See [BCC75](research/BALANCED-CLOSURE-CYCLE-75-D1-MEMBRANE-HOST-FUNCTIONALITY-GUARD.md). D1 runtime staging now requires the exact proposal host to be an intact, functional cytoplasmic membrane, rather than relying only on a functional FM-02 realizer label and host ID. Focused regression coverage rejects damaged, impaired and wrong-kind hosts. Source and test passed GitHub Actions run [#47688836506](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47688836506), including Rust engine checks and GUI typecheck/build. This is a runtime prerequisite guard only. The public SimulationState D1 end-to-end test, passive-transport feasibility and M1 viability remain open.

## BCC76 — Current board/documentation/source reconciliation — 2026-12-06

**Authority and scope:** The live tldraw board remains the scientific/architectural decision authority. This entry reconciles implementation evidence through BCC75; it does not create or alter biological decisions, transformation definitions, resource types, categories, engine boundaries, or milestone criteria. Canonical reconciliation record: [BCC76](research/BALANCED-CLOSURE-CYCLE-76-BOARD-DOCUMENTATION-SOURCE-RECONCILIATION.md).

**Preserved architecture:** Five integrated biological foundations; seven functional transformation categories executed by one shared Transformation Engine; the universal transformation contract applies to every definition; the initial profile has seven fundamental transformation definitions D1–D7 and three coordinating ProcessDefinitions D8–D10. These are not ten independent engines. D8–D10 coordinate child operations and do not own direct material/ATP ledgers. Every concrete state-changing operation uses the existing AUD-089 atomic transaction boundary. Child operations commit independently; a multi-step biological process is not implicitly one all-or-nothing transaction. This reconciles the hierarchy in the Transformation Matrix Register and board cards BCC6-FM-D1-D10-XREF-01, AUD-100 and AUD-131.

**Current source evidence (branch `implementation/step-0-foundation`, head `c53a51838a324eb1b0d711636d20fd72c9da1551`):** BCC70 phase-partitioned patch inventory; BCC71 finite free-substrate/concentration guards; BCC72 public `SimulationState::commit_d1_acquisition` with run-pinned profile/capability/substrate/response-law validation and atomic publication of state/request/execution/transaction; BCC73 stale-proposal rejection; BCC74 end-to-end fixture/test contract; BCC75 exact intact, functional cytoplasmic-membrane host guard. BCC75 focused regression and GUI checks passed CI run [#47688836506](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47688836506). This is not the BCC74 public-entry-point end-to-end proof.

**D1–D3 abstract ledger remains as already approved on the board:** D1: environment glucose −g, R6 +g, ATP 0. D2: R6 −ξ, lactate-equivalent product +2ξ, ATP +2ξ. D3: organism lactate −λ, local environment lactate +λ; ATP effect ε3(λ) remains unresolved. D1, D2 and D3 are separate concrete operations/commits; D3 release is conditional and is not a prerequisite for D2 fermentation. These abstract equations do not establish kinetics, physical feasibility, full constituent/energy closure or M1 viability.

**Immediate work:** Complete BCC74's public `SimulationState::commit_d1_acquisition` successful-path and atomic failure regressions against the coherent run-pinned founder fixture. Then continue the existing AUD-131 balanced closure across all nine workstreams, retaining D1–D10 hierarchy and all existing owner/transaction boundaries. No roadmap completion count changes in this reconciliation. M1 remains not demonstrated; M2/M3 boundaries remain unchanged.


## BCC77 — Existing D1–D10 matrix reconciled against executable source — 2026-12-06

The existing [Transformation Matrix Register](research/TRANSFORMATION-MATRIX-REGISTER.md) now includes a source-to-contract audit of the already-approved D1–D10 architecture. This does not create another matrix or checklist.

**Finding:** current Rust source represents the major resource and structure owners and provides generic AUD-089 state/request/execution/transaction publication. It also contains a partial D1 evaluator/proposal/candidate/commit path. It does not yet contain the shared executable Transformation Engine, an executable D2–D8 pathway network, or D8 process coordination. D9/D10 remain outside the baseline M1 implementation gate. `SimulationState::step` still advances the tick only.

**Important distinction:** generic commit publication is not a biological transformation executor and does not itself validate constituent, material or ATP conservation. State representation is not a resource pathway. The public D1 SimulationState end-to-end test remains open under BCC74. No D2–D8 implementation or M1 viability status is inferred.

**Next implementation sequence:** complete BCC74's public D1 regression; implement the already-specified shared Transformation Engine and Universal Transformation Specification; then connect D2/D3 and the finite-source D4/D5 → D6 → D7 pathways using existing source/target contracts; then implement D8 coordination over independently committed child operations. Preserve unresolved scientific inputs as explicit blockers rather than inventing route chemistry, coefficients or zero-cost effects. No Development Roadmap completion count or milestone status changes.

## BCC78 — BCC74 public D1 SimulationState integration tests — 2026-12-06

**Status: TEST-INTEGRATION ITEM COMPLETE.** The existing BCC74 contract is now exercised through the public `SimulationState::commit_d1_acquisition` entry point using a coherent, run-pinned founder fixture. Seven regressions cover the successful environment-to-R6/cytosol transfer, stale-snapshot rejection, atomic rejection after candidate staging, active-profile mismatch, absent retained catalog, absent D1 definition in the pinned profile, and substrate-evidence mismatch.

**Implementation:** `crates/evosim-core/src/d1_integration_tests.rs` (crate-local test-only support); `crates/evosim-core/src/lib.rs` registers the module under `#[cfg(test)]`.

**Evidence:** commit `ca4e121f8867a55c7be33c4a3bd74ad6dcdb47a9`; [CI run #47698577543](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47698577543): `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (229 passed, 0 failed), and GUI typecheck/build all passed.

This closes only the public D1 integration-test gap. It does not implement a shared Transformation Engine, D2–D8 execution, D1 kinetic/physical feasibility, complete D1–D3 energy/constituent closure, D8 maintenance, or finite-horizon M1 viability. No scientific decision or milestone acceptance criterion changed.


## BCC79 — Independent transformation port effects — 2026-12-06

The existing shared Transformation Engine now accepts independently represented input and output port effects, each with an exact material reference, quantity, port ID and owner reference. Validation covers declared port membership, material identity, quantity basis, coefficient × extent, duplicate effects, required ports, elemental constituent closure and the configured ATP rule. Existing paired-transfer proposals remain supported.

**Source:** `crates/evosim-core/src/transformation.rs`; commit `2b0ae8f36c576d887b8e4d2205eec4ca1b5cf928`.

**Verification:** CI [#47705810336](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47705810336) passed `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (258 passed, 0 failed), and GUI typecheck/build.

**Scope correction to BCC77:** its statement that no shared Transformation Engine existed is superseded by this implementation. The existing runtime root, material/ATP owners and AUD-089 coordinator were also already present. These are partial foundations, not a complete biological execution network. The independent port effects are currently a proposal/validation capability; a generalized runtime adapter that applies their complete multi-owner effect vector is still open. A synthetic integration fixture exercises the narrow R6-to-product commit path, but does not establish a production D2 biochemical route or select glucose/lactate chemistry. D3 and D4–D8 operation execution, D8 process coordination, complete resource-route closure and finite-horizon M1 viability remain open.

**Next:** connect independently declared effects to one validated candidate across all affected environmental, acquired-material, R-pool, product, ATP and structure owners, then publish each child operation through the existing AUD-089 boundary. Do not add a parallel ledger or transaction mechanism, and do not infer unresolved chemistry or energy effects. No checklist count, milestone state or scientific decision changes.


**BCC79 rejection coverage follow-up:** the multi-port regression now also verifies rejection of an output quantity that disagrees with coefficient × extent, duplicate use of one output port, and omission of a required coproduct port. Commit `a8091b8d5271db217917c573355712301597097c`; CI [#47706407327](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47706407327) passed formatting, Clippy, all 258 workspace tests and GUI typecheck/build.

## BCC80 — Typed transformation effect-owner resolution — 2026-12-07

**Status: owner-resolution foundation implemented and CI verified; generalized effect staging/application remains open.** This is implementation of the existing Step 7.4 transformation-port, material-accounting and AUD-089 contracts, not a new biological decision or a replacement matrix.

crates/evosim-core/src/runtime.rs now resolves each independent proposal input/output effect through its exact declared definition port to an authoritative runtime owner. It checks definition identity/version, material identity/version and quantity basis; resolves environmental patches, organism-owned acquired/R1–R10/product locations and uniquely owned structures; and rejects blank, missing, wrong-location, unsupported-sublocation or ambiguous references. Canonical organism sublocations are /acquired, /R1–/R10 and /products.

Regression tests cover owner classes, invalid references and a two-input/two-output proposal. The source passed [CI #2084](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47814159773) on identical source content: Rust engine checks and GUI typecheck/build passed. It was copied to the existing implementation/step-0-foundation branch in commit 8710194ad2a36ad13d78c06a06a673d1c92c6fb0; this branch commit requires its own CI confirmation.

**Historical boundary at BCC80:** owner resolution was implemented first; generic staging/application was still open at that point. BCC81 subsequently added isolated multi-owner staging, explicit ATP-owner binding and a shared AUD-089 stage-and-commit entry point. See the current implementation boundary and remaining work in [BCC81](research/BALANCED-CLOSURE-CYCLE-81-SHARED-TRANSFORMATION-EFFECT-STAGING.md). D2–D8 are not thereby implemented. No chemistry, quantities, coefficients, ATP effects, kinetic laws or destinations are newly approved.


## BCC81 — Shared transformation effect staging and atomic commit path — 2026-12-07

**Status: generic runtime staging/commit foundation implemented and CI verified; full M1 execution-network closure remains open.** The shared adapter stages independent material effects on an isolated runtime clone and replaces the candidate only after all requested owner updates succeed. It covers environmental aggregate/phase inventories where phase choice is unambiguous, acquired material, R1–R10, capacity-limited product inventory, assembled structures and explicit organism-owned ATP reserves. Non-neutral ATP effects require an explicit organism:<id>/atp owner reference.

The shared VersionedState entry point connects candidate staging to the existing AUD-089 commit coordinator, publishing candidate state, OperationRequest outcome, OperationExecution history and Transaction together. No parallel ledger or transaction mechanism was added.

Environmental phase boundaries are deliberately fail-closed: a debit split across multiple phases is rejected as ambiguous, and environmental output into a phase-partitioned patch is rejected because the current port contract does not declare a destination phase. Product credits require exact-version, execution-ready molar capacity evidence. These are explicit limits, not inferred routes.

Regression coverage includes acquired-to-R1 transfer, insufficient-source rollback, environmental phase debit plus R6/ATP credit, structure incorporation and shared stage-and-commit publication. [CI #2101](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47817040020) passed formatting, Clippy, all 265 workspace tests and GUI typecheck/build on commit `70577c0beb3e77efb2b4e99bb36f9f642f610428`.

**Still open:** connect every D1–D8 public operation to the shared Transformation Engine and this adapter; enforce run-pinned catalog/profile admission at the public boundary; add append-only causal material/energy ledger records; prove complete global/local constituent and ATP conservation; reconcile specialized cytosol/R6, PG-carrier and other sub-ledgers; and add public-path success/conflict/insufficiency/capacity/phase-ambiguity/all-or-none regressions. D2–D8 pathways are not thereby implemented, and no M1 viability claim follows. No scientific pathway, coefficient, quantity, ATP rule, rate or destination was newly approved.


## BCC82 — Run-pinned generic transformation evaluation and commit — 2026-12-07

**Status: generic public proposal evaluation/commit entry point implemented and CI verified; D1–D8 route integration remains open.** `SimulationState::commit_transformation` now resolves the exact run-pinned profile and transformation definition, normalizes paired effects into independent port effects, validates material definitions against the run-pinned material catalog, requires explicit capability ownership where declared, evaluates through the shared TransformationEngine, checks transaction scope/state-change coverage, and commits staged owner effects through AUD-089.

The generic entry point deliberately rejects R6 effects that would bypass cytosol-backed substrate reconciliation; those continue through specialized adapters. Public-path regressions cover successful multi-owner transfer, two independent input and output ports in one commit, source underflow rollback, explicit ATP-owner credit and ATP underflow rollback. The ATP tests use synthetic test-only material definitions and do not establish a biological ATP-yield rule.

[CI #2129](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47824190920) passed formatting, Clippy with warnings denied, all **270 workspace tests**, and GUI typecheck/build on commit `b2200fbe798e62c19e9ecdd8909e91a9286f1761`.

**Still open:** construct and integrate the route-specific D1–D8 proposals/evaluators; reconcile specialized R6/cytosol and PG-carrier sub-ledgers; close environmental phase and product-capacity contracts; add append-only causal material/energy ledgers; prove global/local constituent and ATP conservation; expand public-path conflict, stale-state and rollback coverage; complete founder initialization and finite-horizon M1 viability. No D-number completion or milestone exit is implied.


## BCC83 — Explicit environmental phase-qualified transformation locations — 2026-12-07

**Status: typed location and atomic phase-qualified application implemented and CI verified; D3 route remains open.** Added `EnvironmentalMaterialInPhase(PatchMaterialPhase)` so a transformation port can explicitly declare an environmental phase. Runtime staging requires a complete reconciled phase partition and updates aggregate inventory plus the exact phase allocation together. It rejects unresolved partitions, wrong versions and underflow without publishing a partial candidate. Existing unqualified environmental output into a phase-partitioned patch remains fail-closed.

Regressions cover phase-qualified source debits in public multi-port commits, runtime phase credits, and a D3-shaped public product-to-environmental-phase transfer. [CI #2142](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47825825189) passed formatting, Clippy, all **272 workspace tests**, and GUI typecheck/build on commit `0dc093f60c61963cd3b2a3b48fdb03de17a032e8`.

This is only the typed mechanism. It does not select D3's destination phase or implement its route. D1–D8 route-specific proposal/evaluator integration, global/local conservation, causal ledgers, specialized sub-ledger reconciliation, founder initialization and M1 viability remain open. No biological phase or pathway decision changed.


## BCC84 — Public product-to-environmental phase release regression — 2026-12-07

**Status: D3-shaped generic public owner transfer verified; D3 pathway remains open.** The public `SimulationState::commit_transformation` path now has an integration regression that debits an organism product inventory and credits an environmental patch's aggregate inventory plus an explicitly declared phase allocation in one AUD-089 commit. It checks both owner scopes, request publication and preservation of product capacity metadata.

The operation definition and aqueous phase are synthetic test fixtures only. They do not choose D3's real destination phase, material route, evaluator or biological feasibility. See [BCC84](research/BALANCED-CLOSURE-CYCLE-84-PUBLIC-PRODUCT-TO-ENVIRONMENT-RELEASE.md). CI #2142 passed all **272 workspace tests**, formatting, Clippy and GUI typecheck/build.

**Still open:** D3 route-specific proposal/evaluator and destination-phase decision; full D1–D8 route integration; append-only causal ledgers; global/local constituent and ATP conservation; specialized sub-ledger reconciliation; founder initialization and finite-horizon M1 viability. No D3–D8 completion or M1 exit follows.
\n\n## BCC85 — Dynamic phase-volume transaction integration audit — 2026-12-07\n\n**Status: initial typed runtime integration implemented and CI verified; full phase-volume transaction closure remains open.** BCC82–BCC84 close the generic public transformation entry point, explicit environmental material-phase allocation and a synthetic D3-shaped public material transfer regression. They do not update physical occupancy. Source inspection confirms that TransformationProposal has no phase-volume effect/disposition and runtime staging copies PatchPhaseVolumes unchanged while applying material changes. This is a distinct gap under approved BCC2-VOL-DEC-01, not a new design decision.\n\n**Next implementation target:** extend the existing transformation proposal and AUD-089 candidate with typed patch/category signed-volume effects, physical basis/provenance and supported/no-effect/unresolved disposition; apply effects to the same candidate with checked arithmetic and fixed geometric capacity; preserve absent-ledger semantics; and add acceptance regressions. Density metadata alone must never be used for conversion. Do not assign biological D1–D8 volume effects without an approved physical basis. Full contract and source audit: [BCC85](research/BALANCED-CLOSURE-CYCLE-85-PHASE-VOLUME-RUNTIME-INTEGRATION-AUDIT.md). No checklist completion, D-number completion or M1 milestone change is implied.\n

**BCC85 verification update (2026-12-07):** Added typed phase-volume proposal effects and candidate application with supported/no-effect/unresolved dispositions, checked category arithmetic, absent-ledger and underflow rejection, fixed-capacity validation, and AUD-089 PhaseVolume scope/state-change requirements. Three runtime regressions pass. CI #2160 passed all **275 workspace tests**, formatting, Clippy with warnings denied and GUI typecheck/build on commit `16baf8bca9724dfc87c5900e3cb936934d1f056e`. Public paired material+volume commit and single-patch capacity rollback are now verified. Still required: exact per-patch state-change reference mapping, durable causal history for physical basis/provenance, multi-patch/phase-transition/retry and structure non-overlap tests. No biological volume delta or D-number completion is claimed.


**BCC85 public-path verification update (2026-12-07):** CI #2168 passed all **276 workspace tests**, formatting, Clippy with warnings denied and GUI typecheck/build on `4af64301cc55df7504ec0177ffed2ac985249566`. Public success regression confirms material and physical phase-volume effects publish together through one AUD-089 commit. Public over-capacity regression confirms the organism product debit, environmental material credit, phase-volume change, request outcome and state revision all remain unchanged on failure. Remaining BCC85 work is multi-patch/phase-transition/retry coverage, exact per-patch state-change reference mapping, durable causal physical-basis/provenance records and structure/environment occupancy non-overlap. No biological phase-volume effect or D-number completion is implied.


## BCC86 — D1–D8 execution coverage audit — 2026-12-07

**Status: audit complete; biological execution network remains incomplete.** The generic run-pinned Transformation Engine and AUD-089 infrastructure are present, but only D1 has a dedicated specialized evaluator/commit path. D2 is a narrow abstract R6-to-product conversion; D3 is a synthetic generic public release regression; D4 has generic acquired-material transfer; D5/D6 have no complete executable processing/synthesis routes; D7 has lower-level structure incorporation primitives but no complete assembly pathway; D8 has process/attempt foundations but no complete child-operation coordinator or post-T0 maintenance loop. See [BCC86](research/BALANCED-CLOSURE-CYCLE-86-D1-D8-EXECUTION-COVERAGE-AUDIT.md) for evidence and remaining gates. Do not mark D1–D8 complete based on generic owner/transaction support. D9 is M2; D10 remains optional/phase-dependent. No M1 viability or milestone exit is claimed.


**BCC85 multi-patch verification update (2026-12-07):** Added all-or-none staging for a set of phase-volume effects and a two-patch regression proving a valid first effect is not published when a later patch exceeds capacity. CI #2185 passed all **278 workspace tests**, formatting, Clippy with warnings denied and GUI typecheck/build on `67a0a55998fbd2f3b32e31cd5e79bd83894efc5d`. Remaining: public multi-patch material-plus-volume transfer, phase-transition and retry/idempotency tests, durable causal effect records with physical basis/provenance, and structure/environment occupancy non-overlap.


**BCC85 phase-transition/replay verification update (2026-12-07):** Added a synthetic declared volume-preserving category-transition regression and a public same-proposal/transaction replay regression; the second attempt is rejected without applying the phase-volume effect twice. CI #2193 passed all **279 workspace tests**, formatting, Clippy with warnings denied and GUI typecheck/build on `528898a39138632ab95d8a7e0e2990d6e6dd5fc8`. Remaining BCC85 closure: public multi-patch material-plus-volume transfer, durable causal records with exact effect values/basis/provenance/causal links, and structure/environment occupancy non-overlap validation. The synthetic transition is not a universal physical law.


**BCC85 transaction-history payload update (2026-12-07):** AUD-089 Transaction now retains the complete typed phase-volume effect payload, and the public commit boundary requires it to match the evaluated proposal exactly. Public regression verifies patch/category/disposition/delta/state-change reference/physical-basis/provenance are retained in TransactionRegistry history. CI #2205 passed all **279 workspace tests**, formatting, Clippy with warnings denied and GUI typecheck/build on `184650e1b4b7ef0fb31a9b3dbc96a5445008cb75`. This is in-memory transaction/snapshot history, not external persistent storage. Remaining BCC85 gaps: public multi-patch material-plus-volume transfer, specialized D1 path reconciliation, structure/environment occupancy non-overlap and persistence beyond the current snapshot model.


**BCC87 shared-accounting update (2026-12-07):** The generic public AUD-089 path now has multi-patch material-plus-phase-volume success and all-owner rollback regressions. A single organism-to-two-patch operation updates both aggregate material inventories, phase allocations and volume ledgers together; a later-patch capacity failure leaves every owner, transaction history and state revision unchanged. CI #2223 passed **281 workspace tests**, formatting, Clippy with warnings denied and GUI typecheck/build on `f5bea4e06d9d4d46a6e2bdc0f73eb16bbbbbcf66`. See BCC87. Remaining shared gaps: specialized D1 reconciliation, environment/organism/structure occupancy non-overlap, and persistence beyond snapshots.


**BCC88 D1/occupancy update (2026-12-07):** Specialized D1 now fails closed if a transaction attempts to carry phase-volume effects, because its physical-volume contract is unresolved. No volume is inferred from molar uptake; a regression verifies no state/request/execution mutation on rejection. CI #2233 passed **282 tests**, formatting, Clippy and GUI typecheck/build on `99ec2e8a9a49be4d88cec20e653201896675fc96`. Audit confirms SpatialOccupancy is patch membership only and does not reconcile organism/structure volumes with PatchPhaseVolumes.other_occupied. Do not add a duplicate ledger: define authoritative ownership and geometry first. See BCC88. D1 feasibility and occupancy non-overlap remain open.


**BCC89 D1 quantitative transport gap (2026-12-07):** D1 eligibility currently verifies evidence/prerequisites, but its response-law reference is metadata only and proposal amount is separately supplied derived evidence bounded by the external free pool. It does not calculate flux/extent from activity, membrane area, time or transporter capacity. The existing atomic commit accounts for the proposed amount but does not establish biological correctness of that amount. Next D1 work requires an approved response-law mathematical contract and evaluated extent record; no kinetic values should be invented. See BCC89.


**BCC90 D2 boundary (2026-12-07):** Specialized intracellular R6-to-product conversion now rejects proposal or transaction phase-volume effects it does not own/stage. A regression proves rejection has no state/request/execution side effects and preserves the valid conversion path. CI #2248 passed 282 tests, formatting, Clippy and GUI typecheck/build on `376cbce8861e50971f45209870a1add0fd5809ca`. Intracellular volume accounting remains a separate unresolved physical model; do not infer zero or reuse environmental patch volume. See BCC90.


**BCC91 D4-shaped acquisition primitive (2026-12-07):** The generic public environment-to-acquired transfer now names its source phase explicitly (aqueous), and its regression verifies aggregate and phase-allocation debits plus the single acquired-inventory credit. CI #2255 passed Rust and GUI checks on `052e5a6ff545999f69787001d3328c391fd3e9d2`. This is synthetic generic accounting coverage, not a complete biological D4 route. Profile-specific source forms, N/P/S repertoire, capability/evaluator, bioavailability, kinetics and coupling remain open. See BCC91.


**BCC92 D5 ledger boundary (2026-12-07):** The shared conversion engine derives and verifies elemental balances across all ports, but currently only for molar quantities and chemically defined elemental stoichiometry. Mass/count and heterogeneous mass-fraction composition fail closed. This is a genuine resolution limit for D5 source processing, not a reason to create a separate D5 ledger or invent molecular-weight conversions. Next, define supported composition/quantity basis semantics for selected source families, then close residual/cofactor/redox/ATP and D6 handoffs. See BCC92.



**BCC93 shared composition-accounting extension (2026-12-07):** The shared conversion validator now supports complete heterogeneous mass-fraction compositions paired with mass quantities, balancing exact version-pinned constituent identities and mass quantities across all input/output ports. The molar elemental path remains unchanged. Partial composition, mixed bases, count-based composition and implicit mass↔mole conversion remain unresolved and fail closed. CI #47846843802 passed formatting, Clippy, 283 workspace tests and GUI typecheck/build on cb876bae5380bc8a8b20fbff35aeb993475f8038. This is shared accounting infrastructure, not a D5 source route or M1 viability closure. See BCC93.



**BCC94 source-chemistry gate (2026-12-07):** Checked BCC93 against the approved staged-hybrid nitrogen, orthophosphate-primary, cysteine-primary, selective amino-acid and T0-composite source directions. BCC93 covers complete heterogeneous mass-fraction constituent accounting only; it does not balance chemical reactions or convert chemically defined mass quantities to molar elemental totals. Regression guards reject identity-changing chemical conversions, mixed mass/molar ledgers and uncharacterized leaves; chemically defined leaves are conserved only by exact identity and mass. Next: pin exact material identities/forms, compositions, sourced molar-mass basis where required, founder target demands and complete route effects before extending the shared contract. No D5 biological route or M1 viability is claimed. See BCC94.


**BCC94 verification update (2026-12-07):** CI #47848276075 passed on c7b59624cd5763ead56aadb6567279525a82f6f8: formatting, Clippy with warnings denied, 284 workspace Rust tests, and GUI typecheck/build. Identity-changing chemical conversion and mixed mass/molar rejection guards are verified; BCC95 permits chemical leaves only as unchanged identity-bearing constituents. The D5 source chemistry gate remains open; no D5 route or M1 viability item is closed.


**BCC95 hierarchical composition accounting (2026-12-07):** Shared mass-fraction validation now recursively expands nested complete heterogeneous definitions to chemically defined leaf identities, enabling physical mixture partition into exact leaf materials. Uncharacterized leaves, partial compositions, mixed bases and identity-changing chemical transformations fail closed. CI #47849346808 passed 284 workspace tests, fmt, Clippy and GUI typecheck/build. This does not close chemical D5 routes or M1 viability.


**BCC96 profile-scoped M1 target-demand contract (2026-12-07):** Added typed symbolic demand parameter slots for R3 functional machinery, PG support and membrane renewal in `crates/evosim-core/src/target_demand.rs`, attached to an exact `ProfileDefinition` ID/version. The declaration preserves unresolved values/provenance and validates units, target-domain roles, component keys and duplicate slots. No numeric target, composition, source or route was selected. CI #47852793615 passed on 386eb377, and the API-readiness clarification passed CI #47853573482: formatting, Clippy with warnings denied, 292 workspace Rust tests and GUI typecheck/build. The code increment is verified; exact constituent material references now resolve against the supplied run-pinned catalog by ID/version. Profile values and route instances remain unresolved. Latest CI #47854849658 passed 293 Rust tests, formatting, Clippy and GUI build; founder-preflight integration CI #47855354804 passed 294 Rust tests, formatting, Clippy and GUI build. Declared constituent material references are now validated against the run-pinned catalog during integrated founder preflight. See BCC96. See BCC96 and [research record](research/BALANCED-CLOSURE-CYCLE-96-PROFILE-SCOPED-M1-TARGET-DEMAND-DECLARATION.md). Next: verify CI, then continue BCC45's FM-01–FM-13 T0-seeded versus post-T0 renewal dependency audit.


**BCC97 FM dependency reconciliation (2026-12-07):** Source/board crosswalk confirms all FM-01–FM-13 classes are required in the T0 founder seed. D1's first-operation dependency includes FM-01 boundary context and FM-02 glucose acquisition; D2 uses FM-03 and requires explicit FM-04 product disposition. FM-02/FM-03 remain unranked as first renewal candidates; FM-11 continuity/own-renewal and FM-08/09 parallel structural maintenance remain open. This closes the qualitative seeding/dependency map only, not concrete realizer definitions, routes or D8 execution. See BCC97.


**BCC98 target/source evidence audit (2026-12-07):** Reconciled the existing 7.11B.3I/3M/3N/3O/3P calibration cards and BCC13/14 source-form decisions. The E. coli B/r biomass fractions are comparator-only; the membrane geometry formula leaves areal mass unresolved; orthophosphate, glutamine/glutamate, amino-acid and cysteine are candidates with source-specific routes/membership still open. No numerical R3/PG/membrane targets or T0/environmental source membership can be populated without an approved profile evidence scope. See BCC98. Next: establish whether M1 remains organism-agnostic or adopts a reference organism/profile before deriving source-backed aggregate coefficients.


**BCC99 D1/D2 effect-ledger audit (2026-12-07):** Reconciled actual source behavior against BCC45 work-order item 4. D1 atomically debits patch aqueous glucose and credits R6/cytosol with neutral direct ATP, but its response-law reference does not calculate the proposal extent. D2 atomically debits R6, credits two lactate-equivalents and +2 ATP per glucose-equivalent with C/H/O constituent checks; its abstract port model omits full biochemical co-input/cofactor/redox/residual accounting. Lactate retention/D3 export, intracellular volume, D8 and FM-11 continuity remain open. See BCC99.


**BCC100 target-demand completeness contract (2026-12-07):** Added typed required target slots and an independent completeness assessment to `target_demand.rs`. Missing slots are distinguished from present-but-unresolved slots; declaration self-readiness is not treated as target completeness. The requirement set must come from an independent profile/acceptance contract. No biological target values or required-component manifest have been invented. The earlier BCC98 next-step wording about selecting an organism is superseded by the already-approved AUD-113 synthetic unicellular phenotype; reference mechanisms remain comparative evidence, not a fixed species blueprint. Code commit `2dbd543e6ed15325f8b17e1dbafba8e6846df346`; tests authored, CI unavailable/no checks reported. See [BCC100](research/BALANCED-CLOSURE-CYCLE-100-TARGET-DEMAND-COMPLETENESS-CONTRACT.md).


**BCC100 verification update (2026-12-07):** The independent target-demand completeness contract is implemented and verified. CI #2332 / run #47858054214 passed Rust formatting, Clippy with warnings denied, **296 workspace tests**, and GUI typecheck/build on code commit `454b5fac5e620aa46e2f52d72c0b37bf60a63ca1`. The earlier BCC98 wording about selecting an organism is superseded by the already-approved AUD-113 synthetic unicellular phenotype; reference mechanisms remain comparative evidence, not a fixed species blueprint. The next step is to derive the external required-slot manifest from approved M1 profile/acceptance contracts; no values or biological requirements are invented. See [BCC100](research/BALANCED-CLOSURE-CYCLE-100-TARGET-DEMAND-COMPLETENESS-CONTRACT.md).


**BCC101 profile-owned target requirements (2026-12-07):** `ProfileDefinition` now owns an optional required-target-slot manifest. Integrated founder preflight rejects a missing declaration, missing required slots, or present-but-unresolved required slots when that manifest is configured; exact material references continue to resolve against the run-pinned catalog. No concrete M1 manifest or biological values are populated. CI #2342 / run #47858660209 passed formatting, Clippy, **299 Rust tests**, and GUI typecheck/build on code commit `9236a35055100a0d028540b00f0ac9d15fd961fc`. See [BCC101](research/BALANCED-CLOSURE-CYCLE-101-PROFILE-OWNED-TARGET-REQUIREMENTS-AND-FOUNDER-GATE.md).


**BCC102 elemental mass-basis conservation (2026-12-07):** Extended the shared transformation validator to balance elemental masses when every chemically defined leaf has a complete, directly characterized elemental mass composition. Complete heterogeneous mixtures expand recursively. If elemental mass fractions are absent, the prior exact identity-and-mass fallback remains; it cannot authorize identity-changing chemistry. No molecular-weight conversion or inferred composition is introduced. CI #2350 passed formatting, Clippy, **301 Rust tests**, and GUI build on `ca4ec07b930d5b2b37b6d65dee5535798e6aa2d9`. This is accounting capability, not a D5 biological route. See [BCC102](research/BALANCED-CLOSURE-CYCLE-102-ELEMENTAL-MASS-BASIS-CONSERVATION.md).


**BCC102 verification/provenance update (2026-12-07):** Elemental mass compositions now require a non-empty source reference and evidence context in addition to unique, complete elemental mass fractions. The source/context are retained on the material composition record; they are traceability metadata, not a substitute for scientific source-quality or uncertainty review. CI #2362 / run #47860376211 passed formatting, Clippy, **301 Rust tests**, and GUI typecheck/build on final code commit `a87d2b6057f8695a8843222c2f3e358fde90f17b`. See [BCC102](research/BALANCED-CLOSURE-CYCLE-102-ELEMENTAL-MASS-BASIS-CONSERVATION.md).


**BCC102 public shared-engine regression (2026-12-07):** The final BCC102 test now exercises the mass-basis elemental ledger through the public Transformation Engine: conserved C/H/O mass is accepted and an unbalanced product is rejected after exact port identity checks. CI #2371 passed 301 Rust tests, formatting, Clippy and GUI build on `6d731b5991cf1270e2c4d8c3b976496a088da283`.


**BCC103 profile-owned required transformation manifest (2026-12-07):** Added an optional exact-ID/version transformation requirement manifest to `ProfileDefinition`. Required entries must resolve against the profile's own transformation definitions; duplicates, zero versions, missing/wrong versions and later removal/version drift are rejected. This creates a profile-level declaration mechanism for mandatory operations without selecting biological routes or defaulting any D1–D7 requirement set. CI #2381 / run #47863190343 passed formatting, Clippy with warnings denied, **303 workspace Rust tests**, and GUI typecheck/build on code commit `b05a6c1d1b44bd0de04f6a3f907b5033016eaa04`. No D4–D7 route, founder feasibility or M1 viability is claimed. See [BCC103](research/BALANCED-CLOSURE-CYCLE-103-PROFILE-OWNED-REQUIRED-TRANSFORMATIONS.md).


**BCC104 explicit profile transformation handoffs (2026-12-07):** Added profile-owned exact producer-output → consumer-input dependency declarations between required transformations. Validation requires both exact definitions in the required manifest, existing required ports, and matching material ID/version, quantity basis and accounting location; changes to definitions or requirements revalidate existing edges. CI #2386 / run #47864388080 passed formatting, Clippy with warnings denied, **304 workspace Rust tests**, and GUI typecheck/build on code commit `0a87fb92288e490a9705123290dc881bab4bd0a1`. This is a typed handoff contract, not a route solver: no D4–D7 route, chemistry, kinetics, energy or M1 viability is claimed. See [BCC104](research/BALANCED-CLOSURE-CYCLE-104-EXPLICIT-PROFILE-TRANSFORMATION-HANDOFFS.md).


**BCC105 explicit handoff endpoint uniqueness (2026-12-07):** Profile-level transformation dependency validation now rejects producer-output fanout and consumer-input fan-in unless a future explicit split/allocation or merge/aggregation operation is modeled. The constraints are revalidated when profile transformations, required transformations or handoffs change. Two regressions cover ambiguous fanout and fan-in. CI #2388 / run #47865337701 passed Rust formatting, Clippy, workspace tests, GUI typecheck and build on code commit `f206b9fac450e030c4695b4c979400588203c6e7`. This prevents ambiguous endpoint reuse; it does not solve route topology, quantity sufficiency, chemistry, energy or M1 viability. See [BCC105](research/BALANCED-CLOSURE-CYCLE-105-UNAMBIGUOUS-TRANSFORMATION-HANDOFF-ENDPOINTS.md).


**BCC106 D4–D7 route-instantiation gate (2026-12-07):** Reconciled the existing D4→D5→D6→D7 dependency chain and approved source directions against BCC44 founder-demand requirements and BCC94/BCC102 chemistry/accounting boundaries. The immediate blocker is exact source/target instance selection and evidence-backed route data, not another generic transaction category. Recorded explicit D4 species/transport/provenance blockers; D5 reaction/elemental/coproduct/ATP blockers; D6 R3/PG/membrane target and precursor blockers; and D7 assembly/occupancy blockers. Added cross-route safeguards for shared constituent allocation, stereochemistry, phosphate and cysteine double-counting, T0 composition, and exact handoff endpoints. Updated [Transformation Matrix Register §5.3](research/TRANSFORMATION-MATRIX-REGISTER.md) and [BCC106](research/BALANCED-CLOSURE-CYCLE-106-D4-D7-ROUTE-INSTANTIATION-GATE.md). No recipe, chemistry, quantities, kinetics, biological route or M1 viability is invented or claimed.


**BCC107 founder target-to-transformation-output integration (2026-12-07):** Added profile-owned exact bindings from required constituent-material target slots to required transformation output ports. Validation pins the target declaration, exact material ID/version, producer definition/version and required output port; duplicate target or producer-output assignments are rejected. The link is revalidated when related profile contracts change. This provides identity-level route coverage only, not quantity/kinetic/energy sufficiency or D4–D7 closure. Code commit `d1d20c774c3495da03870cbbe886ce7b7ab14b96`. See [BCC107](research/BALANCED-CLOSURE-CYCLE-107-FOUNDER-TARGET-TO-TRANSFORMATION-OUTPUT-INTEGRATION.md).


**BCC108 founder constituent route-coverage gate (2026-12-07):** Integrated BCC107 target-to-output bindings into the existing integrated founder preflight. Every independently required target slot of kind `ConstituentMaterial` must now have exactly one profile-validated binding to an exact required transformation output; missing coverage returns a dedicated fail-closed assessment error. Added a regression proving an execution-ready, catalog-resolved constituent target still fails preflight when no route binding exists. This is identity/topology coverage only: output quantity sufficiency, kinetics, ATP/redox, environmental acquisition evidence, and T0/seed-stock supply remain unproven. No environmental source is credited as acquired inventory, and no implicit seed-stock pathway is inferred. See [BCC108](research/BALANCED-CLOSURE-CYCLE-108-FOUNDER-CONSTITUENT-ROUTE-COVERAGE-GATE.md).


**BCC108 verification update (2026-12-07):** CI run #2404 / run ID 47871520623 executed the BCC108 regression and all **308 workspace tests passed**; formatting passed and GUI typecheck/build passed. Clippy initially failed on a pre-existing BCC107 test's unused import/moved value, then on the recommended slice-reference lint after the first correction. Both diagnostics were corrected in profile test cleanup commits `5f3729e01c822f22df7d73a29c2a4336a2535186` and `322d61ac3e2b1172fa2449592bb8733c08fe9565`. A CI run for the final Clippy-cleanup commit has not yet been returned, so final Clippy/CI success is not claimed.


## BCC109 — Explicit T0 seed-stock target allocations

Added profile-owned `TargetDemandSeedStockBinding` as the alternative to BCC107 transformation-output coverage for a required constituent-material target. Each binding pins the exact target slot and material ID/version, an explicit positive allocation in one material quantity basis, and a nonempty evidence reference. A target slot cannot be assigned to both a transformation output and seed stock, and bindings are revalidated when the target declaration, required-slot manifest, or transformation route bindings change.

Integrated founder preflight now treats a required constituent slot as covered only when it has one of those explicit supply bindings. For every founder candidate, each seed-stock allocation is checked against the candidate's existing acquired-material inventory and `FounderSeedProvenance`: the exact material ID/version must be present, provenance must classify it as `AbioticCompositeStock`, and the sum of allocations for that material must fit within the one authoritative acquired-inventory quantity on the same basis. The preflight does not mint inventory, move stock, or credit environmental source presence as acquired material.

**Boundary:** This is finite-stock identity, provenance-class, and allocated-quantity availability validation. The evidence reference is required but its external scientific content is not adjudicated by this contract. The target declaration still does not carry a required numeric amount for constituent-material slots, so this does not prove that the allocated stock meets total biological target demand, nor does it prove chemical usability, accessibility, residual disposition, conversion, energy/redox coupling, or D4–D7 closure. No material identities or biological quantities have been invented.

Regression added for a constituent target supplied by a finite abiotic stock allocation backed by matching acquired inventory and provenance. CI is pending for the BCC109 implementation commit.


**BCC109 CI correction:** Initial CI #2411 failed because the new founder-preflight helper gained a seed-envelope argument and five older unit-test call sites had not yet been updated. Those call sites now explicitly pass an empty seed slice; the new seed-stock regression supplies its candidate envelope. This was a test-call integration error, not a biological route or inventory validation failure. A fresh CI run for the corrected code is pending.


**BCC109 test extension:** Added a second founder-preflight assertion proving an allocation larger than the candidate's acquired stock inventory is rejected with `TargetDemandSeedStockUnavailable`. The CI #2411 failure was limited to five older test call sites not yet passing the new seed-envelope argument; those call sites were corrected, and the over-allocation regression was added afterward. A fresh workflow result for the final code commits has not yet appeared.


**BCC109 verification complete:** CI run #2424 / run ID 47874451117 passed on the branch after the corrected founder test call sites and over-allocation regression were present. Rust engine checks and GUI typecheck/build both succeeded. This verifies implementation and regression suite execution, not biological target sufficiency or D4–D7 closure.


**BCC110 evidence-backed constituent target quantities (2026-12-07):** Added an independently required typed quantity for each required constituent-material target, keyed by the exact domain and subject and carrying profile-scoped provenance/unit. Founder preflight now rejects T0 allocations below that amount or on an incompatible quantity basis, while retaining the authoritative acquired-stock/provenance check. Synthetic regressions cover sufficient, underfunded, wrong-basis and inventory-overallocated cases. Transformation-output routes still lack a guaranteed output quantity and runtime target-quantity enforcement; no biological amounts or routes are inferred. See [BCC110](research/BALANCED-CLOSURE-CYCLE-110-EVIDENCE-BACKED-CONSTITUENT-TARGET-QUANTITIES.md).

**BCC110 verification update (2026-12-07):** CI run ID 47881838043 passed formatting, Clippy with warnings denied, **309 workspace tests**, and GUI typecheck/build. This verifies the seed-stock allocation-vs-required-quantity gate, not biological evidence adjudication or transformation-output/runtime quantity sufficiency.


**BCC111 constituent route quantity-basis compatibility (2026-12-07):** Profile route bindings now require the exact constituent target's independently required, execution-ready quantity parameter and match its basis to the exact producer output port. The generic engine continues to validate each proposal's actual port effect against the declared basis and stoichiometric extent. Synthetic regression rejects a molar target on a mass-basis output. Total output sufficiency, producer capacity and cumulative fulfillment remain open. See [BCC111](research/BALANCED-CLOSURE-CYCLE-111-CONSTITUENT-ROUTE-QUANTITY-BASIS.md).

**BCC111 verification update (2026-12-07):** CI #2441 / run ID 47882475407 passed formatting, Clippy with warnings denied, **309 workspace tests**, and GUI typecheck/build. Producer capacity and runtime/cumulative target fulfillment remain open.


**BCC112 profile-time seed-stock quantity sufficiency (2026-12-07):** Profile construction now rejects T0 seed allocations below the independently required constituent amount or on an incompatible quantity basis. Founder preflight still checks each candidate's actual acquired stock and abiotic provenance. Underfunded and wrong-basis profile-binding regressions added. This does not prove scientific source validity, usability, transformation output sufficiency or biological route closure. See [BCC112](research/BALANCED-CLOSURE-CYCLE-112-PROFILE-SEED-STOCK-QUANTITY-SUFFICIENCY.md).

**BCC112 verification update (2026-12-07):** CI #2449 / run ID 47882919864 passed formatting, Clippy with warnings denied, **309 workspace tests**, and GUI typecheck/build. This verifies profile-time T0 allocation sufficiency and founder inventory/provenance checks, not biological route closure.


**BCC113 D8 process-attempt operation traceability (2026-12-07):** `ExecutionAttempt` now retains request/execution/outcome/transaction references for each underlying child operation. `ProcessExecution::record_operation` verifies process and attempt origin, request/execution linkage, outcome agreement and unique execution identity. Deferred then committed reevaluation of one request is preserved as distinct execution history; no resource effects are copied into the process record. CI #47891798005 passed Rust formatting, Clippy with warnings denied, workspace tests and GUI typecheck/build. This is a D8 orchestration-history primitive only; ProcessDefinition/configuration, bounded objective evaluation, child planning/sequencing and biological maintenance execution remain open. See [BCC113](research/BALANCED-CLOSURE-CYCLE-113-D8-PROCESS-ATTEMPT-OPERATION-TRACEABILITY.md).


**BCC114 version-pinned process invocation context (2026-12-07):** Added `ProcessExecutionContext` and `ProcessExecution::new_with_context`. Each invocation can pin its selected genome-derived configuration, process mode, objective contract and evaluation baseline alongside its exact ProcessDefinition ID/version and organism identity; blank references are rejected. Existing legacy constructor remains available but does not carry complete context. CI #47892351202 passed formatting, Clippy with warnings denied, workspace tests and GUI typecheck/build. This is invocation metadata only; typed D8 ProcessDefinition/mode schemas, objective predicate evaluation, baseline-state semantics, child planning and maintenance coordination remain open. See [BCC114](research/BALANCED-CLOSURE-CYCLE-114-VERSION-PINNED-PROCESS-INVOCATION-CONTEXT.md).


**BCC115 typed D8 maintenance modes (2026-12-07):** Added the four approved D8MaintenanceMode values and a versioned D8ProcessDefinition carrying the selected mode, genome-derived configuration reference and objective-contract reference. ProcessExecution::from_d8_definition pins the exact definition ID/version, organism, mode, configuration, objective and baseline reference. CI #47892814143 passed formatting, Clippy with warnings denied, workspace tests and GUI typecheck/build. Operation graph, trigger logic, child sequencing and biological effects remain open. See [BCC115](research/BALANCED-CLOSURE-CYCLE-115-TYPED-D8-MAINTENANCE-MODES.md).

**BCC116 evidence-gated process completion (2026-12-07):** Added evidence-linked ProcessObjectiveAssessment history to ExecutionAttempt. Completion now fails closed unless the latest retained assessment is satisfied; blank evidence and assessments outside Evaluating/InProgress are rejected. CI #47893106476 passed formatting, Clippy with warnings denied, workspace tests and GUI typecheck/build. This is a generic completion guard only; D8-specific objective evaluators, maintenance predicates and biological maintenance execution remain open. See [BCC116](research/BALANCED-CLOSURE-CYCLE-116-EVIDENCE-GATED-PROCESS-COMPLETION.md).


## 2026-12-07 — M1 scientific baseline A–N approved

The user approved the complete M1 scientific decision package (A–N; no exceptions). The approved reference direction is a monoderm, predominantly cytosolic heterotrophic founder with one selective cytoplasmic membrane and one PG sacculus; facilitated passive glucose uptake (D1); strict homolactic fermentation (D2, net +2 ATP/glucose-equivalent); gradient-driven facilitated lactate export (D3, with physical coupling and energy consequences still to be evidenced); the minimum N/P/S and demand-derived amino-acid source strategy; only founder-required D5 processing and D6/D7 material/structure routes; condition-based D8 maintenance without a universal interval; a fully declared T0 founder with finite ATP and abiotic composite stock; a finite static-initialized chemically defined low-oxygen freshwater environment without hidden replenishment; passive water exchange and only evidence-supported ion/pH regulation; a minimum capability-to-machinery graph with essential post-T0 renewal; no movement/cross-layer requirement for baseline viability; and sustained founder self-maintenance (not growth/reproduction) as the M1 exit criterion.

**Milestone boundary:** M1 proves the self-maintaining founder. Reproduction and viable descendant establishment remain M2; evolution remains M3. The previously approved combined pre-evolution proof still requires M1 plus M2. No conflict or milestone expansion is implied.

**Not a scientific-parameter closure:** exact source species/recipes and amounts, founder seed composition/quantities, environmental values, kinetic laws and coefficients, D3 coupling, D4 uptake energy effects, D5–D7 reaction/assembly recipes, D8 condition predicates and lifecycle effects, machinery renewal costs, water/ion/pH quantitative laws and acceptance horizon remain evidence-backed specification tasks. Unknown is not zero. See the Decision Status Register and Transformation Matrix Register M1 approval addendum.


**2026-12-07 — General biological simulation foundation approved:** M1's shared kernel and transaction/resource contracts must be organism-architecture agnostic. The monoderm prokaryote-like founder is the first M1 reference profile, not a universal cell schema. Future organism profiles must be able to represent additional/nested membranes, compartments and organelles, distinct genetic organization, intracellular transport, symbiosis, colonies and multicellular specialization (including plant-, fungal- and animal-like forms) without replacing the core transaction engine. M1 scope remains unchanged: implement the general foundations and prevent accidental prokaryote-specific kernel invariants; do not implement eukaryotic biology or multicellular life as M1 acceptance requirements. See the 2026-12-07 addendum in [Decision Status Register](DECISION-STATUS-REGISTER.md) and [Transformation Matrix Register](research/TRANSFORMATION-MATRIX-REGISTER.md).


**BCC117 implementation increment (2026-12-07):** Added typed compartment identity and a generic nested-compartment topology primitive with explicit boundary-structure references and validation for duplicate IDs, missing parents/boundaries, self-parenting and cycles. The M1 envelope requirements remain in the M1-specific founder acceptance contract. This topology layer does not yet model compartment-owned inventories or cross-boundary transport/energy. CI verification pending; see [BCC117](research/BALANCED-CLOSURE-CYCLE-117-GENERAL-BIOLOGICAL-SIMULATION-FOUNDATION.md).


**BCC117 integration increment (2026-12-07):** Compartment topology is now retained by `OrganismStateAggregate` through an explicit validated attachment method, and is revalidated against the organism's owned structure collection. A founder-level regression proves a monoderm M1 organism can retain a membrane-bounded cytosol using the same generic representation. This remains topology-only; per-compartment resource ownership and cross-boundary transport are still open. CI pending.


**BCC118 conditional homeostasis correction (2026-12-07):** Removed Fm12 ion/pH homeostasis from the unconditional M1 baseline machinery manifest. Profile-specific requirements may still include it when justified by the selected phenotype and complete mechanism/accounting evidence. This preserves passive water exchange as baseline and avoids requiring unsupported active regulation. Regression updated; CI pending. See [BCC118](research/BALANCED-CLOSURE-CYCLE-118-CONDITIONAL-ION-PH-HOMEOSTASIS.md).


**BCC119 — Positive T0 ATP presence gate (2026-12-07):** M1 founder readiness now blocks a zero/non-positive explicit ATP reserve and reports it under the EnergyReserve domain. Positive ATP clears only the presence gate; no numeric sufficiency threshold or bootstrap-feasibility claim is inferred. Tests cover zero and positive cases. CI pending; see [BCC119](research/BALANCED-CLOSURE-CYCLE-119-T0-ATP-RESERVE-GATE.md).


**BCC120 — Required capability-to-machinery closure (2026-12-07):** Profile catalog construction now rejects any required capability whose exact versioned realizer's machinery class is absent from the profile's required machinery manifest. Positive and negative regression cases added. This closes only the declared dependency edge; T0 machinery instantiation/activation, transformation prerequisite closure, machinery synthesis/renewal and bootstrap sufficiency remain open. CI pending. See [BCC120](research/BALANCED-CLOSURE-CYCLE-120-REQUIRED-CAPABILITY-MACHINERY-CLOSURE.md).


**BCC121 — Required transformation-to-capability closure (2026-12-07):** Profile catalog construction now resolves every capability ID/version required by each exact required transformation and rejects missing definitions or capabilities not declared founder-required. Combined with BCC120, the static manifest chain is required transformation → exact required capability realizer → required machinery class. This does not establish T0 machinery presence/activation, material/temporal handoffs, finite synthesis/renewal supply or bootstrap feasibility. Regression coverage added; CI verification pending. See [BCC121](research/BALANCED-CLOSURE-CYCLE-121-REQUIRED-TRANSFORMATION-CAPABILITY-CLOSURE.md).


**BCC122 — T0 functional machinery readiness (2026-12-07):** Exact-version founder/profile validation now rejects required machinery classes without a functional realizer on an intact, functional, positively composed host structure. Each required capability must also have its exact profile-scoped instance with Approved/Derived positive expression abundance and a matching functional realizer/host. This upgrades static presence to a declared T0 readiness check; it does not prove kinetic operation, material/ATP sufficiency, bootstrap order or renewal. A regression test rejects zero expression abundance and accepts positive execution-ready expression; CI verification remains pending. See [BCC122](research/BALANCED-CLOSURE-CYCLE-122-T0-MACHINERY-READINESS.md).


**BCC122 extension — executable capability-definition evidence:** T0 founder/profile validation now also requires every required capability's accepted-substrate evidence to be Approved/Derived with at least one exact material ID/version, and its versioned response-law reference to be Approved/Derived. Regression coverage rejects unresolved definition evidence, zero expression abundance and accepts positive execution-ready expression. The gate does not yet resolve substrate references against the run-pinned material catalog or execute the response law; CI remains pending. See [BCC122](research/BALANCED-CLOSURE-CYCLE-122-T0-MACHINERY-READINESS.md).


**BCC122 material-reference integration:** Integrated founder preflight now resolves every required capability's accepted-substrate ID/version against the same run-pinned MaterialCatalog used for the founder batch. Unknown exact material versions are rejected. This is identity/catalog closure only: it does not establish available amount, compartment, accessibility, transport or energetic sufficiency. Regression coverage for unknown material references remains to be added; CI pending. See [BCC122](research/BALANCED-CLOSURE-CYCLE-122-T0-MACHINERY-READINESS.md).


## 2026-12-07 — BCC123: first integrated resource pathway

The first sequential biological resource pathway is now verified through public SimulationState entry points: D1 transfers environmental glucose into R6/cytosolic free substrate; D2 consumes that same state and credits lactate plus the approved ATP yield. Both operations commit separately through the shared transaction boundary. CI run 47909005652 passed formatting, Clippy with warnings denied, 330 workspace tests and GUI typecheck/build. This is a test-fixture integration only; it does not close D3 export, D4–D7 material/structure renewal, D8 maintenance, quantitative bootstrap or M1 viability. See [BCC123](research/BALANCED-CLOSURE-CYCLE-123-INTEGRATED-D1-D2-CARBON-ENERGY-PATHWAY.md).


## 2026-12-07 — BCC124: D3 proton-coupled export contract

Implemented a profile-scoped, evidence-gated D3 candidate in `crates/evosim-core/src/d3.rs`. The exact lactate/proton material versions, transporter identity, positive proton:lactate molar ratio, outward-favourable proton-gradient direction and versioned response law are represented as profile evidence. Execution readiness fails closed unless all evidence is Approved/Derived and the proton gradient is outward-favourable. This is not yet a runtime gradient evaluator or inventory-changing D3 transaction. Exact state-bound electrochemical driving force, material-catalog resolution, local aqueous proton/lactate credits, pH/energetic accounting and atomic commit remain open. See [BCC124](research/BALANCED-CLOSURE-CYCLE-124-D3-PROTON-COUPLED-EXPORT-CONTRACT.md).


BCC124 follow-up: D3 now includes a snapshot-bound electrochemical-gradient evidence state. Export readiness checks exact profile, snapshot and proton material version, approved/derived evidence and a positive inside-minus-external Δμ_H+ in J/mol. It still does not derive Δμ from pH/concentration/voltage or commit material transfers. Runtime state integration and local chemistry/energy accounting remain open.


### BCC125 — Cytosolic solute accounting

Added a distinct organism-owned cytosolic solute inventory and connected it to the shared transformation accounting-location resolver and staging path. It is not an R11 resource category. This supplies a correct physical owner for intracellular dissolved species such as the proton input in the approved D3 candidate. CI run 47916511968 passed formatting, Clippy, 334 workspace tests and GUI typecheck/build. D3's complete two-material atomic transfer, chemistry response and end-to-end regressions remain open. See [BCC125](research/BALANCED-CLOSURE-CYCLE-125-CYTOSOLIC-SOLUTE-ACCOUNTING.md).


### BCC126 — Multi-material identity-preserving transfer

The shared transformation contract now supports two or more distinct material identities moving together as one atomic operation, with exact input/output identity pairing, independent port effects, stoichiometric extent checks and per-species quantity equality. This avoids misclassifying coupled co-transport as chemical conversion or splitting it across transactions. Synthetic tests cover balanced and unbalanced co-transport. D3 execution remains blocked on quantity-bearing electrochemical-gradient energy accounting: the current snapshot-bound J/mol value is intensive and does not specify the total gradient energy depleted by a proton flux. No ATP cost, ratio, pH response or kinetics is inferred. See [BCC126](research/BALANCED-CLOSURE-CYCLE-126-MULTI-MATERIAL-IDENTITY-TRANSFER.md).


### BCC127 — D3 electrochemical work derivation

D3's snapshot-bound proton electrochemical driving-force evidence can now derive the work released by a proposed outward proton amount as `W = Δμ × n(H⁺)`, returned in joules. Stale snapshot, provisional/unfavourable evidence and non-positive amounts fail closed. This is a derived quantity only; it is not yet an authoritative energy reserve or a committed state debit. D3 execution remains blocked until a quantity-bearing gradient-energy reserve is represented and atomically debited with both material transfers. CI run 47918247695 passed formatting, Clippy, 337 workspace tests and GUI typecheck/build. See [BCC127](research/BALANCED-CLOSURE-CYCLE-127-D3-ELECTROCHEMICAL-WORK-DERIVATION.md).


### BCC128 — D3 gradient-energy ownership and atomic debit

Specified the missing authoritative owner and fail-closed commit boundary for D3's BCC127-derived electrochemical work. The reserve must be finite, joule-denominated, organism/profile/proton/snapshot pinned, and explicitly initialized or derived from evidence; it is not ATP or a generic energy source. A single D3 commit must debit lactate, proton and gradient-energy reserve while crediting both exact materials to the same local aqueous phase. Stale driving-force evidence must be refreshed after every successful export. This is a contract specification only: runtime energy ownership, candidate staging, and acceptance tests remain open. See [BCC128](research/BALANCED-CLOSURE-CYCLE-128-D3-GRADIENT-ENERGY-OWNERSHIP-AND-ATOMIC-DEBIT.md).


### BCC128 implementation update — finite gradient reserve owner

Added an optional organism-owned `D3GradientEnergyReserve` to `OrganismMaterialState`, distinct from ATP and material inventories. It is pinned to organism, genome-bound profile, exact proton material version and snapshot; organism aggregate construction rejects owner/profile mismatch. Explicit debit returns a remaining positive reserve pinned to the resulting snapshot and rejects insufficient energy. Reserve retention is preserved when material inventories are rebuilt. D3 remains non-executable: founder initialization, operation-level snapshot validation, joint material/energy candidate staging and one atomic commit are still open. No reserve amount or replenishment is inferred.


### BCC128 implementation update — atomic D3 candidate path

Added a specialized `SimulationState::commit_d3_transformation` entry point. It resolves the exact transformation and material definitions from run-pinned catalogs, checks execution-ready profile-scoped D3 capability evidence, and sends the operation through a specialized VersionedState commit path. That path requires paired lactate/proton source and destination effects, profile-evidenced proton stoichiometry, a shared local aqueous destination occupied by the organism, and declared energy/organism/environment commit scopes. It stages the reserve debit alongside the generic material/phase candidate and publishes once through AUD-089. Exact depletion to zero is represented explicitly. End-to-end success/rollback tests and approved founder reserve initialization remain open; D3 is not yet called executable.


### BCC128 evidence-initialization refinement

Added `D3GradientEnergyReserve::from_evidence`: initialization requires an explicit joule-valued reserve with Approved/Derived status and provenance scoped to the selected profile. Provisional/unresolved evidence and incompatible units fail closed. The low-level explicit constructor remains available for controlled construction/tests, but founder/profile initialization does not yet call the evidence-gated constructor. A reserve may be exactly depleted to an explicit zero balance; subsequent positive debit fails. CI run 47929937973 passed Rust engine checks, workspace tests/Clippy and GUI typecheck/build at this code head. End-to-end D3 transaction regressions and T0 reserve initialization remain open.


### BCC128 atomic commit regression

Added a runtime-level success regression through `VersionedState::commit_d3_transformation_candidate`. It stages and commits the paired identity-preserving lactate/proton transfer into one organism-occupied aqueous patch together with the snapshot-bound gradient-energy debit. Assertions verify both organism inventories are debited, both environmental aqueous inventories receive the exact material quantities, the finite reserve decreases by the derived work and is rebound to the resulting snapshot, one transaction is recorded, and the request is committed at the new revision. Separate candidate-stage tests verify insufficient reserve and stale gradient evidence fail without mutating runtime state. CI run 47931282834 passed Rust formatting, Clippy, all 342 workspace tests and GUI typecheck/build.

**Remaining D3 blockers:** the public `SimulationState::commit_d3_transformation` wrapper still needs a full run-pinned integration regression; reserve evidence is not yet wired into T0 founder initialization; destination-capacity/chemistry limits and fresh-gradient evidence after non-D3 state changes need explicit treatment. D3 is not yet closed or claimed as M1-viable.


### BCC129 implementation cross-check — D3 public commit / D4 source boundary

D3 now has a public `SimulationState::commit_d3_transformation` integration regression against run-pinned profile and material catalogs, in addition to runtime-level atomic material/energy commit tests. CI #47932189487 passed formatting, Clippy, 343 workspace tests and GUI typecheck/build. Synthetic evidence/quantities are test-only; actual M1 D3 remains profile-gated on approved transporter/response-law and T0 reserve evidence.

D4's generic environmental-to-acquired-material atomic transfer path is already exercised by the public generic transformation dispatcher and insufficient-source rollback test. M1-specific D4 acquisition is not closed: exact source forms/versions, source persistence, local availability, compatible transporter/realizer and energetic effects remain unresolved. Do not add a second D4 engine or invent source identities.


### D4 source-route evidence review

Literature supports ATP-coupled GlnPQ uptake of glutamine/glutamate in *Lactococcus lactis* (PMIDs 15795228, 26553850) and ATP-dependent, not PMF-driven, phosphate uptake in *Streptococcus lactis* ML3 (PMID 3119562). Free cysteine remains unsafe as a persistent default: *L. lactis* MG1363 cysteine-transporter expression is conditional/uncertain (PMCID PMC7375092), and free cysteine can oxidize rapidly in oxygenated neutral-pH solutions (DOI 10.1111/mmi.14403). The generic D4 transaction already works; profile-specific source materials/realizers and energetic contracts require a reference-phenotype and cysteine-route decision. No source concentrations, speciation fractions or uptake costs are inferred.


### BCC130 — Approved M1 D4 source strategy

The initial organism profile source strategy is approved: L-glutamine/L-glutamate via ATP-coupled GlnPQ-like uptake; orthophosphate via ATP-dependent, speciation-aware uptake; cysteine excluded as a default source pending a supported free-cysteine/cystine/peptide route and redox/persistence ledger; remaining amino-acid sources derived from reconciled R3/PG demand deficits rather than a universal amino-acid medium. This is a profile decision, not an architecture constraint on the general engine.

D4 must reuse the existing generic environmental-to-acquired atomic transfer and add the ATP debit to the same proposal/commit. Exact material IDs/versions, phase/source availability, capability/realizer, response law, phosphate speciation and ATP coefficients remain execution gates. D5 conversion and all constituent/residual accounting remain separate. See [BCC130](research/BALANCED-CLOSURE-CYCLE-130-APPROVED-M1-D4-SOURCE-STRATEGY.md).


### BCC131 — Demand-derived source deficit primitive

Added a shared target-demand accounting function that computes the positive environmental source deficit for one exact material ID/version after compatible T0 stock and enabled internal-route output are subtracted from aggregate demand. It supports amount, mass and count bases, rejects mixed bases/overflow, and returns no source requirement when supply covers demand. This is the accounting foundation for BCC130's demand-derived amino-acid source membership; it does not select material sources or claim uptake feasibility. Not yet wired to the complete M1 R3+PG demand declaration or D4 source-route execution. See [BCC131](research/BALANCED-CLOSURE-CYCLE-131-DEMAND-DERIVED-SOURCE-DEFICITS.md).


### BCC132 — Cross-domain exact-form demand aggregation

Added aggregation of approved/derived constituent material + required-amount slots across R3, PG and membrane domains. Identical material ID/version demand is summed with checked arithmetic; L/D forms and distinct versions remain separate. Missing/unresolved pairs, mixed bases and overflow fail closed. Regression confirms shared L-alanine demand combines across R3+PG while D-alanine remains separate. CI #47950031659 passed formatting, Clippy, 347 workspace tests and GUI typecheck/build. This is not yet bound to a complete M1 profile or source-set/runtime D4 route. See [BCC132](research/BALANCED-CLOSURE-CYCLE-132-CROSS-DOMAIN-CONSTITUENT-DEMAND-AGGREGATION.md).


### BCC133 — Demand-to-source-deficit integration

Connected cross-domain target-demand aggregation to exact-form environmental source deficit derivation. The profile declaration now computes positive deficits only after every demanded material has an explicit compatible T0/internal-supply record; missing records, duplicates, mixed bases and overflow fail closed. Regression exercises distinct L- and D-alanine deficits. CI #47950259883 passed 348 workspace tests, Clippy, formatting and GUI typecheck/build. Actual M1 demand and organism inventory bindings plus D4 source-specific routes remain open.


### BCC134 — ATP-coupled identity-preserving acquisition

The shared transformation validator now allows identity-preserving material transfer to carry an explicit ATP effect when the definition declares a per-extent ATP specification; neutral definitions still reject non-neutral effects and unresolved ATP specifications remain deferred. This is required to model ATP-coupled D4 uptake without pretending the acquired molecule changes identity. A public SimulationState regression exercises source debit, acquired-material credit and ATP debit in one transaction. CI verification is pending. Test coefficients are synthetic only; M1 source-specific ATP costs remain unresolved. See [BCC134](research/BALANCED-CLOSURE-CYCLE-134-ATP-COUPLED-IDENTITY-TRANSFER.md).


### BCC134 CI verification

CI #47950983539 passed formatting, Clippy, all 350 workspace tests and GUI typecheck/build. The public atomic acquisition regression verifies exact source debit, acquired-material credit and ATP reserve debit in one transaction/revision. The coefficients and material are synthetic test fixtures; no M1 uptake coefficient is selected.


### BCC135 — D5 MurI glutamate racemization vertical slice

Implemented a profile-scoped, evidence-gated D5 conversion from acquired L-glutamate to D-glutamate using a MurI-like Fm06 realizer. The public SimulationState test verifies acquired-source debit, D-form product credit, exact C/H/N/O balance and one atomic transaction/revision. MurI's L↔D glutamate reaction is cofactor-independent; D-Glu incorporation by MurD is a separate ATP-dependent downstream step. CI #47951534629 passed formatting, Clippy, 351 workspace tests and GUI typecheck/build. Test material chemistry/quantities and host abundance are synthetic; actual source speciation, M1 profile expression/capacity and downstream MurD route remain open. See [BCC135](research/BALANCED-CLOSURE-CYCLE-135-D5-MURI-GLUTAMATE-RACEMIZATION.md).


### BCC136 — D5 RacD aspartate racemization vertical slice

Added a profile-scoped, evidence-gated RacD-like Fm06 conversion from acquired L-aspartate to D-aspartate, with exact C/H/N/O balance and atomic acquired/product inventory movement. RacD is PLP-independent; downstream AslA incorporation of D-Asp into the UDP-MurNAc/L-Lys precursor is ATP-dependent D6 work. CI #47951985054 passed formatting, Clippy, 352 workspace tests and GUI typecheck/build. Test values are synthetic; source availability/speciation, RacD expression/capacity and AslA ATP/ADP/phosphate accounting remain open. See [BCC136](research/BALANCED-CLOSURE-CYCLE-136-D5-RACD-ASPARTATE-RACEMIZATION.md).


### BCC137 — Sequential D4→D5 glutamate resource pathway

A single public SimulationState run now executes finite aqueous L-glutamate acquisition into organism acquired-material inventory with an explicit ATP debit, followed by MurI-like L-glutamate→D-glutamate processing into product inventory with C/H/N/O balance. The second operation consumes the exact material credited by the first and commits at the next revision. CI #47952666370 passed formatting, Clippy, 353 workspace tests and GUI typecheck/build. Source stock, ATP coefficient and response-law values are synthetic fixture data, not M1 defaults. Actual source speciation, transporter evidence, target-demand binding and D6/D7 remain open. See [BCC137](research/BALANCED-CLOSURE-CYCLE-137-SEQUENTIAL-D4-D5-GLUTAMATE-PATHWAY.md).


### BCC138 — D4 ATP-coupled L-glutamine acquisition

Added a profile-scoped GlnPQ-like Fm05 acquisition route for exact L-glutamine material identity. The public SimulationState regression debits finite local aqueous stock, credits organism acquired-material inventory and debits ATP in one atomic transaction. CI #47953026456 passed formatting, Clippy, 354 workspace tests and GUI typecheck/build. Source amount and ATP coefficient are synthetic fixture values; actual M1 chemical speciation, transporter response, energetic calibration and environmental stock remain open. See [BCC138](research/BALANCED-CLOSURE-CYCLE-138-D4-GLUTAMINE-ACQUISITION.md).


### BCC139 — Evidence-gated orthophosphate speciation

Added a shared phosphate equilibrium helper that distributes a finite local orthophosphate total across H3PO4, H2PO4-, HPO4²- and PO4³- using profile-scoped approved/derived conditional pKa evidence and the patch pH. The resulting state is pinned to profile, snapshot and patch; no pKa, pH, stock or replenishment is hardcoded. CI #47953486343 passed 358 workspace tests, Clippy, formatting and GUI build/typecheck. This is not yet wired to environmental species inventories or D4 transporter/ATP acquisition. See [BCC139](research/BALANCED-CLOSURE-CYCLE-139-ORTHOPHOSPHATE-SPECIATION.md).


**BCC139 proton accounting extension:** speciation output now also reports the amount of proton equivalents bound to phosphate relative to PO4³-. This exposes the finite buffer/proton burden; it does not debit or replenish the buffer automatically. The environment model must reconcile that amount and pH response before phosphate chemistry is considered closed.

BCC139 verification: CI #47953783142 passed formatting, Clippy, 358 workspace tests and GUI typecheck/build. Speciation state also reports phosphate-bound proton equivalents relative to PO4³-; the finite buffer/proton inventory remains an explicit environment-model obligation.


### BCC140 — D3 atomic export evidence gate

The D3 atomic commit now requires an execution-ready profile-scoped contract, matching transformation profile, and exact required capability ID/version. Provisional/unresolved transporter, coupling ratio, outward gradient direction or response-law evidence is rejected before staging; regression verifies no state or request-history mutation. Existing runtime integration verifies lactate + proton transfer to one local aqueous patch and finite snapshot-bound gradient-energy debit in one atomic transaction. CI #47955340305 passed formatting, Clippy, 359 workspace tests and GUI typecheck/build. Synthetic test evidence/quantities only; M1 transporter, ratio, response law, gradient potential, reserve initialization/quantity and sustainable capacity remain open. See [BCC140](research/BALANCED-CLOSURE-CYCLE-140-D3-ATOMIC-EXPORT-EVIDENCE-GATE.md).


## Adaptive-resolution foundation — 2026-12-08

**Approved direction:** adaptive, mixed-resolution representation; pause broad chemical-species expansion; establish conservative aggregate/refinement compatibility; integrate R1–R10 and migrate D1–D8 incrementally; stress-test with detailed Glm chemistry; benchmark population scale. This is a staged refactor, not a wholesale M1 rewrite.

**Canonical plan and acceptance checklist:** [Adaptive-Resolution Foundation Plan](ADAPTIVE-RESOLUTION-FOUNDATION-PLAN.md). **Execution tracker:** [GitHub Issue #14](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/14).

**Status:** planning/documentation established; adaptive-resolution runtime contract, refinement/coarsening implementation, transformation compatibility, migration and performance gates remain NOT STARTED / NOT VERIFIED. Begin at ARF-1 and the smallest ARF-2 vertical slice. Do not mark tasks complete without source, test and CI evidence.


### Implementation progress — 2026-12-08

**ARF first slice merged and verified:** [PR #15](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/15), merge commit `a3201e5411e674bc44a11ee60d975877b7172be3`; post-merge CI [48089225672](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48089225672) passed (Rust engine + GUI).

The core now has an organism-independent, versioned resolution policy (minimum/default/maximum levels), per-pool resolution, absolute `MaterialQuantity`, provenance-backed composition, and pure exact-version mass-refinement proposals. Partial compositions retain unresolved remainder; missing evidence, unknown material versions and incompatible quantity bases fail closed.

**Still open:** runtime owner-state integration and atomic replacement; richer availability/uncertainty/concentration/capacity semantics; general composition bases; coarsening; transformation minimum-resolution contracts; R1–R10/D1–D8 migration; Glm mixed-resolution stress test; population benchmarks. Continue at ARF-1/ARF-2, not biochemical inventory expansion.


### Adaptive-resolution runtime integration — 2026-12-08

[PR #16](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/16) merged as `9ca555dae57c9eeaa79086734d25576b049bbe1e`. PR CI passed ([48092081112](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48092081112), Rust + GUI). The R1–R10 resource owner now supports an explicit adaptive aggregate state; exact-version complete-composition refinement stages into a revision-bound runtime candidate and is published through the existing atomic transaction commit. Partial composition cannot be silently discarded. Post-merge CI [48092214165](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48092214165) is pending. Next: mixed-resolution aggregate/detailed transformation compatibility and conservative coarsening.


### Mixed-resolution resource ownership and coarsening — 2026-12-08

[PR #17](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/17) implements mixed identified-plus-unresolved R-pool ownership and conservative coarsening. Partial refinement preserves known exact-version material entries and a quantified unknown mass remainder in one pool. Coarsening rebuilds a partial aggregate composition without assigning an identity to the remainder; fully identified mass inventories require caller-supplied composition evidence. Candidate staging is revision-bound; atomic publication remains on the existing transaction path. PR CI [48094737202](https://github.com/${repo}/actions/runs/48094737202) and post-merge CI [48095003622](https://github.com/${repo}/actions/runs/48095003622) both passed Rust and GUI. Merge commit: `a40d7e641a42b0ec18b38a53ccac0f3be7ea7325`. ARF-2 remains partially open for richer non-mass composition, uncertainty/information-loss, availability/activity/capacity semantics and additional property tests. Next: transformation minimum-resolution contracts and mixed-resolution transaction execution.


**Post-merge verification:** [CI 48095003622](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48095003622) passed on merge commit `a40d7e641a42b0ec18b38a53ccac0f3be7ea7325` (Rust engine + GUI).


### Adaptive-resolution transformation contracts — 2026-12-08

[PR #18](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/18) adds per-input minimum-resolution requirements and enforcement in both transformation evaluation and runtime staging. Exact identified entries in mixed pools remain executable; aggregate inputs request refinement; unknown constituents and unsupported detailed chemistry defer. Aggregate-native transformation effects/ledgers and output-side requirements remain open. CI pending.


### Output-side transformation resolution — 2026-12-08

PR #19 adds per-output minimum-resolution requirements and runtime/evaluator checks. Material-specific credits may target identified, mixed, or explicitly absent pools; adaptive aggregate destinations request refinement and unresolved destinations defer. Aggregate-native transformation effects remain open. CI pending.


### D1 mixed-resolution pathway integration — 2026-12-08

[PR #20](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/20) proves end-to-end D1 acquisition into mixed R6 through the public atomic SimulationState commit. The exact glucose source debit equals the R6 identified-entry credit; unknown remainder/evidence are preserved. Cytosolic free-substrate reconciliation now accepts identified entries inside mixed R6 without treating the unknown remainder as substrate. PR CI [48099036304](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48099036304) passed; post-merge CI pending. Next migrate D2–D8 with operation-specific substrate-resolution requirements.


### D1→D2 mixed-resolution pathway — 2026-12-08

[PR #21](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/21) extends D1 acquisition into D2 fermentation using the same mixed R6 state. D2 consumes only 0.25 mol identified glucose, credits 0.5 mol lactate and ATP, preserves the 1 kg unknown remainder/evidence, and updates cytosolic glucose to the remaining 0.375 mol. PR CI [48099664649](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48099664649) passed Rust and GUI; post-merge CI pending. This is an end-to-end D1→D2 proof, not aggregate-substrate fermentation.


## D4/D5 source-path status correction and next M1 gate — 2026-12-08

A source audit of the current implementation branch found that D4 and D5 were already implemented beyond the prior adaptive-resolution handoff's stated next action:

- `d4_source.rs` provides demand-bound exact material/version matching against finite aqueous phase stock, retaining unmet demand explicitly and authorizing only amounts within the matched deficit.
- `SimulationState::commit_d4_aqueous_acquisition` validates the exact aqueous source → acquired-material identity transfer, run-pinned transformation/capability, exact accepted substrate, ATP effect and shared atomic commit.
- Public integration test `public_d4_glutamate_acquisition_flows_into_d5_mur_i_processing_in_one_run` commits D4 finite L-glutamate uptake with ATP debit, then consumes that exact acquired material through D5 MurI to produce D-glutamate, with material/ATP assertions.
- Public test `public_d4_glnpq_glutamine_acquisition_debits_source_and_atp_atomically` proves a second D4 source/material path and ATP debit.
- D5 L-glutamate→D-glutamate and L-aspartate→D-aspartate conversions have separate public atomic tests.

**Important boundary:** These D4/D5 proofs are ordinary exact-material transaction paths. They do not yet prove D4/D5 interoperability with mixed-resolution R1–R10 pools. D1→D2→D3 remains the only connected mixed-R6 end-to-end proof. Do not count the D4/D5 tests as completion of the adaptive-resolution D1–D8 migration.

### Correct next M1 work

The next biological-pathway gate is **D6 Gate 1: profile-owned target choice and exact material-identity closure**, not another generic transaction scaffold and not a speculative MurC–MurF implementation.

BCC141 and `M1-D6-PEPTIDOGLYCAN-PRECURSOR-IMPLEMENTATION-BOUNDARY.md` explicitly block executable D6 chemistry until the selected profile's exact species, ionic/protonation convention, PG chemotype (mDAP vs L-lysine or other evidenced branch), complete precursor/cofactor identities, and route dependencies are closed. Existing Glm species/catalog and four Glm reaction declarations are useful partial assets, but the D1 test catalog's glutamate/glutamine/aspartate entries remain test-only and cannot be promoted to production identities.

D7 structure incorporation and D8 maintenance remain downstream of a complete, owned D6 precursor and its membrane/carrier/translocation route. D8's process-operation traceability primitive is not a biological maintenance cycle.

**Adaptive-resolution status:** D1→D2→D3 is proven through mixed R6. D4/D5 have exact-material atomic pathways but no mixed-resolution R1–R10 migration proof. D6/D7/D8 adaptive migration remains open. Aggregate-native effects/ledgers, Glm mixed-resolution stress testing and population scaling remain open.

**Next action:** close the profile decision/evidence boundary for the first D6 target and exact source/material manifest. Do not create executable chemistry, seed hidden UDP-MurNAc, infer ATP costs or choose mDAP/lysine without explicit profile evidence. Once Gate 1 closes, implement the first fully balanced D6 reaction as a connected transaction and migrate it into adaptive-resolution contracts.


## BCC145/BCC146 — approved mDAP profile and supply-route gate (2026-12-08)

The first M1 prokaryotic profile now selects **meso-diaminopimelate (mDAP)-based peptidoglycan** at MurE, by explicit user approval. This is a profile-owned choice, not a universal engine invariant. See [BCC145](research/BALANCED-CLOSURE-CYCLE-145-APPROVED-MDAP-PROKARYOTIC-PROFILE-DECISION.md).

The mDAP product choice does not select its biosynthetic route. BCC146 records the common LysC→Asd→DapA→DapB upstream spine and four lineage-dependent THDPA-to-mDAP variants (succinylase, acetylase, DapL aminotransferase, DapDH dehydrogenase). The first profile has not selected a named organism/phenotype or supplied enzyme-presence evidence, so no variant is silently chosen and no route is executable. See [BCC146](research/BALANCED-CLOSURE-CYCLE-146-MDAP-BIOSYNTHESIS-DEPENDENCY-MANIFEST.md).

**Next work:** profile-owned mDAP target and pathway-variant declaration (including unresolved/blocked state), then establish organism/phenotype enzyme evidence or an explicitly finite environmental mDAP acquisition route. Pin exact ionic species and balanced reactions before implementation. D-aspartate is not mDAP. MurE remains blocked pending complete UDP-MurNAc-tripeptide context, mDAP supply, ATP/ADP/Pi and divalent-cation accounting. Adaptive-resolution migration and D7/D8 remain open.


## BCC147 — sequencing correction: adaptive/general foundation precedes M1 completion (2026-12-08)

**Authoritative execution order, reaffirmed:**

1. Generalize the simulation architecture so organism-specific biology is supplied by profiles rather than hardcoded into core engine behavior.
2. Complete adaptive resolution across aggregate pools, functional subpools, identified materials and detailed molecular species, including refinement/coarsening, mixed-resolution accounting and uncertainty/information-loss semantics.
3. Generalize transaction execution and ledgers across D1–D8: resolution-aware inputs/outputs, conservation, energy/cofactor accounting, atomic commit, stale-state rejection and rollback.
4. Stress-test the generalized foundation using Glm and connected mixed-resolution resource flows, including aggregate-native effects and finite energy/coproduct accounting.
5. Resume M1 biological pathway completion (including the approved mDAP profile, D6, D7 and D8) on top of that foundation.
6. Scale to populations of hundreds/thousands of cells and validate performance/correctness.

**Scope correction:** mDAP approval (BCC145) is a preserved profile decision for the later M1 pathway phase. mDAP supply-route research (BCC146) is background/dependency knowledge, not authorization to divert the current implementation sprint into completing M1 biology. Do not implement additional organism-specific pathway chemistry now unless it directly closes a prerequisite for the general adaptive-resolution foundation or a deliberately chosen foundation stress test.

**Immediate work priority:** resume the adaptive-resolution/generalization backlog. In particular close generic amount/count and concentration/activity semantics, availability/capacity and uncertainty/information-loss semantics; aggregate-native transformation effects and ledgers; migrate D4/D5 and then D6–D8 as resolution-aware transaction proofs; complete Glm stress test; then population scaling. Preserve all existing exact-material pathways as test fixtures while avoiding organism-specific expansion.

This sequencing supersedes any BCC145/BCC146 wording that could be read as making mDAP biosynthesis the next implementation priority. The tldraw planning board, issue #14 checklist and GitHub roadmap must all reflect this same order.


## BCC148 — synchronized baseline and adaptive-resolution handoff (2026-12-08)

This entry supersedes earlier status snapshots and any older “next action” text that directs work straight into D6/mDAP chemistry or treats D1→D2 as the latest mixed-resolution proof. Historical records remain intact.

### Project interpretation
M1 has substantial reusable foundations and biological transaction work. Adaptive resolution is a generalization/migration of that work, not a restart and not a reason to discard exact-material pathways. Preserve existing M1 code and tests as reference implementations and fixtures; migrate the relevant operations through the generalized contracts incrementally.

### Verified current adaptive baseline
- PRs #15–#19: policy/representation, runtime ownership and candidate staging, mixed identified-plus-unresolved pool ownership, conservative mass-basis coarsening/refinement, and material-specific input/output minimum-resolution guards are merged.
- PR #20: D1 acquisition into mixed R6 is merged.
- PR #21: D1→D2 mixed-resolution chain is merged.
- PR #23: D1→D2→D3 connected mixed-resolution chain is merged. PR CI #48103848797, branch push CI #48103828701, and post-merge CI #48104090833 passed Rust + GUI.
- D4/D5 already have exact-material public atomic pathways (including glutamate acquisition→MurI processing and glutamine acquisition), but these are not yet mixed-resolution R1–R10 migration proofs.
- Existing Glm identities/reaction-balance and catalog work are useful detailed fixtures, not proof of an executable mixed-resolution pathway.

### Current gates
- ARF-1: PARTIAL — contextual versioned policy and four representation levels exist; policy inheritance/overrides and complete semantic qualifiers remain.
- ARF-2: PARTIAL — evidence-backed mass-basis refinement/coarsening and explicit unresolved remainder exist; generic amount/count composition, concentration/activity, availability/capacity and uncertainty/information-loss semantics remain.
- ARF-3: PARTIAL — material-specific input/output resolution guards exist; aggregate-native effects/ledgers and complete process-level contracts remain.
- ARF-4: PARTIAL — D1→D2→D3 is proven through mixed R6; migrate existing D4/D5 and then D6–D8 where dependencies and exact constituent requirements permit. Do not infer aggregate-safe chemistry.
- ARF-5: NOT STARTED — mixed aggregate/detailed Glm pathway stress test with finite substrates, coproducts and energy.
- ARF-6: NOT STARTED — population-scale correctness/performance benchmarks.
- ARF-7: IN PROGRESS — keep board, plan, roadmap, issue, source/tests and exact-commit CI synchronized.

### Immediate execution sequence
1. Close the next generic adaptive-resolution semantic gap (prioritize quantity/unit dimensional semantics and uncertainty/information-loss without assuming mass fractions generalize to counts or moles).
2. Generalize transaction effects/ledgers only where a concrete operation supplies a defensible conservation contract; preserve fail-closed behavior otherwise.
3. Migrate the existing D4/D5 real pathways into mixed-resolution ownership as the next integration proof; then continue D6–D8 only as dependencies become evidence-complete.
4. Use Glm as the detailed-pathway stress test after the generic contracts support it.
5. Resume remaining M1 biological pathway closure on the generalized foundation; then benchmark population scaling.

The approved mDAP choice (BCC145) remains a profile-owned decision for the later M1 pathway phase. BCC146 is dependency research, not the current implementation target. No M1 viability claim is made.


## BCC149 — generic quantity and uncertainty primitives (2026-12-08)

Implemented on `implementation/step-0-foundation`:
- `MaterialQuantity::checked_scale_fraction` preserves amount/mass/count basis during fractional allocation and rejects non-integral discrete counts.
- `MaterialQuantityInterval` stores closed absolute-quantity uncertainty bounds and rejects inverted intervals or incompatible bases.
- Focused unit tests cover all supported bases, invalid fractions, count integrality and interval ordering.

This closes a small generic quantity primitive gap, not the adaptive-composition gate. Heterogeneous composition and refinement/coarsening remain mass-basis; uncertainty propagation/information-loss semantics and transaction-ledger integration remain open. Continue with those semantics before broadening organism-specific M1 chemistry. Existing D1–D5 implementations remain preserved regression fixtures; the next pathway migration must consume the generalized contracts rather than bypass them.


## BCC150 — bounded quantity uncertainty propagation (2026-12-08)

Added deterministic interval scaling and interval addition for absolute material quantities across amount, mass and count bases. Bounds remain basis-safe; discrete count endpoints must remain integral. These primitives do not yet authorize uncertain composition refinement: constituent fraction intervals still need joint composition constraints and unresolved-remainder propagation. This is a generic foundation increment; M1 organism-specific pathway expansion remains sequenced after the adaptive-resolution gates.


## BCC151 — joint bounded-composition refinement (2026-12-08)

Added a pure adaptive refinement proposal for jointly constrained mass-fraction intervals. It validates simplex feasibility, derives the unresolved-remainder interval from the shared composition constraints, resolves exact material versions through the catalog, and carries source/constituent/remainder quantity intervals with provenance. Constituent interval extrema are correlated and must not be summed as independent simultaneous allocations. No inventory commit or transaction-ledger semantics are introduced yet.


## BCC152 — persistent bounded mixed-resolution pool (2026-12-08)

Added an interval-valued mixed-resolution pool state carrying its shared source-total interval, identified constituent bounds, unresolved remainder, characterization and evidence. A lossless coarse view retains total/remainder uncertainty and provenance; it does not invent point estimates. Tests cover round-trip preservation and rejection of non-mass bases. Runtime inventory integration and quantitative transaction-ledger conservation remain open; no interval-aware atomic resource commit is claimed.


### BCC153 — retain joint feasible composition through adaptive state

Corrected BCC152 so persistent bounded pools and their aggregate views retain the original joint `BoundedComposition` simplex constraints, not merely per-constituent quantity intervals. This prevents a later transaction layer from treating correlated extrema as independent. CI verification pending.


## Adaptive-resolution status reconciliation — 2026-12-08 (PR #38 exact head)

This section supersedes earlier adaptive-resolution status snapshots in this roadmap. The current source of truth for implementation detail is `docs/ADAPTIVE-RESOLUTION-FOUNDATION-PLAN.md` on branch `implementation/bcc162-aggregate-chemical-effects` (blob `aa83ead9ddc23415cac396d34af2755c70613983`). Do not use older status snapshots below to infer current completion.

### Verified current state

- **BCC156 / D4–D5:** merged and CI-verified. D4 glutamate/glutamine acquisition and D5 glutamate/aspartate racemization operate on identified constituents within mixed R2; the connected D4→D5 glutamate path preserves the unresolved molar remainder and accounts for source/ATP debits. This closes the old claim that D4/D5 mixed-resolution migration is wholly outstanding. It does not close D6–D8.
- **BCC157–160:** merged foundation increments for concentration/activity and availability/capacity intervals, uncertain compartment/source snapshots, phase-volume ledgers, and explicit resolution information retention/loss. ARF-2 remains partial; end-to-end uncertainty/free-substrate execution semantics and broader edge/property coverage remain.
- **BCC161:** narrow aggregate ownership-partition operation merged and post-merge CI-verified. It is not chemical conversion and does not close ARF-3.
- **BCC162 / PR #37:** typed aggregate chemical-effect contract approved and merged as design/typed records. **PR #38 remains open and draft**; its pure feasible-set verifier and proof-to-proposal binding are implemented but remain non-executable.
- **PR #38 exact head:** `93ac71b0ca849451b073ab4a60d75f7b7fde3d92`. Exact-head PR CI run [48165007861](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48165007861) and push CI run [48164993497](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48164993497) both passed Rust engine and GUI typecheck/build.
- **Verifier limits:** mass-basis joint-simplex proof only; requires explicit version-pinned constituent rules; checks elemental mass conservation from directly characterized or complete catalog-expanded composition; preserves unknown remainder. It is not bound to executable proposals or port ledgers, is not yet authorized against the run-pinned profile/catalog at runtime, and does not stage/publish through the atomic transaction coordinator. Energy/cofactor/phase-volume proof integration and stale-state/rollback tests remain.
- **D1–D3:** connected mixed-R6 chain proven. **D4–D5:** mixed-R2 migration proven as above. **D6–D8:** not complete. D6 precursor identity/source/energy closure, D7 carrier/translocation, and D8 actual maintenance/repair cycle remain deferred until adaptive foundation gates close.
- **Glm:** aggregate/detailed interoperability stress test not yet proven; remains gated.
- **Population scaling:** hundreds/thousands-of-cells benchmark not yet completed.

### Current gate disposition

- ARF-1: partial — policy/levels/mixed owner exist; inheritance/overrides and complete transition/provenance contract remain.
- ARF-2: partial — substantial mass-basis and interval semantics exist; generic end-to-end uncertainty/information-loss and broader quantity-basis/property coverage remain.
- ARF-3: partial — resolution guards, partition slice and pure feasible-set verifier exist; executable aggregate chemical effects, complete port/side-effect ledgers and atomic runtime integration remain.
- ARF-4: partial — D1→D2→D3 mixed R6 and D4→D5 mixed R2 proofs exist; D6–D8 remain.
- ARF-5: not started — Glm aggregate/detailed stress test.
- ARF-6: not started — population scaling benchmarks.
- ARF-7: in progress — this roadmap/register/Issue #14 reconciliation is being applied; tldraw board still requires a fresh read/write verification.

### Next implementation order

1. Bind the PR #38 feasible-set proof to aggregate effect proposals and reconcile it with declared input/output ports and correlated joint material ledgers.
2. Integrate energy, cofactors and phase-volume effects with the same proof boundary; enforce run-pinned profile/catalog authorization.
3. Stage and publish through the existing atomic transaction coordinator; test stale revision, failure rollback, and no partial state/history mutation.
4. Only after that executable boundary is proven, run the connected Glm aggregate/detailed stress test.
5. Close remaining ARF-1/2 semantics and then D6–D8 migration; complete population-scale benchmarks before returning to broad M1 work.

**Sequencing decision BCC147 remains controlling: adaptive/general foundation first; M1 pathway expansion remains paused.**


### BCC162 proof-to-proposal binding — latest verified code checkpoint

PR #38 now binds the verifier-created feasible-set proof to a `VerifiedAggregateChemicalEffect` wrapper. Binding checks exact source snapshot and proof-method references, requires one-to-one correspondence between nonzero source material ports and proof input bounds, requires consumed input dispositions, and checks one-to-one output material/disposition ports against proof output bounds. Missing, extra, duplicate or quantity-mismatched ports fail closed. Zero-quantity projections are excluded from required ports.

This is still a **non-executable** proposal wrapper. It does not yet validate energy/cofactor/phase-volume effects against the selected operation, authorize against the run-pinned profile/catalog, resolve authoritative owners, stage candidate state, or publish through the atomic coordinator. Stale-state and rollback proofs remain open. Exact-head CI run [48166132154](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48166132154) passed on the code checkpoint before the subsequent documentation-only clarification; PR-head CI is being rerun after synchronization.


## Adaptive-resolution checkpoint — BCC162 typed owner locations (2026-12-08)

BCC162 now requires typed accounting locations on every proof-bound aggregate material input/output port; proof binding rejects missing locations. Exact-head push and pull-request CI passed on `a5eb4dd3c06eb37ffee2118a7da03d9df1da7501` (Rust engine and GUI typecheck/build; runs 48167802211 and 48167818176). This is a contract/validation increment only. Candidate-runtime owner resolution, run-pinned authorization, derived joint-feasible-set representation, side-effect staging and atomic commit remain open. Glm and M1 remain gated.


## Adaptive-resolution checkpoint — BCC162 runtime owner resolution (2026-12-08)

A read-only resolver now maps every proof-bound aggregate input/output port to an authoritative runtime owner using its typed accounting location. Wrong owner classes are rejected; tests cover successful resolution and mismatch rejection. Exact commit `62ed47db4981614fdb88b51aab24f7170a95a6e3` passed push CI run 48168755254 (Rust and GUI jobs). Inventory stock/quantity validation, run-pinned authorization, derived joint-feasible-set retention, side-effect staging and atomic commit remain open. Glm and M1 remain gated.


## Adaptive-resolution checkpoint — BCC162 exact representation class (2026-12-08)

The verifier can now derive a proof-carrying output composition for bijective one-to-one, exact unit-mass-yield mappings only. Source simplex fractions, correlations, characterization and unknown remainder are preserved exactly. Non-bijective or split mappings are rejected rather than approximated from marginals. Exact commit `64b6bd841fb48f98accfc6b167b7085997f8a68d` passed push and pull-request CI (runs 48169309031 and 48169324335; Rust and GUI jobs). Runtime pool materialization, general derived-set representation, operation authorization, side-effect staging and atomic commit remain open. Glm and M1 remain gated.


## Adaptive-resolution checkpoint — BCC162 output pool materialization (2026-12-08)

The verifier's exact bijective unit-yield output composition now materializes as a persistent `BoundedMixedResolutionPool`, preserving the source total interval, bounded fractions, joint simplex, characterization, unknown remainder and provenance. Complete and partial materialization tests pass. Exact commit `02e85213a682da8417f3f36d283b8e215a5485e1` passed push and pull-request CI (48170212877, 48170230332; Rust and GUI). This produces a proof-carrying pool value only; authoritative inventory replacement, input/output staging, operation authorization, side-effect validation and atomic commit remain open. Glm and M1 remain gated.


## Adaptive-resolution checkpoint — BCC162 authorized candidate staging (2026-12-08)

Profile catalogs now resolve aggregate chemical operation definitions by exact profile and definition versions, rejecting cross-profile and duplicate definitions. Candidate staging now supports a narrow class: verifier-bound bijective unit-yield mass conversion, point-valued material ports, neutral energy/no cofactors/no phase-volume effects, and one organism R-pool output. It validates exact material-catalog version and profile-owned definition, debits inputs on an isolated clone, and installs a proof-derived bounded output pool. A VersionedState wrapper rejects stale revisions and mismatched proof source snapshots. CI passed for profile registration (48171183415) and staging (48171836136), Rust and GUI jobs. This does not yet publish state or establish that the supplied profile catalog is the actual run pin; transaction coordinator integration and rollback tests remain open. Glm and M1 remain gated.


## Adaptive-resolution checkpoint — BCC162 end-to-end candidate proof (2026-12-08)

An end-to-end test now proves the narrow profile-authorized aggregate conversion candidate: exact environmental source is debited only in the candidate and the output is installed as a bounded R6 pool with composition retained. A numeric-projection issue was corrected by deriving debit quantities from exact source total/fractions, never widened marginal projections or midpoints. Exact commit `67d47bf5ceffe84fe2943e07814b17b164593c49` passed CI run 48172761256 (Rust fmt/clippy/tests and GUI build). Run-pin integration, shared transaction commit, rollback and stale-race tests remain open. Glm and M1 remain gated.


## Adaptive-resolution checkpoint — BCC162 run-pinned candidate boundary (2026-12-08)

The aggregate candidate entry point now lives on `SimulationState` and sources profile/material catalogs and profile version from the active run's retained pins. It rejects profile mismatch and missing pins, then uses the proof snapshot to stage an isolated candidate. Exact commit `a578483afacbde8fe5be00d4cd5a507a1175ae74` passed CI 48173126956 (Rust and GUI). Candidate is not yet published; typed aggregate transaction/provenance record, commit-scope validation, AUD-089 publication and stale/rollback tests remain open. Glm and M1 remain gated.


## Adaptive-resolution checkpoint — BCC162 typed commit path (2026-12-08)

A typed aggregate chemical transaction record now retains proof/method, run profile and material catalog versions, source simplex, derived output composition, all material ports and side-effect ledger. `SimulationState::commit_aggregate_chemical_effect` validates exact request/definition/snapshot references, proof record, conservation references, affected owner scopes and per-port material state changes, then stages from run-pinned catalogs and delegates publication to the shared AUD-089 atomic commit boundary. CI passed (48174132629, 48174318002; Rust and GUI). The current end-to-end test covers candidate staging, not full commit; add full commit, stale-snapshot and late-failure rollback integration tests before closing BCC162. Glm and M1 remain gated.


## Adaptive-resolution checkpoint — BCC162 full commit acceptance (2026-12-08)

The full aggregate chemical commit path is now integration-tested at the `SimulationState` boundary. A single test exercises successful publication, stale-source rejection and late-failure rollback. Success debits the environmental material inventory, installs the proof-derived bounded R6 output, advances the revision, and records the request outcome, execution event and transaction. Stale proof snapshots are rejected without mutation. A deliberately terminal request forces a failure after candidate staging and confirms no runtime/registry/execution changes leak through. Exact head `72d6dc1d334f7f7a5457a9a581fa1953084f7470` passed CI [48179722063](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48179722063), Rust fmt/Clippy/workspace tests and GUI typecheck/build.

**Next:** continue BCC162 hardening only where required by the broader adaptive contracts, then execute D6–D8 cross-resolution stress coverage. Do not resume M1 until those adaptive acceptance gates pass. Current narrow BCC162 execution still excludes split/non-bijective outputs, non-neutral energy, cofactors, phase-volume effects and broader owner topologies.


## Adaptive-resolution checkpoint — typed BCC162 port accounting (2026-12-08)

Hardened the aggregate-chemical transaction record to preserve typed accounting-location and direction-specific disposition enums instead of debug strings. The end-to-end commit test now asserts the environmental source is a consumed input and the organism R6 destination is a product output. Exact commit `8e769c9f556ee6e795b4b8472b46659ebf1e3524` passed CI [48180679834](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48180679834), including Rust fmt/Clippy/workspace tests and GUI typecheck/build. This is an audit-contract hardening only; BCC162's supported execution scope remains narrow. Next: review D6–D8 dependencies and implement the first genuinely connected pathway only after its required material, energy, owner and transaction contracts are evidenced.


## Adaptive-resolution checkpoint — BCC162 side-effect rejection (2026-12-08)

Added a negative regression using a valid proof-bound material conversion with a declared non-zero energy debit. The current narrow runtime adapter rejects the operation as `UnsupportedSideEffects` and proves candidate state remains unchanged. Exact commit `e3abc49862e429fedf316e3e86713b0efb8f3049` passed CI [48181295805](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48181295805), Rust fmt/Clippy/workspace tests and GUI typecheck/build. This confirms unsupported energy effects fail closed; it does not implement energy-coupled chemistry.


## Adaptive-resolution checkpoint — run-pinned policy and inheritance (2026-12-08)

Added an optional run-level adaptive policy pin to `SimulationConfig`/`SimulationState` and persisted it in `SimulationSnapshot` (schema v3). Added state/process override resolution with monotonic narrowing: children inherit unspecified fields, can narrow bounds/disable transitions, and cannot widen the parent envelope or re-enable disabled transitions. Tests cover run policy retention, nested overrides, rejection of widening, missing policy and snapshot restoration. Exact commit `48decf6ed4829e58882368792b69ada5ea9a96b2` passed CI [48182073445](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48182073445), Rust fmt/Clippy/workspace tests and GUI typecheck/build. Remaining ARF-1 work: persist overrides with actual state/process owners and route adaptive operations through this authoritative resolver.


## Adaptive-resolution checkpoint — state/process policy ownership (2026-12-08)

Added retained state-level overrides to `SimulationConfig`/`SimulationState` and process-level overrides to `ProcessExecution`. `SimulationState::resolve_adaptive_resolution_policy_for_process` now applies the run pin, then the state override, then the exact process invocation override; every child layer can only narrow bounds or disable transitions. The state override survives snapshot schema v3. Exact code head `87a89803e5a866d807d0507c716184c944f03bb9` passed CI [48182669278](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48182669278). Still open: migrate all adaptive operations to consume the resolver and persist/recover process execution history.


## Adaptive-resolution checkpoint — policy-enforced candidate entry points (2026-12-08)

Added SimulationState candidate APIs for bounded refinement, identified refinement, mixed-pool coarsening and identified-pool coarsening. These APIs require the exact ProcessExecution and resolve run/state/process policy before calling existing snapshot-pinned candidate staging. The missing-run-policy regression rejects staging before touching runtime state. Exact code head `a4659c5df16c0232d7807817c3db13cb3145693a` passed CI [48183221184](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48183221184), Rust fmt/Clippy/workspace tests and GUI typecheck/build. Remaining: migrate all production adaptive-operation call sites, persist/recover process history, and complete semantic/quantity-basis coverage.


## Adaptive-resolution checkpoint — process policy controls real refinement (2026-12-08)

Added a connected runtime regression for adaptive R6 refinement through the SimulationState entry point. A process override disabling refinement fails closed and leaves authoritative state unchanged; an unrestricted process stages an isolated refined candidate without publishing it. Exact code head `da3e9a34a44648d0607c6bae09f77d904b451aef` passed CI [48183821083](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48183821083), Rust fmt/Clippy/workspace tests and GUI typecheck/build. The next remaining ARF-1 task is migrating existing production call sites to the policy-enforced entry points.


## Adaptive-resolution checkpoint — public policy bypass closed (2026-12-08)

Restricted low-level adaptive refinement/coarsening mutation and candidate-builder methods to crate visibility. Public consumers now have to enter through SimulationState APIs, which resolve run → state → process policy before staging. Exact code head `5becb26e7245340363a6204e653a6df2c6ae18ea` passed CI [48184339055](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48184339055), Rust fmt/Clippy/workspace tests and GUI typecheck/build. This closes the public bypass for those four operations; internal call sites remain subject to review.


## Adaptive-resolution checkpoint — basis-explicit bounded compositions (2026-12-08)

Added a non-operational `BoundedQuantityComposition` representation with explicit amount/mass/count basis, joint simplex fraction bounds, exact material identity/version, complete/partial characterization and unresolved remainder. Tests cover amount/count representation and validation. It deliberately does not convert between bases or enter the existing mass-only feasible-set verifier. Exact code head `d04e390efe5d8f3d76e5c2ca703875101a7eee7e` passed CI [48184790073](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48184790073), Rust fmt/Clippy/workspace tests and GUI typecheck/build. Next: add basis-specific conservation evidence and wire only the proven basis into refinement/coarsening transactions.


## Adaptive-resolution checkpoint — amount/count composition retained by pools (2026-12-08)

Added an evidence-backed basis-explicit composition slot to AdaptiveMaterialPool. Its amount/mass/count basis must match the pool's absolute total. Existing mass refinement explicitly rejects the generic composition until a basis-specific proof exists; no silent conversion occurs. Tests cover amount/count retention, basis mismatch and rejection by mass refinement. Exact code head `4e8d4fd5b6833b8e8df18247dd1746d1ba70b167` passed CI [48185218024](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48185218024). Next: basis-specific conservation/refinement proof and transaction integration.


## Adaptive-resolution checkpoint — amount-basis refinement proposal (2026-12-08)

Added a pure amount-of-substance refinement proposal from a basis-matched joint composition. It resolves exact material catalog versions, derives bounded amount allocations and the coupled unknown remainder, and retains composition/evidence. Count-based refinement remains fail-closed until discrete integer-lattice feasibility is available. Exact code head `ccf25ff19b1b006358a60a1d7ad1325ce5d32f8c` passed CI [48185694907](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48185694907). This does not yet stage or publish a runtime state transition.


## BCC163 — correlated multi-output aggregate proof (2026-12-08)

**Verified starting point:** PR #38 code head `c5fc86d9fb6a2a0d3cf6248233c8b869b2b70c48`; CI [48185845830](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48185845830) passed. Documentation sync CI [48185838812](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48185838812) passed. PR #38 remains draft/open.

**Next:** implement BCC163 as a pure, proof-carrying representation for multiple correlated outputs from one bounded aggregate source. All sibling outputs must remain projections of the same source feasible set and transformation mapping. No independent marginal allocation, guessed chemistry, or silent outer approximation is allowed. Preserve unresolved remainder, exact material versions, output dispositions and mass/elemental conservation evidence. Reject non-exact or unsupported cases.

**Acceptance:** test shared uncertainty across outputs, infeasible combinations of marginal maxima, partial/unknown remainder, catalog/version mismatch, missing/duplicate dispositions, conservation failure and unsupported bases. This increment must not mutate runtime. Only after exact derived-set representation is established should owner staging, energy/cofactor/phase-volume integration and atomic commit be widened.

Other gates remain open: amount-basis runtime refinement; count integer-lattice feasibility; adaptive policy call-site migration/process-history recovery; Glm; D6–D8; population scaling. M1 pathway expansion remains paused per BCC147.


### BCC163 implementation checkpoint — shared correlated output set

Added a proof-owning `CorrelatedAggregateOutputSet` with borrowed sibling output projections in `aggregate_feasible_set.rs`. All projections retain the same source proof, simplex, evidence and mapping; no independent output pools are constructed. Regression: two 10 kg marginal maxima cannot be interpreted as two independent allocations from one 10 kg source. Code commit `037e79cce659997221dbe70d3cdf25ff5f21accc`; CI [48206148248](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48206148248) was queued when recorded.

Next: implement and test joint-output vector feasibility over the shared source constraints. This is still pure proof work. Runtime materialization/commit, side-effect accounting and broad transformation support remain blocked until that feasibility contract is complete.


### BCC163 implementation increment 2 — joint output allocation classifier

Added a conservative classifier for exact sibling-output mass vectors. It reconstructs the shared output/source yield matrix, solves only uniquely identifiable source allocations, and checks all recovered amounts against the common source-total, fraction and unknown-remainder bounds. Regression coverage includes infeasible independent maxima, a feasible 6 kg + 4 kg allocation, and underdetermined mappings.

Code commit `d97fee483b5573b8be56028d3ae23f37318a9e13`. GUI CI passed; Rust CI attempts failed during toolchain download before compilation and a retry is queued. Do not mark this increment validated until Rust CI completes. This remains pure proof work; no runtime staging or transaction support is widened.


### BCC163 increment 2 validation correction — 2026-12-09

The joint-output vector feasibility increment is now validated at code head `a2a9f88f66d1c759edad117dd0254729fae19966`. Initial Rust CI exposed one Clippy `needless_range_loop` warning in the row-reduction solver; the solver was rewritten with iterator-based row operations. Final CI run [48207330653](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48207330653) passed GUI typecheck/build, `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (474 passed, 0 failed). This validates the proof/classifier increment only. Runtime staging, materialization and transaction publication remain unimplemented; rank-deficient cases remain explicitly `Underdetermined`. The tldraw status card could not be read back after the latest attempt, so no synchronization claim is made; ARF-7 remains open.


### BCC163 — correlated output transaction and runtime staging increment (2026-12-09)

The aggregate chemical transaction ledger now retains the complete source-to-output mapping (source/output material IDs and versions, mass yields, and dispositions) instead of requiring the proof to collapse to a single derived output composition. The transaction coordinator has a specialized aggregate-chemistry commit gate that checks the transaction record against the verifier-derived record before atomic publication; the SimulationState aggregate-chemistry path now uses that gate.

Runtime staging now supports one source constituent splitting into multiple exact, point-valued mass outputs (for example product plus coproduct) at one organism R-pool destination. Each output amount is derived from the same source allocation and yield matrix, reconciled against the verifier's output bounds, and merged into the destination inventory as one candidate update. The integration regression exercises a 1 kg source split into 0.4 kg product and 0.6 kg coproduct, and the end-to-end SimulationState commit test now checks the identified inventory result.

Validation at head `0758c439272a8b4b76afac4d0a212419ec96ea56`: CI [48209052617](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48209052617) passed both Rust checks and GUI typecheck/build. Earlier failed runs during this increment were caused by compile/test integration issues and have been corrected; they are superseded by this passing head.

**Remaining boundary:** runtime staging still requires complete, point-valued mass composition, neutral energy, no cofactor or phase-volume effects, and all outputs to one organism R-pool destination. General bounded multi-output pools, cross-owner correlated output lifecycle, broader side-effect accounting and fully generalized transaction materialization remain the main work. M1 remains paused until the adaptive foundation is complete. The tldraw status-card read-back remains unavailable; ARF-7 remains open and the board is not claimed synchronized to this code head.


## BCC163 — exact sibling outputs across multiple runtime owners (2026-12-09)

The aggregate-chemistry runtime candidate now routes each exact point-valued sibling output through its own declared organism R-pool accounting location, rather than requiring all output ports to target one resource pool. Every debit and credit is applied to one isolated candidate runtime; any invalid destination or late failure discards the whole candidate. The verifier-derived source-to-output mapping remains the authority for each material/disposition quantity, and duplicate output material/disposition ports are rejected because the proof currently exposes one joint bound for that aggregate output rather than an independently justified per-owner split.

This expands the executable topology only for complete, point-valued mass source composition, neutral energy, no cofactors or phase-volume effects, one common input owner, and organism R-pool output destinations. Bounded interval-valued output storage, multi-owner input staging, cross-owner correlated inventory lifecycle/withdrawal, and broader side-effect accounting remain open. CI for code head `4d5057a88a37e3a95829d900dc004da237d3be94` is running; do not treat this increment as validated until it passes.


### BCC163 follow-up — distinct R-pool destinations proven (2026-12-09)

The end-to-end stale-safe atomic-commit regression now exercises one source split into a 0.4 kg product and a 0.6 kg coproduct, with the product routed to organism R6 and the coproduct to organism R7. Both destinations are published through one aggregate chemical transaction. Code head `43f4cff1889207bc82a942f57f6289725793a4ff` passed CI run [48289166519](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48289166519), including Rust formatting, Clippy, workspace tests and GUI checks.

Scope remains point-valued outputs only. The next major step is a persistent shared correlated-output runtime representation for bounded intervals, with joint withdrawal/consumption checks and atomic updates across all referenced owners. M1 remains paused.


## Correlated output realization boundary — 2026-12-09

The shared output ledger now distinguishes two different states that must not be conflated:

1. **Proof-space bounds:** the verifier retains one correlated set of possible sibling outputs. Marginal intervals are not independently spendable balances.
2. **Realized runtime inventory:** a concrete output vector is selected and accepted only if `CorrelatedAggregateOutputSet::classify_joint_output_allocation` verifies it against the common source proof. The resulting `CorrelatedAggregateOutputLedger` retains the proof, the selected exact output vector, and cumulative withdrawals.

Partial withdrawals are now supported *after* realization, independently bounded by each selected exact output quantity. A proposed batch is checked together and returns a replacement ledger; overdraw is rejected without changing the prior ledger. This corrects the earlier overly restrictive API that treated consumption deltas as if they were a complete output realization.

The regression covers a jointly verified 4 kg / 6 kg sibling realization, a partial withdrawal from one sibling, further withdrawals across both siblings, and rejection of overdraw. CI passed on code head `6e04b03e0629b533bf06075e6e6e89a261f6b64e` (runs [48298404264](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48298404264) and [48298415244](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48298415244)).

**Still open:** this ledger is not yet attached to runtime resource-pool entries; the runtime still needs a persistent group registry and guarded multi-owner debit path. It also does not yet represent a still-uncertain output polytope as consumable inventory. Runtime integration must preserve this distinction rather than silently choosing marginal bounds.


## Runtime registration of correlated output inventory — 2026-12-09

The proof-backed output lifecycle now reaches `SimulationRuntimeState` for exact point-valued aggregate chemical conversions:

- Each committed conversion registers one runtime-owned correlated output group. The group retains the common verifier proof, the concrete realized output vector, and one owner/material link per verifier-ordered output projection.
- Ordinary material-effect debits are rejected when they target a registered correlated output. This prevents a transformation from silently spending a sibling balance without updating its shared ledger.
- `stage_correlated_output_withdrawal` stages one output withdrawal against the group ledger and the exact owner inventory on a cloned runtime. Both changes publish together, or neither does.
- The runtime integration regression verifies a 0.4 kg / 0.6 kg two-owner conversion, a 0.1 kg partial withdrawal from the first owner, matching inventory/ledger balances, and failure-atomic rejection of a 0.31 kg overdraw.
- Because the group registry is part of `SimulationRuntimeState`, it is carried by runtime clones and the existing versioned snapshot state.

Validation passed on code head `a3723abfe85e925ee893140a988acf5fd964560c`: Rust formatting, Clippy, all 476 Rust tests, and GUI typecheck/build. CI runs [48303992778](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48303992778) and [48304004152](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48304004152) passed.

**Remaining limits:** this integration covers exact realized outputs from the current narrow BCC163 path. Still-uncertain output polytopes are not yet spendable runtime inventory. Other direct inventory mutation paths must be audited and routed through the correlated guard before claiming universal enforcement. Energy/cofactor/phase-volume effects and broader multi-input/output topologies remain open.

## ARF-1 process-history snapshot persistence — 2026-12-09

SimulationState now retains ordered ProcessExecution records with stable-ID duplicate rejection and controlled replacement after attempts/operation records are updated. SimulationSnapshot persists and restores that history; the snapshot schema is now v4. Regression coverage verifies snapshot recovery and duplicate-ID rejection.

Exact code head: e87b7b7c7641531175ee1d83b2f9bf4c24a07d59. Exact-head CI run [48307326140](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48307326140) passed Rust formatting, Clippy, workspace tests, and GUI typecheck/build.

This closes process-history storage/recovery only. Migration of remaining production adaptive-operation call sites and the remaining generalization/runtime acceptance gates are still open; no M1 readiness claim is made.

## Correlated-output inventory pathway guards — 2026-12-09

The runtime guard now covers both debits and credits against registered correlated outputs. Adaptive refinement/coarsening and bounded-pool ownership transitions reject pools containing registered outputs; the direct D1 R6-transfer credit and legacy R6-to-product debit paths also reject changes to a registered sibling output. A regression verifies that the legacy R6 conversion cannot debit a registered correlated output outside the shared ledger. The authorized atomic correlated-withdrawal path remains the only supported withdrawal route.

Exact code head: 44f53a9ec820611d0f740c62b81c24463dd84b38. Exact-head CI run [48308084284](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48308084284) passed Rust formatting, Clippy, workspace tests, and GUI typecheck/build.

This closes the identified direct-mutation pathways for the currently supported exact realized R-pool output representation. It does not claim support for uncertain output-polytope runtime inventory or broader side-effect classes.

## Generalized multi-input/multi-output runtime regression — 2026-12-09

The end-to-end aggregate-chemical runtime/commit regression now exercises two distinct source constituents and input ports, each with its own transformation mapping, producing four sibling outputs across two organism R-pool owners in one atomic transaction. It verifies the exact output quantities, shared correlated-output registration, owner-specific inventories, and a ledger-authorized partial withdrawal. This is the currently supported complete, point-valued mass execution class; it does not widen support to uncertain runtime output polytopes or non-neutral side effects.

Exact code head: 6208315a4ac25401c12205350f48cb2a381ca33c. Exact-head CI run [48308959171](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48308959171) passed formatting, Clippy, all 477 workspace tests, and GUI typecheck/build.

## Multi-owner aggregate input staging — 2026-12-09

Removed the unnecessary single-input-owner restriction from the verified aggregate runtime adapter. Proof binding still requires exactly one matching input port per proof input bound; each port is independently resolved and debited from its declared owner, and the commit coordinator requires all resolved owner scopes. The end-to-end regression now sources two constituents from separate environmental patches, transforms them into four sibling outputs across two organism R-pools, and commits the complete operation atomically.

Exact code head: 96d0576e76033d9f08c0e11585062984e02fbced. Exact-head CI run [48309830013](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48309830013) passed Rust formatting, Clippy, workspace tests, and GUI typecheck/build.

## Correlated multi-output execution across mixed-resolution pools — 2026-12-09

The end-to-end generalized multi-owner conversion regression now starts with mixed R6 and R7 pools containing pre-existing identified material plus unresolved mass remainders. A two-input/four-output conversion credits both mixed pools while preserving their pre-existing entries and unresolved remainders. Correlated withdrawals update the selected identified entry without changing the unresolved remainder, and direct coarsening of a pool containing registered correlated outputs is rejected through the adaptive guard.

Exact code head: 12056f379d852df3890e548bac7d708ea30846d2. Exact-head CI run [48310252539](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48310252539) passed Rust formatting, Clippy, workspace tests, and GUI typecheck/build.

## Final correlated-pool transition guard coverage — 2026-12-09

Extended the correlated-output guard to both source and destination pools for bounded-pool transfers and partitions. This prevents a transfer from adding material into, or moving material out of, a pool whose identified entries are still governed by a shared correlated-output ledger.

Exact code head: 0967d065b9651d2849f1d24d03e02c82e4e9caaa. Exact-head CI run [48310820248](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48310820248) passed Rust formatting, Clippy, workspace tests, and GUI typecheck/build.


### BCC164 — aggregate transformation side-effect integration (2026-12-09)

Code head `2dbea22998593c0e1a12a7ac309e8aa24afe79ed` passed CI [48322211545](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48322211545) (Rust formatting, Clippy, workspace tests, GUI typecheck/build).

The aggregate proof-bound runtime candidate now stages exact ATP effects through the mol-ATP reserve, exact point-valued cofactor debits/credits through typed owner locations and pinned material definitions, and supported phase-volume effects through the checked patch-volume adapter. Transaction records retain full cofactor and phase-volume details and require matching MaterialInventory, Energy, and PhaseVolume state-change references. A connected regression verifies material, ATP, cofactor and phase-volume changes together on one candidate.

**ARF-3 status remains partial.** Non-neutral physical joule effects remain blocked in the generic aggregate adapter because they require an explicit physical-energy owner contract; no ATP conversion is inferred. Interval-valued/retained cofactor semantics and uncertain correlated output-polytope inventory remain gated. M1 remains paused.


### BCC165 — physical joule owner integration (2026-12-09)

A typed `AggregatePhysicalEnergyEffect` binds owner, Energy state-change reference and evidence. A dedicated versioned aggregate commit path debits the organism's D3 gradient reserve only when the owner/profile/snapshot/evidence pins match and the proposal's consumed joules exactly equal work derived from the D3 gradient contract. Joule production, joule-to-ATP conversion and unowned physical energy remain rejected. The normal aggregate candidate API still fails closed for non-neutral joules. The energy debit commits atomically with material, ATP, cofactor and phase-volume effects. Rust checks, workspace tests, GUI build/typecheck and docs synchronization passed CI [48326137576](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48326137576). A full end-to-end aggregate+D3 transaction regression remains outstanding; ARF-3 remains partial.


### BCC166 — atomic D3 coupling acceptance boundary (2026-12-09)

D3 gradient reserve debits now require a strictly positive remainder; exact depletion is distinct from overdraw and fails without mutation. The aggregate/D3 commit gate additionally requires an exact consumed proton input on the proposal, matching the D3 contract's material ID/version, organism cytosol owner, and molar extent used for the physical work calculation. Failure-atomic regression coverage confirms unlinked conversions cannot debit D3 energy or publish state/request/execution history.

The current aggregate feasible-set proof remains mass-basis and therefore cannot yet prove the required molar proton port. A successful aggregate+D3 commit remains intentionally unavailable until the proof model can carry that exact molar port (or an equally strong coupled proof certificate). No molecular-weight or mass/mole conversion is inferred. CI passed [48328823320](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48328823320). ARF-3 remains partial.

## Superseding checkpoint — 2026-12-09: generalized accounting merged

PR #38 (BCC162), PR #50 (BCC164), and PR #53 (BCC167) are merged into `implementation/step-0-foundation`. Final merge commit: `b3c0ac347257f782297985aa6ff64cfb60acc716`. Post-merge CI [48351442779](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48351442779) passed.

The combined aggregate + D3 path now has a successful end-to-end commit regression. Its exact catalog-pinned molar proton identity transfer is represented separately from the mass-basis aggregate proof; no cross-basis conversion is inferred. Material, D3 energy and supported side effects publish atomically.

**ARF-1 correction:** process history is persisted in snapshot schema v4; public adaptive candidate APIs resolve run → state → process policy; low-level refinement/coarsening mutation and candidate APIs are crate-private. A source audit of all 38 Rust files found no production adaptive-operation call sites outside the API implementation; direct low-level calls are tests/internal implementation. No production call-site migration is currently required. New callers must use the policy-enforced SimulationState APIs.

**Remaining scope:** uncertain correlated-output runtime inventories and interval-valued cofactor execution remain unsupported, but are deferred unless a concrete M1 pathway requires them. Amount-basis refinement is proposal-only; count-basis execution remains fail-closed. Do not implement universal conversions.

**M1 sequence:** D1–D3 mixed-R6 is validated; D4/D5 mixed-R2 migration is recorded in issue #14; D6–D8 remain. The only pre-M1 compatibility gate retained is a focused aggregate/detailed Glm coexistence test. Population-scale benchmarks are deferred. After Glm compatibility and status synchronization, resume D6 Gate 1 (BCC141), closing the profile-owned PG target and precursor/dependency manifest before D6 chemistry.

## Sequencing correction — 2026-12-09: D6 Gate 1 can begin without Glm execution

The current Glm tests cover exact species/catalog identity, four structural transformation definitions and three handoffs. The Glm route is not executable yet. D4/D5 mixed-R2 tests separately establish detailed identified-material processing while preserving unresolved aggregate remainder. A new Glm runtime pathway is not required before starting D6 Gate 1; making it a prerequisite would expand scope. Defer Glm runtime compatibility until the selected M1 route needs it.

**Next M1 work:** D6 Gate 1 (BCC141) only — close the profile-owned mDAP target's exact ionic/speciation identity and finite supply dependency. BCC146 lists alternative mDAP routes but has not selected one; no organism enzyme manifest or route is to be invented. D6 chemistry remains blocked until that profile-owned choice is evidence-backed.

## BCC168 — profile-owned peptidoglycan supply route (2026-12-09)

PR #54 merged as `69a50f0602c42aa84d432f518567681fd833ef81`; post-merge CI [48353672634](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48353672634) passed. The profile target-demand schema now has a peptidoglycan-only supply-route slot that can remain explicitly unresolved. Its regression pins mDAP as the approved chemotype while leaving exact material identity and supply route unresolved, and confirms the profile is not execution-ready.

Next: resolve the profile's exact mDAP ionic/speciation identity and finite supply route from evidence. Do not invent a route or enzyme manifest. This is D6 Gate 1; no D6 reaction implementation begins before it closes.


## BCC169 — exact mDAP species candidate (2026-12-09)

Added a version-1 production material candidate for the meso-DAP dizwitterion (ChEBI:57791; PubChem CID 1549101; C7H14N2O4; net charge 0; (2S,6R); InChIKey GMKMEZVLHJARHF-SYDPRGILSA-N). The species is annotated as the major form at pH 7.3, but no numeric profile cytosolic pH has been silently selected. Explicit catalog extension and duplicate rejection are tested. PR #55 merged (09e88b3f7fea71f813f99c0a3da1186e4e482dfa); CI 48360662151 passed. This closes the exact chemical identity candidate only. Next D6 Gate 1 decision is the finite profile-owned mDAP supply route; no pathway variant is selected yet.


## BCC182 — M1 D1–D5 single-run integration started (2026-12-09)

The current branch head entering this work is `226f5a70ad336616e7588dc9fa585da4a01af479`. The authoritative adaptive-resolution status card and this checklist have been reconciled against merged PR #38/BCC162, PR #50/BCC164 and PR #53/BCC167; their combined post-merge CI run 48351442779 passed. ARF-1 policy-enforced APIs/process-history snapshot v4 are implemented; ARF-2 mixed identified/unresolved pools and bounded mass composition are implemented with amount/count/uncertainty limitations; ARF-3 supported point-valued aggregate material, ATP/cofactor/phase-volume effects and specialized D3 energy effects are verified. Uncertain correlated-output runtime inventories and interval-valued cofactor execution remain unsupported and are deferred unless an M1 operation requires them. D1→D2→D3 mixed-R6 and D4→D5 mixed-R2 are separate connected proofs, not yet one shared run.

**Immediate target: GitHub Issue #66** — one founder, one finite environment, one continuous state-revision chain exercising D1 glucose acquisition, D2 processing, D3 export, D4 finite aqueous L-glutamate acquisition with ATP debit, and D5 L→D-glutamate processing. Preserve exact material/version/owner/quantity and all request/execution/transaction records; assert unresolved R6/R2 remainder and evidence remain unchanged. Add failure atomicity cases for insufficient source, stale proposal, wrong identity/version/destination, ATP underflow and late commit failure. Existing synthetic fixture values remain test-only; no biological calibration/default claim. Scope excludes D6–D8 and new chemistry. M1 remains NOT DEMONSTRATED until Issue #66, subsequent D6–D8 and Issue #67 engine-backed renderer plus finite-horizon viability are accepted.

**Sequencing correction:** M1 is active again. D6 proceeds after Issue #66, using the already approved profile-owned mDAP succinylase route; close finite inputs/cofactors/energy and executable reaction contracts before implementing chemistry. D7 assembly and D8 post-T0 maintenance follow. Glm runtime compatibility and population scaling are deferred unless a concrete M1 dependency requires them.


## BCC183 — Issue #66 positive-path integration verified (2026-12-10)

Draft PR #68 combines the existing D1→D2→D3 mixed-R6 proof and D4→D5 mixed-R2 proof in one founder, one finite environment, one SimulationState and one continuous revision chain. The integrated regression asserts each operation's committed revision and request/execution outcome, transaction history, finite aqueous L-glutamate debit, ATP debit/balance, and final preservation of the unresolved R6/R2 remainders and their evidence. Exact head `a9eb31f3fa2cdd1dbc23ef56beaec671a2cad030` passed CI run `48442183971`: `cargo fmt`, Clippy with warnings denied, all 503 workspace tests, and GUI typecheck/build.

PR #68 remains draft and Issue #66 remains OPEN. Remaining acceptance work: explicit combined-state failure/rollback cases for insufficient source, stale proposal/snapshot, wrong material version and destination, ATP underflow, and late commit failure. Each must assert no changes to affected environmental/organism owners, ATP, state revision, transaction registry, request outcome or execution history. Synthetic fixture quantities and coefficients remain test-only; no biological calibration claim is made.


## BCC192 — approved M1 initial L-aspartate field (2026-12-10)

The first-profile field is now fixed as a user-approved synthetic scenario over the approved radius-15, one-layer, 721-patch world: 663 patches at 2 nM and 58 patches (8.0444%) at 15 nM, grouped into deterministic compact clusters of 20/19/19 centered at axial coordinates (-7,0), (7,0), and (0,7). The 15 nM value and spatial arrangement are scenario assumptions informed by, but not directly observed in, the Lake Zurich study. Exact coordinates, inventory calculation, evidence boundary and limitations are in [BCC192](research/BALANCED-CLOSURE-CYCLE-192-USER-APPROVED-SYNTHETIC-L-ASPARTATE-INITIAL-FIELD.md).

The Rust core now contains `m1_initial_field`, which deterministically generates all 721 concentration assignments and converts a patch concentration to finite moles only when the caller supplies an explicit aqueous volume. Tests cover the topology, assignment counts, cluster membership, determinism and conversion. This is a reusable configuration/data contract, not yet production World seeding: exact material catalog identity/version, profile environmental conditions, and atomic integration into the initial environment remain to be closed. No uptake capability or D6 execution is implied. Rendered concentration map and machine-readable patch export remain pending. M1 remains NOT DEMONSTRATED.


## M1 reference geometry standard — 2026-12-10

The first M1 reference profile now uses 100 µm world-uniform patch depth and 1.0 nL geometric capacity per patch. For regular pointy-top hexes this fixes patch area at 10,000 µm² and derives centre spacing as 107.4569931823542 µm. The radius-15 disk remains 721 patches; total geometric capacity and T0 aqueous volume are 721 nL. BCC192's L-aspartate concentrations and spatial assignments are unchanged, while finite stocks are recalculated to 2.0e-18 mol per 2 nM background patch and 1.5e-17 mol per 15 nM hotspot patch; total field inventory is 2.196e-15 mol. This supersedes the former 100 µm centre spacing / 0.8660254 nL geometry. Runtime world seeding, exact material catalog pin, environmental conditions, renderer/map and patch export remain outstanding.


## M1 finite reference World materialization — BCC194 (2026-12-10)

The approved BCC192 L-aspartate field is now materialized by an engine API, `build_m1_reference_world`, into an actual finite `World`: 721 patches, exact-version patch inventories, reconciled aqueous phase allocations, and explicit T0 phase-volume ledgers using BCC193 geometry. The builder derives absolute molar stocks from each concentration and the geometry's own patch volume. It requires explicit world identity, origin, boundary, environmental conditions, exact material ID/version, and an immutable catalog. The exact catalog definition must carry chemical identity CHEBI:29991. No default conditions or latest-version fallback are supplied.

The new in-memory test fixture validates construction and rejection behavior, but is not a production catalog entry. Remaining: admit the exact aspartate definition/version to the run-pinned production catalog; construct and validate the versioned EnvironmentConfiguration with full patch metadata/provenance; decide production environmental conditions and boundary; generate map/export; close remaining D6 budgets; continue D6–D8 and M1 viability.


BCC194 implementation is merged as PR #80 at `dbd988f4b01982581372e7c0d5e572186fb24619`. Exact-head CI run 48591338549 passed formatting, Clippy, workspace tests and GUI build. Post-merge push CI has not appeared yet. Production catalog admission, versioned EnvironmentConfiguration/run integration, and explicit production condition inputs remain open.


## M1 initial environment condition decision — 2026-12-10

The user approved applying the existing initial-MVS overlay to the M1 reference world: 20 °C (293.15 K), pH 7.2 and 101.325 kPa (101325 Pa), uniformly across all 721 patches; the finite-world boundary remains closed. Implemented in `m1_world.rs` and merged via PR #81 (`9cb7438108a65ce6db83998488fc25b9eb7c6b5e`). Exact-head CI #48595135746 passed Rust formatting, Clippy, all workspace tests and GUI typecheck/build. This resolves only the M1 initial-condition selection, not a universal lake-like profile. Production L-aspartate catalog admission/version and full `EnvironmentConfiguration`/run pinning remain open. M1 remains NOT DEMONSTRATED.


## M1 next integration step — 2026-12-10

- **Merged:** PR #82 makes the M1 world constructor enforce the approved closed finite-world boundary; exact-head and post-merge CI passed.
- **Merged:** PR #83 builds the complete versioned M1 `EnvironmentConfiguration`, including 2,163 condition metadata records, 3,605 phase-volume metadata records, and 721 material-inventory metadata records. It validates exact catalog pins and `RunConfiguration` construction; exact-head CI #48596543296 passed.
- **Merged and verified:** PR #84 adds a canonical catalog builder from existing version-1 production ChEBI definitions and an end-to-end M1 configuration/run-pin regression. Exact-head CI #48599420969 and post-merge CI #48599579648 passed. The catalog revision remains an explicit caller-supplied value; the runtime caller must persist and pin the selected revision.
- **Merged and verified:** PR #85 records the first L-aspartate uptake evidence gate. Exact-head CI #48600264549 and post-merge CI #48600402854 passed.
- **Next:** wire the canonical M1 catalog and reference configuration into the actual run/bootstrap path, then close finite D6 inputs and chemistry. M1 is not yet demonstrated.


## BCC198 — M1 reference material catalog

The code now exposes a canonical M1 reference material-catalog builder over the existing version-1 ChEBI identities for L-aspartate, ATP, 4-phospho-L-aspartate and ADP. Catalog revision is caller-pinned, not invented by the builder. End-to-end configuration/run-pin regression is included; CI pending. Catalog definition membership does not imply finite environmental stock or reaction execution. Remaining gates include persistent catalog revision selection, uptake authorization, ATP bootstrap and D6 execution.


## BCC200 — M1 L-aspartate D4 uptake gate

PR #84 merged and post-merge CI passed. The canonical version-1 species catalog and 721-patch environment/run-pin construction are now implemented. The next M1 blocker is physical uptake: AcaP is a candidate in *Lactococcus lactis*, but published tests use 2.2 μM aspartate, 147× above the 15 nM hotspot and 1,100× above the 2 nM background. No rate law at M1 concentrations is supported. Keep the approved field unchanged; do not enable D4 acquisition until a compatible, execution-ready transporter is evidenced. See BCC200 research note.

## BCC201 — L-aspartate transporter compatibility (2026-12-10)

A nanomolar-affinity lead was found: GltPh from hyperthermophilic *Pyrococcus horikoshii* (Km 120 ± 30 nM; Vmax 3.7 ± 0.3 nmol mg protein−1 min−1 under the published 30 °C, inward-Na+ assay). It is not currently compatible with the approved M1 profile: at least two Na+ ions are coupled per aspartate, the assay used 100 mM external NaCl and an inward Na+ gradient, the source organism is hyperthermophilic, and uptake was minimal at the low end of the measured temperature range. M1 is 20 °C and has no specified sodium gradient or sodium-pump/ATP maintenance route. Do not add GltPh to the founder or enable D4. The first M1 profile is a generalized mDAP-bearing prokaryote and does not select a named species. See BCC201 research audit.


**BCC201 research refinement:** A mesophilic *Streptomyces hydrogenans* system-I aspartate uptake study describes a high-affinity, proton-motive-force-sensitive L-aspartate transport component at pH 6.5, but the accessible abstract does not provide its numerical aspartate Km/Vmax or molecular transporter identity. This is a promising lineage/energy-coupling lead for follow-up, not evidence of nanomolar kinetics. A related 1983 glutamate carrier Km (0.081 μM) with aspartate inhibition (Ki 0.164 μM) must not be misreported as aspartate transport kinetics. D4 remains disabled; keep the M1 field unchanged. See BCC201.


**PR #86 validation note (2026-12-10):** CI run #48603071211 passed Rust and GUI checks on commit `1dacae5c300d0ccf5a8536dd9224e1423b8d69d2`. The PR was subsequently advanced to `e76a44f8604b22eb8be9b338dcd443484ae777cd` to record the full-text retrieval limitation for the *Streptomyces hydrogenans* lead. The only subsequent change was a three-line documentation-only roadmap note, verified by commit comparison. PR #86 merged at `7f645db6e5b9d1153aa892d1df83da77ba3f73bd`; post-merge CI is pending.


**BCC201 merged status:** PR #86 is merged. The research audit keeps the 2 nM / 15 nM field and 20 °C M1 conditions unchanged, and does not enable D4. GltPh is too mismatched on sodium coupling, temperature and source organism; *Streptomyces hydrogenans* system I is the next research lead, pending recovery of numeric aspartate kinetics and molecular transporter identity. Post-merge CI for the merge commit is pending.


**BCC202 — Streptomyces ion-coupling refinement:** historical follow-up studies show K+ and membrane-potential effects on *S. hydrogenans* aspartate uptake: K+/Rb+ stimulate, Na+ inhibits, and a short hyperpolarization is followed by secondary K+ influx. The literature does not establish stoichiometry or a quantitative ion/energy law. Do not model this as simple proton symport. M1 has no approved K+/Na+ gradients or maintenance route. Keep D4 disabled; retrieve the system-I aspartate Km/Vmax and identify its transporter before further implementation. See BCC201/BCC202.


**BCC202 merged:** PR #87 records the potassium and membrane-potential evidence for *S. hydrogenans* system-I aspartate uptake. Exact-head CI #48603987972 passed. The ion-coupling law remains unresolved; do not assume simple proton symport or add an unapproved K+/Na+ gradient. Numeric system-I aspartate kinetics and molecular transporter identity are still missing. D4 remains disabled. Post-merge CI pending.


## Superseding M1 integration checkpoint — 2026-12-10

**Integration head:** `implementation/step-0-foundation` @ `fd5215199a754d0e3b393464d68f7ed210299c0f`. All pull requests are closed (zero open PRs); the branch has 74 remote branches requiring separate hygiene work. Issue #66 is closed as completed. Post-merge push CI #48604220029 passed on the integration head. PR #87/BCC202 post-merge CI #48604220029 also passed.

### Current M1 status

- **Environment:** production configuration/run pin and finite 721-patch world are implemented; 100 µm depth, 1.0 nL aqueous volume per patch, 2 nM background / 15 nM synthetic L-aspartate hotspots, 20 °C, pH 7.2, 101.325 kPa, closed boundary. T0 suspended mineral solids are explicitly omitted by approved profile policy.
- **D1–D5:** combined founder/environment integration and failure rollback acceptance completed in PR #76; Issue #66 closed. This verifies software transactions and finite-source test fixtures, not calibrated biology.
- **D4 L-aspartate:** remains disabled. AcaP lacks kinetics at the approved nanomolar field; GltPh is not compatible with the selected profile/temperature/ion conditions; *S. hydrogenans* system I lacks accessible numeric L-aspartate Km/Vmax and molecular transporter identity. Keep the field unchanged.
- **D6:** mDAP succinylase participant identities and PLP/Zn cofactor identities are established. Finite source/amount/availability, ATP and NADPH budgets, pyruvate and succinyl-CoA supply, glutamate allocation, retained cofactor inventory, coproduct disposition and executable route closure remain open.
- **D7/D8:** structural assembly and post-T0 maintenance remain open.
- **Renderer:** Issue #67 remains open; the UI is not yet connected to authoritative committed Rust state.
- **Viability:** not demonstrated.

### Next work

Return to the organism, not another foundation expansion. First reconcile the D6 finite-input audit with the approved geometry/aqueous-volume decisions and explicit T0 suspended-mineral omission. Then close source accessibility and the finite D6 ledger before implementing route-specific operations. Preserve the existing generalized transformation/atomic transaction APIs; do not build a parallel chemistry subsystem or invent transport, stoichiometry, energy or source quantities.

Older roadmap entries describing 0.866025 nL patches, unresolved suspended-mineral policy, pending Issue #66, or pending BCC202 post-merge CI are historical snapshots and are superseded by this checkpoint.


### Production-source boundary correction — 2026-12-10

The configured M1 reference world is presently a finite **L-aspartate field**, not a complete populated nutrient environment. `build_m1_reference_world` materializes only L-aspartate; the canonical M1 catalog has four definitions (L-aspartate, ATP, 4-phospho-L-aspartate, ADP). Glucose, glutamine/glutamate, orthophosphate and cofactor source inventories are not present merely because their source classes or material identities are documented. Issue #66 verifies D1–D5 software integration using synthetic fixtures, not production source stock or biological transporter feasibility.

The next environmental task is to close the minimum finite M1 source manifest (glucose, selected nitrogen source families, orthophosphate, and required cofactors) with exact identities, patch/phase allocations, provenance and realizer evidence. Do not assign unsupported concentrations or treat catalog membership as inventory. D4 aspartate remains disabled despite its finite external field stock.


### Source-manifest work item

The next active M1 task is [Issue #88 — close finite environmental source manifest and D6 input budget](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/88). Candidate glucose evidence is low-nanomolar (Lake Zurich 4–10 nM; freshwater free-saccharide studies 5–50 nM, not glucose-specific). No glucose field is selected. The production world builder remains L-aspartate-only; do not confuse source-class approval, catalog membership, or synthetic D1–D5 fixtures with populated production inventory.


### M1 multi-material source-field builder — PR #89 merged

PR #89 merged to the integration line as `924dd42eb540a2669f61c40b2471ba52b927c4a7`. Post-merge CI #48610839959 passed. The M1 environment builder now accepts multiple exact-version aqueous material fields with an explicit state for every patch: present with a quantity, explicitly absent, or unresolved. It validates full 721-patch coverage, unique material fields, exact catalog resolution, quantity basis and aqueous phase partition, and writes per-patch provenance metadata. The existing L-aspartate builder remains a compatibility wrapper and its approved field is unchanged.

The new builder does not create any additional production source stock, choose concentrations, or enable transport. The production reference world still materializes only L-aspartate until Issue #88 closes source quantities and accessibility. Synthetic ATP fixtures in the tests are test-only.

Validation: PR CI #48610590157 passed — cargo fmt, Clippy, GUI typecheck/build, and 541 Rust tests. Post-merge push CI #48610839959 passed.


## Issue #94 — authoritative body geometry and regional PG accounting (2026-12-10)

**Implementation in progress on `implementation/step-0-foundation`.** The organism aggregate now retains optional profile-version-pinned analytic body geometry separately from its explicit environmental patch footprint. Profile-authored normalized surface regions support localized membrane/PG condition. The capsule remains `Candidate`; no provisional dimension is promoted to a production default.

The first regional material-accounting increment adds `StructureRegionMaterialAllocation` and an opt-in `StructureState::with_regional_material_allocations` contract for the PG sacculus. It requires one allocation for every declared surface region, exact material ID/version matching, consistent quantity basis, and an exact conserved sum equal to the existing parent sacculus composition. It rejects unresolved parent composition, missing/extra regions, non-PG structures and material mismatches. It does not create a second inventory owner, alter parent material totals, infer wall thickness/areal density, or implement biological transformations.

**Verification:** focused regional-accounting tests were added. Exact branch head `47ee3a9962782500b3b0f6e0afc73161a0fd178d` passed CI run [48624620484](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48624620484): Rust engine checks (including formatting, Clippy and workspace tests) and GUI typecheck/build. This verifies the software contract, not biological calibration or completed wall transformations.

**State-preservation follow-up:** generic organism material updates now reattach profile-pinned body geometry, and generic assembled-structure composition updates retain localized surface condition. A PG structure with regional material accounting rejects generic whole-structure composition changes; it must wait for a region-targeted atomic operation rather than silently losing or invalidating its regional partition. Exact code head `77ce7d32c14a11ed7defc14278caca6d34c16bed` passed CI run [48625124546](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48625124546), including Rust engine checks and GUI typecheck/build.

**Region-targeted PG transformation increment:** `StructureState::apply_regional_material_change` now stages insertion/removal against one declared region, updating that region's allocation and the parent sacculus composition together, then revalidating exact conservation. The existing Transformation Engine accepts an assembled-structure owner reference in the form `<structure-id>/<surface-region-id>`; ordinary structure IDs retain the legacy whole-structure path, which correctly fails closed for structures with regional allocations. Missing regions/materials, version mismatches, basis mismatches, zero changes and removal underflow are rejected. Focused tests cover insertion, removal, exact parent/regional updates, overdraw, unknown regions and unchanged source values. Exact code head `71cc84e78fea4bb6779b4ffba9f9eea305c8c0eb` passed CI run [48627766923](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48627766923): Rust formatting/Clippy/workspace tests and GUI typecheck/build.

**Transformation-engine integration verification:** an end-to-end runtime test now stages an acquired-material debit followed by incorporation into `structure:pg/surface:outer`, then verifies that the acquired inventory is debited and both parent PG composition and the selected regional allocation receive the exact same material quantity. This exercises region-qualified owner resolution and the existing isolated-candidate staging path, not only the lower-level structure method. Exact code head `7ca5b9ec1156042035dc4161919905588e5b0b38` passed CI run [48628664985](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48628664985): Rust formatting, Clippy, workspace tests, GUI typecheck and build all passed.

**Remaining Issue #94 gates:** physical body-to-hex-footprint placement/intersection and movement consistency; material transfer/partition operations through the existing atomic transformation boundary; cross-linking/remodeling/repair/turnover/damage semantics; snapshot round-trip and committed renderer-event preservation; renderer consumption of authoritative geometry and localized wall state. Do not animate or calibrate wall thickness until these contracts and evidence exist.


## Issue #88 — finite-source and D6 dependency audit (2026-12-10)

The current integration branch has been reconciled against Issue #88, BCC171, the D6 finite-input/phase-volume audit, BCC201, and the draft synthetic-lake profile framework. The approved environment is a fictional purpose-designed lake; it is not constrained to reproduce one natural site. The T0 reference world is 721 radius-15 hex patches, one layer, 100 µm depth, 1.0 nL aqueous volume per patch (721 nL total), 20 °C, pH 7.2, 101.325 kPa and a closed boundary. T0 suspended mineral/organic particles and other non-aqueous environmental occupancy are absent by profile policy; founder body volume is sub-grid for environmental volume accounting only.

**Approved external field:** L-aspartate is the only populated production environmental field: 663 patches at 2 nM and 58 patches at 15 nM, total 2.196e-15 mol. The 58 hotspots are 8.0444% of the world. Stock presence is not access: D4 aspartate acquisition remains disabled because no profile-compatible execution-ready transporter response law is established at the selected nanomolar concentrations.

**Finite-input classification:**
- Environmental stock present: L-aspartate only (finite and exact; inaccessible to the founder under the current D4 gate).
- Environmental stock not yet selected/populated: glucose; L-glutamine; L-glutamate; orthophosphate; Mg2+; Zn2+; any other transporter-specific ions. The synthetic-environment framework is approved, but these numerical fields and exact species/phase allocations are not.
- Founder-seeded finite pools: positive T0 ATP reserve is required; its quantity is unresolved. PLP(2−) may be founder-seeded or synthesized; source/occupancy/renewal are unresolved. No hidden seed inventory is permitted.
- Internally produced but not yet closed: NADPH/NADP+, pyruvate, succinyl-CoA/CoA, and potentially glutamate. Their producer routes, exact balances, finite pools and allocation are not closed. Glucose-to-pyruvate and oxPPP labels do not establish yield or executable supply.
- Retained catalytic requirements: LysC Mg2+, DapC PLP(2−), DapE Zn2+. Exact occupancy, finite owner, binding/renewal and capability limits remain unresolved; catalytic cofactors are not default per-turnover debits.
- Aqueous water is available as the T0 solvent phase; exact reaction participant/speciation and proton/water coproduct accounting remain tied to balanced route definitions.
- Explicit residual/product ownership remains required for ADP, Pi, NADP+, CoA, 2-oxoglutarate, succinate and all route intermediates/carrier states.

**D6 route boundary:** the approved first profile selects the mDAP succinylase route and NADPH-dependent DapB realization. The LysC→Asd→DapA→DapB common spine and DapD→DapC/ArgD→DapE→DapF branch are dependency requirements, not yet a production-executable chain. The current identity catalog is not the complete D6/PG catalog; MurA/B, MurC–F, UDP-MurNAc-pentapeptide, carrier, lipid I/II and downstream envelope participants still require exact identity/speciation, balanced equations and finite ownership. ATP startup must be derived from the actual pre-first-D2 dependency graph while preserving D1 direct ATP effect = 0 and D2 abstract net +2 ATP/glucose-equivalent. No gross glycolytic ATP ledger or pathway yield is authorized by those abstractions.

**Critical dependency:** numeric source quantities cannot be responsibly derived until a first-founder maintenance demand exists. The current profile framework correctly keeps that demand symbolic: body/envelope geometry, wall coverage/areal-density basis, target maintenance interval and explicit incorporation/removal/recycling path are not all pinned. Issue #94 is therefore a narrow prerequisite for the demand calculation and wall renderer, not a reason to expand into genome programming or molecular wall simulation. Its existing 2.0 × 0.8 µm capsule and R8 mass estimate remain provisional references, not approved production dimensions or wall parameters. Do not derive PG demand from patch volume or assume wall thickness/turnover.

**Existing work / branch hygiene:** PR #93 contains the synthetic-lake profile framework and related roadmap/register documentation, but remains draft and is 25 commits behind the current integration branch; its head CI passed on its own head. Treat it as an unintegrated draft, not current implementation. Do not merge it without reconciling it against the current integration head. The current integration head `e3f33b8` has passing push CI.

**Next sequence:** (1) close the narrow profile geometry/maintenance-demand basis through Issue #94 without promoting provisional dimensions silently; (2) complete exact balanced identities and coproduct ownership for only the selected mDAP-PG route; (3) derive minimum ATP/redox/cofactor startup and precursor demand; (4) select finite synthetic environmental fields and explicit access contracts; (5) implement only the earliest fully supported atomic D6 slice. Until then, keep unsupported sources and operations unresolved/disabled and leave production world seeding L-aspartate-only. M1 remains NOT DEMONSTRATED.


## M1 founder capsule geometry — approved provisional baseline (2026-12-10)

**Status: USER-APPROVED PROVISIONAL M1 PROFILE BASELINE.** The M1 first-founder body uses a capsule with 2.0 µm effective total tip-to-tip length and 0.8 µm diameter (radius 0.4 µm). This is a profile-scoped geometric reference, not a universal organism shape. For a spherocylinder with cylindrical section length 1.2 µm, the derived body volume is 0.871268 µm³ and external surface area is 5.02655 µm² (approximately 0.871 µm³ and 5.03 µm²). These are derived geometry values, not measured biomass or wall material quantities.

This approval resolves the founder body-shape reference only. It does not approve wall thickness, membrane/PG coverage details, PG areal density, wall mass/composition, cross-link density, material allocation, maintenance interval, damage/repair/turnover rates, or any R8-derived mass estimate. Those remain UNDECIDED or comparator-only until independently supported and explicitly approved. Do not infer wall mass from body surface area without an approved areal-density/coverage model. Keep the existing analytic capsule implementation profile-scoped and preserve alternative geometry support.

**Next Issue #94 work:** use this geometry as the fixed reference for body-to-world placement and hex-footprint intersection/movement consistency, then close the smallest evidence-backed membrane/PG coverage representation. The geometry approval alone does not close Issue #94 or authorize a quantitative PG maintenance demand.

## Issue #94 — capsule-to-hex footprint projection (2026-12-10)

**Implemented and CI-verified:** `body_footprint.rs` now provides a profile-geometry-driven projection from one capsule pose (continuous world position + 12-way heading) onto the configured pointy-top axial hex lattice. The capsule is projected as its central 2-D segment dilated by its radius. Hex patches are included when their closed polygons intersect that projected body; exact boundary contact includes both patches. Patch centers use the configured world origin and axial basis derived from the configured centre spacing. Only supplied finite-world patch coordinates can be returned. The projection is deterministic and sorted by the existing `SpatialFootprint` contract.

The API also validates an explicit stored footprint against the projection and projects an ordered sampled movement trace to ordered footprints. The caller then passes those footprints through the existing `MovementProposal` / `SpatialOccupancy` checks. Projection is a pure calculation: it does not mutate the aggregate, silently regenerate stored occupancy, or bypass collision validation. This closes the geometric mapping rule and provides the movement projection primitive; it does not yet wire the helper into the aggregate movement commit boundary or add per-sample pose data to the legacy proposal type.

Focused tests cover centered one-patch occupancy, shared-edge two-patch occupancy, translation/heading changes, movement-trace ordering, explicit-footprint mismatch, off-world nonintersection and profile-dependent body dimensions. Exact-head CI run #48632970531 passed Rust fmt, Clippy, workspace tests and GUI typecheck/build.

**Remaining Issue #94 gates:** aggregate/world integration that validates the stored footprint and each movement sample before atomic commit; snapshot/restore and committed event persistence; renderer consumption of committed geometry and localized state; and evidence-backed membrane/PG coverage representation. No wall thickness, PG areal density, wall mass, maintenance interval or turnover parameter is implied or added. M1 remains NOT DEMONSTRATED.


**Aggregate validation follow-up (2026-12-10):** `OrganismStateAggregate::validate_body_footprint` now checks its retained continuous position, heading and explicit footprint against the attached profile geometry and supplied finite `World`. `with_validated_spatial_state` returns a replacement aggregate only when the new spatial state passes that same check. This prevents a geometry-bound aggregate from accepting an inconsistent destination footprint through this API. The existing `SpatialOccupancy` owner still performs collision validation and its own occupancy commit; cross-owner aggregate + occupancy atomic commit and per-sample pose validation remain a separate integration gate. Exact-head CI #48633321792 passed Rust formatting, Clippy, all workspace tests and GUI typecheck/build.


## M1 spatial representation clarification (2026-12-10)

**User-approved model rule:** An organism retains a 3D body geometry and volume as biological/profile data, while its environmental spatial representation is a 2D projection onto the hex patch plane. The 2D patch footprint is an indexing/visualization representation only. It is not a 3D volume allocation, does not displace aqueous volume, and must not trigger aqueous-displacement calculations. Multiple organisms may occupy overlapping patch footprints; overlap is not a conflict and must not block registration or movement. The occupancy index therefore stores a set of organism IDs per patch. This rule does not assert that organisms physically interpenetrate in a shared 3D volume; it explicitly means the 2D patch map is not a collision or exclusivity model.

The capsule-to-hex projection remains useful for rendering and spatial indexing. The organism's 3D volume/surface area remain derived from its profile geometry for organism-level representation; neither value is charged against patch aqueous volume. Any future 3D physical interaction model would require separate explicit approval and must not be inferred from 2D footprint overlap.

Implementation: `SpatialOccupancy` now supports many organisms per patch, and registration/movement accept overlapping footprints. The singular `occupant()` accessor returns a value only for exactly one occupant; use `occupants()` for overlapping cases. The former spatial-collision rejection has been removed. Focused regressions cover overlapping registration, overlapping movement and index consistency.

## BCC203 — First M1 condition-triggered PG repair target — 2026-12-10

**Status: user-approved workload specification; no biological execution or quantitative PG demand claimed.** The first M1 D8 maintenance workload is condition-triggered repair of one localized region of the founder's mDAP-containing PG sacculus. Eligibility requires the selected region to be `Damaged` and `Impaired`; `Degraded`/`Nonfunctional` states remain outside this first repair mode. Repair demand is the exact typed material deficit caused by a causally recorded regional damage operation, not a value inferred from capsule area, patch volume, wall thickness, areal density or assumed repeat/cross-link counts.

The target uses existing regional PG allocations and the shared Transformation Engine/AUD-089 child-operation boundary. D8 coordinates independently committed D6 synthesis, D7 assembly and region-targeted incorporation operations; the process itself is not atomic and may not create a parallel wall ledger. If the current causal transaction/state-change record cannot expose the exact regional deficit to D8, extend that existing record/reference contract rather than duplicating material ownership.

**Important separation:** this selects the first M1 *PG maintenance workload*. It does not resolve BCC26's separate first post-T0 essential-machinery renewal comparison (FM-02 vs FM-03, with FM-11 as a shared enabling dependency), and it does not close the mDAP D6 precursor route, D7 assembly, D8 coordinator, finite resource budget, or M1 viability. See [BCC203](research/BALANCED-CLOSURE-CYCLE-203-FIRST-M1-CONDITION-TRIGGERED-PG-REPAIR-TARGET.md).

**Next implementation slice:** prove the causal regional damage-deficit trace and expose it to a version-pinned D8 repair request; then add the combined regional material/condition candidate update. Keep chemistry and assembly execution blocked until the selected finite D6/D7 pathway is executable. Synthetic fixture quantities are test-only.

## BCC204 — Causal regional PG damage/repair trace audit — 2026-12-10

**Status: source audit complete; typed regional condition/material transaction trace is the next implementation dependency.** Existing `StructureState::apply_regional_material_change` conserves parent/regional PG material and the shared runtime can apply region-targeted material effects to a candidate organism. The ordinary shared `TransformationProposal` path does not yet retain those structural material deltas as a typed transaction record. The detailed aggregate-chemistry transaction record is a precedent but does not cover every generic transformation path. The current generic runtime also has no paired typed regional integrity/function effect, so material removal/insertion cannot yet atomically publish the matching Damaged/Impaired or restored region condition.

**Next implementation slice:** extend the existing proposal/transaction contract with a typed regional structure effect (organism, structure/version, region, material ID/version, basis, direction, quantity and before/after condition); stage material and condition effects on the same candidate; publish through the existing AUD-089 transaction boundary; and make the committed damage transaction queryable by D8. This is causal transaction evidence, not a second inventory/ledger. Test with explicit synthetic quantities only. D6 chemistry and D7 assembly remain separate prerequisites for production execution. See [BCC204](research/BALANCED-CLOSURE-CYCLE-204-CAUSAL-REGIONAL-PG-DAMAGE-REPAIR-TRACE.md).


---

## M1 mechanical structural response — approved direction and execution plan (2026-12-11)

**Plan:** [M1 Mechanical Structural Response and Damage Plan](research/M1-MECHANICAL-STRUCTURAL-RESPONSE-AND-DAMAGE-PLAN.md)  
**Implementation tracker:** [Issue #96 — derive independent mechanical resistance for wall and internal structure](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/96)  
**Governing decision family:** `EVO-STRUCT-001`, with material, transformation, evolutionary and spatial constraints from `EVO-MAT-001`, `EVO-TRANS-001`, `EVO-EVOL-001`, `EVO-ENER-001`, and `EVO-SPAT-001`.

### Approved architectural direction

The cell wall and internal structural material are distinct load-bearing systems. Each requires its own constituents, supporting geometry, organization and independently derived mechanical resistance. The founder's initial PG structural specification/resistance is uniform across its declared regions; damage may create later localized differences. Both resulting resistance values can change through mutation of heritable structural traits. They must respond independently to the same disturbance; no shared organism-wide strength or health scalar is permitted.

This is an architectural/profile requirement, not approval of any numerical physical parameter. M1 does not implement mutation or reproduction; it must preserve the ability for future mutations to alter the two structural systems independently.

### Verified implementation baseline

- `StructureKind` contains `PeptidoglycanSacculus` and generic `InternalAssembly`.
- `StructureState` owns versioned composition and categorical integrity/function, but its current contract excludes geometry and mechanical calibration.
- Regional material allocation is PG-specific. PR #95 adds typed regional PG material/condition effects and transaction-derived repair-demand discovery, but remains open/unmerged.
- Profile-pinned capsule geometry and 2D footprint projection are implemented. They do not define PG wall thickness or internal load-bearing geometry.
- The current integration code does not contain constituent mechanical-property records, a derived resistance calculation or a mechanical disturbance operation.
- The existence of `InternalAssembly` does not establish that the M1 founder actually instantiates a defined internal structure.

### Ordered work and dependencies

1. **Reconcile geometry and regional PG state:** complete remaining Issue #94 aggregate/snapshot/renderer-contract work; review PR #95 and merge only with explicit approval. Reuse existing geometry, structure ownership and atomic regional transactions.
2. **Audit the M1 internal structure:** inspect the actual founder profile/initializer and establish whether `InternalAssembly` is instantiated, its essential function, constituents, geometry and owner. Do not assume a named cytoskeleton or organism-specific mechanism.
3. **Close the minimum structural physical specification:** independently identify wall and internal constituents, geometry, organization, load-bearing configuration, one selected M1 failure mode, compatible stress units, evidence and provenance. Unknown values remain UNDECIDED.
4. **Implement independent derived resistance:** extend existing versioned material/structure contracts. Derive each value from its own constituent properties, composition, geometry and organization. Do not maintain a separate resistance/health ledger.
5. **Implement one controlled mechanical event:** compare each structure independently with the same localized load. Test no-op below threshold, boundary, overload, localization, differential response and deterministic replay.
6. **Record exact PG damage:** overload is not itself a material quantity. A calibrated, dimensionally valid mapping must produce a finite constituent-material deficit, committed through the existing regional PG transaction. No guessed damage coefficient or material debit.
7. **Close numeric D6 demand and budget:** BCC205's exact repair-deficit dependency remains controlling. Source/route research can proceed in parallel, but final quantitative precursor/source pools must be derived from the actual recorded damage deficit and complete route dependencies.
8. **Complete D6/D7/D8 repair:** D6 supplies finite precursors, D7 incorporates material into the damaged PG region, and D8 coordinates independently atomic child operations. Internal-structure repair is required only if the approved M1 essential-function contract establishes that it is necessary.
9. **Complete Issue #67 renderer proof:** display committed Rust geometry, resistance inputs/results, affected structure/region, damage and repair; no frontend-invented behavior.
10. **Run full M1 qualification:** finite resources, both independently represented structural systems, differential mechanical response, quantitatively accounted PG damage, finite-resource repair and sustained founder viability over the required horizon.

### M1 qualification — additional mandatory checks

- [ ] Founder contains both the cell-wall structure and an explicitly defined internal structural-material system.
- [ ] Each system has its own version-pinned constituent specification, supporting geometry/organization and independently derived resistance.
- [ ] Both resistance calculations use compatible, declared stress/failure modes and units; all physical inputs have provenance and profile scope.
- [ ] The same controlled disturbance produces a verified differential response between the two structures.
- [ ] At least one localized PG region sustains damage with exact material removal recorded in the existing transaction/owner system.
- [ ] Existing D8 maintenance restores the PG region through finite D6/D7 operations; no hidden healing or categorical reset.
- [ ] Internal structural function remains adequate, or any damage to an essential internal structure is accounted for and repaired through an approved operation.
- [ ] Snapshot/restore and deterministic replay preserve the structures, inputs, derived resistance results (or reproducible derivation inputs), localized state and transaction evidence.
- [ ] Renderer values reconcile with committed engine state and transaction records.
- [ ] Mutation execution is not required for M1; future independent mutability of wall and internal structural traits is preserved in the model contract.

### Explicitly unresolved; do not invent

PG wall thickness/coverage/areal density/cross-link organization; internal-structure geometry and exact constituents; constituent mechanical properties; the first failure mode and effective-resistance calculation; environmental mechanical-load calibration; overload coefficient and conversion to material deficit; numeric damage and repair quantities; any internal-structure repair route. The approved 2.0 × 0.8 µm capsule is body geometry only and cannot be used to infer these values.

### Scope guard

No general-purpose mechanics engine, fluid dynamics, collision physics, finite-element analysis, molecular mesh, multiple damage mechanisms, generic health score, parallel damage ledger, mutation execution, population evolution, generalized turnover or new repair subsystem. Preserve the 721-patch one-layer M1 world, 100 µm depth, 1.0 nL per patch, overlapping 2D footprints and explicit exclusion of aqueous displacement.

**M1 status remains NOT DEMONSTRATED.** Mechanical test completion is one qualification slice, not M1 completion. The full M1 exit criteria and existing D6/D7/D8, finite-source, renderer and finite-horizon viability gates remain controlling.


## M1 mechanical structural response — Gate 0 audit checkpoint (2026-12-11)

**Current integration head:** `74c0f6569b1cd283b7154d8dba73b679e8ae334b`. See [the mechanical structural response plan](research/M1-MECHANICAL-STRUCTURAL-RESPONSE-AND-DAMAGE-PLAN.md) and [Issue #96](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/96).

**Founder audit result — internal structure is not yet implemented or specified:**

- `StructureKind::InternalAssembly` is only a generic enum option; no M1 founder instance is created.
- `M1BaselineRequirements` requires one cytoplasmic membrane and one PG sacculus only. It has no internal-assembly requirement.
- `ProfileDefinition` does not declare structural assemblies or their functions/constituents.
- The inspected founder module provides seed-envelope validation and non-publishing assessment, not a production M1 founder initializer that constructs a defined internal assembly.
- Consequently, the internal system's essential function, constituents, material owner, geometry and organization remain unresolved. Do not add an empty or invented `InternalAssembly` merely to satisfy the mechanical checklist.

**Gate 0 checklist update:**

- [x] Audit the M1 founder structure requirements and generic structure representation.
- [x] Verify whether `InternalAssembly` is instantiated: **no**.
- [x] Verify whether the M1 production profile declares its function/constituents: **no**.
- [ ] Reconcile PR #95 against current integration head and review exact branch head; PR remains open/draft/unmerged.
- [ ] Complete remaining Issue #94 geometry/aggregate/snapshot acceptance.
- [ ] Obtain an approved functional definition for the internal structural system before specifying its material or geometry.

**Branch reconciliation:** PR #95 is 20 commits ahead / 8 behind; PR #93 is 5 ahead / 8 behind. The eight integration-only commits since their common base are documentation-only. This reduces likely source conflict but does not replace exact-head review or authorize merging either PR.

**Next step:** resolve the internal structure's essential function first (internal shape support, load distribution/coupling to the wall, or another explicit role). Then select only evidence-supported constituents and coarse geometry needed for that function. No strength values, wall thickness, internal dimensions or damage calibration are approved. M1 remains **NOT DEMONSTRATED**.


### Approved internal scaffold function and renderer coupling (2026-12-11)

**Decision:** the M1 internal structural system is a coarse intracellular scaffold whose function is to support internal organization and distribute mechanical loads. This is a functional definition only; specific constituents, named protein networks, geometry/topology and strength values remain unresolved pending evidence.

**Renderer is coupled to the physical structure contract from the beginning.** The engine/profile owns the scaffold's spatial location, coarse geometry/topology, constituent organization, resistance inputs/results and committed condition/damage state. The renderer consumes and depicts that same state; it must not invent geometry or maintain an independent structure simulation. Use an interior/cutaway view if it helps reveal the structure. Apply the same ownership rule to the PG wall and its localized condition.

The scaffold occupies the organism's physical interior, not environmental patch space. This does not alter the 2D patch projection, introduce collision rules or aqueous displacement, or require a general 3D mechanics engine. Select only the coarsest evidence-supported geometry that can express the required internal support/load path. Bring renderer contract requirements forward into structure specification and resistance implementation so missing physical fields are discovered early.

**Qualification addition:** verify the rendered scaffold and wall geometry/state against committed engine state, including localized changes, clone/snapshot/restore and deterministic replay.


### PR #95 regional PG transaction integration (2026-12-11)

PR #95 was reconciled against the current integration branch, its exact nine-file Rust source/test diff reviewed, refreshed CI passed (Rust engine and GUI typecheck/build, run #48793412306), and it was squash-merged as `03513340bef35efaaf83a7f02b1c06b1130f63eb`. This integrates the typed regional material/condition effect, exact AUD-089 transaction evidence, atomic commit-boundary matching, aggregate geometry preservation on structure rebuild, and causal PG repair-demand discovery. It does not implement mechanical resistance, a mechanical disturbance, production damage quantities or D6/D7/D8 repair orchestration.

PR #93 remains separate and open: five commits ahead / fourteen behind integration, documentation-only diff. Refresh and review it independently.


### M1 synthetic lake T0 profile and BCC205 D6 budget — 2026-12-10

The owner-approved M1 environment is a fictional, purpose-designed lake scenario. The source-profile framework is documented in [M1-SYNTHETIC-LAKE-T0-ENVIRONMENTAL-PROFILE.md](research/M1-SYNTHETIC-LAKE-T0-ENVIRONMENTAL-PROFILE.md). The finite L-aspartate field remains unchanged; no other production nutrient fields or quantities are selected.

BCC205 reconciles the first-profile mDAP succinylase dependency graph against finite environmental stocks, founder startup pools, internal intermediates, retained cofactors and coproduct ownership. Numeric source/founder budgets remain blocked by exact PG repair demand and executable source/producer routes. T0 ATP is required to be positive, but its sufficient amount is unresolved. D4 aspartate uptake remains disabled.

The 2.0 × 0.8 µm founder capsule is approved, but PG coverage, wall areal density/mass, composition and production damage quantity remain unresolved. Do not infer PG demand from body area. PR #95 integrated the causal regional material/condition transaction and repair-demand evidence; PR #106 adds proportional, bounded mechanical damage and committed regional repair-demand derivation. PR #107 now defines the full eight-step LysC→Asd→DapA→DapB→DapD→DapC→DapE→DapF mDAP precursor chain with nine profile-pinned material handoffs, including ATP/redox participants and retained Mg2+/PLP/Zn2+ cofactor ports. The mechanical damage path is implemented through committed transaction evidence, and PR #107 now also defines a profile-pinnable glucose→oxidative-PPP NADPH regeneration candidate (glucokinase, ZWF, PGL, GND) with finite-pool and carbon-allocation gates still open; biological repair is not yet executable. Next: complete the LysC→Asd→DapA→DapB common spine and close finite D6 inputs/energy/cofactor dependencies, then implement D7 assembly and D8 orchestration. See [BCC205](research/BALANCED-CLOSURE-CYCLE-205-D6-FINITE-INPUT-BUDGET-BOOTSTRAP-CLOSURE.md), [D6 implementation boundary](research/M1-D6-PEPTIDOGLYCAN-PRECURSOR-IMPLEMENTATION-BOUNDARY.md) and [Issue #88](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/88).


### PR #93 synthetic lake source-profile integration (2026-12-11)

PR #93 was refreshed and merged separately as `552ebbbbf2c110dc3ff0ef59108cf77d16d00bb4`. Its documentation-only scope adds the M1 synthetic lake T0 environmental profile and BCC205 D6 finite-input dependency checkpoint, and synchronizes the decision register and roadmap. The profile was reconciled with PR #95's merged regional transaction foundation and the approved internal scaffold/renderer contract. No new production environmental fields, concentrations, founder pools, reaction yields or D6 execution were added.

Refreshed PR CI passed (run #48794488434); post-merge integration CI passed (run #48794653886). PRs #93 and #95 are both closed/merged. M1 remains **NOT DEMONSTRATED**.


### Gate 1 material/structure/renderer audit — superseded by BCC209 (2026-12-11)

The earlier Gate 1 description below this heading is superseded by [BCC209 — Reuse-first M1 integration audit](research/BALANCED-CLOSURE-CYCLE-209-REUSE-FIRST-M1-INTEGRATION-AUDIT.md). The earlier wording incorrectly described several already-implemented mechanical and regional-transaction primitives as absent.

Current verified state:

- `mechanics.rs` contains a discrete transverse-bending event, structure-specific stress derivation from profile load share and section modulus, failure-mode-matched stress assessment, and evidence-calibrated proportional material-deficit proposals bounded by available material. These are calculations/proposals; they do not themselves publish organism state.
- `StructureState` owns composition and condition. PG regional allocations are authoritative and conserve their parent composition. Its regional material-change operation returns a validated replacement structure.
- `TransformationRegionalStructureEffect` carries typed regional insert/remove and before/after condition effects. Runtime staging applies these to an isolated candidate; `SimulationState::commit_transformation` uses the existing shared AUD-089 transaction path.
- `RegionalRepairDemand::discover` derives outstanding deficits from committed transaction evidence. It does not execute D6 synthesis, D7 assembly, or D8 scheduling.
- Profile-level strength, section-modulus, load-share and damage-yield declarations exist, but no production M1 values are approved. The code does not yet derive each structure's effective resistance from its constituent material properties, composition and spatial organization.
- A production M1 founder initializer and an engine-backed biological renderer/snapshot bridge remain absent. The current internal architecture declaration is coarse; it does not supply metric scaffold topology or placement.

Do not build replacement damage, inventory, regional accounting, transaction or repair-demand systems. The next implementation should connect the mechanical proposal to the existing typed transformation and AUD-089 commit path, then connect committed demand to the existing D6/D7/D8 machinery. See BCC209 for the reuse map and precise gaps.
### Internal scaffold evidence candidate — 2026-12-11

For the approved rod/capsule founder, an MreB-like actin-homolog cortical filament network is the leading evidence-supported candidate for the internal scaffold. Optical-trap experiments on live E. coli found MreB disruption reduced cell bending stiffness by about 30% on average, with the cytoskeleton mechanically coupled to PG (Wang et al. 2010, DOI 10.1073/pnas.0911517107). In-vitro MreB bundles exhibit stiffness; a later model describes a dynamic helical bundle beneath the inner membrane reinforcing PG. This supports a distinct but coupled internal scaffold/wall representation. It does not supply an M1 failure stress, transferable dimensions, bundle count, protein concentration or stress-to-material-loss calibration. The cited bending-stiffness change must not be treated as failure strength.

Renderer candidate: a discontinuous membrane-proximal cortical filament network, generally circumferentially biased, shown separately from the external PG shell in an interior/cutaway view. Do not assume a continuous cell-spanning helix: later cryo-electron tomography and functional-label work challenged that older depiction; segment length and organization vary across species and conditions. Crescentin-like systems are more specialized for curved morphologies; FtsZ is division-specific and outside the non-dividing M1 target. MreB-like inclusion is now approved. See the mechanical plan's evidence review.


### MreB-like scaffold architecture implementation — 2026-12-11

Owner approval received for an MreB-like cortical filament network as the M1 internal-scaffold candidate, retaining generic `InternalAssembly` for future organisms. The engine now has a typed `StructureArchitecture` on `StructureState` and exact-profile-version `ProfileStructureDeclaration` records. The M1 baseline structural gate now requires one membrane, one PG sacculus and one internal assembly, with the corresponding bilayer, PG shell and MreB-like cortical network architectures. The M1 internal assembly cannot pass structural readiness while its composition is unresolved or non-positive.

This is a coarse spatial/topological architecture only. It does not identify a species-specific protein, invent a material inventory, or set filament dimensions or mechanical values. The audit found no production M1 founder initializer yet, so profile declarations and engine architecture validation are implemented as reusable contracts; wiring the concrete M1 profile/founder path remains open. The biological renderer and Rust snapshot/event bridge also remain unimplemented. The renderer must consume the same committed Rust structure architecture and body geometry, not create its own biological representation.

Next: resolve constituent material identity/quantity and minimum metric geometry, specify evidence-backed mechanical properties and a shared failure mode, then implement independent resistance and the controlled damage/repair path. M1 remains **NOT DEMONSTRATED**.


### MreB topology/mechanics evidence refinement — 2026-12-11

The MreB-like renderer architecture must not assume a continuous cell-spanning helix. Later cryo-electron tomography challenged early helical images; current evidence supports discontinuous membrane-associated filaments/patches, often with circumferential motion/orientation, while filament length and organization vary by species and condition. The renderer should show only explicit engine/profile geometry.

MreB in-vitro network measurements (Esue et al. 2006) include a storage modulus around 2.2–2.4 Pa at 24 µM and shear softening around 2–3% strain, but these are condition-specific network rheology results, not in-vivo failure stress. Live E. coli measurements show MreB contributes substantially to whole-cell bending stiffness and couples to PG, but do not give standalone failure stress. E. coli cell-wall elastic moduli (23±8 MPa axial, 49±20 MPa circumferential) and turgor (29±3 kPa) are not ultimate strength. Wet/dry PG tensile strengths measured in B. subtilis bacterial thread vary dramatically with hydration and are not adopted. The E. coli outer membrane also contributes strongly to envelope mechanics, so whole-cell values cannot be assigned to PG and MreB alone.

No mechanical value is approved. Select the disturbance/load mode before choosing a shared stress measure; if the same event loads the wall and scaffold through different components, derive their local loads separately rather than comparing unlike stresses. Detailed sources and limitations are recorded in the mechanical plan.


### Transverse-bending failure-strength evidence contract — 2026-12-11

The first M1 mechanical disturbance is now approved as a controlled transverse bend. The owner also approved estimated and inferred evidence as admissible for assigning failure strengths, provided each value is version-pinned and records its evidence class, source(s), physical context, transfer/derivation method, assumptions and uncertainty. Directly measured values must remain distinguishable from estimates. Elastic modulus, bending rigidity, storage modulus, turgor and softening strain are not failure strength unless an explicit supported model connects them to a failure criterion.

The same bend event loads the PG sacculus and MreB-like cortical network, but each structure's local bending stress and resistance are derived independently from its own geometry, organization and evidence-backed strength. Candidate comparison measure: local bending-induced normal stress in Pa, with a matching tensile/compressive failure mode. The body capsule geometry does not establish wall thickness or scaffold geometry. No production numerical strengths, geometry, bend magnitude or overload-to-material-deficit coefficient have been selected. Stress excess is not a material quantity and cannot be debited directly; localized PG damage still requires a dimensionally valid mapping and the existing regional transaction.

Next: implement the sourced failure-strength property contract, then profile-pinned load-bearing geometry and deterministic bend event, followed by local stress derivation and threshold/sensitivity/replay tests. M1 remains **NOT DEMONSTRATED**.


### M1 mechanical failure-strength property contract — 2026-12-11

- [~] Implement the evidence-backed material failure-strength property contract. PR #99 adds typed stress, tensile/compressive modes, direct/inferred/estimated provenance, sources, physical context, derivation, assumptions, uncertainty, and exact material-version resolution. Remaining: profile-level selection/pinning, load-bearing geometry, deterministic bend event, local stress derivation and calibrated damage mapping. No production strengths assigned. See [mechanical plan §18](research/M1-MECHANICAL-STRUCTURAL-RESPONSE-AND-DAMAGE-PLAN.md#18-executable-failure-strength-property-contract).


### M1 transverse-bending mechanical pipeline — 2026-12-11

- [x] PR #99: evidence-backed, version-pinned failure-strength material properties.
- [x] PR #100: profile selection and founder validation of exact strength properties.
- [x] PR #101: profile-pinned section modulus per structure/material/region.
- [x] PR #102: local bending stress from explicit moment share and section modulus.
- [x] PR #103: evidence-backed regional load shares summing to one.
- [x] PR #104: discrete transverse-bending event contract.
- [x] PR #105: mode-correct stress-versus-strength assessment.
- [x] PR #106: proportional excess-stress-to-material-deficit proposal, capped by available material.
- [x] Stage regional PG material removal and the Damaged/Impaired condition transition on one candidate structure; require matching regional transaction evidence before commit.
- [x] Test localized removal, source-state immutability, and repeated damage while retaining Damaged/Impaired condition.
- [x] Commit regional removal and condition change atomically with exact transaction-effect matching; discover typed repair deficit from committed transaction evidence.
- [x] Support multiple material deficits in one regional damage transaction with one shared condition transition.
- [x] Accumulate successive damage transactions until a committed repair; clear the prior demand episode after repair.
- [x] Verify stale-snapshot rejection, mismatched regional transaction-evidence rejection, and replay rejection without a second material debit.
- [x] Verify regional overdraw rejection without partial publication, alongside stale-snapshot, mismatched-evidence and replay rejection.
- [ ] Damage repair/finite-resource qualification; connect D6 → D7 → D8.

PRs #97–#107 are now merged into `implementation/step-0-foundation` in dependency order. Their exact-head CI runs passed before merge; the post-merge integration run for #107 must be checked independently. No production mechanical calibration values have been invented. See [mechanical plan §19](research/M1-MECHANICAL-STRUCTURAL-RESPONSE-AND-DAMAGE-PLAN.md#19-mechanical-implementation-progress--2026-12-11).


### Current M1 integration checkpoint — 2026-12-11

- [x] PRs #97–#107: mechanical structural architecture, transverse-bending assessment, localized transactional damage/repair-demand recording, mDAP pathway definitions and NADPH candidate definitions merged into integration.
- [x] PR #108 ATP accounting correction merged: ATP chemical stoichiometry is routed through the single authoritative ATP reserve without a second cytosolic debit.
- [ ] Production M1 founder initializer with actual finite T0 membrane, PG and MreB-like scaffold allocations. PR #118 now supplies the profile-scoped MreB protein identity and total-pool reference, but scaffold-incorporated fraction, metric filament organization and finite structural allocation remain unresolved.
- [ ] Evidence-backed production mechanical geometry/strength/load calibration; no production damage values selected.
- [ ] Close finite environmental/founder source manifest and ATP/NADP(H)/cofactor startup budget (Issue #88).
- [ ] Implement snapshot-bound executable D6/D7/D8 repair with finite-resource accounting.
- [ ] Implement engine-backed renderer snapshot/event bridge and visible deterministic M1 run (Issue #67).

M1 remains **NOT DEMONSTRATED**.


### M1 mechanical damage proposal adapter — 2026-12-11

- [x] PR #117 merged: adds the narrow adapter from a bounded `LocalizedMechanicalDamageDeficit` to the existing typed regional transformation proposal.
- [x] Exact structure-region material debit is paired with an equal aqueous environmental waste output and an explicit regional condition transition.
- [x] Zero deficit is a no-op; internal assemblies without regional material allocations and degraded/nonfunctional prior conditions fail closed.
- [x] Adapter selects exactly one required consumed AssembledStructure input and one required aqueous Waste output matching material ID/version and quantity basis from the supplied definition; missing/ambiguous ports are rejected.
- [ ] Add the production M1 profile-owned regional-damage definition; the current run-pinned definition is a synthetic integration fixture.
- [x] Drive a synthetic bending event through stress derivation, failure assessment, bounded deficit, adapter and run-pinned `SimulationState::commit_transformation`; verify regional material reduction, Damaged/Impaired condition and aqueous waste credit.
- [x] Exact-head CI passed on commit `a674ad0bece268d59f1fc66ff3c3e1e3419600c4`; PR #117 was merged after green Rust engine and GUI checks.

The synthetic damage-to-commit integration gate is complete. Production damage calibration, founder initialization, D6 → D7 → D8 repair and renderer proof remain open; M1 remains **NOT DEMONSTRATED**.


### Founder and integration consolidation — 2026-12-11

- [x] PR #109 merged: aggregate-level geometry/profile binding, membrane/PG surface-region cross-validation, and versioned snapshot round-trip coverage for body geometry, explicit footprint and localized wall state. This is acceptance coverage, not a production founder initializer.
- [x] PR #117 merged: mechanical-deficit-to-typed-regional-proposal adapter, equal aqueous-waste accounting, condition transition and synthetic run-pinned bending-to-commit integration.
- [x] PR #118 merged: consolidates founder structural-bundle readiness and profile-scoped MreB evidence. The MreB reference identity is E. coli K-12 MreB (347 aa; 36,958 Da), and the slow-growth total-cell pool reference is approximately 17,000 molecules/cell. These are identity/total-pool references, not a finite scaffold inventory.
- [ ] Production founder initializer: instantiate the exact profile-declared membrane, PG sacculus and MreB-like internal scaffold in one authoritative organism aggregate, with finite and conserved T0 constituent allocations.
- [ ] Resolve scaffold-incorporated MreB fraction and minimum metric filament organization. Do not convert total cellular MreB abundance into scaffold material by assumption.
- [ ] Resolve PG wall coverage and material-density/thickness basis; body capsule geometry does not determine PG mass.
- [ ] Bind the production founder to finite environmental/startup inventories and execution-ready D6 requirements (Issue #88).
- [ ] Select evidence-backed production mechanical geometry, load shares, strengths and damage-yield calibration for both load-bearing structures (Issue #96).
- [ ] Implement executable finite-resource D6/D7/D8 repair and connect transaction-derived demand to actual wall insertion.
- [ ] Deliver the engine-backed renderer and a reproducible finite-resource M1 run (Issue #67).

The three integration PRs were merged into `implementation/step-0-foundation` after their exact-head Rust/GUI CI checks passed. The board synchronization remains outstanding because the tldraw editor did not return a verifiable read/edit result in this session. M1 remains **NOT DEMONSTRATED**.


## M1 founder materials and visible-renderer work — 2026-12-11

The founder/environment audit has been extended with quantitative membrane and PG evidence and an engine-backed renderer contract:

- `docs/research/M1-MEMBRANE-AND-PEPTIDOGLYCAN-MATERIAL-BUDGET-AUDIT.md` derives ~5.02655 µm² capsule surface area, a literature-scaled candidate membrane inventory (~14.4–20.1 million phospholipids; ~18.3–25.6 fg using a provisional E. coli average lipid mass), and a geometry-scaled candidate PG amount (~2.01 million DAP-bearing repeat units). These remain candidate estimates, not approved production T0 quantities. Exact M1 20 °C membrane species/ratios and PG muropeptide/cross-link distribution remain unresolved.
- `docs/research/M1-RENDERER-AUTHORITATIVE-SNAPSHOT-CONTRACT.md` defines the first visible slice: one exact-profile founder rendered inside the finite reference world from a Rust-owned snapshot projection.
- Existing `SimulationState::snapshot()` already captures the pinned configuration, world/organism runtime state, profile/material catalogs, tick and process history. The contained `VersionedState` also retains the in-memory transaction registry. However, this is a Rust clone/restore object, not a wire format: there is no current serde/JSON export, WASM crate or local API service.
- The next renderer engineering task is therefore a narrow Rust-owned, versioned DTO projection from the existing snapshot and transaction registry, followed by a minimal bridge (evaluate WASM first, compare with local API) and a T0 environment/founder view. The TypeScript UI must remain presentation-only.
- The tldraw board remains the authoritative plan, but automated editor calls timed out; no board update is claimed.

M1 remains **NOT DEMONSTRATED**. No production founder initializer, complete finite source manifest, engine-backed renderer, or visible reproducible M1 run has been delivered by this audit.

### Renderer projection JSON verification — 2026-12-11

- [x] Native Rust renderer projection now exposes a versioned JSON representation of its presentation DTO. Nested patch and organism records implement serialization; engine domain/runtime objects remain outside the wire format.
- [x] Serialization tests cover world patch fields, organism footprint/state, committed transaction metadata, and absent optional pressure.
- [x] Exact-head CI passed on `d2d76694c16cb6bbe4a4d6803e88bf2a4f1d1539` (run #48854490668): Rust format/Clippy/workspace tests and GUI typecheck/build.
- [ ] WASM/browser bridge and visible renderer remain unimplemented. The current web client still uses the preview adapter; this DTO is not yet displayed.
- [ ] Production founder initializer remains the immediate M1 blocker. It must construct one profile-bound aggregate from explicit finite T0 membrane, PG, scaffold, information, startup-resource and provenance inputs, and must reject unresolved required quantities rather than inventing them.

**M1 remains NOT DEMONSTRATED.** This verification closes the native DTO serialization slice only; it does not demonstrate a founder in the rendered environment.


## Comprehensive M1 status reconciliation — 2026-12-11 (supersedes earlier checkpoint summaries)

Audit record: [M1 current-state audit](research/M1-CURRENT-STATE-AUDIT-2026-12-11.md). Audited integration head before this documentation update: `498ddc0b9142be17bd96419c8103887193206f78`.

- [x] Mechanical transverse-bending calculation, proportional bounded PG deficit, typed regional damage proposal and synthetic run-pinned atomic damage commit are implemented and tested. This is a synthetic PG path, not production M1 calibration; internal-scaffold damage is not supported by the current regional adapter.
- [x] Regional repair-demand discovery from committed damage transactions exists. It does not execute D6 synthesis, D7 assembly/incorporation or D8 repair coordination.
- [x] Eleven catalytic enzyme capabilities map to twelve PG precursor transformations, with reciprocal profile closure and live organism capability/host checks.
- [x] Typed catalytic kinetic-evidence contract is implemented and CI-verified. It records mechanism, substrate affinity/turnover and assay context; it does not calculate enzyme flux. GlmM activation/phosphorylation and active enzyme abundance remain unresolved. DapB's NADH/NADPH evidence must not be represented as NADPH exclusivity.
- [ ] Canonical M1 profile/catalog covering all twelve required machinery classes and complete execution-ready capabilities.
- [ ] Successful production founder/run initialization with complete genome, finite T0 inputs, machinery instances, ATP/acquired stock, and provenance. The strict local initializer exists but fails closed without these inputs.
- [ ] Resolve the provisional 8,000-MreB-to-scaffold allocation against the evidence boundary that whole-cell abundance is not scaffold-incorporated stock.
- [ ] Complete finite environmental/startup source budget. Current production world has only finite L-aspartate populated; D4 uptake remains disabled. D1–D5 integrated proofs use synthetic fixtures.
- [ ] Executable catalytic flux, full D6 precursor production, D7 assembly/incorporation and D8 finite-resource repair.
- [ ] Production wall/scaffold geometry and mechanical resistance/yield calibration.
- [ ] Expand the Rust renderer DTO to expose actual inventories, geometry, structures and transaction deltas; implement browser bridge and visible authoritative T0 founder.
- [ ] Synchronize this checkpoint with the authoritative tldraw board; the live editor could not be inspected in this audit.

**M1 remains NOT DEMONSTRATED.** Do not call the organism autonomous or near-complete until the reproducible engine-backed founder/environment run and finite-resource biological acceptance are achieved.



## Implementation progress — canonical M1 profile and renderer projection v2 (2026-12-11)

- [x] Add a fail-closed canonical M1 profile catalog factory in `crates/evosim-core/src/m1_profile.rs`. It composes the three approved founder structure architectures, all twelve M1 machinery class requirements, and the existing 11-enzyme/12-transformation FM06 PG precursor pathway.
- [x] Require caller-supplied, exact-profile, approved/derived transport capability definitions for all eleven non-FM06 machinery classes. Reject missing classes, an FM06 transport definition that conflicts with the catalytic pathway, and unresolved/provisional transport evidence.
- [x] Test fail-closed missing-class behavior and full profile assembly with test-only capability fixtures. Test fixtures are not production capability definitions.
- [x] Expand authoritative Rust renderer projection to schema v2: exact patch material inventories and phases; body geometry; structure compositions, architecture, conditions and regional allocations; PG carrier; R1–R10 pools; ATP; acquired/product/cytosolic inventories; machinery realizers and capability instances; genome identity/integrity/profile binding; lifecycle state; transaction summaries.
- [x] Preserve exact material counts and quantity bases using decimal-string quantities; retain unresolved/aggregate-only knowledge states explicitly.
- [ ] Supply production, evidence-backed definitions for the eleven non-FM06 machinery classes. The canonical factory does not invent these.
- [ ] Supply production founder T0 genome, machinery instances, finite ATP/acquired material stocks and complete provenance; successfully initialize and publish the founder into the actual world.
- [ ] Resolve the provisional MreB scaffold allocation without treating whole-cell abundance as scaffold-incorporated stock.
- [ ] Implement the browser/WASM/API bridge for projection v2 and replace PreviewClient in engine-backed mode. No visible authoritative founder exists yet.
- [ ] Close finite environment/startup resources, executable catalytic flux, D6/D7/D8, and production mechanical calibration.
- [ ] Synchronize the updated status with the authoritative tldraw board; its live editor remained unavailable during this work session.

CI: #48874358912 and #48874533769 passed (Rust engine and GUI typecheck/build). The latest audited implementation branch remains PR #119, open/draft. **M1 remains NOT DEMONSTRATED.**


**Profile-factory input correction (2026-12-11):** the factory accepts both transport and catalytic capability definitions for the eleven non-FM06 classes, plus their exact transformations and handoff dependencies. It does not assume those classes are all transporters. Production capability identities/evidence remain caller-supplied and unresolved until curated.



## Existing M1 machinery reuse audit — 2026-12-11

A source-level reuse audit has confirmed that the M1 work is not eleven wholly missing systems. The repository already has production FM06 catalytic capability definitions (11 enzyme activities / 12 exact Glm+mDAP precursor transformations), material chemistry identities for Glm/glucose/oxPPP/DAP and candidate cofactors, typed catalytic kinetic evidence, founder structure/initializer contracts, and tested D1→D2, D4→D5 and D4 glutamine transaction vertical slices. The latter are synthetic fixture regressions, not production-calibrated M1 routes.

The corrected twelve-class map, reuse boundaries and concrete profile-factory defect are recorded in [M1 existing machinery and pathway reuse audit](research/M1-EXISTING-MACHINERY-REUSE-AUDIT-2026-12-11.md).

Immediate tasks:
- [ ] Add exact MReB profile binding to the canonical M1 profile factory and test the resulting catalog through strict founder-profile validation; the current factory omits a binding that the validator requires for its declared MReB-like structure.
- [ ] Create an evidence-backed manifest mapping every required machinery class to existing production definitions, fixture-only examples, material owners, source evidence and missing founder instances.
- [ ] Reuse D1→D2, D4 glutamate→D5 and D4 glutamine integration paths; do not duplicate their transaction/accounting machinery or promote synthetic fixture values.
- [ ] Close production capability/finite-stock gaps for the selected glucose and nutrient sources, then finish PG carrier/assembly, membrane renewal, expression renewal and D8 maintenance.
- [ ] Keep M1 marked NOT DEMONSTRATED until a complete founder is initialized in the finite world and displayed from the authoritative engine snapshot.


## 2026-12-11 — Renderer resource-resolution fidelity

The Rust renderer projection previously emitted an empty material list for every `Mixed`, `Bounded`, and `Adaptive` resource pool. That hid identified material inside mixed pools (including pools used by the existing D1/D2 and D4/D5 integration paths), even though the engine retains those identities.

Commit `ec8a6dd4bb90610097bbe38bad1d03b1191dd75b` advances the renderer projection contract to schema v3 and preserves:

- identified material entries inside mixed pools;
- exact unresolved remainders and exact total quantities when their quantity bases are compatible;
- bounded constituent quantity intervals and their joint non-point status;
- adaptive aggregate total, resolution level, available unresolved-remainder information and composition evidence reference;
- source evidence references for mixed and bounded composition records.

A regression test in commit `b5d5872e75118d023fd8af3f1caed2b1cb1e09a7` exercises a mixed pool containing a known molar glucose entry plus an unresolved mass remainder. It asserts that the identified glucose remains visible, the unresolved remainder remains separately dimensioned, and no invalid mol/kg total is manufactured. A follow-up test-field correction is in `e605a448a4934c7a39e83ad4b11221304c681207`.

This is a projection-fidelity improvement only. It does not implement the browser/WASM bridge, initialize a founder, or make the renderer live. CI for the final code commit is the verification gate.


The first CI attempt for this renderer change caught a test-only field-name error (the interval endpoint exposes `value`, not `quantity_value`). The assertion was corrected in commit `744bc27f1a32122202754e5fb013b8240e1fdf1a`; the corrected commit is awaiting Rust/GUI CI. The earlier failing run is not counted as verification.


**Verification complete:** latest branch head `9ee2e4d39314ea3a486330a2a76a374a0feea43c` passed both Rust engine and GUI typecheck/build in CI run [#48879628686](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48879628686). The run includes the renderer v3 code and the mixed-pool regression. This confirms code/test success, not a browser bridge or M1 demonstration.


## 2026-12-11 — Browser connected to authoritative Rust environment

Implemented the first browser-to-engine bridge. The React frontend no longer uses the counter-only `PreviewClient`; it loads a WebAssembly build of `evosim-core`, initializes the existing 721-patch M1 reference environment through the existing catalog/configuration/world builders, and renders schema-v3 output from `project_snapshot`. Reset and tick controls now call the Rust bridge. The map shows patch coordinates and relative configured L-aspartate stock; the inspector truthfully reports zero organisms because no founder has been initialized or published.

A Node runtime smoke test instantiates the actual WASM binary and verifies all 721 patch records, exact aspartate material entries, the configured 663-background/58-hotspot allocation split, zero fabricated founders, and Rust clock advancement from tick 0 to 1. The smoke test is part of `npm run build`; generated WASM is built locally/CI and not committed.

CI run [#48883822962](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48883822962) passed native Rust formatting/Clippy/tests, wasm32 release compilation, WASM runtime smoke test, TypeScript typecheck and Vite production build. Detailed implementation boundary and remaining limitations: [M1 browser/Rust WASM bridge audit](research/M1-BROWSER-RUST-WASM-BRIDGE-2026-12-11.md).

**Acceptance boundary:** the Rust engine and browser data path are connected and runtime-tested, but the page has not yet been visually inspected in a real browser in this session. No founder exists in the browser projection. Biological/environmental processes are not executed by the clock bridge. M1 remains NOT DEMONSTRATED until a strict T0 founder is initialized, published into this finite world, and visibly rendered from the same authoritative snapshot.


### Follow-up — real browser visual verification

The first browser bridge entry above stated that the page had not yet been visually inspected. That limitation is now closed for the environment-only milestone. Added Playwright Chromium smoke coverage in CI. It loads the production Vite build, waits for all 721 SVG patches, confirms the UI reports 721 patches and zero founders, clicks Step and confirms the visible Rust tick advances 0→1, and checks for uncaught browser errors. The test captures a screenshot artifact.

CI run [#48884443986](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48884443986) passed the complete pipeline, including the browser test. Screenshot artifact: [m1-reference-world.png](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48884443986/artifacts/16574180622). The screenshot has been inspected: the 721-patch field and three brighter configured stock clusters are visible, and the inspector correctly reports zero founder cells.

This closes the visible finite-environment gate. It does **not** close M1: the founder has not been initialized, published into the world, or rendered.


## 2026-12-11 — Founder T0 readiness re-audit after browser milestone

Corrected the older founder/environment audit: a strict T0 constructor already exists in `m1_founder_initializer.rs`; the blocker is no longer “missing initializer”. The constructor still cannot be given a production-ready bundle. It requires exact profile/material catalogs, all twelve machinery classes, positive ATP, positive finite acquired stock, intact genome with positive R10 carrier material, Living condition, exact realizer/capability instances and complete provenance. The canonical profile factory composes FM06 but requires caller-supplied execution-ready definitions for the other eleven classes; the available all-class helper is test-only and explicitly not biological evidence.

The accepted finite structural baseline is already wired into the constructor (membrane family counts, PG repeat units, 8,000 MreB model allocation and 150,000-equivalent PG carrier). Do not reopen those accepted working values unless new evidence requires it. The unselected startup ATP amount, acquired-stock identity/quantity and R10 genome-carrier identity remain genuine blockers. The integrated founder assessor also remains read-only and leaves source-provenance/profile-compatibility and profile-requiredness/bootstrap-feasibility unresolved. The current browser UI reports zero organisms and does not yet draw organism footprints/body geometry.

Detailed current blocker map and ordered implementation plan: [M1 founder T0 readiness audit](research/M1-FOUNDER-T0-READINESS-AUDIT-2026-12-11.md). This is the next workstream after the environment-only browser milestone.


## 2026-12-12 — M1 project-intent and code reconciliation audit

See [M1 project-intent cross-artifact audit](research/M1-PROJECT-INTENT-CROSS-ARTIFACT-AUDIT-2026-12-12.md). This audit reconciles the governing M1 decisions with the current implementation and corrects the prior D1 PTS recommendation.

**Scientific scope reaffirmed:** M1 is the approved synthetic monoderm, lactic-acid-bacterium-like heterotroph (AUD-117/AUD-119), not an E. coli K-12 reconstruction. D1 remains selective passive/facilitated whole-glucose transfer down an inward free-glucose activity gradient, no conversion and zero direct ATP effect (BCC57). D2 remains the separate aggregate homolactic transformation. BCC59's coarse-grained biology and M1/M2/M3 milestone boundaries remain governing.

**Source conflict found:** `m1_founder_baseline.rs` still seeds 8,000 E. coli-reference MreB molecules into the MReB-like cortical assembly, while BCC206 explicitly leaves scaffold incorporation unresolved. The T0 readiness audit's characterization of 8,000 as accepted is superseded. The membrane's 75/20/5 PE/PG/cardiolipin ratio also needs applicability review against the approved lactic-acid-bacterium-like profile. No source values were changed in this audit.

**Implementation status reaffirmed:** the strict founder T0 constructor exists; it lacks a complete production input bundle. The Rust/WASM browser displays the real 721-patch environment, but no founder is published/rendered and the browser Step advances the engine clock rather than executing biology. M1 remains **NOT DEMONSTRATED**.

**Checklist effect:** no task is marked complete, reopened or scientifically reapproved by this audit. The next work is to resolve the MReB inventory conflict, review membrane composition applicability, preserve and close the approved D1 passive route, then continue production founder closure. Do not create a PTS implementation.

**Board synchronization:** the authoritative tldraw board was located but the editor did not connect for read-back. No board edits were made. This roadmap addendum and repository audit are not declared board-synchronized; the live board must be read before the cross-artifact synchronization gate can close.


## 2026-12-12 — Provisional Founder starting configuration

The user approved an evidence-based estimate-and-test approach. The first provisional T0 candidate is recorded in [M1 Provisional Founder Starting Configuration v0.1](research/M1-PROVISIONAL-FOUNDER-STARTING-CONFIGURATION-2026-12-12.md), with sources, assumptions, confidence and sensitivity values. This is a completed documentation/configuration-selection step only; it does not mean the values are wired into the production initializer or that M1 is demonstrated.

**Newly assigned provisional values:** freshwater glucose field (10 nM nominal); ATP reserve (3.5 mM nominal and derived finite amount); membrane lipid count/headgroup split; PG whole-wall comparator thickness, cross-link index and mass estimate; MReB scaffold contour-equivalent estimate from native E. coli polymer imaging; finite UndP/UndPP carrier hypothesis; and wet PG mechanical comparator properties. The unsupported heterologous 50% MReB polymerization fraction is excluded.

**Next implementation tasks, in dependency order:**
- [ ] Bind the selected values and provenance to existing profile-owned M1 T0 inputs; add the coarse-grained other-lipid family identity without inventing acyl-chain species.
- [ ] Derive and validate the exact PG regional partition from the existing body-geometry regions; preserve exact parent/region conservation.
- [ ] Close the approved passive D1 realizer at the selected freshwater glucose level. Do not substitute PTS, proton symport or ATP-driven uptake.
- [ ] Complete the finite D6 precursor/cofactor budget and compatible source path; reuse existing material and reaction machinery.
- [ ] Supply the missing production capability definitions/instances, genome/R10 carrier and finite acquired stock.
- [ ] Complete D3 product disposition and D7 PG assembly/turnover.
- [ ] Calibrate and execute the existing transverse-bending damage model, then demonstrate finite D6/D7/D8 PG repair.
- [ ] Initialize and publish one Founder into the existing 721-patch world; execute biology and render the actual Founder, structures, material state, damage and repair from authoritative Rust state.

The browser/WASM environment bridge is already implemented and automated-browser-tested; the current page truthfully displays the 721-patch world and zero organisms. The remaining renderer work is Founder publication and visible organism/structure projection, not building the environment bridge again.

M1 remains **NOT DEMONSTRATED**. The provisional values are hypotheses to test, not evidence of viability.

## 2026-12-12 — Material parameter range binding increment

The existing MaterialQuantityParameterRange now binds an exact material ID and catalog version, and validates the actual MaterialInventoryEntry supplied from its existing owner against identity, version, quantity basis and configured interval. This reuses the existing inventory and range types; it adds no parallel owner or inventory system.

The four core inventory-binding regression tests passed in CI run #48982374096 at commit f128bb96499d2a7be1388f29d4ecf3d54dc79467 (Rust and GUI jobs). One additional zero-version regression test and a documentation comment were committed afterward; they are not yet verified on the current head.

**Still open:** instantiate the M1 provisional ranges for the actual membrane/PG/MReB/carrier entries; pass and validate them in the strict Founder T0 initializer; compare required parameter IDs against a profile-owned declaration set; retain the realized parameter-value link with the run/Founder state; and add the coupled constraints that existing structure/ownership validators do not already cover. The required flag on an individual range is still declaration metadata and does not detect an omitted required range by itself.

## 2026-12-12 — Materialize the provisional finite glucose field

The canonical M1 environment configuration now includes both the approved finite L-aspartate source field and the provisional 10 nM D-glucose field. The glucose helper verifies exact catalog ID/version and ChEBI:4167 identity, converts the concentration using the configured 1.0 nL aqueous patch volume, and materializes one finite aqueous inventory in each of the 721 patches. The resulting world stock is 1.0e-17 mol per patch and 7.21e-15 mol total. The field is not replenished and does not enable D1 uptake.

Tests were added for exact chemical identity, finite per-patch amounts, total stock and canonical configuration integration. This advances the environment T0 configuration; it does not initialize a Founder or demonstrate glucose uptake.

## 2026-12-12 — Bind provisional structural values and ranges to Founder initialization

The M1 catalog now includes the coarse-grained other-membrane-lipid-family token needed to avoid inventing a PE/cardiolipin split. A typed T0 builder assembles the nominal membrane inventory (11,256,000 PG-family and 5,544,000 other-family equivalents), the 32.8 fg PG mass candidate, an exact one-region PG partition, and the 150,000-equivalent finite carrier pool. A paired range builder creates profile-scoped evidence records for those exact material identities/versions.

The strict M1 Founder initializer now requires one matching required range for every actual structural material and the total carrier pool. It validates profile scope, exact material identity/version, quantity basis and interval membership, and retains the ranges on the initialization result. Tests cover the structural values, parameter ranges, exact catalog versions, missing range coverage and profile mismatch.

**Still blocking a publishable Founder:** MReB scaffold composition/organization remains unresolved in the approved profile reference. The 716-equivalent cross-study estimate is exploratory only and is not wired into the Founder. The D1 passive uptake realizer, eleven non-FM06 execution-ready capability definitions/instances, exact genome/R10 stock, D6 production precursor route/cofactors, D3 product disposition, and complete damage/repair operation also remain open. The new builders produce valid candidate inputs, not a complete Founder or M1 demonstration.

### Verification note — CI run 48984474419

The first CI run for this integration was on pre-fix head `88ce2fc265e3f80049cbb87bca7bd0a604d28a6d`. Rust formatting completed, but clippy/tests stopped at a moved `glucose_id` in the canonical configuration test. The GUI build independently found that the browser bridge still called the environment builder with the old argument list; the browser smoke test then could not start because the WASM build failed. Both compile issues were corrected in later commits. The latest head at this note is `81e400d754001285e65baf3d0a9c12a604f03435`, for which no workflow run is currently associated. Therefore current code is **not yet verified**; rerun full Rust and GUI CI on the latest head before treating this integration as complete.

## 2026-12-12 — Render both finite environmental source fields

The renderer now projects and displays the actual glucose inventories already present in the Rust world. Each patch shows uniform D-glucose stock as a blue outer marker and relative L-aspartate stock as a teal inner marker. The inspector reports the authoritative per-patch and total glucose amounts. The browser regression checks 721 patch groups, both map layers, 1.000e-17 mol per patch and 7.210e-15 mol total.

Exact-head CI run #48984934240 passed Rust fmt, Clippy, 645 workspace tests, WASM build/smoke test, GUI production build and browser smoke test. The browser still correctly reports zero Founder organisms. This is environment visibility, not Founder rendering or M1 acceptance.

## 2026-12-12 — D1 passive-facilitated uptake rate-law primitive

D1 previously checked eligibility (exact substrate identity/version, inward activity gradient, external/internal free-substrate snapshots, membrane area, capability expression and functional realizer), but its acquisition proposal still required an independently supplied molar amount. The response-law ID was only a label.

A profile-scoped passive-facilitated rate law now calculates the amount from measured external/internal free concentrations, evidence-backed Km and Vmax-per-dry-mass, dry mass, relative expression and an explicit TimeSeconds operation duration. It uses a reversible occupancy-difference model, retains the law/evidence/duration on the snapshot-pinned proposal, and caps transfer at the actual finite external stock. It does not debit ATP. Zero internal glucose activity is now valid at Founder startup.

The provisional comparator uses Weisser et al. (1995) Glf kinetics (Km 4.1 mM; Vmax 75 nmol/min/mg dry mass at 15 C). At 10 nM, 200 fg dry mass, relative expression 1.0 and a one-second operation, the model predicts about 6.10e-25 mol/s (0.37 molecules/s). This is a very low flux: about 20 days to import enough glucose to generate the nominal ATP reserve at 2 ATP/glucose, assuming constant external concentration and no other constraints. This is a model estimate, not a viability result. The Bifidobacterium passive-facilitator comparator has even lower affinity (Kt 14.8 ± 3.4 mM), reinforcing that the selected freshwater glucose concentration may be too low for known passive facilitators.

**Still open:** the simulation clock currently advances integer ticks without physical duration. The rate-law primitive accepts explicit seconds, but the scheduler does not yet supply a duration per operation. M1 transporter expression normalization and a production D1 capability instance are also unresolved. Do not increase glucose concentration or substitute an active transporter without evidence and approval.


### Verification — exact head f3273ded63a622f9c3fdf17fe4f31d27f8133b7a

CI run #48985908512 passed:
- cargo fmt
- cargo clippy --workspace --all-targets -- -D warnings
- cargo test --workspace: 651 tests passed, zero failed
- WASM compilation/smoke
- GUI production build
- Playwright browser smoke: 721 authoritative patch groups, tick 0→1, glucose/aspartate layers and exact glucose quantities visible; Founder count zero.

This verifies the implementation primitives and browser projection, not D1 production operation or M1 viability.

## 2026-12-12 — Bind provisional ATP reserve to Founder T0

The provisional 3.5 mM ATP concentration at the 200 fg nominal dry-mass point corresponds to 2.10 × 10⁻¹⁸ mol using the documented 0.600 fL intracellular aqueous volume. The M1 baseline now builds the authoritative `AtpReserve` and its profile-scoped `ConfigurationParameter` from the same typed value. The strict Founder initializer requires the parameter to be required and profile-matched, validates that its value exactly matches the organism's one ATP reserve, and retains the parameter with the initialized result. This is evidence/provenance binding, not a bootstrap-feasibility or self-maintenance pass.

**Unified configuration:** `M1FounderStructuralEnergyT0Bundle` now assembles the exact-version membrane/PG/carrier inputs, their matching material parameter ranges, and the ATP reserve/parameter pair into one profile-scoped T0 package. MReB remains caller-supplied and unresolved by default, so the bundle cannot silently pass the strict initializer without a defensible MReB composition.

**Verification:** CI run #48987136203 passed at code commit `6f81607a341a1dde6e3ea6f511a071262a779141`: Rust formatting, Clippy with warnings denied, all workspace tests, GUI typecheck/build and browser smoke. This includes the ATP binding and combined structural-energy bundle tests. The PR branch subsequently advanced with additional capability-layer changes; those later changes are not covered by this exact-head CI run.

**Next:** determine whether the existing MReB evidence is sufficient to select a bounded provisional scaffold composition for T0 without pretending it establishes load-bearing resistance. Keep the resistance calculation blocked until material/geometry evidence supports it.

## 2026-12-12 — Canonical M1 D6 precursor/NADPH route composition

The canonical M1 profile factory now composes the existing 12 PG-precursor transformations (four Glm plus eight mDAP) with the existing four-step oxidative PPP NADPH regeneration route. The combined profile requires 16 transformations, 15 catalytic capability definitions (11 FM06 PG enzymes and four FM10 oxidative-PPP enzymes), and 18 explicit material handoffs. Cross-pathway handoffs bind ZWF→Asd NADPH, GND→DapB NADPH, and GlmS L-glutamate→DapC L-glutamate. The profile factory supplies these curated FM06/FM10 definitions; ten other machinery capability definitions remain caller-supplied. Total required capabilities remain 25.

The oxidative-PPP steps now have exact capability IDs and the correct FM10 machinery class. The pathway builders append to existing profile transformations/dependencies rather than replacing caller-supplied content.

**Boundary:** this closes pathway identity and capability definitions only. It does not establish executable D6 flux, finite source quantities, enzyme abundance, reaction extents or viability. Still missing finite sources include F6P, glutamine, acetyl-CoA, UTP, L-aspartate, pyruvate, succinyl-CoA and NADP+, plus Mg2+, PLP and Zn2+ cofactors. GlmU's UTP input has no connected synthesis/salvage route or assigned finite starting quantity. PG assembly beyond UDP-GlcNAc and meso-DAP (UDP-MurNAc-pentapeptide, lipid II, carrier cycling, translocation, polymerization and cross-linking) remains open.

**ATP accounting correction:** the previously noted possible double debit is resolved by the existing runtime contract and regression test: ATP material stoichiometry plus its matching per-extent ATP specification debit the authoritative ATP reserve once and credit ADP once. This is software accounting verification only.


### Verification — D6 profile integration code head 4063fc421bf1d9851c977dfec2a5fe581d1db495

CI run #48986921512 passed:
- cargo fmt
- cargo clippy --workspace --all-targets -- -D warnings
- cargo test --workspace: 655 tests passed, zero failed
- GUI production build and Playwright browser smoke test
- Browser: 721 authoritative SVG patches rendered, tick advanced 0→1, Founder count remained zero.

This verifies the D1 kinetic primitive, D6 profile composition, structural parameter binding and renderer projection contracts. It does not establish an initialized Founder, production D6 flux, or M1 viability.


## 2026-12-12 — Canonical D1 capability included in M1 profile

The canonical M1 profile factory now supplies the approved FM02 passive-glucose capability definition itself, pinned to the same response-law ID/version used by the executable D1 rate-law primitive. It accepts exact glucose material version 1 and explicitly excludes PTS, proton symport and ATP-driven uptake. Caller-supplied FM02 definitions are rejected to prevent duplicate or conflicting D1 mechanisms.

The canonical profile now supplies FM02 D1 plus the 15 curated FM06/FM10 catalytic capabilities. Nine other machinery capability definitions remain caller-supplied; total required capability definitions remain 25.

**Still open:** the physical membrane-protein material and quantity that realizes D1, its actual capability instance/expression, and scheduler-supplied physical duration. A capability definition is not a functioning transporter.


### Verification — exact head a614d6953f1d9410865a99796dea30e1549e7952

CI run #48987430529 passed:
- cargo fmt
- cargo clippy --workspace --all-targets -- -D warnings
- cargo test --workspace: 658 tests passed, zero failed
- GUI production build and Playwright browser smoke

Browser smoke confirms 721 authoritative SVG patches, tick 0→1, glucose/aspartate layers and exact glucose quantities; Founder count remains zero. This verifies the canonical D1 capability/profile binding, D6/oxPPP pathway composition and structural parameter contracts, not a production Founder or M1 viability.


## 2026-12-12 — Provisional MReB scaffold T0 value integrated

The evidence review identified that native E. coli MReB filaments are antiparallel double-stranded. The earlier 716 count was a single-strand contour-equivalent and understated the structural monomer count. The first-run T0 candidate is now 1,432 MReB monomer-equivalents (7.3 polymers × 500 nm ÷ 5.1 nm × two strands), with a 938–1,974 sensitivity interval propagated from the 328–690 nm mutant-length bracket.

The provisional structural-energy bundle now builds the exact material identity/version entry and matching profile-scoped range. The strict initializer validates this entry like the membrane, PG and carrier quantities. The separate 17,000-molecule total-cellular comparator is not seeded; no soluble MReB pool is initialized, avoiding duplicate ownership. The E. coli K-12 protein identity is used only as a single-protein mechanism comparator for synthetic M1, not as a whole-organism template.

**Still unresolved:** higher-order bundle multiplicity, filament segment locations/lengths/pitch, membrane attachment, section modulus, load share and mechanical resistance. The scaffold count does not by itself establish those properties. This supersedes the earlier 716-equivalent exploratory-only and unresolved-T0 statements.


### Verification — exact head adfe1e514b91c5172f1cf14f190480d28b7badb0

CI run #48988593197 passed:
- cargo fmt
- cargo clippy --workspace --all-targets -- -D warnings
- cargo test --workspace: 660 tests passed, zero failed
- GUI production build and Playwright browser smoke

The structural-energy bundle now supplies and validates the MReB 1,432-equivalent T0 point and 938–1,974 range. Browser smoke confirms 721 authoritative SVG patches and tick advancement; Founder count remains zero. This is software verification, not an initialized Founder or M1 viability demonstration.
