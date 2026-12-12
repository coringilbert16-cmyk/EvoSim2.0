# EvoSim2.0 — Decision Status Register

**Purpose:** Distinguish approved scientific requirements from temporary implementation choices and questions that remain open. A convenient software representation must not silently become a permanent biological restriction.

**Authority:** The approved developmental board remains the scientific source of truth. This register reconciles repository plans to decisions explicitly recorded in the board and subsequent user approvals. Where detail is unavailable or wording conflicts, mark the item provisional or undecided rather than guessing.

## Status meanings

- **ESTABLISHED** — An approved scientific or architectural decision. Implementation must preserve it unless the user explicitly approves a change.
- **PROVISIONAL** — A current reference-profile choice, abstraction, or implementation strategy. It is useful now but must remain revisable and must not become a universal biological rule.
- **UNDECIDED** — No complete decision has been made. Plans may identify the question and constraints, but implementation must not invent the missing mechanism, equation, value, or default.

**Approval/workflow labels are not scientific statuses.** On the board, `APPROVED` identifies an approval action or approved scope; it does not mean every value, equation, parameter or sub-question in that card is established. `CLOSED` records closure of a design/work item, not universal scientific completeness. `OPEN` and `PENDING` identify unresolved sub-questions or implementation work; classify the underlying scientific item as PROVISIONAL or UNDECIDED as appropriate. Where a card contains both approved framework content and open details, preserve both scopes explicitly.

A required capability is not necessarily a designed algorithm. A mechanism not yet implemented is not necessarily ruled out scientifically.

## 1. Established decisions

| Area | Established decision | Boundary |
|---|---|---|
| Biological architecture | Five integrated foundations: Materials, Reactions, Structures, Energy and Information. | They are not five isolated mini-simulators. |
| Transformation architecture | Seven functional transformation categories share one Transformation Engine; the Universal Transformation Specification defines the common transformation contract and the kinetic framework is approved. | Categories are classifications, not seven separate engines. Individual transformation definitions still require definition-by-definition completion and calibration. |
| Resource classification and material composition | Ten canonical internal functional resource types R1–R10 remain distinct from environmental compounds/materials. Material identity, composition and inventory allocation are separate. Chemically defined materials retain only the chemical detail needed by the selected profile; heterogeneous materials identify constituent materials by mass fraction and may be explicitly partially characterized. | A named environmental substance is not automatically a new R-type. Composition does not establish biological usability: access depends on organism acquisition capabilities and valid transformations, not a universal material-level usable fraction. Nested heterogeneous compositions are approved and preserve their hierarchy; circular composition references are rejected. Five initial material-distribution recipe families are ESTABLISHED: uniform, spatial gradient, localized deposit, explicit patch-by-patch allocation, and seeded stochastic. A material distribution may combine multiple recipe families through **additive layering**: each selected recipe contributes to the combined distribution, and contributions accumulate rather than replacing or taking precedence over preceding layers. Recipe contributions combine additively and the resulting per-patch allocations determine the world total; no predetermined total is required and no automatic normalization or scaling is performed. The calculated aggregate is preserved through generation and subsequent allocation. An optional user-defined world-total limit is a separate, undecided feature. Recipe quantity authoring is fully customizable; no single quantity-entry mode is imposed, and users may author the desired spatial allocation. Initial suggested biome layouts are limited to small water-based environments (lakebed, puddle, tide pool and deep-sea hydrothermal vent); these are editable starting presets, not ecological constraints. Terrestrial biomes (including forests, deserts and tundra) are out of scope for this initial preset set. Exact contribution formulas, family-specific parameters, exact algorithms, stochastic distributions, preset-specific values, profile-specific composition values and per-field provenance remain UNDECIDED. |
| Environmental configuration semantics | Salinity derives from dissolved material composition with a profile-declared metric and basis; the initial reference profile's metric remains undecided pending reference-chemistry finalization. Water availability is physical water quantity only, with accessibility handled by organism capabilities. Optional environmental energy-source records support static initial availability and temporal profiles, with external supply distinguished from environmental consumption/depletion. Initial conditions support uniform defaults, reusable spatial assignment definitions and explicit patch-level overrides. Environmental operating-range validation is limited to universal physical validity. | These choices do not supply numerical values, detailed derivation equations, source categories/fields, or biological capability mechanics. |
| Energy currency | ATP is the single abstract intracellular spendable energy currency. | Joule-valued energy and chemical energy in substrates are not duplicate ATP-like reserves. |
| Patch phase-volume ownership | Phase volumes are dynamic patch-owned physical occupancy state, initialized by environment configuration. Post-t0 occupancy changes require explicit, physically supported aggregate volume effects in the same AUD-089 atomic commit as associated material/structure changes. Represented phase volume may never exceed fixed geometric patch capacity. | Phase volume is not a second material inventory. Density metadata alone never authorizes conversion. Unknown required effects block quantitative spatial-capacity evaluation. The semantic effect is mapped to AUD-089; executable transaction/commit integration remains unimplemented. See the [effect mapping](research/BALANCED-CLOSURE-CYCLE-02-PHASE-VOLUME-EFFECT-MAPPING.md). |
| Evolutionary neutrality | Transformation definitions can change through evolution; mathematical validity does not imply benefit. | No preferred substrate, product, pathway, equation, complexity level or evolutionary outcome may be hard-coded. |
| World topology | Finite explicit three-dimensional patch set built from uniform-depth pointy-top axial-hex patches; patch identity includes (q,r,k); six lateral neighbors within each layer and explicitly present vertical neighbors. | No implicit patch/layer creation or wraparound. Different columns may have different explicit stack counts; gaps/overhangs and layer footprints remain open. |
| Uniform patch depth | Every patch shares one invariant world-configured depth h; local vertical extent is represented by explicit stacked-patch count per (q,r) column. Initial single-cell MVS uses one patch depth. | h and d are uncalibrated; no permanent one-layer ceiling; no genome-controlled stack count or organism-driven layer creation established. |\n| Organism headings | Twelve distinct headings, separated by 30 degrees. | They are not aliases for six lateral patch-neighbor directions. |
| Spatial representation | Continuous Cartesian 3D world position, heading and explicit 3D patch footprint are separate state elements; patch identity is (q,r,k), and horizontal patch-center mapping uses the approved centre-spacing parameter d. Vertical footprint mapping remains open. | Do not infer body shape or footprint from position/heading. Position is not assumed to be the footprint centroid. Legacy square-grid 4×2 footprint projections are superseded pending a hex-compatible footprint contract. |
| Environmental redistribution | One configurable, material/energy-specific redistribution system; established horizontal material movement is limited to edge-adjacent axial-hex patches within a layer and obeys material properties, local driving gradients/availability, conditions, barriers and capacity/rate constraints. Vertical patch adjacency is established geometrically, but cross-layer material/energy/water transfer is not authorized until its specific law and accounting contract are approved. Transfers conserve material. | High-level drivers and accounting constraints are established; exact per-material laws, equations, coefficients and calibration remain undecided. |
| Accounting principles | Material identity and quantity must be conserved/accounted; no hidden pooling, replenishment, external input or unrecorded boundary exchange. | Detailed ledger and transfer algorithms remain future work. |
| State ownership | Organisms and World/Environment own their respective state; engines coordinate/evaluate operations rather than becoming duplicate state owners. | Exact implementation boundaries may evolve while preserving single ownership. |
| Evaluation and commit | Evaluation is read-only; state changes occur through validated commits, with failed/deferred work having no partial effect. | Detailed scheduler/conflict-resolution algorithms are not all specified. |
| Software authority | Rust core owns simulation behavior; GUI and analysis are non-authoritative clients/observers; CI verifies the version-controlled implementation. | Visualization must not change outcomes or become a second simulation implementation. |
| Boundary classes | Closed, open and reservoir boundary concepts are distinct. | Exact flux/source/sink mechanics remain to be specified. |
| Reference MVS | Initial reference profile: one genome-configured heterotrophic prokaryotic organism in a finite freshwater environment. The historical “40×40” notation is retained but does not yet establish 1,600 patches, a rectangular layout or a radius. | A starting test profile, not a universal biological or engine limit; explicit finite axial-hex patch-set and size migration remain open. |
| MVS structure | Reference MVS specifies a selective membrane and an external support layer. | This profile choice does not prohibit multilayer structures in the general model. |

## 2. Provisional decisions and abstractions

| Area | Current provisional approach | Required protection |
|---|---|---|
| Membrane/boundary software representation | Use one organizational membrane boundary in the initial software abstraction. | This is not a universal physical-layer rule. The reference MVS physical profile is one selective membrane plus a distinct external support layer; the general Structures foundation permits ordered multilayer envelopes and specialized regions/interfaces. |
| Reference-profile numerical anchors | Use explicitly labelled reference geometry/comparator-derived ranges where approved for calibration (for example, the provisional 3L geometry and evidence-derived membrane/support anchors). | These are profile-scoped reference/calibration values, not universal biological constants. Preserve uncertainty, evidence and status for each value; do not turn provisional estimates into fixed defaults. |

## 3. Undecided scientific and algorithmic questions

### Environmental transport and material movement

**Already established at the guiding-principle level:** one configurable redistribution system applies material/energy-specific rules; material transfer depends on configurable transport properties and local concentration/availability differences; material mobility/constraints differ; conditions and barriers may affect/prevent transfer; transfer accounts for driving conditions, capacity/rate and resulting state; transfers conserve each material and are restricted to edge-adjacent hex patches. Energy availability is source-dependent and not governed by one universal redistribution rule.

**Still undecided / to be specified per mechanism:** which exact transport law or rule family applies to each material/source; how the driving gradient is calculated; direction and amount per update; time integration; parameter values and calibration; numerical stability/tolerances; fluid-flow or other higher-resolution mechanisms where justified.
- How are finite patch volumes, phases, dissolved/undissolved states and constituent balances coupled?
- What are the numerical algorithms, stability constraints, tolerances and calibration values?
- What are the detailed membrane permeability/transport mechanisms and their relationship to environmental transport?

**Known constraints:** environmental redistribution may only connect explicitly approved adjacent patches, must preserve identity and quantity, and must account for material-specific transport properties, local driving conditions, barriers, and capacity/rate. Existing lateral transport is within a layer; cross-layer transfer remains open and requires a separately approved vertical rule. The high-level model is approved; exact per-material transport laws and numerical equations are not yet selected.

### Transaction mathematics and interactions

**Already established:** the Universal Transformation Specification is approved as the common definition contract (inputs, outputs, validity/conservation, capability requirements, conditions, kinetics/capacity, energy consequences and state changes); all seven categories use one shared execution mechanism. The Step 7.11.2 kinetic specification is approved as a framework: choose a suitable rate-law family per transformation, with limiting factors, capacities, conditions, time/units, justified stochasticity, calibration rationale and validation.

**Still undecided / to be audited per transformation:** the approved Reactions foundation establishes seven functional transformation categories and a shared definition contract; the initial-profile register separately establishes D1–D10 as ten named transformation definitions, each mapped to a canonical versioned mvs.* ID. Individual rule inventory and rule-specific equations, stoichiometry, coefficients, numerical methods, calibrated rates/capacities and operating ranges must be audited from the actual named definitions without inventing identifiers or a fixed count. For each definition, verify whether its exact executable equation/rule, stoichiometry, coefficients, numerical method, calibrated rate/capacity and operating ranges are actually approved. The ten initial-profile definitions are already identified; complete the definition-level relationship audit without inferring a universal fixed count. Also specify precise scheduling/arbitration and conflict-resolution behavior for simultaneous requests competing for materials, machinery, space or ATP.
- How are inputs selected, acquired, reserved and consumed?
- How do outputs, coproducts, intermediates, residuals and losses behave?
- How do transactions interact when they compete for shared materials, machinery, space or ATP?
- What are the exact ordering, concurrency, conflict-resolution and retry rules?
- What determines rates, durations, capacities, catalysts, condition dependence and energy coupling?
- How are definitions represented so evolution can change inputs/outputs and equations without breaking generic execution?

**Known constraint:** one shared engine and mutable definitions are established architectural requirements. Detailed equations and interaction algorithms are not thereby established.

### Organism movement and physical interaction

- Movement distance, speed/rate, duration, energetic cost and capability rules.
- Path interpolation, swept-volume collision and collision tolerance.
- Mapping between continuous Cartesian position and explicit patch footprint.
- Barrier, obstruction, boundary-crossing and contact semantics.
- Whether/how headings are enabled or constrained by organism capabilities.

**Known constraint:** twelve distinct headings and explicit footprint representation are established. These do not determine movement mechanics.

### Membranes, structures and information

- Detailed physical membrane layer count, composition, regions, permeability and transport mechanisms beyond the reference profile.
- Whether later organisms use more complex or multiple compartments.
- Internal encoding of heritable information, including whether a later level models sequence/component structure.
- Mutation operators, copying fidelity, rearrangement, expression/interpretation and causal mapping from information to capabilities/transactions.
- Relationship between information carrier material and internal information payload beyond the approved carrier/accounting contract.

### Configuration and calibration

- Complete initial-world parameter schema, approved units/ranges, physical consistency rules and provenance for every field.
- For the five established initial material-distribution recipe families, specify family-specific parameters, target/selection semantics, allocation equations or explicit quantities, stochastic distribution semantics, seed scope, validation and per-patch provenance. These are configuration-time generation rules, not runtime transport laws.
- Numerical calibration values not explicitly approved.
- Exact environmental energy-source record schema, source identities, quantities, spatial/temporal scope, gradients and profile-specific availability; optional general records are permitted but no fixed category set is established.
- Exact salinity calculation from dissolved composition and any required chemical-speciation inputs; the representation choice is established, not its numerical algorithm or value.
- Organism-specific mechanisms by which capabilities determine access to physical water quantities.
- Initial placement record ownership ESTABLISHED: immutable run configuration owns initial placement inputs (world location, initial position, heading and explicit footprint); organism initialization consumes the record to create initial biological/spatial state; live organism state belongs to the organism and Environment maintains occupancy/collision indexing.

### Additional explicit implementation-only status notes

- **Empty parameter-set rejection:** the current Rust configuration constructor rejects an empty parameter set. This is a **PROVISIONAL implementation constraint**, not an established scientific rule or an approved requirement that every future profile contain a parameter. See [configuration implementation record](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md). Do not generalize it beyond the current constructor.
- **Salinity and water availability:** ESTABLISHED as specified in the 2026-12-02 approval record below. Salinity is derived from dissolved material composition; water availability is represented by physical water quantity only, with accessibility handled through organism capabilities. No independent salinity or environmental accessibility field is authorized by these decisions. Numeric salinity values, exact composition-to-salinity derivation, and organism capability mechanics remain open.

## 4. Distinctions every plan must preserve

1. **Adjacency is not a transport algorithm.** “Only adjacent patches” is established; “diffusion with a particular coefficient” is not.
2. **A transformation category is not an equation.** Seven categories and one shared engine are established; definition-specific mathematics and transaction-interaction algorithms require their own approved contracts; the ten initial-profile D1–D10 definitions are registered separately from the seven categories.
3. **A software boundary is not a physical-layer limit.** One organizational membrane boundary is provisional; multilayer structures remain possible.
4. **The initial MVS information abstraction is profile-scoped.** Functional/opaque heritable information is established for the initial MVS; higher-resolution representation in future profiles is undecided and requires separate approval.
5. **A reference profile is not a universal organism.** MVS choices must not become hard-coded engine limits.
6. **A checklist item is not scientific approval.** Tests prove code follows a rule; they cannot approve the rule itself.
7. **Unresolved is not zero, false, absent or default.** Unknown scientific values remain explicitly unresolved.

## 5. Stable decision IDs and board crosswalk

| Decision ID | Subject | Status | Board location |
|---|---|---|---|
| `EVO-ARCH-001` | Five integrated foundations | ESTABLISHED | 01 — Project Charter & Core Principles · `shape:unified-genome-configured-system-architecture`; 13 — MVS · `shape:mvs-step6-1-unified-state-domains-ownership` || `EVO-TRANS-001` | Seven categories / one shared Transformation Engine | ESTABLISHED | 03 — Reactions Foundation · `shape:universal-transformation-specification-draft` |
| `EVO-MAT-001` | Ten internal resource types R1–R10 | ESTABLISHED | 02 — Shared Material System · `shape:materials-resource-families`; 14.1–14.3 · `shape:mvs-step7-2-canonical-units-quantities` |
| `EVO-ENER-001` | ATP as single intracellular spendable energy currency | ESTABLISHED | 00 — Overview & Integrated Model · `shape:evosim-energy`; 14.1–14.3 · `shape:mvs-step7-2-canonical-units-quantities` |
| `EVO-EVOL-001` | Evolutionary neutrality and mutable transformation definitions | ESTABLISHED | 03 — Reactions Foundation · `shape:reactions-principle-1`; 00 — Overview & Integrated Model · `shape:evosim-genome` |
| `EVO-WORLD-001` | Finite explicit hex patch topology, axial coordinates, physical geometry relationships, six edge-neighbors, no wraparound | ESTABLISHED | 05 — Environment · `shape:environment-hex-12-heading-approved-amendment`; `shape:hex-coordinate-contract-01-proposal`; `shape:hex-physical-scale-contract-02-proposal`; `shape:hex-world-extent-contract-03-proposal`; 13 — MVS · `shape:mvs-initial-world-physical-configuration` (legacy square-grid assumptions visibly superseded); `shape:mvs-step6-2-world-environmental-patch-schema` (axial coordinates and d/h geometry reconciled); 14.11B · `shape:mvs-step-7-11-2a-physical-volume-quantity-baseline`, `shape:mvs-step-7-11-3a-aqueous-volume-policy`; 14.1–14.3 · `shape:recovered-step7-3-3` |
| `EVO-MOVE-001` | Twelve distinct organism headings at 30° | ESTABLISHED | 00 — Overview & Integrated Model · `shape:evosim-world`; 05 — Environment · `shape:environment-hex-12-heading-approved-amendment` |
| `EVO-SPAT-001` | Independent Cartesian position, heading and explicit footprint; approved axial-to-physical patch-center mapping | ESTABLISHED | 05 — Environment · `shape:environment-hex-12-heading-approved-amendment`; `shape:hex-organism-position-contract-04-proposal` (approved and corrected; AUD-010 closed); `shape:environment-step3-organism-interaction`; 00 — Overview & Integrated Model · `shape:evosim-world`; 13 — MVS · `shape:mvs-scope-success-criteria`, `shape:mvs-step6-3-organism-state-schema`; 14.1–14.3 · `shape:recovered-step7-3-4` |
| `EVO-ENV-001` | Adjacent-only redistribution and high-level transport accounting/drivers | ESTABLISHED constraints; exact laws/rates UNDECIDED | 00 — Overview & Integrated Model · `shape:evosim-world`; 05 — Environment · `shape:environment-step2-redistribution`; `shape:environment-hex-12-heading-approved-amendment`; 14.1–14.3 · `shape:mvs-step7-2-canonical-units-quantities` |
| `EVO-STRUCT-001` | Reference membrane/support profile; extensible multilayer Structures | Reference profile ESTABLISHED; one-boundary software abstraction PROVISIONAL | 04 — Structures & Information · `shape:structures-foundation-approved`; 00 — Overview & Integrated Model · `shape:uAkBo7pN_5T3Aq359jGqq`; 14.11B · `shape:mvs-step-7-11-3n-minimum-viable-assembly-quantities` |
| `EVO-INFO-001` | Finite heritable information associated with R10 carrier | Heritable role ESTABLISHED; functional/opaque abstraction ESTABLISHED for initial MVS; broader molecular detail outside MVS UNDECIDED | 04 — Structures & Information · `shape:information-foundation-approved`; 13 — MVS · `shape:mvs-step6-3-organism-state-schema`; 14.11B · `shape:mvs-step-7-11-3g-initial-organism-configuration`; 14.4–14.5 · `shape:mvs-tx-heritable-copy-inherit-offspring-v1` |
| `EVO-BIO-002` | Physically constrained biological parameter ranges; viability and environmental competitiveness emerge from modeled interactions | ESTABLISHED at principle level; numerical ranges, distributions and profile-specific coupled constraints remain UNDECIDED | Repository approval 2026-12-12; detailed contract: [Biological Parameter Ranges and Viability](BIOLOGICAL-PARAMETER-RANGES-AND-VIABILITY.md); 00 — Overview & Integrated Model · `shape:evo-bio-002-parameter-ranges` |
| `EVO-CONFIG-001` | Reproducible versioned initial-world configuration and provenance | Requirement ESTABLISHED; Step 7.8 general contract RECONSTRUCTED/RE-HOMED; complete field schema IN PROGRESS; initial placement record ownership ESTABLISHED (run configuration owns immutable initial placement inputs; organism initialization materializes live state; Environment owns occupancy indexing) | 14 — Canonical Data Contracts Index · `shape:canonical-contracts-step-index`; 14.6–14.8 — Persistence, Validation & Configuration · `shape:step-7-8-configuration-and-parameters`; 14.11B — Initial World & Numerical Calibration · `shape:step-7-8-recovery-record` · `shape:mvs-step-7-11-2a-physical-volume-quantity-baseline`, `shape:mvs-step-7-11-3a-aqueous-volume-policy`, `shape:mvs-step-7-11-3h-initial-world-organism-integration`, `shape:mvs-step-7-11-3j-consolidated-initial-mvs-configuration`; 00 — Overview & Integrated Model · `shape:evosim-world`; 00 — Governance & Traceability · `shape:traceability-known-conflicts` (contains historical placement-ownership wording predating the 2026-12-02 approval; board read-back pending); 13 — MVS · `shape:mvs-step6-6-reproducibility-configuration-schema` (contains historical placement-owner wording predating the 2026-12-02 approval; board read-back pending); 14.1–14.3 · `shape:mvs-step7-2-canonical-units-quantities`, `shape:recovered-step7-3-2`, `shape:recovered-step7-3-3`; 14.6–14.8 · `shape:mvs-step7-7-1-validation-model-rules`; repository contract: [Step 7.8 — Configuration & Parameters](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md), reconstructed from surviving approved sources (original wording not recovered); environmental model/generation contract: [Step 0.1 — Environmental Model and Generation Specification](STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md) |
| `EVO-SW-001` | Rust simulation authority; GUI/analysis as non-authoritative clients; CI verification | ESTABLISHED | 12 — Software Architecture · `shape:architecture-organism-capabilities-transformation-boundary`; 14.1–14.3 · `shape:mvs-step7-1-canonical-identifiers-reference-rules`; repository CI workflow |

The full change protocol and artifact responsibilities are in [TRACEABILITY-AND-SYNCHRONIZATION.md](TRACEABILITY-AND-SYNCHRONIZATION.md). IDs are stable; never reuse an ID for a different decision. When a decision is replaced, mark the old ID SUPERSEDED and link its successor.

## 6. Required plan-maintenance rule

Every new model or implementation decision must record its status, rationale, source/approval reference, affected contracts and tests. A provisional item may become established only after explicit user approval. An undecided item may be implemented only after its governing scientific rule is approved. If a plan contains stronger wording than this register, reconcile it rather than silently choosing the more restrictive interpretation.

## 7. Immediate next design work

1. Complete Step 0.1's approved initial-world configuration schema without inventing missing fields or values.
2. Initial organism-placement ownership is ESTABLISHED (2026-12-02); complete the still-open board-card read-back recorded as AUD-042. Do not reopen the ownership decision absent a new governing approval.
3. Before Step 0.3 implementation, complete the material/source-by-material transport specification matrix: select and approve each law family, equation, coefficient, time dependence and calibration while preserving the established adjacency, driver, barrier and conservation constraints.
4. Before biological transformation implementation, inventory actual individual transformation definitions from the authoritative specification; audit each definition's equations/stoichiometry/rate-law selections/calibration and reconcile simultaneous-request arbitration/resource-conflict rules. The generic Universal Transformation Specification and kinetic framework are already established.
5. Preserve the one-boundary membrane software abstraction as provisional. Keep the initial MVS functional/opaque information abstraction established; treat higher-resolution future-profile representation as undecided.


## 8. Explicit approvals recorded 2026-12-01 — material composition, distribution recipes and energy-source separation

The following architectural decisions were explicitly approved by the user after review of the initial-world schema gaps:

- **Material identity, composition and allocation are separate concepts.** A material definition (for example, clay) identifies a modeled material; its composition describes constituent materials; inventories record quantities allocated to particular patches or organism-owned structures. Chemically defined materials retain chemical identity with optional elemental stoichiometry; heterogeneous materials identify versioned constituents by mass fraction and may be explicitly partially characterized. Nested heterogeneous composition preserves hierarchy. A material's composition does not itself declare biological usability.
- **Biological accessibility is capability/ transformation-dependent.** A constituent is available to an organism only through the organism's actual acquisition and transformation capabilities and valid mutable transformation definitions. Do not add a universal usable fraction or material-level usability flag.
- **Environmental distribution supports composable recipe families.** Five initial families are established: uniform, spatial gradient, localized deposit, explicit patch-by-patch allocation, and seeded stochastic. Multiple families may be combined within one material distribution. The generated explicit per-patch allocation is the inspectable configured result and is reproducible. Additive layering is established: recipe-family contributions accumulate in the combined distribution rather than replacing or taking precedence over earlier contributions. The world total is calculated afterward as the sum of resulting patch quantities; it is not a predetermined input or target. No automatic normalization or scaling is performed. The calculated aggregate is preserved through generation and subsequent allocation. Any optional user-defined world-total limit is a separate, undecided feature. Recipe quantity authoring is fully customizable; users are not restricted to a single quantity-entry mode and may author the desired spatial allocation. Initial suggested biome layouts are limited to small water-based environments: lakebed, puddle, tide pool and deep-sea hydrothermal vent. These are editable starting presets, not ecological constraints; terrestrial biome presets (including forests, deserts and tundra) are out of scope for this initial set. Preset-specific values and recipe configurations are not approved by this decision. Exact contribution formulas, family-specific parameters, blending details, generation algorithms and stochastic semantics remain undecided.
- **The GUI participates in environment customization.** It is a non-authoritative authoring/inspection client for selecting/configuring distribution recipes and reviewing resulting allocations. It must not implement independent simulation or silently normalize scientific values.
- **Environmental energy sources remain distinct from material substrate inventories and intracellular ATP.** ATP remains the single intracellular spendable currency. The initial closed MVS profile must not gain an invented external energy source or implicit input. A general energy-source record is included only where a selected profile explicitly models such a source; the initial-MVS source set is empty unless an approved active process requires otherwise.

**Still UNDECIDED:** profile-specific composition values and required fields; distribution recipe-family contribution formulas, blending details, family parameters, target/selection semantics, allocation algorithms and randomization semantics; whether any optional user-defined world-total limit is needed and its semantics; exact environmental energy-source types/fields for profiles that use them; quantitative availability/accessibility rules. The general composition representation, five recipe families and additive accumulation rule are established; no specific recipe arithmetic or scientific values are implied.


### Approval — initial organism placement ownership (2026-12-02)

Initial placement record ownership is ESTABLISHED. The immutable run configuration owns the initial placement record, including the world location, initial position, heading and explicit footprint. Organism initialization consumes that record to construct the organism's initial biological and spatial state. Thereafter, the organism owns its live biological/spatial state, while Environment maintains its corresponding occupancy/collision index. Configuration does not become a second owner of live state. This decision settles ownership only; it does not set placement values, initialization algorithms, biomass, structural proportions or numerical calibration.

**Board synchronization note:** The register's crosswalk still identifies the Governance & Traceability and MVS cards that carried the earlier undecided wording. Their current text was not independently read back in this specification pass. The 2026-12-02 repository approval is recorded, but these board cards must be updated/read back before this placement decision is described as fully synchronized across artifacts.


## 2026-12-02 approval reconciliation — salinity, water availability, energy sources and operating ranges

The user approved four configuration policies:

- **Salinity (A) — ESTABLISHED:** derive salinity from dissolved material composition; do not add a competing independent salinity field. Exact calculation, basis/speciation details, required inputs and numeric value remain open.
- **Water availability (A) — ESTABLISHED:** represent physical water quantity only. Organism capabilities govern accessibility; do not add a separate environmental accessibility measure. Capability semantics and implementation remain open.
- **Environmental energy sources (A) — ESTABLISHED:** permit general optional source records by profile. Such records matter only when a valid biological transformation uses the source. No fixed universal source-category list, universal source presence, source identity, quantity, gradient or external input is implied. Detailed schema remains open.
- **Operating ranges (A) — ESTABLISHED:** enforce universal physical validity only. Do not add profile-specific preferred/biological operating ranges or additional ecological cross-field constraints under this decision. Independently established dimensional, finite-value, positivity and conservation invariants continue to apply where relevant.

These approvals settle representation and validation policy, not numerical calibration, detailed derivation algorithms, organism capability mechanics or source-specific behavior. The initial-MVS reference chemistry and closed-boundary decisions remain separately governed by their existing approvals.


## 2026-12-02 approval reconciliation — salinity metric, source timing and spatial condition scope

The user approved the following refinements, all **ESTABLISHED**:

- **Salinity metric (C):** salinity remains derived from dissolved material composition, and each environment profile must declare the salinity metric and its basis. Do not impose one universal metric or basis. The derivation must avoid double-counting chemical species; exact profile metrics, equations and inputs remain to be specified.
- **Energy-source records (C):** support both static initial availability and optional temporal availability/input profiles. Temporal profiles are explicitly optional. This does not imply any source is present, authorize a fixed universal source-category list, or settle source identities, values, schedules, external-boundary rules or runtime transformation behavior.
- **Spatial initial conditions (C):** support both uniform initial condition values and patch-specific initial values. This establishes configuration capability only; it does not select gradient/deposit algorithms, interpolation, randomization, or any particular profile's values.

These refinements do not change the previously approved universal-physical-validity-only policy, water-quantity-only semantics, or the distinction between initial configuration and evolving runtime state.


## 2026-12-02 approval refinement — reference salinity, source accounting and spatial assignment

The user approved these refinements:

- **Initial reference-profile salinity metric — UNDECIDED (D):** do not select a metric or basis for the initial reference profile until its reference chemistry is finalized. The previously established general rule remains: salinity is derived from dissolved material composition, and each environment profile declares its own metric and basis. No universal metric/basis is imposed; species accounting must avoid double-counting. This refinement does not reverse the general representation policy; it explicitly leaves the reference profile's concrete choice open.
- **Environmental energy-source profiles — ESTABLISHED (C):** support static initial availability and optional temporal profiles, and represent external supply/input separately from environmental consumption/depletion. These are distinct accounting/process concepts and must not be collapsed into one undifferentiated time-varying availability curve. Temporal profiles remain opt-in. This does not establish any source identities, categories, values, schedule, consumption mechanism, boundary behavior, or runtime coupling.
- **Initial-condition spatial assignment — ESTABLISHED (C):** support uniform defaults, reusable spatial assignment definitions, and explicit patch-level values/overrides. The schema must preserve the distinction between a reusable assignment definition and the resulting patch values, with field/patch provenance. No gradient formula, interpolation, localized-deposit shape, stochastic assignment, precedence beyond explicit patch overrides of the uniform default, or profile values are approved.

These decisions refine configuration representation only. They do not complete the initial-world schema or authorize runtime environmental energy dynamics.


## 2026-12-02 approval — reference chemistry representation

The user approved all three reference-chemistry representation decisions:

- **Authoritative dissolved composition (C) — ESTABLISHED:** represent the dissolved chemical composition as an explicit inventory of identified chemical species with explicitly specified quantities. Bulk analytical measurements/totals may also be recorded as separate measurements where available; they are not additional species inventory and must not be double-counted with the species representation.
- **Missing-constituent semantics (C) — ESTABLISHED:** distinguish explicitly absent constituents, explicitly zero quantities, and unresolved/not-yet-characterized constituents. Omission must not silently mean zero or absence.
- **Speciation/equilibrium handling (C) — ESTABLISHED:** retain the specified initial composition as the configuration input and support a separate speciation-validation result. This does not require an equilibrium solver as a prerequisite or imply that one is implemented. Any future speciation calculation must remain separately identifiable from the specified input composition.

These approvals establish representation and validation boundaries only. They do not select chemical species, concentrations, analytical methods, equilibrium constants, solver algorithms, numerical tolerances or the initial reference-profile salinity metric. The salinity metric remains UNDECIDED until the reference chemistry is finalized.

## 2026-12-02 approval — reference freshwater chemistry scope and uncertainty

The user approved all four reference-chemistry scope decisions:

- **Hybrid specification (C) — ESTABLISHED:** retain an explicit inventory with quantities for selected dissolved chemical species, and allow separately recorded bulk analytical measurements where useful. Bulk measurements are observations/summary properties, not additional species inventory; they must not be double-counted.
- **Trace constituents (C) — ESTABLISHED:** the initial reference profile specifies major constituents. Trace constituents remain unresolved unless a later scientific requirement calls for them. Unresolved does not mean absent or zero; preserve the previously established explicit constituent-state semantics.
- **Reference target (B) — ESTABLISHED:** construct a representative natural freshwater reference environment grounded in published measurements. It is not tied to one specific real-world water body. Record source provenance and reported limitations/uncertainty for selected values.
- **Uncertainty representation (B) — ESTABLISHED:** store nominal values and optional uncertainty metadata, such as reported ranges or measurement uncertainty. Uncertainty metadata does not itself authorize random sampling or runtime stochastic variation.

These decisions establish the profile's scientific sourcing and representation approach, not the constituent list, nominal values, concentrations, analytical methods, measurement sources, or salinity metric/basis. Those remain to be selected and documented. The existing rule that salinity is derived from dissolved composition remains; the initial profile's concrete metric and basis remain undecided until its chemistry is finalized.

## 2026-12-02 approval — reference freshwater data selection

The user approved all four reference-data decisions:

- **Population (A) — ESTABLISHED:** anchor the representative freshwater profile in inland surface waters, specifically lakes and rivers. Do not silently broaden the reference population to groundwater, springs or wetlands.
- **Nominal-value method (B) — ESTABLISHED:** derive representative nominal values by aggregating measurements from multiple comparable published datasets. The aggregation method and comparability criteria remain to be specified; no particular statistical method is approved yet.
- **Temporal scope (A) — ESTABLISHED:** define one static initial reference condition. Seasonal and other time-varying chemistry may be considered later, but is not part of this initial profile decision.
- **Conflicting evidence (B) — ESTABLISHED:** retain conflicting published measurements and document the basis for selecting nominal values. Do not conceal disagreement or automatically exclude a constituent solely because sources disagree.

These decisions define the target population, evidence strategy and initial temporal scope. They do not select publications, datasets, locations, constituents, concentrations, aggregation statistics, acceptance thresholds, or salinity metric/basis. Source quality, comparability, sampling conditions and conflict handling still require explicit methodology. The initial reference-profile salinity metric/basis remains undecided pending finalization of chemistry.

## 2026-12-02 approval — reference freshwater dataset comparability

The user approved all four dataset-methodology decisions:

- **Geographic coverage (C) — ESTABLISHED:** include datasets from multiple geographic regions and retain climate/geographic context so regional differences can be evaluated. Do not assume geographic context is irrelevant.
- **Sampling conditions (B) — ESTABLISHED:** require documented sampling conditions and exclude measurements that cannot be interpreted reliably. The exact minimum metadata and reliability criteria remain undecided.- **Nominal-value calculation (C) — ESTABLISHED:** choose the statistical method separately for each constituent based on its distribution and available evidence. No particular statistic or decision rule is selected yet.
- **Outlier handling (B) — ESTABLISHED:** retain observations unless there is a documented measurement or data-quality reason for exclusion. An unusual natural value is not, by itself, grounds for exclusion.

These decisions refine the evidence-selection and aggregation methodology. They do not establish specific datasets, statistical estimators, sampling metadata requirements, reliability thresholds, outlier tests or exclusion criteria. Retain source observations, provenance, sampling context and any documented exclusions so nominal values remain traceable. The initial reference-profile salinity metric/basis remains undecided pending finalization of chemistry.


## 2026-12-02 approval reconciliation — reference chemistry constituent scope

The user approved the following **ESTABLISHED** reference-chemistry scope:

- **Constituent groups:** the initial reference profile is to cover major dissolved ions, dissolved inorganic carbon, and dissolved nutrients. The exact constituent/species list and nominal concentrations are not selected here.
- **Dissolved inorganic carbon:** represent dissolved CO2, bicarbonate and carbonate as separately identified species, with a separately derived aggregate total. The aggregate is derived from the species inventory and must not be counted as an additional independent constituent.
- **Dissolved oxygen:** support oxygen as an optional profile constituent, not a universal requirement. Omission, explicit absence, zero quantity and unresolved status remain distinct.
- **Nutrients:** represent individual dissolved nutrient species where characterized; optional aggregate analytical nutrient measurements may also be recorded separately. Aggregate measurements are observations, not additional species inventory.

These choices establish constituent coverage and representation only. They do not select exact nutrient species, analytical methods, concentrations, equilibrium/speciation algorithms, constants, tolerances, or the initial reference-profile salinity metric/basis. Preserve provenance and unresolved/absent/zero distinctions, and prevent double counting between species inventories and analytical aggregates.

## 2026-12-02 approval reconciliation — reference-data admissibility

The user approved the following **ESTABLISHED** evidence/admissibility requirements for reference freshwater chemistry:

- Prefer directly measured constituent values. Derived values are admissible when their methods, inputs and uncertainty are documented.
- Preserve lake-versus-river population context. Combine observations only when constituent-specific comparability is justified.
- Retain sampling dates and seasonal context and account for them in comparability assessment. The initial profile remains a static condition; this does not require seasonal runtime simulation.
- Accept peer-reviewed publications, government monitoring datasets and other documented scientific datasets when they satisfy the evidence requirements.

These decisions establish evidence handling, not a specific dataset, source list, statistical estimator, season, comparability threshold or exclusion threshold. Preserve provenance and rationale for derived values and any pooling of observations.


## 2026-12-02 — reference freshwater dataset research

Candidate-source reconnaissance is recorded in [REFERENCE-FRESHWATER-DATASET-RESEARCH.md](REFERENCE-FRESHWATER-DATASET-RESEARCH.md). This is an evidence-gathering register, not an approval of source datasets, sample values, species mapping, estimators or thresholds. No nominal concentrations are selected.


## 2026-12-02 — freshwater chemistry research update

The documentation-level parameter/metadata mapping and the GEMStat v3 version correction are recorded in [REFERENCE-FRESHWATER-DATASET-RESEARCH.md](REFERENCE-FRESHWATER-DATASET-RESEARCH.md). This is not raw sample extraction or statistical analysis; no values or source datasets have been approved.


## 2026-12-02 approval — lake-like reference scenario and typicality target

The user approved the following **ESTABLISHED** reference-profile decisions:

- **Initial reference class — ESTABLISHED:** the initial freshwater reference scenario is lake-like.
- **Reservoir evidence — ESTABLISHED:** reservoir observations contribute to the lake-like reference evidence base as a distinct, traceable stratum. Preserve reservoir origin/type and relevant context; do not relabel reservoirs as natural lakes. The exact weighting and constituent-specific comparability rules remain open.
- **Meaning of typical — ESTABLISHED:** the initial condition is a deliberately selected, scientifically plausible baseline. It is not required to equal a literal global mean, pooled median, or statistically average real-world lake.

These decisions select the reference scenario concept and target of typicality. They do not select a lake subtype, trophic state, climate/geographic class, depth/stratification state, reservoir inclusion weight, constituent value, estimator, or numerical chemistry. Those remain open pending source-level coverage and evidence analysis. The baseline remains static under the prior established decision.


## 2026-12-02 clarification — lake-like evidence population

The lake-like reference-scenario approval narrows how the earlier inland-surface-water evidence decision is applied:

- The **profile being constructed is lake-like**; lake observations are the primary evidence population.
- **Reservoir observations contribute** to the lake-like evidence base as a distinct, traceable stratum. Preserve reservoir origin/type and relevant context; exact weighting and constituent-specific comparability rules remain open.
- River datasets remain useful comparative evidence. They must retain river identity and must not be silently relabelled or pooled into the lake-like profile. Constituent-specific pooling is permitted only where documented comparability justifies it.

This clarification preserves the earlier requirements for multiple sources, geographic/contextual coverage, direct-measurement preference, seasonal metadata and explicit comparability/conflict handling. It does not select datasets, lake subtype, reservoir weights, constituents, estimators or concentrations.


## 2026-12-02 approval — environment-first reference definition

The user approved the following **ESTABLISHED** environment-character decisions:

- **Ecological character — High:** the initial lake-like reference environment is a deliberately selected, scientifically plausible high-productivity freshwater case. This does not automatically establish a named trophic class, lake subtype, bloom state, hypoxia, organism community, climate, season or numerical nutrient/resource values.
- **Physical structure — Mixed:** the environment definition includes the water column, sediment and shoreline/nearshore variation as relevant domains. This does not decide whether the water column is vertically layered or aggregated within each patch.
- **Research scope — Essential:** research and model representation are limited to variables and processes necessary for the simulation's environmental state, active organism capabilities, survival/resource use/interactions, required derivations and accounting. Nonessential ecological detail is excluded.

The environment-first conceptual model and its unresolved structural gates are recorded in [Environment-First Blueprint](ENVIRONMENT-FIRST-BLUEPRINT.md). These approvals do not authorize numerical resource values or close the open structural decisions listed in that blueprint.


## 2026-12-02 approval — historical water-column depth model (depth representation superseded by EVO-WORLD-002)

The user approved the following environment representation and high-level behavior for the lake-like reference on 2026-12-02. The 2026-12-04 EVO-WORLD-002 decision supersedes the 2D/continuous per-patch depth representation below while retaining the high-level connected-water equalization target pending reconciliation:

- **Historical representation — superseded by EVO-WORLD-002.** The 2D aggregated water column is no longer the governing spatial representation; the world now uses explicit uniform-depth patches stacked vertically.
- **Historical representation — superseded by EVO-WORLD-002.** The continuous nonuniform per-patch bathymetric-depth field is replaced by different counts of uniform-depth patches stacked in each vertical column. Local vertical extent is derived from stack count; no patch has its own depth value.
- **Connected-water equalization.** Connected water-bearing patches exchange water across adjacent hex edges and tend toward equalization of **water-surface elevation**, not equal per-patch volume. Depths and volumes can differ with bed elevation.
- **Conservation.** Internal water transfers conserve total water in a closed world. Explicit boundary fluxes, if configured under an applicable profile, remain separately accounted. Disconnected components and explicit barriers do not exchange water.

This historical approval retains the high-level connected-water equalization target, but its continuous-depth representation is superseded by EVO-WORLD-002. The discrete-column reconciliation, bed/base datum, water-surface derivation, partial top-patch fill, vertical/lateral flow, rates/capacity, timestep, wetting/drying, numerical stability and implementation milestone remain OPEN. No runtime equalization or automatic water movement is authorized by this historical decision alone.


## 9. Explicit approvals recorded 2026-12-02 — environmental material catalogue Levels 1–11

The user explicitly approved the eleven-level environmental material and composition framework. The full approved content and definitions are recorded in [Environment-First Blueprint §10](ENVIRONMENT-FIRST-BLUEPRINT.md#10-approved-environmental-material-catalogue-and-composition-architecture--levels-111-2026-12-02) and translated into the [Step 0.1 Environmental Model and Generation Specification §11](STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md#11-approved-environmental-material-catalogue-and-recipe-generation-framework--levels-111).

Approval scope:
- Levels 1–3: base environmental material families, basic composites and higher-level environmental formations.
- Level 4: patch coexistence model distinguishing water column, dissolved constituents, suspended particles, bed substrate and shoreline/nearshore substrate without double-counting.
- Level 5: patch material accounting by identity, composition, quantity, physical state, location and organism-relative usability.
- Level 6: eight reusable environmental recipe templates.
- Level 7: patch-level, regional and procedural spatial assignment methods, using the five established distribution recipe families.
- Level 8: six reusable representative patch profiles.
- Level 9: spatial transition principles, including heterogeneous neighboring patches, justified sharp boundaries, adjacent material-specific transfers and conservation.
- Level 10: conceptual initial-environment generation order.
- Level 11: core biological inputs, environmental structure/context and conditional material categories.

These are **ESTABLISHED conceptual decisions** for the initial lake-like environmental model. They do not approve numerical composition, fixed proportions, mandatory presence of all recipe materials, detailed chemical pathways, transport equations/rates or implementation completion. Level 12's eight recipe assessments have since been completed and conceptually approved. The next activity is numerical composition research and calibration, beginning with Recipe 1 (typical lake water). No numerical baseline or recipe proportions are approved. The tldraw board was not updated as part of this repository change; board synchronization is pending access.



## 2026-12-02 approval — Level 12 recipe assessments and evolutionary-origin rule

The user approved the conceptual assessments for Level 12 Recipes 1–5 and the revised Recipe 6 framework. These are composition structures only; no numerical concentrations, fixed proportions, recipe calibration, or runtime process rates are established.

### Approved Level 12 recipe structures

1. **Recipe 1 — Typical lake water:** background freshwater matrix comprising water; major dissolved cations (calcium, magnesium, sodium, potassium); major anions (bicarbonate/carbonate, sulfate, chloride); dissolved silica; dissolved organic material where justified; dissolved nitrogen and phosphorus constituents; other essential constituents; and dissolved gases where relevant. ANC/buffering is a chemical property, not an additional inventory. pH is not interchangeable with ANC. Dissolved and total nutrient measurements are distinct. This is a scientifically plausible background matrix, not a universal lake composition or a numerical baseline.
2. **Recipe 2 — Nutrient-bearing water:** an additive enrichment layer over the background water matrix. Distinguish dissolved inorganic nitrogen (ammonium/ammonia, nitrate, and nitrite where useful), dissolved organic nitrogen, particulate/bound nitrogen, dissolved inorganic phosphorus (orthophosphate), dissolved organic phosphorus, and particulate/bound phosphorus. Total N/P are aggregate accounting/measurement views, not extra inventories. Nutrient presence does not imply biological availability, a bloom, hypoxia, or contamination.
3. **Recipe 3 — Suspended particulate mixture:** fine inorganic particles; organic detrital particles; biological particulate material; and mixed particulate aggregates/flocs. Aggregation is organization of existing material, not an additional inventory. Turbidity is not a direct mass measure. Settling and resuspension transfer existing material between water-column and bed domains. Biological particles require an eligible source within the simulation's evolutionary tree under the later-approved provenance rule.
4. **Recipe 4 — Mineral lakebed sediment:** silicate mineral material; carbonate mineral material; reactive iron/manganese minerals; and conditional other secondary inorganic minerals. Particle size is an independent physical descriptor, not another material inventory. Porewater is distinct from solid sediment and is not double-counted.
5. **Recipe 5 — Mixed lakebed sediment:** mineral fraction; coarse organic detritus; fine decomposed organic matter; and mixed organomineral aggregates. Organic source provenance (inside/outside lake) and mineral association are descriptors, not additional inventories. This recipe is subject to the evolutionary-origin restriction below: biological organic matter cannot be imported from an assumed external ecosystem.
6. **Recipe 6 — Organic-rich sediment:** the initial independently populated recipe is withdrawn/reframed. It is not a required initial environmental recipe. Organic-rich sediment is an emergent formation that may develop through material generated by organisms in the simulated evolutionary tree. Its composition, provenance, decomposition state and associated mineral fraction remain traceable; no substantial pre-existing biological biomass is assumed.

### Governing evolutionary-origin rule for biological organic matter — APPROVED

All **biological organic matter** in the simulated environment must originate from organisms belonging to the evolutionary tree being simulated.
- The initial environment contains no assumed pre-existing biological biomass, dead organisms, biological detritus, biological waste, or biological organic deposits from an external/pre-existing ecosystem.
- Biological material enters environmental inventories through simulated organisms' growth, metabolism, waste, death, turnover and decomposition, as supported by configured capabilities and modeled processes.
- Biological material and its transformed products retain traceable provenance to their simulated biological source where relevant to accounting.
- Abiotic organic compounds may exist only where scientifically justified and relevant. They are explicitly distinguished from biologically produced material and do not imply an external biological community.
- The environment must not spontaneously generate biological organic matter or replenish it to sustain organisms.
- Biological particulate matter in Recipe 3 and biological organic components of Recipe 5 must obey this rule.
- Recipe 6 is an emergent sediment formation, not an independently seeded initial recipe. Organic-rich deposits can accumulate only through permitted, traceable sources and transformations.
- This rule does not prohibit inorganic mineral material or scientifically justified abiotic organic compounds.

### Recipe 7 — Shoreline substrate — APPROVED

Shoreline substrate represents geological material at the submerged, partially submerged and exposed transition around the lake. Shoreline is a physical location/condition, not a separate biological ecosystem.

Four components:
1. **Consolidated mineral substrate:** exposed rock and bedrock.
2. **Coarse unconsolidated mineral material:** boulders, cobbles, gravel and sand.
3. **Fine unconsolidated mineral material:** silt and clay.
4. **Mixed mineral deposits:** mixtures of the preceding mineral materials.

Particle size, compaction, slope and exposure are descriptors, not additional inventories. Component distribution depends on local geology, wave exposure, fetch, slope, shelter and water-level variation; sheltered settings may accumulate finer material while exposed settings may retain coarser material, but these are tendencies rather than universal rules.

The shoreline may be submerged, partially submerged or exposed according to bed elevation and water-surface elevation. Material may exchange with adjacent lakebed and suspended inventories through erosion, transport and deposition. No separate terrestrial ecosystem or initial vegetation/biological debris is assumed. Biological material remains subject to the approved evolutionary-origin rule. No universal shoreline composition or numerical proportions are established.

### Recipe 8 — Carbonate-rich sediment — APPROVED

Carbonate-rich sediment is an optional geological/environmental formation, not a mandatory feature of every lakebed and not inherently a biological deposit.

Four components:
1. **Calcite-rich material:** calcite and magnesium-bearing calcite, including fine carbonate mud and larger mineral grains.
2. **Other calcium carbonate forms:** aragonite, included conditionally where the environmental chemistry and geological setting justify it.
3. **Calcium-magnesium carbonate material:** dolomite and related forms, conditional rather than assumed in every freshwater setting.
4. **Mixed carbonate sediment:** carbonate minerals combined with silicate, clay and other inorganic sediment, including marl-like mixtures.

Mineral identity and particle size are descriptors of these components, not additional inventories. Carbonate may enter as detrital geological material or form through abiotic precipitation under suitable chemical conditions. Dissolution and precipitation transfer material between solid sediment and dissolved environmental inventories; the same material must not be double-counted as both mineral and dissolved ions. Carbonate minerals may influence water chemistry and buffering through modeled dissolution/precipitation, but alkalinity or dissolved ions are not duplicate sediment inventories.

Geological/detrital and abiotic carbonate are permitted where scientifically justified. Biological carbonate, including shells and skeletal structures, is excluded from the initial environment and may appear only if produced by organisms in the simulated evolutionary tree. No universal carbonate composition, precipitation mechanism/rate or numerical proportion is established.

### Shared accounting and scope constraints

- Material identity, composition, quantity, physical state, location and organism-relative usability remain distinct as applicable.
- Dissolved, suspended, particulate, deposited, bound and porewater states must not be conflated.
- Aggregate measurements/totals do not create additional material inventories.
- Nutrient-bearing particles and organic compounds must not be double-counted as freely dissolved nutrients.
- Presence does not imply biological usability; configured organism capabilities and valid acquisition/transformation pathways govern usability.
- The recipe structures are reusable and configurable. They do not require every recipe or component to be present in every initial world.
- Numerical values, proportions, chemical pathways, sediment dimensions, transport laws/rates and runtime implementation remain open.



## 2026-12-02 — session-wide documentation reconciliation and D/R research status

The 2026-12-02 research approvals concerning the lake-like reference environment, environmental structure, water-depth/equalization behavior and environmental material Levels 1–12 are already recorded in the sections above and in the linked Environment-First Blueprint and Step 0.1 Environmental Model and Generation Specification. This entry does not create duplicate decision IDs or change their scientific status.

**Transformation-category / R1–R10 research status:** The common signed state-change, material/constituent conservation, ATP accounting, feasibility and transaction framework is documented in [Transformation-Category and R1–R10 Relationship and Equation Audit](research/TRANSFORMATION-CATEGORY-R1-R10-RELATIONSHIP-AND-EQUATION-AUDIT.md). It is an accounting/research framework, not a completed canonical definition mapping and not approval of new transformation mechanisms, equations, coefficients or kinetic laws. The category-level relationship map remains distinct from the named-definition matrix; the current initial-profile D1–D10 definitions are mapped in the Transformation Matrix Register.

**Board synchronization status:** The canonical board was located and open requests were issued on 2026-12-02, but the editor did not connect and no board content was read or edited. Repository documentation must not be described as board-synchronized until successful board read-back verifies the current cards. See [AUD-054](STEP-0.1-CROSS-ARTIFACT-AUDIT.md#aud-054--2026-12-02-session-wide-decision-and-documentation-reconciliation).

**Working branch:** `implementation/step-0-foundation` remains the active documentation branch. The default `main` branch is behind and has not been merged or rewritten.


## 2026-12-02 — Reactions foundation canonical extract read-back

The user supplied the canonical Reactions foundation extract (`turn17file0`). Treat it as the current source-verified record of EVO-TRANS-001 at the approved functional level. It confirms the shared universal transformation contract; seven functional categories; Category 1's four transport strategies and ordered multi-layer barrier crossing; Category 2 breakdown/conversion; Category 3 energy transformation; category-level principles for synthesis, assembly, information copying/reproduction and turnover/recycling/repair; the exact R1–R10 functional identities; ATP as separate currency E; the open environmental material vocabulary; material and energy accounting; and heritable, versioned, evolvable organism-specific transformation rules constrained by invariant validity, conservation and transaction rules. It also establishes that validation is not fitness and that no preferred evolutionary outcome is prescribed.

**Scope boundary:** This extract establishes the seven functional categories and category-level examples. The initial-profile D1–D10 register is established separately on Steps 7.10.9 and 7.11B.3O; it does not impose a universal fixed count of individual transformation rules. Category-level examples (including R7→R6, R2→R3, etc.) are possible routes only and must not be assigned invented identifiers or treated as mandatory universal pathways. The actual named individual rules, their source locations, versions, exact input/output mappings, coefficients, ATP effects, dependencies, conditions and kinetic/capacity rules remain to be inventoried from the authoritative specification. See [Transformation-category and R1–R10 Relationship and Equation Audit](research/TRANSFORMATION-CATEGORY-R1-R10-RELATIONSHIP-AND-EQUATION-AUDIT.md) and cross-artifact audit AUD-057.

## 2026-12-02 — consolidated material and transformation architecture record

The complete user-supplied consolidated foundations page has been transcribed into [Shared Material and Transformation Architecture — Consolidated Record](research/SHARED-MATERIAL-AND-TRANSFORMATION-ARCHITECTURE.md). This record consolidates EVO-MAT-001, EVO-STRUCT-001, EVO-INFO-001, the universal transformation specification, and the Step 7.4 request/evaluation/result/commit overview at the level actually supplied.

The record explicitly preserves:
- four material-accounting locations (environmental materials, organism resource pools, assembled structures, environmental outputs); acquisition packets are temporary interfaces, not resource types;
- the ten R1–R10 functional identities and ATP as a separate universal energy currency;
- the distinction between environmental material identity, composition, resource-pool classification, structure incorporation and organism-relative usability;
- one shared Transformation Engine across all seven functional categories;
- the four Category 1 transport strategies and multi-layer barrier-crossing rules;
- the category-level examples and limits for Categories 2–7;
- the universal transformation definition contract and Step 7.4's versioned request, immutable evaluation, typed proposal, ownership, atomic commit, rollback and outcome semantics;
- the Structures and Information foundations, including their approved initial abstractions;
- evolutionary mutability of organism-specific transformation definitions and invariant conservation/validity/transaction rules; and
- the distinction between validation and fitness.

**Identifier correction:** the initial profile has ten registered D1–D10 transformation definitions, each mapped to a canonical mvs.* ID. The seven category numbers identify functional categories only. Do not infer a universal fixed rule count, rule-specific equations or coefficients beyond the actual approved definitions.

This is a documentation consolidation, not a new scientific approval. Rule-specific stoichiometry, coefficients, ATP consequences, kinetics, capacities, operating ranges and numerical calibration remain unresolved unless separately specified and approved. No tldraw edit or direct board read-back is claimed.


## 2026-12-02 — documentation navigation and consistency review

The repository now has a central [Documentation Guide](README.md), linked from the root README. It defines the distinct authority and purpose of the board, Decision Status Register, scientific specifications, roadmap, audit log, research documents, source code and tests. It also provides a categorized index of the current documents.

The repository-wide documentation cleanup and link/heading verification are recorded in [AUD-059](STEP-0.1-CROSS-ARTIFACT-AUDIT.md#aud-059--repository-documentation-structure-and-consistency-cleanup). This maintenance entry does not change scientific decisions or mark implementation work complete.


## 2026-12-03 — transformation hierarchy and material provenance synchronization

The live board was successfully opened and read back on 2026-12-03. The user approved the proposed three-level transformation hierarchy and the matrix-organization recommendations. The following scientific decisions are now established:

- **EVO-TRANS-HIER-001 — ESTABLISHED:** transformations are organized as (1) fundamental transformations, (2) composite transformations, and (3) biological processes. These levels describe organization, not separate engines. All use the one shared Transformation Engine and its universal definition/evaluation/accounting/transaction contract. The seven functional categories remain orthogonal classifications. ProcessDefinitions coordinate work over time and do not become atomic transformations or state owners.
- **EVO-MAT-002 — ESTABLISHED:** biological organic matter must originate from organisms within the modeled evolutionary tree. Pre-existing external biomass, dead organisms, biological waste, biological detritus and biogenic organic deposits are excluded from initial conditions. Abiotic organic compounds may be included only when scientifically justified and relevant, explicitly distinguished from biological material. Biogenic material requires traceable lineage/organism or originating-transformation provenance. Provenance does not confer accessibility or usability.

The board records these decisions on **03 — Reactions Foundation** (shape:evosim-transformation-hierarchy-001; shape:evosim-transformation-hierarchy-contract-001) and **02 — Shared Material System** (shape:evosim-material-provenance-002). The governance status card is updated with both stable IDs.

The live board confirms ten named initial-MVS transformation-definition cards on **14.4–14.5 — Transformations & Processes**, registered as D1–D10 in Steps 7.10.9 and 7.11B.3O and mapped to canonical mvs.* IDs in [Transformation Matrix Register](research/TRANSFORMATION-MATRIX-REGISTER.md). This does **not** establish a universal fixed transformation count. Hierarchy-level classification of those ten definitions and complete definition-by-definition relationship extraction remain in progress.

The category-level R1–R10 audit remains valid as a category-level overview. It must be linked to, not confused with, the named-definition register. No rule-specific equation, coefficient, ATP cost/yield, kinetic law or dependency has been inferred where the board leaves it open.


## 2026-12-03 — new stable decision IDs

| Decision ID | Status | Board page/card | Repository authority | Scope boundary |
|---|---|---|---|---|
| EVO-TRANS-HIER-001 | ESTABLISHED | 03 — Reactions Foundation: shape:evosim-transformation-hierarchy-001; 14.4–14.5: shape:evosim-transformation-hierarchy-contract-001 | [Transformation Matrix Register](research/TRANSFORMATION-MATRIX-REGISTER.md); [Shared Material and Transformation Architecture](research/SHARED-MATERIAL-AND-TRANSFORMATION-ARCHITECTURE.md) | Three organizational levels: fundamental transformations, composite transformations, biological processes. One shared engine; seven functional categories remain orthogonal. Definition-by-definition level classification remains open. |
| EVO-MAT-002 | ESTABLISHED | 02 — Shared Material System: shape:evosim-material-provenance-002 | [Shared Material and Transformation Architecture](research/SHARED-MATERIAL-AND-TRANSFORMATION-ARCHITECTURE.md); [Transformation Matrix Register](research/TRANSFORMATION-MATRIX-REGISTER.md) | Biological organic matter requires provenance from the modeled evolutionary tree; external/pre-existing biological biomass and detritus are excluded. Abiotic organic compounds remain conditionally permitted when scientifically justified and relevant. Biogenic material remains subject to capability-dependent usability. |

The live board contains ten initial-MVS transformation definitions D1–D10 on Steps 7.10.9 and 7.11B.3O, mapped to canonical mvs.* IDs in the Transformation Matrix Register. These are not dependency-type labels and do not establish a universal fixed count.


## 2026-12-03 — correction to D1–D10 interpretation

The earlier 2026-12-03 synchronization note stated that the live board did not establish D1–D10 identifiers. That statement is superseded by direct read-back of the full board. **D1–D10 are explicitly established as the ten initial-profile transformation definitions** in Step 7.10.9 and Step 7.11B.3O, each mapped to a canonical versioned mvs.* definition. They are not dependency-type labels, and the initial-profile count does not limit future profiles or evolved variants. The seven reaction categories remain separate functional classifications. See the corrected [Transformation Matrix Register](research/TRANSFORMATION-MATRIX-REGISTER.md) and category/equation audit §16.


## 2026-12-03 — approved initial-profile hierarchy classification

**User approval recorded:** D1–D7 are classified as fundamental transformation definitions at the current MVS abstraction; D8–D10 are classified as biological ProcessDefinitions coordinating underlying transformation requests. This resolves the classification proposal in AUD-063 and supersedes the pending status recorded immediately before approval.

- D1–D4 are bounded acquisition, reaction or transfer operations.
- D5–D7 remain fundamental transformation-definition families, with concrete source/route or target instances configured independently.
- D2 remains one aggregate fundamental operation unless its internal stages are deliberately exposed and coordinated.
- D8 coordinates maintenance, repair, replacement and turnover modes; D9 coordinates the reproductive/lifecycle sequence; D10 coordinates conditional net structural growth.
- Preserve the D1–D10 source identifiers, canonical mvs.* source identities and version history. This approval does not invent new ProcessDefinition IDs or authorize a schema/code migration. Canonical ProcessDefinition identity and migration mapping remain a separate contract task.
- ProcessDefinitions coordinate requests but do not own material state or replace the shared Transformation Engine. Core Simulation Engine scheduling remains under Step 7.5.

**Repository authority:** [Transformation Matrix Register §10](research/TRANSFORMATION-MATRIX-REGISTER.md#10-approved-initial-profile-hierarchy-classification--user-approval-2026-12-03). **Related decision:** EVO-TRANS-HIER-001. **Audit:** AUD-064 records the approval and synchronization work.



## 2026-12-03 — D8 process decomposition decision approved

**User approval recorded:** D8 remains one biological ProcessDefinition with four configurable modes: baseline maintenance, condition-triggered repair, component replacement, and turnover/dismantling. Each mode invokes the required underlying fundamental transformations through the shared Transformation Engine. The modes are not separate ProcessDefinitions by default. A future split requires evidence of independently meaningful lifecycle, activation or scheduling contracts and a separate approval. No new process IDs or schema migration are authorized by this decision.

**Repository authority:** [Transformation Matrix Register §10.2](research/TRANSFORMATION-MATRIX-REGISTER.md#102-process-decomposition-question--d8-modes). **Related decisions:** EVO-TRANS-HIER-001. **Audit:** AUD-065.


### D5 — essential-constituent processing families (APPROVED 2026-12-03)

**Decision:** D5 is organized into three independently configurable constituent-processing families: nitrogen (N), phosphorus (P) and sulfur (S). Each family may contain multiple source-specific routes only where compatible inherited capabilities and valid transformations support them. N, P and S remain separately conserved constituents. Sulfur routes are required only where sulfur is present in configured biomass or functional machinery.

**Boundaries:** Environmental presence does not imply biological accessibility or usability. No specific source chemical forms, biochemical pathways, product identities, R1–R10 mappings, coefficients, stoichiometry, recovery fractions, ATP effects, rates or operating ranges are approved. D5 processes acquired constituent-bearing material into accounted intermediates/precursors; D6 remains responsible for downstream synthesis of functional materials.

**Status:** Structural decision approved; source-specific routes and chemistry remain open.


### D1–D10 abstract transaction model before material-specific mapping — APPROVED 2026-12-03

**User decision:** define and reconcile all D1–D10 transactions at an abstract level before deciding which specific materials can be used in each transaction. The abstract pass must establish coherent inputs/outputs, inventory ownership and debit/credit boundaries, constituent conservation, unchanged material, structural/information effects, energy-accounting interfaces, typed prerequisites, failure/incomplete outcomes and end-to-end dependencies/order. Material-specific compatibility, source forms, chemistry and quantitative details follow only after the abstract flows agree.

This does not replace or reopen the shared Transformation Engine contract, nor does it authorize invented runtime semantics or chemical pathways. Existing established transaction facts remain valid; unresolved details stay open. Repository authority: [Transformation Matrix Register §10.3](research/TRANSFORMATION-MATRIX-REGISTER.md#103-abstract-transaction-first-design--approved-2026-12-03).

### Candidate nitrogen-source classes — APPROVED FOR LATER ASSESSMENT 2026-12-03

The five environmental nitrogen classes approved for later compatibility assessment are ammonium/ammonia, nitrate, nitrite, dissolved organic nitrogen, and particulate/bound nitrogen. This is not a finding of organismal accessibility, D4 acquisition compatibility or D5 processing compatibility. Assessment is deferred until the abstract transaction model is reconciled. See [Transformation Matrix Register §10.4](research/TRANSFORMATION-MATRIX-REGISTER.md#104-candidate-environmental-nitrogen-classes--approved-for-later-compatibility-assessment).

### D4 acquired-material inventory — APPROVED 2026-12-03

D4 has one authoritative acquired-material inventory. Constituent identities and quantities are metadata/accounting attributes of the acquired material, not duplicate independently spendable physical inventories. D5 debits the authoritative acquired material and explicitly accounts for all outputs, intermediates, coproducts and residuals; non-used constituents remain represented. See [Transformation Matrix Register §10.5.1](research/TRANSFORMATION-MATRIX-REGISTER.md#1051-d4-authoritative-acquired-material-inventory--approved-2026-12-03).


### D2 organism-associated product inventory — APPROVED 2026-12-03

D2 credits its product to an explicit organism-associated product inventory, separate from R1–R10. D3 debits that same inventory on release and credits the environmental destination inventory. Product remains organism-associated between the two transactions; accumulated product is represented in state and may constrain subsequent D2 activity through validated prerequisites. No numerical capacity threshold or D3 energy-coupling rule is established. See [Transformation Matrix Register §10.5.2](research/TRANSFORMATION-MATRIX-REGISTER.md#1052-d2-explicit-organism-associated-product-inventory--approved-2026-12-03).


### D5 complete source-constituent accounting — APPROVED 2026-12-03

Every constituent in a D5-debited acquired source material must remain accounted for. Constituents used by the selected route are credited to appropriate products/intermediates; unused constituents remain represented as retained material or explicitly accounted coproduct/residual inventories. The source material is debited once, and constituent views do not create duplicate stocks. No source chemistry, pathway, output identity, stoichiometry, recovery fraction or ATP effect is implied. See [Transformation Matrix Register §10.5.3](research/TRANSFORMATION-MATRIX-REGISTER.md#1053-d5-complete-source-constituent-accounting--approved-2026-12-03).



### D6 consumed-input and complete-product accounting — APPROVED 2026-12-03

For a successful D6 synthesis transaction, debit only the quantities actually consumed from their authoritative input inventories and credit the complete declared synthesized product. Explicitly account for coproducts and residuals. Leave unconsumed input quantities in their original inventories. An incomplete or unsuccessful synthesis does not create or credit the completed target product. Preserve the shared atomic-commit contract; no partial authoritative debits or product credit. This is an abstract accounting decision only and does not approve target recipes, material identities, stoichiometry, ATP effects, kinetics or partial-progress semantics. See [Transformation Matrix Register §10.5.4](research/TRANSFORMATION-MATRIX-REGISTER.md#1054-d6-consumed-input-and-complete-product-accounting--approved-2026-12-03).



### D7 incomplete assembly and construction accounting — APPROVED 2026-12-03

D7 must evaluate completion feasibility before commit. Successful assembly debits required free-material inputs and credits the completed structure atomically. Failed, rejected or deferred assembly makes no partial authoritative changes; unused materials remain in their original inventories. A partially assembled structure may exist only as an explicitly defined, valid, independently accounted intermediate state—not as an accidental remnant of failed assembly. Later assembly must account for existing intermediates and incorporated material without double-counting. No specific recipes, material identities, structure types, quantities, ATP effects, kinetics or universal partial-structure requirement are established. See [Transformation Matrix Register §10.5.5](research/TRANSFORMATION-MATRIX-REGISTER.md#1055-d7-incomplete-assembly-and-construction-accounting--approved-2026-12-03).



### D8 multi-operation maintenance process accounting — APPROVED 2026-12-03

D8 coordinates multiple underlying fundamental transformation requests. Each operation uses the shared atomic transaction contract, but the complete maintenance episode is not automatically one atomic transaction. Previously committed operations remain valid if a later operation fails; D8 re-evaluates current state before continuing. D8 tracks succeeded, failed, deferred and outstanding operations. Reversal requires a separately valid transformation; no implicit rollback. Applies across all four D8 modes. Operation sequences, retry policies, scheduling and genome-control architecture remain open. See [Transformation Matrix Register §10.5.6](research/TRANSFORMATION-MATRIX-REGISTER.md#1056-d8-multi-operation-maintenance-process-accounting--approved-2026-12-03).



### Genome configuration and regulation of D8–D10 — APPROVED 2026-12-03

The genome encodes biological capabilities, ProcessDefinition configurations, regulatory logic and relevant parameters for D8, D9 and D10. These processes respond to organism state and environmental conditions, then request and coordinate D1–D7 fundamental transformations through the shared mechanism. D8–D10 coordinate biological objectives but do not directly mutate authoritative material state. D1–D7 perform requested fundamental transformations but do not independently determine biological objectives. The Core Simulation Engine retains general scheduling, validation, arbitration and atomic commitment. The genome does not encode universal engine mechanics. This establishes the conceptual hierarchy only; genome schema, gene-to-process mapping, regulatory-network representation and detailed algorithms remain open. See [Transformation Matrix Register §10.5.7](research/TRANSFORMATION-MATRIX-REGISTER.md#1057-genome-configuration-and-regulation-of-d8d10--approved-2026-12-03).



### D9 replication and offspring-establishment accounting — APPROVED 2026-12-03

Each underlying D9 operation uses the shared atomic transaction contract; the entire replication and establishment process is not automatically atomic. Successfully committed operations remain valid and accounted for after later failure; no implicit rollback or silent discard. D9 explicitly tracks applicable copying, material-allocation, assembly and establishment states. An offspring is credited as successfully established only after its declared establishment requirements are met. Incomplete attempts retain accurate accounting of committed materials and structures, and continuation re-evaluates actual current state. Specific mechanisms, ratios, operation order, viability criteria, retries and state representation remain open. See [Transformation Matrix Register §10.5.8](research/TRANSFORMATION-MATRIX-REGISTER.md#1058-d9-replication-and-offspring-establishment-accounting--approved-2026-12-03).



### D10 net-growth accounting — APPROVED 2026-12-03

D10 credits growth only when the organism has a net increase in valid, functioning biological structure. Each underlying operation is atomic, but a multi-operation growth episode is not automatically process-wide atomic; committed operations remain valid if later operations fail. Incorporated material leaves free-material inventory exactly once. Maintenance, repair and replacement do not automatically count as net growth. Incomplete construction is not completed growth and may exist only as an explicitly defined, independently accounted intermediate state. D10 re-evaluates actual organism state after each committed operation. Quantitative growth metrics, validity criteria, biomass convention, rates, operation sequences and partial-construction representation remain open. See [Transformation Matrix Register §10.5.9](research/TRANSFORMATION-MATRIX-REGISTER.md#1059-d10-net-growth-accounting--approved-2026-12-03).



### D1–D10 cross-transaction consistency audit — 2026-12-03

The abstract definitions are consistent on authoritative inventory ownership, transfer versus conversion, constituent conservation, transformation/process separation, per-operation atomicity and the approved genome/process/engine responsibility boundary. D4's acquired-material inventory, D2's organism-associated product inventory, D5 constituent conservation, D6 consumed-input accounting and D7 atomic assembly rules resolve their earlier inventory/failure questions.

**The operation architecture is not yet closed.** Three coverage gaps require explicit decisions: (1) D9 needs an atomic heritable-information copying/variation operation not explicitly identified among D1–D7; (2) D8 includes dismantling/turnover but no distinct deconstruction/recovery operation is identified; (3) D10 requires structural-loss accounting to calculate net rather than gross growth, but no complete loss/degradation operation mapping is established. Do not silently fold these into existing definitions or let ProcessDefinitions mutate state directly.

Further open contracts include D9 parent/candidate-offspring inventory ownership, Core Simulation Engine process-state/retry/resumption semantics, unspecified ATP effects outside D1/D2, and the detailed genome mapping. See [Transformation Matrix Register §10.6](research/TRANSFORMATION-MATRIX-REGISTER.md#106-d1d10-cross-transaction-consistency-audit--2026-12-03).



### D9 heritable-information copying — APPROVED 2026-12-03

D9 must request an explicit, independently defined atomic information-copying transformation. It reads a valid heritable template and produces a separately accounted copied heritable state. Information copying is distinct from synthesis of the physical material that carries or supports the information. Variation is permitted only through explicitly configured rules. The information-state change commits atomically through the shared transformation mechanism. D9 coordinates the request and must not directly mutate authoritative heritable state or bypass the Transformation Engine.

No new operation identifier or copying chemistry is assigned. Whether variation is part of copying or a separate operation, fidelity/error rates, mutation rules, physical carrier synthesis, parent/offspring allocation, sequence, ATP effects and runtime schema remain open. See Transformation Matrix Register §10.7.


### AUD-078 — Expanded decision restatement (same approved copying contract)

D9 must request an explicit, independently defined atomic information-copying transformation. It reads an existing valid heritable template and produces a separately accounted copied heritable state. Information copying is distinct from synthesizing the physical material that carries or implements the information. Variation is permitted only through explicitly configured rules. The information-state change commits atomically; D9 does not bypass the shared transformation mechanism or directly mutate authoritative heritable state. No new operation identifier, molecular mechanism, sequence representation, mutation model, error rate, physical material requirements, allocation policy or parent/offspring ownership model is established. See [Transformation Matrix Register §10.7](research/TRANSFORMATION-MATRIX-REGISTER.md#107-d9-heritable-information-copying--approved-2026-12-03).



### D8 structural dismantling and material recovery — APPROVED 2026-12-03

D8 must request a distinct atomic structural-deconstruction transformation. It removes a declared incorporated structure/component from valid structural state, removes its incorporated material from structural accounting exactly once, and explicitly accounts for recovered material and unrecovered residuals. Recovered material is credited only to an appropriate authoritative inventory; residuals are not treated as usable recovered stock. Structural-state and material-accounting changes commit atomically.

D8 coordinates the request and does not directly mutate structural or material state. Deconstruction is not presumed to be D7 run in reverse. No new operation identifier, material identities, recovery fractions, chemistry, triggers, sequence, ATP effects or kinetics are established. Whether this also covers spontaneous structural degradation/loss relevant to D10 remains open. See Transformation Matrix Register §10.8.


### D10 structural-loss accounting — APPROVED 2026-12-03

Every reduction in valid, functioning biological structure must be represented by an explicit, independently accounted atomic structural-loss operation. The operation identifies the affected structure/component, updates authoritative structural state atomically, accounts for resulting recovered/degraded/retained residual material as applicable, and supplies the loss information D10 needs to evaluate net growth. The D8 deconstruction operation may serve where its semantics fit, but deliberate deconstruction and spontaneous degradation or other structural loss are not presumed identical. D10 evaluates actual net structural change, not gross additions alone. No operation identifier, chemistry, triggers, recovery fractions, material identities, sequencing, ATP effects, kinetics or quantitative growth metrics are established. See Transformation Matrix Register §10.9.


### D1–D10 operation-coverage re-audit — 2026-12-03

The three operation-coverage gaps previously identified for D9 information copying, D8 structural deconstruction/recovery and D10 structural loss are now closed at the abstract contract level (Transformation Matrix Register §§10.7–10.10; audits AUD-078–AUD-081). The shared atomic transaction boundary remains authoritative; D8–D10 coordinate requests and do not directly mutate state. This does not close Step 0.1 or the full matrix. Remaining open contracts include D9 parent/offspring state and inventory ownership, Core Simulation Engine process execution-state/retry/resumption semantics, ATP effects beyond established D1/D2 facts, detailed genome mapping, operation identities, material-specific pathways and quantitative parameters.
### D9 parent/offspring information and inventory ownership — APPROVED 2026-12-03

The parent's heritable information, structures and material inventories remain authoritative and are not silently modified or transferred by copying or offspring establishment. Once copied heritable information exists, it and all candidate-offspring structures/materials are separately accounted for. Information copying does not duplicate physical material: candidate material must be acquired or transferred through valid transactions, with source debit and destination credit exactly once. An incomplete candidate is not an established organism. Establishment is an explicit transition after declared requirements are met, at which point the offspring receives its own authoritative state and inventories. Failure does not erase or roll back previously committed transactions or automatically restore materials to the parent.

This establishes ownership/accounting boundaries only; mechanisms, quantities, ratios, sequence, viability criteria, schema, retries, carrier synthesis, ATP effects and quantitative parameters remain open. The D9 process remains non-atomic as a whole; each underlying operation retains its own atomic transaction boundary. See Transformation Matrix Register §10.11 and audit AUD-082.
### Core Simulation Engine biological-process execution lifecycle — APPROVED 2026-12-03

The Core Simulation Engine tracks D8–D10 ProcessDefinition execution separately from the atomic states of underlying operations. Approved process states are **Pending** (requested, not evaluated), **Evaluating** (assessing current conditions and required operations), **In progress** (one or more operations committed, objective incomplete), **Deferred** (continuation currently unavailable but may be reconsidered), **Interrupted** (execution stopped before completion with progress preserved), **Completed** (declared objective satisfied) and **Failed** (current execution attempt cannot continue).

Process state is orchestration metadata and does not mutate authoritative biological or material state. Underlying operations remain individually atomic; process-wide atomicity is not implied. Committed operation effects remain authoritative across deferral, interruption or failure. Resumption and retry must inspect actual current state and must not repeat committed effects or assume uncommitted proposals occurred. Completion requires satisfaction of the declared process objective.

A concrete transition graph, triggers, scheduling, persistence schema, timeouts, retry limits/backoff, failure taxonomy, cancellation, concurrency and implementation algorithms remain open. See Transformation Matrix Register §10.12 and audit AUD-083.


### Core Simulation Engine process-state transitions — APPROVED (2026-12-03)

The abstract process-execution transition structure is approved and recorded in Transformation Matrix Register §10.13 and Step 0.1 audit AUD-084. Pending → Evaluating; Evaluating → In progress / Deferred / Completed / Failed; In progress → Evaluating / Deferred / Interrupted / Completed / Failed; Deferred → Evaluating; Interrupted → Evaluating; Failed → a new execution attempt subject to re-evaluation; Completed is terminal for its execution record. A new attempt preserves the prior failed attempt and committed history. Completion is terminal only for that execution record, not for future independent invocations.

The transition model changes orchestration metadata only. It does not alter the shared atomic transaction contract, introduce process-wide atomicity, or roll back committed operations. Triggers, scheduling, persistence, timeout/cancellation, retry policy, failure taxonomy, concurrency and attempt identity remain open. Documentation synchronization is not implementation or CI verification.


### ProcessDefinition, ProcessExecution and ExecutionAttempt identity — APPROVED 2026-12-03

The process model has three distinct identity levels. **ProcessDefinition** identifies the configured biological process and its version. **ProcessExecution** identifies one invocation, pins the exact definition version/configuration used at its start, identifies its owning organism and groups the invocation's attempts. **ExecutionAttempt** identifies one effort within that invocation and carries its own lifecycle state and operation/transaction history. Each record has a unique stable identity that is never reused.

The seven approved lifecycle states apply to ExecutionAttempt. Deferred/interrupted work resumes under the same attempt after re-evaluation. A failed attempt remains in history; retry creates a new attempt under the same ProcessExecution. Every new attempt inspects current authoritative state and cannot repeat committed effects or assume uncommitted proposals occurred. Each committed operation links to its originating attempt and authoritative transaction record. Satisfying the declared objective closes the ProcessExecution; a later independent invocation receives a new identity.

This is an abstract identity and traceability contract, not a database schema or implementation decision. It preserves per-operation atomicity, process-level non-atomicity and authoritative state ownership. Persistence representation, identity encoding, scheduling, triggers, cancellation/timeouts, retry limits/backoff, failure taxonomy, concurrency/locking and concrete schema remain open. See Transformation Matrix Register §10.14 and audit AUD-085.


### Operation-request identity, transaction identity and idempotency — APPROVED 2026-12-03

Every underlying operation request receives a unique, stable **OperationRequest** identity distinct from its operation definition, originating process/attempt and any transaction/commit. Process-originated requests link to their ProcessExecution and ExecutionAttempt. Each successful authoritative state change receives a separate unique transaction identity linked to exactly the request that authorized it. A request is not evidence of a commit; rejected/deferred/failed outcomes remain traceable without being represented as successful commits.

Repeated delivery of the same request identity must never create a second committed effect or second successful transaction. If it has committed, duplicate delivery references the existing authoritative outcome/transaction. Concurrent duplicate deliveries must not both commit; duplicate detection and commit must form one atomic correctness boundary, without choosing a particular locking/storage mechanism. Request semantic content is immutable: reuse of an identity with materially different operation type, inputs, targets or intended effect is an identity conflict and must be rejected/flagged. A genuinely new operation receives a new identity, even if similar to a prior request. Unchanged deferred/interrupted requests retain their identity; materially changed requests receive a new identity and may link to the prior request. A new ExecutionAttempt inspects history and does not automatically replay old requests or repeat committed effects.

The traceability chain is ProcessDefinition version → ProcessExecution → ExecutionAttempt → OperationRequest → authoritative outcome/transaction. Request metadata does not reserve/debit materials or mutate biological state. This preserves the shared atomic transaction contract and process-level non-atomicity. ID generation/encoding, payload canonicalization/fingerprinting, deduplication horizon, concurrency mechanism, transaction-log schema, crash recovery, indeterminate commit acknowledgements, external side effects and concrete retry policies remain open. This is an abstract contract, not an implementation/schema decision. See Transformation Matrix Register §10.15 and audit AUD-086.


### Authoritative operation-request outcomes — APPROVED 2026-12-03 (AUD-087)

The five authoritative OperationRequest outcomes are **Committed, Rejected, Deferred, Failed and Indeterminate**. Committed means exactly one successful atomic transaction exists and the request is terminal; duplicate delivery references that transaction. Rejected means invalid/ineligible and has no state effect; a materially corrected operation receives a new request identity. Deferred means valid but temporarily unable to proceed and may be reevaluated under the same unchanged request identity. Failed means execution did not complete and authoritative history establishes that no commit occurred; retry may retain the same identity after reevaluation and confirmation of no commit. Indeterminate means commit existence cannot be established; stop and reconcile authoritative transaction history before any further execution—never blindly retry it.

Keep **OperationRequest** (requested action/identity), **OperationExecution** (preserved engine handling/attempt history and diagnostics) and **Transaction/Commit** (authoritative state change, if committed) distinct. Evaluation errors are execution diagnostics, not a sixth request outcome: map to Failed only when no commit is established; otherwise use Indeterminate. A proposal or feasible evaluation is not a commit. Rejected, Deferred and Failed operations have no partial authoritative effects. Multiple operations within D8–D10 remain process-level non-atomic: earlier committed operations persist if later requests do not commit. This is an abstract contract; failure taxonomy, retry limits/backoff, cancellation/timeouts, reconciliation/recovery protocol, concurrency/locking, persistence and implementation remain open. See Transformation Matrix Register §10.16 and audit AUD-087.


## 2026-12-03 — Decision crosswalk and supersession note (AUD-078–AUD-087)

The current approved abstract D1–D10 and process/request contract sequence is Transformation Matrix Register §§10.7–10.17. Earlier entries that list these matters as open are historical snapshots and are superseded to the extent closed by later approvals: operation coverage (AUD-078–081), D9 ownership (AUD-082), process lifecycle (AUD-083), transitions (AUD-084), process/attempt identity (AUD-085), request identity/idempotency (AUD-086) and authoritative request outcomes (AUD-087). The seven lifecycle states apply to ExecutionAttempt; older scheduler labels and evaluation-level result fields are not competing state/outcome sets. Transaction reconciliation/recovery protocol and implementation details remain open. See Step 0.1 Cross-Artifact Audit whole-board reconciliation record.


## Current transformation/execution decision sequence — 2026-12-03

The approved initial-profile D1–D10 definitions, their abstract transaction relationships and the shared process/request/transaction contracts are recorded in [Transformation Matrix Register §§2–10.17](research/TRANSFORMATION-MATRIX-REGISTER.md). AUD-067–AUD-087 are approved and synchronized at the abstract documentation level. In particular, D1–D7 are fundamental transformation definitions and D8–D10 are biological ProcessDefinitions; the ProcessDefinition → ProcessExecution → ExecutionAttempt hierarchy and seven ExecutionAttempt lifecycle states are authoritative; OperationRequest, OperationExecution and Transaction/Commit remain distinct; and the five request outcomes are Committed, Rejected, Deferred, Failed and Indeterminate.

Open: same-identity Failed OperationRequest retry linkage across a new ExecutionAttempt; disposition after Indeterminate is reconciled to no commit; concrete transaction reconciliation/recovery protocol. Definition-specific equations, pathways, ATP effects beyond established D1/D2 facts, kinetics, capacities and numerical calibration remain open. These approvals do not close Step 0.1 or imply implementation/test/CI completion.


## AUD-088 — Transaction reconciliation and retry recovery (approved 2026-12-03)

**Status: Approved — abstract contract.** The authoritative commit record is the evidence of successful commit. An absent record in incomplete or unrecovered history is not proof of non-commit. An unresolved request remains Indeterminate and cannot be re-executed. Once authoritative recovery proves a matching commit, resolve Committed and reference the existing Transaction/Commit; never repeat the effect. If recovery proves no commit, resolve Failed when execution failed or Deferred when the valid request is temporarily unable to proceed, then permit safe reevaluation under the same unchanged OperationRequest identity.

A same-identity retry after a failed ExecutionAttempt creates a new ExecutionAttempt under the same ProcessExecution. The OperationRequest remains stable; the new OperationExecution links to it and the new attempt. Preserve original origin, originating attempt, prior execution records and failure history; never overwrite provenance. Materially changed semantics require a new OperationRequest ID.

The five AUD-087 outcomes remain exhaustive. If evidence is inconclusive, remain Indeterminate and fail closed. This approval defines no transaction-log, storage, locking, durability, recovery algorithm, acknowledgement, ID encoding, retry scheduling or external-side-effect implementation. Step 0.1 remains in progress; this is not an implementation or test completion claim.



## AUD-089 — Transaction record contract (approved 2026-12-03)

**Status: Approved — abstract contract.** The approved record model consists of immutable-semantic `OperationRequest`, per-handling `OperationExecution`, successful authoritative `Transaction/Commit`, and append-only execution/transaction history. It applies to every underlying atomic operation, including operations coordinated by D8–D10.

A request records stable identity, exact operation definition/version, immutable semantic payload, origin and applicable process/attempt/context references. An execution records its own identity, request/attempt links, evaluated authoritative context, evaluation findings, optional proposal, arbitration result, diagnostics, one of the five AUD-087 outcomes when determined, transaction link only when committed, and execution timing. A transaction exists only on successful commit and records one authorizing request, the producing execution and definition version, affected commit scope, complete state changes, applicable conservation accounting, authoritative state basis and resulting state reference, commit evidence and commit ordering/time.

**Approved granularity:** one successful Transaction/Commit per OperationRequest, containing all state changes belonging to that atomic operation. D8–D10 workflows that invoke multiple requests produce multiple transactions and remain process-level non-atomic.

**Approved state references:** every transaction records both the authoritative state basis and resulting authoritative state reference; it need not duplicate a full organism snapshot.

Append-only history preserves provenance, evaluations, failures, uncertainty and reconciliation. Core invariants: at most one successful transaction per request; exactly one authorizing request per transaction; all-or-none atomic completeness; no duplicate/implicit inventory; immutable original provenance; commit evidence rather than proposal as proof; and no successful transaction for Rejected, Deferred, Failed or unresolved Indeterminate outcomes.

Implementation choices remain open: ID encoding, serialization, schema types, state revision/evidence mechanisms, transaction-log durability/recovery, concurrency/locking, atomic persistence, retention/storage, numerical precision and material-specific tolerances. Step 0.1 remains in progress; no implementation/test/CI completion is implied. Detailed contract: Transformation Matrix Register §10.19.


## AUD-090 — Evolutionary mutability and realized-capacity principle (approved 2026-12-03)

**Status: Approved — governing biological-model design principle.** Biological variables should be mutable wherever a scientifically plausible mechanism can change them. Avoid unnecessary hardcoding of biological capabilities, capacities, rates, thresholds, efficiencies, preferences and other traits. Assess genetic variation, regulatory variation, developmental variation, physiological adjustment and environmental influence separately, and consider the evolutionary consequences of each. Include only mechanisms justified by biology and the model's abstraction/resolution.

Keep universal physical, conservation, accounting and execution-correctness invariants distinct from heritable/genome-configured traits, expressed/developmental phenotype, current physiological state, environmental conditions and realized outcomes. The genome configures inherited capabilities and traits; it does not override universal constraints or directly mutate authoritative state. The simulation evaluates expression and feasibility; shared execution/accounting contracts enforce valid effects.

For capacity-limited operations, distinguish inherited/genome-configured capacity, expressed/current capacity, environmental feasibility, requested extent and realized/committed extent. Actual activity must respect every applicable limit. Evaluation may reduce a requested extent to what is feasible but may not invent an amount or exceed declared request scope or biological capacity.

**D1 application:** maximum glucose-uptake capacity is genome-configurable and evolvable. Keep inherited transport capacity, expressed/current capacity, membrane/transport condition, environmental glucose and inward gradient, requested extent, feasible extent and committed extent distinct. Preserve D1's equal environmental debit/R6 credit, no conversion and zero ATP delta. D1 kinetics, permeability, saturation, selectivity, costs and calibration remain open.

Apply the assessment across D1–D10 and other biological variables; do not presume every mechanism applies to every variable. Genetic encoding, mutation operators, inheritance, regulation, development, plasticity and quantitative trait architecture remain open design work. Detailed contract: Transformation Matrix Register §10.20. Step 0.1 remains in progress; no implementation/test/CI completion is implied.


## AUD-091 — D1 variable and evolutionary-mechanism audit (2026-12-03)

**Status: Audit findings recorded; not a final kinetic or genetic-encoding decision.** D1 v1 remains selective passive glucose uptake, with equal environmental debit/R6 credit, no material conversion and zero ATP delta. Uptake cannot proceed against its passive driving gradient. D1 requests explicitly declare extent and cannot exceed inherited/genome-configured capability, current feasible capacity, source availability or destination headroom.

D1 candidate evolvable traits include transporter presence/type and sequence, abundance/copy number, affinity, turnover, substrate selectivity, regulatory response, membrane composition/physical properties, membrane integrity, transporter localization, and organism surface area/size. Expressed transporter abundance, membrane condition, localization and actual flux may also vary physiologically or environmentally. Actual capacity should preferably emerge from mechanistic traits rather than one opaque genetic maximum; an aggregate maximum may remain as a derived validation ceiling.

**Critical distinctions:** internal passive-transport gradient must use glucose-specific free internal activity/concentration, not automatically total R6 quantity if R6 aggregates multiple carbohydrate species. D2 consumption can alter this gradient over time without making D1 energy-coupled. OperationRequest metadata does not reserve source inventory; concurrent requests are arbitrated against authoritative state and atomic commit prevents double debit. D1's older "not already reserved" wording must be interpreted/revised accordingly.

Passive glucose facilitation is documented (e.g. Zymomonas mobilis Glf), but is not the dominant uptake strategy across bacteria; D1 v1 is a profile-specific choice, not a universal prokaryote rule. Full audit, sources and open items: Transformation Matrix Register §10.21.

Open: reference lineage justification; internal free-glucose/R6/volume representation; rate law and kinetics; genetic versus regulatory encoding; transporter expression/turnover/assembly/localization; membrane/proteome costs; environmental modifiers; destination capacity; time unit/evaluation interval; calibration. No numerical parameters, kinetic equation or implementation is approved by this audit.


**AUD-092 — APPROVED (2026-12-03):** D1 v1 passive glucose facilitation is only the current initial-profile mechanism, not an evolutionary ceiling. Other scientifically plausible uptake systems (including ion-gradient-driven, ATP-coupled and group-translocation routes) must be evolvable and represented with their own correct transformation and energy/material accounting. D1's passive gradient and ATP-neutral rules remain specific to D1 v1. See Transformation Matrix Register §10.22.


## AUD-093 — D2 variable and evolutionary-mechanism audit (2026-12-03)

**Status: Audit findings recorded; kinetic/genetic implementation remains open.** D2 v1 strict homolactic fermentation remains one glucose-equivalent consumed, two lactate-equivalents produced, +2 abstract ATP (E) net, no CO₂ and no oxygen input. Redox recycling remains implicit within the aggregate pathway capability. Lactate remains explicitly inventoried and D3 export remains separate. All material and ATP effects commit atomically and scale only with committed extent.

Candidate evolvable traits include pathway identity/topology and substrate range; catalytic machinery presence/type, sequence, affinity, specificity, turnover and stability; enzyme abundance, expression and regulation; allosteric feedback and branch-point control; cofactor specificity/availability/regeneration and redox management; ATP-generation/coupling architecture; product spectrum/tolerance; and environmental operating ranges. Realized flux should emerge from active machinery, substrate, pathway bottlenecks, regulation, redox state, product inhibition, ATP headroom and environment rather than an opaque duplicate capacity parameter.

**Evolutionary scope:** D2 v1 is not an evolutionary ceiling. Alternative fermentation or other energy-conversion routes may evolve when scientifically plausible, with their own versioned rules and complete material, redox and ATP accounting. D2 v1's exact +2 ATP, lactate-only, no-CO₂ and oxygen-independent boundaries remain specific to that version. See Transformation Matrix Register §10.23. Sources and detailed open work are recorded there.

Open: reference lineage; kinetic/rate law and calibration; genetic/regulatory encoding; enzyme expression/turnover costs; redox abstraction; product tolerance and D3 coupling; ATP reserve capacity; environmental modifiers; timestep; and pathway-variant inheritance/validation. No numerical parameter or implementation is approved.


## AUD-094 — D3 lactate release/export audit

D3 v1 remains a conserved, atomic lactate location transfer; its transport mechanism, directionality, coupling, kinetics and capacity remain unresolved. No implicit ATP-neutral or ATP-cost assumption is allowed. Candidate evolvable traits include transport architecture, substrate/species specificity, transporter sequence/affinity/turnover/abundance/regulation, coupling and gradients, membrane properties, geometry, pH/speciation response, acid tolerance and environmental response. D3 v1 is not an evolutionary ceiling; alternative routes require versioned definitions and complete material/energy accounting. Proton/ion-gradient effects are not direct ATP credits. D2 and D3 remain separate operations. Full audit and sources: Transformation Matrix Register §10.24. No lineage, mechanism, rate law, numerical calibration or implementation is approved.


## AUD-095 — D4 constituent acquisition variable/evolutionary audit

D4 v1 remains acquisition/transfer only and writes to the single authoritative acquired-material inventory. N/P/S identities and quantities are constituent-accounting metadata, not separate spendable inventories. Acquired source compounds retain all represented co-constituents; D4 cannot silently isolate, reduce, hydrolyze, fix or otherwise process them. Such chemistry requires separate transformations.

Candidate evolvable traits include source-form repertoire, transporter architecture and specificity, affinity/turnover, abundance/expression/regulation, coupling, membrane/envelope traits, nutrient sensing, geometry and environmental response. Nitrogen, phosphorus and sulfur use diverse, non-universal mechanisms. N2 fixation and organic nutrient liberation are processing, not simple acquisition. Environmental presence is not bioavailability; organic source provenance restrictions remain binding. D4 v1 is not an evolutionary ceiling. Full findings, scientific sources and open decisions: Transformation Matrix Register §10.25. No lineage, source catalogue, mechanism, kinetic law, numerical calibration or implementation approved.

## AUD-096 — D1–D7 transaction-contract reconciliation (APPROVED 2026-12-03)

Approved: D4 uses one authoritative organism-owned acquired-material inventory; N/P/S remain composition/accounting metadata and never become separate spendable inventories. D4 transfers source material with all represented co-constituents and does not perform downstream processing. D5 remains the separate processing transformation.

Approved: D7 may commit an incomplete assembly only when it qualifies as an explicitly defined, independently accounted authoritative intermediate. Otherwise incomplete assembly has no partial commit. Valid intermediates can be continued only through a new request and atomic transaction. Free-pool material and incorporated structural material cannot be double-counted.

AUD-089 applies as the shared record contract to D1–D7. Each operation's complete state changes, applicable conservation accounting, state basis, resulting state reference and commit evidence must be traceable. D1–D7 definition-level reconciliation and remaining open scientific/kinetic work are detailed in Transformation Matrix Register §10.26. Step 0.1 remains in progress; no implementation or test completion is claimed.

## AUD-097 — D8–D10 process-level transaction reconciliation (APPROVED 2026-12-03)

The audit confirms that D8–D10 do not own or directly mutate authoritative material, ATP, structural or heritable-information inventories. Each underlying OperationRequest and its atomic Transaction/Commit owns its complete state effects. A process may coordinate multiple commits without process-wide atomicity; prior commits survive later failure, deferral or interruption. Process lifecycle, request outcome, operation execution diagnostics and transaction existence remain distinct layers.

D8's four modes, D9's separate parent/candidate accounting and explicit establishment boundary, and D10's net-functioning-structure accounting are consistent with the shared AUD-089 contract. All process progress and underlying request/transaction references must be preserved and reevaluated against current state.

**Approved decision A — supporting atomic definitions:** Required supporting atomic operations beyond D1–D7, including heritable-information copying, structural deconstruction/recovery and structural-loss handling, must be first-class, canonical, versioned Fundamental Transformation definitions unless an existing definition is demonstrated to fit their semantics. Each must define its inputs, outputs, conservation/accounting and AUD-089 transaction behavior. D8–D10 request these operations; they do not perform their state changes. D1–D7 remain the current initial-profile definitions, not a closed universal catalogue. Deconstruction/recovery may cover a structural-loss case only where semantics match; otherwise define a distinct operation.

**Approved decision B — bounded ProcessExecution:** Each ProcessExecution pins its exact ProcessDefinition version and selected configuration/mode, and declares an objective plus evaluation baseline/context. It completes only when its objective predicate is satisfied. Recurring D8 baseline maintenance runs as bounded executions, with each later invocation creating a new ProcessExecution. D9 completes only when declared offspring-establishment criteria are met. D10 evaluates net change in valid, functioning structure against its declared baseline, including relevant additions and losses. These rules do not make process execution atomic.

No specific canonical IDs, detailed molecular recipes, numerical thresholds, kinetic laws, sequencing policy, retry schedule or implementation mechanism is selected by these approvals. Step 0.1 remains in progress; no implementation, tests, CI or full-board parity completion is implied.
## AUD-098 — supporting atomic-transformation inventory (APPROVED 2026-12-03)

The inventory and all three boundary recommendations are approved. The required supporting atomic definitions are heritable-information copying, deliberate structural deconstruction/recovery, and structural loss/degradation. Deconstruction and structural loss remain distinct unless a specific pathway has genuinely identical semantics; they share applicable structural/material accounting invariants and the AUD-089 transaction contract. Copying remains separate from physical information-bearing carrier synthesis. Heritable-state modification/recombination occurring independently of copying requires its own atomic definition if modeled. Candidate-offspring establishment is derived from committed candidate state by default; any necessary non-derivable authoritative identity/ownership/registry transition must be an explicit atomic operation, never an implicit D9 side effect.

Each required operation must be a first-class, canonical, versioned Fundamental Transformation unless an existing definition is demonstrated to fit its complete semantics. D8–D10 coordinate requests and do not directly mutate authoritative state. D1–D7 remain the current initial-profile definitions, not a closed catalogue. No D11+ numbering is introduced.

At the AUD-098 decision point, canonical IDs had not yet been assigned; AUD-099 subsequently assigned the three IDs documented in Transformation Matrix Register §10.29. Detailed mechanisms remain unresolved. See §§10.28–10.29 for the full approved contracts and boundaries. Step 0.1 remains in progress; no implementation, tests, CI or full-board parity completion is implied.


## AUD-099 — canonical identities and abstract supporting-operation contracts (APPROVED 2026-12-03)

Approved three separately versioned Fundamental Transformation definitions: `mvs.heritable_state.template_copy` (new separately accounted information-state copy; source remains intact; physical carrier synthesis is separate); `mvs.functional_structure.deconstruction_recovery` (deliberate eligible removal with recovered material and unrecovered residuals fully accounted); and `mvs.functional_structure.loss_degradation` (actual loss of valid/functioning structural status with resulting material dispositions accounted). Deconstruction/recovery remains distinct from structural loss/degradation unless a specific pathway genuinely shares semantics. Copying may include only explicitly configured template-to-copy variation; independent modification/recombination remains a separate definition if modeled. Candidate-offspring establishment is derived from committed candidate state by default; any required non-derivable identity/ownership/registry transition must be explicit, never an implicit D9 effect.

All three use AUD-086–AUD-089 request identity, idempotency, outcome, provenance and atomic Transaction/Commit invariants. No D11+ numbering, detailed chemistry, rates, recovery fractions, thresholds, sequencing, ATP effects or implementation schema are selected. Full contracts: Transformation Matrix Register §10.29. Step 0.1 remains in progress; no implementation, tests, CI or full-board parity completion is implied. The Information Foundation also requires heritable copying to account for material and energy: the physical R10 carrier is synthesized/allocated separately from the copied information state, and the configured copying process must declare its material and energy requirements without assuming a free copy. Exact chemistry, quantities, energy source/conversion and ATP coupling remain undecided; see the Information Foundation reconciliation appended to Transformation Matrix Register.


## Transaction Matrix reconciliation status — 2026-12-03 (audit progress; no new biological decisions)

The current definition-card read-back has been reconciled into Transformation Matrix Register §13. The resource matrix now distinguishes direct R-pool effects from separate acquired-material, product, structural and information state domains.

Confirmed refinements:
- D4 transfers complete represented source material into one authoritative acquired-material inventory. N/P/S are constituent metadata, not independent spendable pools; D4 has no established direct R1–R10 pool credit.
- D5 contains independently configurable N, P and S processing families, but its source chemistry, product identities, R1–R10 mappings, coefficients, recovery, ATP and kinetics remain unresolved.
- D6's R2→R3, R4→R5, R9→R10, R6→R7 and R6→R8 relationships are target-specific functional mappings, not single-input complete recipes. Required co-constituents and coproducts remain target-specific.
- D7's initial target classes are explicit: membrane from compatible R4/R5, external support from R8, and internal machinery from compatible R2/R3. Each target needs its own composition/organization rule and structural incorporation ledger.
- D8–D10 coordinate work and evaluate process outcomes; they do not own or directly mutate material, ATP, structural or heritable-information inventories.
- D10 growth is optional and is not required for baseline viability.
- D9 copying and physical carrier provision remain separate; the carrier, information state, allocated materials and candidate state must each be accounted.

The abstract transaction and ownership handoffs are coherent. Full constituent-level and energy conservation is **not yet proven** for D4–D10 or the supporting operations because target recipes, source/product compositions, coefficients, coproduct/residual mappings and energy-conversion rules remain open. No chemical pathway, coefficient, ATP value, kinetic law, capacity or numerical calibration is approved by this status update.

**Next audit gate:** complete the source-to-intermediate mappings for D4/D5, target-specific constituent recipes for D6, and composition/organization constraints for each D7 structural target. Then populate typed capability/machinery dependencies and run representative success, failure, interruption and competing-request conservation tests. Step 0.1 remains in progress; no implementation or test completion is claimed.


### Transaction Matrix audit continuation — 2026-12-03

The current audit has extended the typed resource crosswalk through Transformation Matrix Register §§13.9–13.14. Direct-board read-back refined D4 (one acquired-material inventory, no direct R-pool credit), D5 (N/P/S processing families with unresolved output mappings), and D7 (membrane R4/R5, support R8, internal machinery R2/R3). The initial-profile dependency graph now distinguishes required material handoffs from conditional process requests and identifies the remaining machinery/bootstrap-cycle audit.

The fully specified D1–D3 glucose/lactate pathway now has explicit abstract ledger equations: D1 transfers environmental glucose to R6 with zero ATP delta; D2 consumes glucose-equivalent R6, produces two lactate equivalents and +2 abstract ATP per glucose-equivalent; D3 transfers lactate product to the environment with route-specific ATP effect unresolved.

Fifteen transaction/conservation acceptance cases are specified for source competition, gradient failure, ATP/product headroom, co-constituent retention, incomplete processing/assembly, synthesis balance, process interruption, candidate failure, carrier/payload separation, net growth and indeterminate commit. These are specification cases only; no implementation or executable tests have run.

**Current assessment:** abstract transaction ownership, process coordination and the explicit D1–D3 accounting spine are coherent. Full constituent/energy conservation, D4–D7 target recipes, and machinery/bootstrap dependency proof remain open. No new biological pathway, chemistry, coefficient, ATP value, kinetic law, capacity or numerical parameter is approved by this audit continuation.


## AUD-101 — D4/D5 source-material and constituent-accounting interface (2026-12-03)

**Status: Abstract interface reconciliation recorded; no new biological or chemical pathway approved.** Transformation Matrix Register §13.15 now specifies the controlling D4/D5 boundary against the live source cards, AUD-096, Step 7.4.5 and AUD-089.

- D4 transfers the complete represented source material and every represented co-constituent into one authoritative acquired-material inventory. N/P/S remain composition metadata, not separate spendable inventories. The selected constituent is a compatibility/selection criterion, not permission to strip it from its source compound.
- D5 processes organism-associated acquired material through a separately configured N, P or S family. Every mapped product, intermediate, coproduct, unprocessed input, retained material, residual and declared release must appear in a constituent-wise balance on a common composition basis.
- R1–R10 credits require an explicit compatible functional mapping. D5 outputs are not automatically usable precursors, and D5 does not perform D6 synthesis.
- D4 and D5 must account for all energy/ATP effects explicitly; no universal cost or yield is assumed. If a route requires an unresolved energy interface, it is not quantitatively executable.
- Shared-source competition, atomicity, valid-intermediate handling, provenance and retry/idempotency are included in the acceptance contract.

The abstract interface is closed; source-form catalogue, bioavailability, specific chemistry/routes, product identities, coefficients, ATP/energy conversion, kinetics, capacities and calibration remain open. Fifteen acceptance cases are specified but **not executed**. Step 0.1 remains in progress; no implementation, test, CI or empirical conservation proof is claimed.



## AUD-102 — D6 target-specific functional-material synthesis interfaces (2026-12-03)

**Status: Five abstract target interfaces specified; chemical recipes and quantitative parameters remain open.** Transformation Matrix Register §13.16 defines the shared D6 synthesis contract and separate target contracts for R2→R3 functional protein material, R4→R5 functional lipid material, R9→R10 physical information-bearing carrier, conditional R6→R7 storage carbohydrate, and R6→R8 structural carbohydrate.

The reconciliation establishes:
- Each target is an independently configured D6 instance, not a complete single-substrate equation.
- All required co-inputs, constituent sources, consumed versus reusable cofactors/catalysts/templates, machinery, conditions, target product, coproducts, retained/unconverted inputs, residuals and releases must be declared.
- Full represented constituent vectors balance across all inputs and outputs on a common basis. Material and energy/ATP accounting are both mandatory and atomic.
- R7 storage and R8 structural carbohydrate remain distinct, with shared R6 competition arbitrated against one authoritative input inventory.
- R10 is physical carrier material, not copied heritable payload; D9 coordinates payload copying and carrier allocation separately.
- D6 synthesis does not perform D7 structure assembly, protein folding/localization, membrane insertion or external-layer construction by implication.
- D5 is a conditional precursor source, not a universal prerequisite where compatible inputs already exist.

Fifteen acceptance cases are specified but **not executed**. Specific source/product chemistry, complete stoichiometry, co-input identities, coproducts/residuals, ATP/energy conversion, kinetics, capacities and calibration remain unresolved. No implementation, test, CI or empirical conservation proof is claimed. Step 0.1 remains in progress.



### AUD-103 — D7 target-specific structural assembly interfaces

**Status:** Abstract interfaces specified and reconciled; acceptance cases specified, not executed. **Date:** 2026-12-03. **Authority:** Transformation Matrix Register §13.17.

Approved/refined boundary:
- D7 organizes compatible existing materials into structure-owned composition; it creates organization, not matter. The existing canonical definition remains `mvs.functional_structure.assembly_construction` v1.
- Three independent targets are defined: (1) the single selective membrane from compatible R4/R5 plus explicitly declared target-specific co-inputs/components; (2) the distinct external support layer from compatible R8 plus any declared co-inputs/anchoring requirements; and (3) explicitly identified internal machinery/assemblies from compatible R2/R3 plus all declared required components and interfaces.
- Each request declares target identity/version, owner/location, all material inputs and full composition vectors, compatibility, component requirements, organization/topology/orientation/interfaces, machinery/capabilities, capacity, energy effects, expected incorporated composition and all other outputs.
- Incorporated material is debited from free inventories and credited to structure-owned composition in one AUD-089 atomic commit. No free-pool/structure double count. All represented constituents and ATP/energy effects are accounted.
- Incomplete assembly commits only as an explicitly valid, independently accounted intermediate under AUD-096; otherwise no partial authoritative effect. Continuation is a new request and transaction.
- D6 synthesis, D8 repair/turnover, D9 ownership/allocation and D10 net-growth evaluation remain separate. D8–D10 coordinate; they do not own material ledgers.
- Evolution may alter target repertoire, material compatibility, component alternatives/ratios, geometry, topology, interfaces, sequence, localization, machinery, regulation, capacity and energy coupling, subject to biological validity and invariant accounting.

Sixteen acceptance cases are specified but **not executed**. Exact chemistry, component identities/ratios, geometry, machinery, kinetics, capacities, ATP/energy coupling and calibration remain unresolved. No implementation, test, CI or empirical conservation proof is claimed. Step 0.1 remains in progress.


### AUD-104 — Whole-system conservation, dependency and bootstrap audit

**Status:** Abstract reconciliation completed; no contradiction found in explicit D1–D3 equations or D1–D10 ownership boundaries. Whole-system conservation and bootstrap feasibility remain open. **Date:** 2026-12-03. **Authority:** Transformation Matrix Register §13.18.

Findings:
- D1–D3 glucose/lactate handoffs are abstractly coherent at the approved resolution. D2's +2 ATP/glucose-equivalent is specific to the configured strict homolactic v1 route; D3 energy coupling remains unresolved.
- D4/D5 have a coherent single acquired-material inventory and full constituent-accounting requirement, but source compositions, processing products and R-pool mappings remain unresolved; precursor supply to D6 is therefore unproven.
- D6/D7 target boundaries and structure ownership are coherent, but complete recipes, composition vectors and energy balances remain unresolved.
- Supporting deconstruction/recovery and loss/degradation require explicit recovery/disposition and causal-loss routes; no universal yield or ATP effect is assumed.
- D8–D10 remain coordinators, not material ledger owners. D9 separates payload copying from physical R10 carrier provision and requires material/energy. D10 growth remains optional and counts only committed net functioning structural changes.
- No unconditional cycle is established in the explicit material handoffs. Actual bootstrap feasibility is unknown until membrane/transport, processing/synthesis, assembly/maintenance, energy and information-copy machinery dependencies are mapped against an explicit initial seed state.

Closure gates: G1 initial-state/seed manifest; G2 capability-to-machinery graph; G3 D4/D5 source-to-product closure; G4 D6/D7 recipe/structure closure; G5 energy closure; G6 lifecycle/failure closure; G7 executable validation after the earlier gates.

18 whole-system acceptance cases W1–W18 are specified, not executed. No implementation, test, CI, simulation or empirical proof is claimed. Step 0.1 remains in progress.


### AUD-105 — G1 initial-state and seed manifest contract

**Status:** Abstract manifest schema specified; concrete initial seed contents and bootstrap feasibility remain unresolved. **Date:** 2026-12-03. **Authority:** Transformation Matrix Register §13.19.

The G1 contract defines a versioned, profile-specific time-zero declaration for spatial/environmental context, structures and condition, environmental/acquired/free/structure-owned material inventories, heritable information payload, physical R10 carrier, ATP/energy state, machinery/capabilities, enabled operations, damage/loss and provenance. It preserves the separation between immutable run configuration (initial placement and reproducible initial-world specification), organism initialization (materializes initial biological/spatial state), live organism state (organism-owned) and Environment occupancy/collision indexing.

Key reconciliations:
- Preserves EVO-MAT-002: no external/pre-existing biological biomass, detritus or biological waste in environmental initial conditions. Abiotic organic compounds remain conditionally permissible when scientifically justified and explicitly distinguished. A founder's internal biological state is declared as the modeled lineage's initialization seed, not an environmental biomass import or invisible runtime synthesis; its provenance and initialization boundary must be explicit.
- Environmental abiotic material, acquired inventory, free R1–R10, structure-owned material, information payload, physical R10 carrier and ATP/energy are separate authoritative domains. N/P/S remain composition metadata. No duplicate ownership or shadow inventories.
- Explicitly distinguishes founder seed state, environmental abiotic state, supported pre-time-zero construction, not present, unknown and not modeled. Unknown is not zero or absent. Runtime-generated state requires normal AUD-089 requests/evaluations/atomic commits; no backdated transactions.
- Every required capability must identify a physical realizer and its initial availability or valid construction route. G1 records initial facts; G2 performs capability graph and bootstrap-cycle analysis.
- Initial status can be viable, bootstrap-capable but not yet viable, nonviable test fixture, or unresolved. Schema completeness is not proof of viability, conservation or executable behavior.
- Preserves multiple profile-specific, biologically defensible founder/seed strategies; no universal initial organism or invented values are imposed. Existing uniform/patch-specific initial conditions and opt-in temporal profiles remain intact.

Fifteen acceptance cases I1–I15 are specified, not executed. No actual founder quantities, chemical compositions, machinery, ATP/energy values, viable bootstrap route or organism phenotype are approved. No implementation, test, CI, simulation or empirical proof is claimed. Step 0.1 remains in progress; G2 is the next gate.


### AUD-106 — G2 capability-to-machinery dependency and founder-boundary audit

**Status:** Abstract capability/realizer/dependency contract specified; profile-specific graph and biological feasibility unresolved. **Date:** 2026-12-03. **Authority:** Transformation Matrix Register §13.20.

**Founder boundary approved for documentation:** The initial organism may enter fully formed without modeling or explaining its pre-simulation origin. The initial manifest declares its time-zero structures, machinery, information, material inventories, energy, condition and capabilities. It does not require a causal prehistory or fabricated transaction log. This does not introduce environmental biological biomass and preserves EVO-MAT-002. It is not a runtime transformation or conservation exemption. From the first simulated instant onward, all changes follow normal transformation/process and AUD-089 transaction contracts. Descendants receive no founder exemption.

G2 defines capabilities as biologically realized abilities, not free-standing booleans, materials or transformations. Every capability maps to one or more physical realizers and declared material, energy, environmental and supporting-capability prerequisites. Relationships are many-to-many and profile-configurable; alternative realizers and routes are supported. Typed dependency edges cover required capabilities, physical realization, material/energy/environment requirements, construction, maintenance, replacement, alternative realization and invocation.

Bootstrap cycles are evaluated for valid founder seeds, independent alternatives and permitted boundary routes. A cycle is a warning, not automatically a deadlock. A deadlock is declared only when all entry routes depend on the same unavailable dependency set and no valid seed or independent route exists.

Initial capability classes cover boundary/exchange, acquisition/processing, functional-material synthesis, structural assembly, energy, information, regulation, maintenance/turnover, growth/reproduction and environmental response/homeostasis. These are catalogue classes, not a claim that every class is mandatory in every life strategy.

Fifteen acceptance cases C1–C15 specified, not executed. Exact machinery, profile-specific dependency edges, chemistry, energy costs, founder contents and biological bootstrap feasibility remain unresolved. D1–D7 remain fundamental transformations; D8–D10 remain process coordinators; all runtime state changes remain under AUD-089. No implementation, test, CI, simulation or empirical proof is claimed. Step 0.1 remains in progress; G3–G6 remain open.


### AUD-107 — G3 D4/D5 source-to-product closure audit

**Status:** Abstract source/acquisition/processing interfaces reconciled; concrete source catalogue, routes and product mappings remain open. **Date:** 2026-12-03. **Authority:** Transformation Matrix Register §13.21.

G3 establishes a source-to-product contract without inventing chemical facts:
- Environmental sources must have explicit provenance and be distinguished from prohibited external/pre-existing biological biomass, detritus and biological waste under EVO-MAT-002. Abiotic organic compounds remain conditional on scientific justification and explicit classification.
- Source records represent identity, full composition and basis, form/phase, location, availability/accessibility, capacity and uncertainty. Unknown is not zero or proof of bioavailability.
- D4 transfers whole source material and all represented co-constituents from the environment into the single authoritative acquired-material inventory. D4 does not fractionate/convert material or directly credit R1–R10. N/P/S remain composition metadata.
- D5 declares all whole inputs/co-inputs, consumed versus reusable participants, every output/intermediate/coproduct/residual/release disposition, and full constituent balances. Independently configured N/P/S processing families do not create shadow spendable inventories or omit non-target constituents.
- R1–R10 credits require explicit product identity, functional form and compatibility mapping; elemental content alone is insufficient. D5→D6 is conditional on the configured D6 target accepting the product and all required co-inputs being available.
- Material accounting and energy/ATP accounting remain distinct. Energy-source participation and all conversion/coupling/dissipation effects must be declared; unresolved energy coupling is not silently zero.
- D4, D5 and D6 retain their own operation/transaction ownership under AUD-089. D8–D10 coordinate but do not directly mutate ledgers.


Additional coverage finding from the initial-profile crosswalk:
- D1 glucose-to-R6 and D2/D3 lactate handling are the only explicit environmental carbohydrate route identified here; source chemistry and executable parameters remain open.
- No source-specific N-, P- or S-bearing D4/D5 route or D5-to-R2/R4/R6/R9 product mapping is approved.
- R1 is water, but D4 v1 addresses N/P/S essential-constituent acquisition and does not establish a water-acquisition/availability/ownership route. The profile must decide whether water is an environmental co-input, an organism-associated pool, or a separately acquired material and specify its route. It must not silently assume environmental water is already intracellular.
- These are coverage gaps, not evidence that the corresponding biological routes are impossible. Founder time-zero inventories may supply initial material under G1; descendants and all post-initialization changes remain governed by ordinary transactions.

G3-01–G3-18 are specified acceptance cases, **not executed**. Actual environmental source identities, bioavailability, chemical forms, D5 routes/recipes, products, coproducts, R-pool mappings, D6 precursor compatibility, energy conversion, ATP effects, kinetics, capacities and machinery dependencies remain unresolved. No implementation, test, CI, simulation or empirical conservation proof is claimed. G2 profile-specific graph population, G4–G7 remain open; Step 0.1 remains in progress.

### AUD-108 — G4 D6/D7 recipe-to-structure closure audit

**Status:** Abstract D6/D7 interfaces reconciled; connected recipes, machinery, energy and quantitative conservation remain open. **Date:** 2026-12-03. **Authority:** Transformation Matrix Register §13.22.

Findings:
- D6's five target outputs remain distinct: R3 functional protein material, R5 functional lipid material, R10 physical information-bearing carrier, optional R7 storage carbohydrate and R8 structural carbohydrate.
- D7's three structure targets remain distinct: selective membrane (compatible R4/R5 plus explicitly required components), external support layer (compatible R8 plus declared co-materials/anchoring), and named internal machinery/assemblies (explicit compatible R2/R3 component sets).
- The membrane wording was corrected: any protein component is compatible R3 protein material, not R5, which remains the lipid-material class. This is a type/terminology correction, not a claim that every membrane requires protein.
- D6→D7 is conditional on product compatibility and availability. D6 creates free functional material; D7 separately debits free inventory and credits structure-owned composition atomically. No duplicate ownership or implicit synthesis is permitted.
- R10 belongs to the D9 carrier/payload workflow, not D7 structural assembly by default. R7 storage is distinct from R8 structural material; no R7 mobilization is implied.
- R1 water is a possible co-input only if a configured target recipe establishes that requirement. No universal water debit or water-acquisition route is assumed; if required, source, ownership and availability must be resolved.
- G2 physical realizers and dependencies are required for every configured D6/D7 capability. Founder-initialized machinery may satisfy time-zero prerequisites under G1; runtime construction and replacement use ordinary transactions.
- Target-specific energy/ATP coupling, complete constituent balances, precursor source recipes, component identities, structural predicates and capacities remain unresolved. D8–D10 remain coordinators, not ledger owners.

G4-01–G4-18 are specified acceptance cases, **not executed**. No chemistry, stoichiometry, ATP value, kinetics, capacity, implementation, test, CI or empirical viability is claimed. G5 energy closure and remaining G2/G3/G6 profile-specific edges remain open; Step 0.1 remains in progress.

### AUD-109 — G5 whole-system energy-source, ATP-coupling and reserve-closure audit

**Status:** Energy-accounting boundaries specified; profile-specific sources, coupling, reserves and quantitative total-energy closure remain open. **Date:** 2026-12-03. **Authority:** Transformation Matrix Register §13.23.

G5 reconciles the current energy model without introducing a second spendable currency:
- ATP (E) remains the single intracellular spendable energy currency, separate from R1–R10.
- Substrate chemical energy is not a shadow ATP-like inventory. A dual-role material is debited once from its material inventory; its energy conversion is coupled to the same operation.
- Other physical energy stores, gradients or joule-valued states are profile-optional, typed and non-duplicative. They are not automatically fungible spendable currencies.
- D1 selected passive uptake remains exactly ATP-neutral. D2 strict homolactic v1 remains +2 abstract ATP per glucose-equivalent. These are definition-specific; neither is generalized to other routes.
- D3–D7 and supporting atomic operations have unresolved/route-specific energy effects. No generic zero, ATP cost, yield or surcharge is assumed.
- D8–D10 own process coordination, not ATP ledgers. Each underlying atomic operation owns its own energy effect and commits it atomically with its material effects under AUD-089.
- G1 must declare the founder's ATP reserve and provenance; G2 must map energy capabilities to physical realizers and bootstrap dependencies. D2's positive net yield does not prove a feasible first transaction.
- A quantitative total-energy claim requires a common energy basis and accounting for modeled material-associated energy, ATP, other explicit stores/potentials, boundary fluxes and dissipation/heat without double counting. Current R-type abstractions and D2 net ATP result do not support a complete thermodynamic proof.

G5-01–G5-20 are specified acceptance cases, **not executed**. No source identity, ATP costs/yields beyond D1/D2, reserve values, joule conversion, efficiency, heat quantity, thermodynamic proof, implementation, tests or empirical viability is approved. G2/G3/G4/G6 and G7 remain open; Step 0.1 remains in progress.

### AUD-110 — G6 lifecycle, structural loss, recovery and reproductive-failure closure audit

**Status:** Abstract lifecycle/failure contracts specified; causal triggers, recovery routes, reproductive strategy, growth metric and quantitative material/energy closure remain open. **Date:** 2026-12-03. **Authority:** Transformation Matrix Register §13.24.

G6 establishes these lifecycle boundaries:
- Physical material, functional status, structural organization and ownership are distinct. Loss of function is not material recovery; damage is not necessarily complete structural loss.
- Repair, replacement, controlled dismantling, deconstruction/recovery and causal loss/degradation are separate operations with explicit material and energy dispositions. Recovery credits only actually recovered compatible material.
- Every represented constituent receives an explicit retained, incorporated, recovered, coproduct/intermediate/residual, release/export or declared model-boundary disposition. No universal recovery fraction or silent material disappearance.
- D8–D10 coordinate workflows but own no material/energy ledger. Each underlying atomic operation has its own identity and AUD-089 commit.
- A later process failure does not roll back prior valid commits. Resume/retry uses committed state and idempotency identity; no duplicate effects or free cleanup.
- D9 keeps payload copying, R10 carrier synthesis/allocation, candidate construction, evaluation, establishment and failure disposition separate. Candidate failure does not automatically recover or erase resources.
- Parent persistence, division/partition and death are profile-specific reproductive-strategy outcomes. Descendants receive no founder initialization exception.
- D10 growth reads committed valid net functioning structural changes; its metric and individual/lineage scope remain profile-specific.

G6-01–G6-23 are specified acceptance cases, **not executed**. Causal loss triggers, recovery yields, route-specific energy, reproductive strategy, parent/offspring partition, growth metric, machinery and quantitative conservation remain open. No universal life cycle, cleanup, recovery fraction, ATP cost, implementation, tests or empirical viability is claimed. G2/G3/G4/G5 profile-specific closure and G7 executable validation remain open; Step 0.1 remains in progress.


### AUD-111 — G1–G6 cross-gate reconciliation and minimum-profile readiness (2026-12-03)

**Status:** Abstract cross-gate reconciliation complete; profile-specific closure and G7 readiness remain open. **Authority:** Transformation Matrix Register §13.25.

- No demonstrated contradiction was found among the approved G1–G6 abstract contracts. The remaining gap is a sufficiently populated, evidence-supported initial biological profile.
- The approved founder may be fully formed at time zero without a modeled prehistory. This is an initialization boundary, not a runtime exception, environmental biomass import, hidden inventory or conservation exemption. Descendants and all post-time-zero changes use ordinary operations and AUD-089.
- G1 manifest, G2 capability/realizer graph, G3 source/acquisition/processing routes, G4 synthesis/assembly recipes, G5 energy/reserve effects and G6 lifecycle/failure behavior must close for the operations the selected profile actually enables. They need not universally instantiate every optional route.
- Genuine G7 blockers are: a concrete versioned founder/environment manifest; capability-to-realizer closure for enabled operations; first-action feasibility; complete material/energy effects for enabled operations; explicit dispositions for enabled lifecycle/failure events; and executable schema/test mapping.
- D5-derived R6, every N/P/S source route, every D6/D7 target, R1/water acquisition, total-energy thermodynamics, R7 storage/mobilization, D10 growth and specific recovery routes are conditional on the selected profile and its enabled behaviors. They are not universal blockers merely because their details remain open.
- If reproduction is enabled, D9's payload/carrier separation, candidate construction/evaluation/establishment, failure disposition and parent/offspring ownership must close. A profile that does not enable reproduction cannot claim to have demonstrated a reproducing/evolving lineage.
- XG-01–XG-20 are specified acceptance cases, **not executed**. No implementation, tests, CI, simulation, empirical viability or quantitative conservation proof is claimed.

**Explicit user decisions still required before detailed profile recipes/calibration:** (1) whether the first executable milestone must include reproduction or may first validate a viable founder's baseline operations; (2) reference biological lineage/context or scientifically constrained synthetic phenotype; (3) reproductive strategy if reproduction is in scope; and (4) ATP/E-only operational closure versus broader quantitative total-energy/thermodynamic accounting. The audit itself does not select exact compounds, recipes, machinery, coefficients, ATP values, kinetics or capacities.


### AUD-112 — Two-milestone executable organism and reproductive-lineage plan (2026-12-03)

**Status:** Development sequence approved; milestone contracts recorded. **Authority:** Transformation Matrix Register §13.26.

- **M1 — Baseline executable organism:** fully formed founder at time zero; explicit G1 manifest and environment; G2 closure for enabled capabilities; selected G3/G4 material routes; G5 reserve and per-operation energy closure; at least one real post-time-zero material/energy-changing operation; and at least one D8-coordinated baseline maintenance action. All underlying operations use AUD-089 atomic commits. M1 does not claim reproduction or an evolving lineage.
- **M2 — Reproductive lineage:** extends a validated M1 profile with an explicitly selected reproductive strategy; D9 payload copying, distinct physical R10 carrier synthesis/allocation, candidate construction/evaluation/establishment, candidate failure disposition, parent/offspring ownership and interruption/retry/idempotency. Descendants have no founder exception.
- D10 growth, unused D5/D6/D7 pathways, R7 storage/mobilization, unused lifecycle routes and broad thermodynamic modeling remain optional unless required by the selected phenotype. Unknown required energy/material effects are not treated as zero.
- M1 promotion requires a concrete versioned founder/environment manifest, enabled capability closure, executable material/energy transactions, first-action reserve feasibility, a validated D8 maintenance action, failure/retry/idempotency coverage and recorded actual test outcomes. Schema validation or abstract coherence alone is insufficient.
- M2 promotion requires successful descendant establishment under explicit criteria, complete candidate failure and parent/offspring dispositions, closed D9 dependencies, preserved M1 regression results and actual executed acceptance tests.
- M1/M2 scope and exit criteria are documented in Matrix §13.26. No implementation, tests, simulation, viability or evolutionary result is claimed.

**Next profile decisions:** reference biological lineage/context or scientifically constrained synthetic phenotype; exact M1 baseline operation set and viability/maintenance claims; M1 ATP/E-only operational accounting versus broader quantitative energy model; and (for M2) reproductive strategy. No exact chemistry, machinery, recipe, coefficient, kinetic parameter or ATP value is chosen by AUD-112.


### AUD-113 — Reference-guided synthetic unicellular phenotype selection (2026-12-03)

**Status:** Design direction approved; phenotype specification pending. **Authority:** Transformation Matrix Register §13.27.

- M1/M2 will use a scientifically constrained synthetic unicellular phenotype. Maximum evolutionary flexibility is a primary design objective; no single extant species is the fixed blueprint.
- Natural organisms provide evidence-bearing reference mechanisms, capability alternatives, trade-offs and evolutionary examples. Reference systems include *Escherichia coli* (metabolic/regulatory adaptation and long-term evolution), *Saccharomyces cerevisiae* (eukaryotic organization and life-cycle mechanisms), *Chlamydomonas reinhardtii* (photosynthesis, motility and experimentally observed multicellular transition), and *Dictyostelium discoideum* (motility, signaling and conditional aggregation), alongside broader microbial diversity.
- Cross-taxon combinations are allowed only after explicit compatibility analysis across cell architecture, membranes/compartments, material and energy routes, regulation, machinery, inheritance and lifecycle. Real mechanisms do not become compatible merely because each exists in nature.
- Capabilities and physical realizers remain modular and profile-configurable. Use alternative realizers where supported; expose biologically defensible heritable parameters and trade-offs without assuming every parameter is independently mutable or unconstrained.
- No free novelty or accounting exemption: post-t0 changes obey AUD-089 and material, energy, ownership, provenance and structural invariants. Founder remains a declared fully formed time-zero state only.
- Each adopted mechanism needs an evidence record: reference/context, abstraction, realizer/machinery, dependencies, material/energy effects, compatibility, trade-offs, heritable parameters and evidence status.
- Exact cell architecture, metabolic repertoire, photosynthesis, motility, reproductive strategy, recipes, machinery, coefficients and energy values remain undecided. No viable synthetic organism or evolutionary result is claimed.
- Next work: comparative reference-mechanism catalogue, candidate capability modules/alternatives, compatibility/dependency matrix, then minimum coherent M1 phenotype proposal.


### AUD-114 — Comparative reference-mechanism catalogue (2026-12-03)

**Status:** Initial evidence-backed catalogue established; compatibility analysis and M1 selection remain open. **Authority:** Transformation Matrix Register §13.28.

- Natural reference systems are compared by capability, not used as fixed organism blueprints. The initial catalogue covers metabolic innovation, metabolic switching, sensing, motility, photosynthesis, compartmentalization, envelope architecture, dormancy, horizontal gene transfer, aggregation/multicellularity and lifecycle strategies.
- *E. coli* long-term evolution demonstrates historical contingency, metabolic innovation and ecological feedback; prior adaptations can potentiate or constrain later innovation.
- Facultative bacterial metabolism demonstrates condition-dependent switching among respiration/fermentation modes, with route-specific redox, substrate and energy requirements.
- Bacterial chemotaxis and *Chlamydomonas* phototaxis/motility demonstrate distinct sensing-to-effector architectures; bacterial rotary flagella and eukaryotic cilia/flagella are not interchangeable.
- *Chlamydomonas* demonstrates unicellular photosynthesis, chloroplast organization, flagellar motility and heterotrophic growth under some conditions. Photosynthesis remains optional and carries substantial machinery/compartment dependencies.
- Eukaryotic yeast/algal compartmentalization and bacterial/archaeal envelope diversity show that cellular architecture is a foundational compatibility decision. Bacterial/eukaryotic G3P ester-linked membrane chemistry and archaeal G1P ether-linked chemistry are not plug-compatible recipes.
- *Bacillus subtilis* sporulation is a costly, regulated developmental program; dormancy/persistence strategies must remain mechanism-specific rather than a generic pause state.
- Bacterial horizontal gene transfer is widespread but not automatically adaptive or successfully integrated; it remains a possible later module, not a substitute for D9 vertical inheritance.
- *Dictyostelium* and volvocine algae demonstrate distinct forms of aggregation, coordination and transitions toward multicellularity. These are optional later capabilities, not M1 requirements.
- Maximum evolutionary flexibility does not mean maximum initial complexity. M1 should use a coherent minimum enabled set while preserving validated routes for later acquisition, modification, loss and replacement of capabilities.
- AUD-114 does not select cell architecture, membrane chemistry, organelles, metabolism, photosynthesis, motility, dormancy, gene transfer, aggregation, reproduction or exact recipes/parameters. No synthetic phenotype viability is claimed.
- Next: build an architecture compatibility matrix and candidate M1 phenotype proposal, documenting alternative realizers, shared prerequisites, incompatibilities, material/energy dependencies and heritable degrees of freedom.


### AUD-115 — Cell-envelope and internal-architecture compatibility matrix (2026-12-03)

**Status:** Architecture alternatives and dependency bundles compared; no architecture selected. **Authority:** Transformation Matrix Register §13.29.

- Cell envelope and internal organization are separate but coupled decisions. Prokaryotes can possess protein-based and membrane-based compartments; compartmentalization is a spectrum, not a binary prokaryote/eukaryote distinction.
- Envelope families compared: bacterial monoderm, bacterial diderm, archaeal-type, specialized mixed/hybrid lipid, and eukaryotic plasma-membrane systems.
- Internal organization compared: predominantly cytosolic, protein-based compartments, internal membrane compartments, complex eukaryotic endomembrane/nuclear systems, and endosymbiotic organelles.
- Bacterial/eukaryotic G3P ester-linked and archaeal G1P ether-linked lipid systems have distinct default biosynthetic architectures. Specific bacteria demonstrate archaeal-like ether-lipid synthesis alongside bacterial lipids; mixed membranes are a real but machinery-dependent exception, not plug-and-play compatibility.
- Motility, energy conversion, membrane protein insertion, transport, wall assembly, protein targeting, information inheritance, division and organelle inheritance must be checked as integrated interfaces.
- No envelope or internal-organization family is selected. A complete architecture bundle must be compared against M1's enabled capabilities and transaction set before selection.
- No implementation, viability or evolutionary result is claimed.


### AUD-116 — Candidate M1 cellular architecture bundles (2026-12-03)

**Status:** Candidate bundles compared; recommended direction presented for user decision. **Authority:** Transformation Matrix Register §13.30.

- Compared a monoderm lactic-acid-bacterium-like heterotroph, a diderm facultative bacterial heterotroph, a compartmentalized unicellular eukaryote, an archaeal-type heterotroph and a defined hybrid/mosaic architecture.
- Candidate A (monoderm lactic-acid-bacterium-like heterotroph) has the strongest direct reference alignment with the approved D1–D3 glucose/homolactic-fermentation/lactate path. *Lactococcus lactis* informs homolactic fermentation and conditional metabolic shifts; *Lactiplantibacillus plantarum* informs strain-level metabolic and carbohydrate-use cassette diversity.
- Candidate A is recommended as the M1 starting architecture direction, not as a claim of maximal universal evolvability. It keeps initial architecture bounded while preserving explicit routes for later pathway, regulation, transport, stress-response, motility and other capability changes.
- Eukaryotic architecture offers different avenues for organelle specialization, cytoskeletal motility, sexual cycles and multicellularity but imposes a larger initial dependency/maintenance burden. Diderm and archaeal options remain viable alternatives with distinct machinery requirements.
- User approval is required before selecting Candidate A and populating the G1 founder manifest. No exact strain, wall chemistry, environment, recipe, machinery or viable phenotype is selected; no implementation or simulation is claimed.


### AUD-117 — M1 starting architecture selected (2026-12-03)

**Status:** APPROVED by explicit user decision. **Authority:** Transformation Matrix Register §13.31.

- Selected Candidate A as the M1 starting direction: a synthetic monoderm, lactic-acid-bacterium-like heterotroph with a glucose/homolactic baseline and an extensible heritable metabolic/regulatory repertoire.
- Natural references inform mechanisms, not an exact adopted species/strain or an indiscriminate combination of traits: *Lactococcus lactis* for homolactic fermentation/conditional metabolic shifts; *Lactiplantibacillus plantarum* for strain-level metabolic and carbohydrate-use diversity.
- Approval is limited to the broad architecture direction. Exact membrane lipid chemistry, wall/surface-layer chemistry, founder contents, environment, machinery, recipes, coefficients, energy costs, optional capabilities and reproductive strategy remain open.
- The starting bundle must be internally coherent across membrane, compatible wall/surface layer, information/translation, organization, energy conversion, transport, division and maintenance as enabled. D1–D3 remain intended baseline abstractions; their concrete biological realizers and full accounting are not yet closed.
- M1 still requires a defined D8 maintenance action, first-transaction energy feasibility, profile-specific G1–G6 closure and executed G7 validation. Reproduction remains M2.
- Evolutionary flexibility means heritable/selectable alternatives and viable transition routes, including gain, modification, loss, replacement and specialization—not arbitrary incompatibility or maximal initial complexity.
- Next: specify the evidence-backed monoderm envelope/wall bundle, then minimum environment and enabled D1–D3 routes, G2 realizers, selected G3/G4/G5/G6 dependencies, and only then populate the G1 founder manifest.
- No exact species/strain, viable phenotype, implementation, simulation or test result is claimed.


### AUD-118 — Candidate A envelope/wall reference bundle (2026-12-03)

**Status:** Evidence review complete; conservative bundle recommended, pending user confirmation. **Authority:** Transformation Matrix Register §13.32.

- Recommended core: one bacterial-type cytoplasmic membrane using a glycerophospholipid/ester-linked-fatty-acyl reference class, surrounded by an external peptidoglycan sacculus.
- Wall-associated polymers/proteins are variable rather than universal. LTA is a leading optional accessory; WTA is not mandatory. Capsule/exopolysaccharide, S-layer, pili, flagella and specialized surface proteins remain optional modules.
- No diderm outer membrane, LPS, periplasm, internal membrane organelle or specialized compartment by default; predominantly cytosolic organization for the initial profile.
- Membrane lipid composition is a plausible regulated/heritable degree of freedom, but composition ranges and compatible transitions need evidence and complete material/energy accounting.
- PG wall growth/maintenance requires precursor production, membrane-linked intermediates and transport, polymerization/crosslinking, controlled hydrolase remodeling, and coordination with membrane growth/division. D8 repair cannot be a free status change.
- Critical open matrix issue: R8 must not be assumed to equal peptidoglycan. PG precursor functional-pool mappings and the G4 representation of PG wall construction remain unresolved; D6 R8 and D7 external-support assembly do not automatically close this route.
- User confirmation requested for the bounded reference bundle. No exact chemistry, strain, recipe, ATP cost, founder contents, viability, implementation or test result is approved/claimed.
- Evidence references are listed in Matrix §13.32.8.


### AUD-119 — Candidate A envelope/wall reference approved (2026-12-03)

**Status:** APPROVED. **Authority:** Transformation Matrix Register §13.33.

- Approved one bacterial-type cytoplasmic membrane, external peptidoglycan sacculus and predominantly cytosolic organization as the M1 envelope reference bundle.
- Accessory wall polymers/proteins remain variable; LTA is a leading optional accessory and WTA is not mandatory. No diderm outer membrane, LPS, periplasm, internal membrane organelle or specialized compartment by default.
- Exact membrane/PG chemistry and machinery remain open. PG is not R8 and requires its own precursor, carrier, translocation, polymerization/crosslinking and remodeling route. D8 repair must use explicit AUD-089 accounting.
- No viability, implementation, simulation or test result claimed.


### AUD-120 — Minimum M1 environment proposal

**Status:** APPROVED as the bounded M1 environmental direction under AUD-121. **Authority:** Transformation Matrix Register §§13.34–13.35 and explicit user approval on 2026-12-03.

- Recommended environment class: controlled aqueous, chemically defined, low-oxygen/anaerobic baseline; glucose as D1/D2 fermentable substrate; water and inorganic ions; chemically defined abiotic N/P/S source candidates; only those anabolic precursors, vitamins and cofactors required by selected genotype/machinery.
- Avoid complex extracts (yeast extract, peptone, casein, lysate) and external biomass/detritus/waste. Chemically defined organic compounds require explicit abiotic provenance. No assumed external ecosystem.
- Do not hard-code *L. lactis* strain auxotrophies. Defined-medium evidence shows strain-dependent amino-acid/vitamin requirements; the synthetic genotype may encode alternative biosynthetic capacity, subject to machinery and energy closure.
- Strict homolactic fermentation is the intended baseline; oxygen-dependent respiration, photosynthesis, motility, HGT, dormancy and reproduction are not enabled by this environmental proposal.
- Peptidoglycan requires specific amino-sugar and peptide precursors, membrane lipid carrier, translocation and polymerization/crosslinking; it is not supplied merely by glucose or R8. Exact precursor route and ATP coupling remain open.
- Explicit gaps: R1 water acquisition/ownership; exact N/P/S source species and D4/D5 routes; PG precursor and membrane lipid source routes; amino-acid/protein and vitamin/cofactor supply; lactate/pH boundary; G5 reserve and first-transaction/first-repair feasibility; G2/G6 transport and maintenance machinery.
- User approved the environmental class and intended baseline modes only under AUD-121. Exact compounds, concentrations, pH, temperature, recipes and nutrient requirements remain undecided. No growth medium, viable organism, implementation or tests claimed.
- Evidence: Jensen & Hammer 1993 (PMCID PMC195913); van Niel & Hahn-Hägerdal 1999; Bolotin et al. 2001 (PMCID PMC311110); Chapot-Chartier & Kulakauskas 2014 (PMCID PMC4155827); Typas et al. 2012 (PMCID PMC3282409).


### AUD-121 — Approval of the minimum M1 environmental envelope (2026-12-03)

**Status:** APPROVED. **Authority:** explicit user approval of the AUD-120 environmental proposal; Transformation Matrix Register §13.35.

- Approved a controlled, aqueous, chemically defined, low-oxygen/anaerobic M1 environment.
- Glucose is the selected primary fermentable substrate for the existing D1 uptake and strict homolactic D2 baseline.
- Water and inorganic ions/salts are present as environmental classes, but environmental availability does not silently create organism-associated or intracellular inventory. R1 water acquisition/ownership remains an explicit open interface.
- N/P/S shall come from chemically defined abiotic source candidates; exact source species/speciation, D4/D5 routes, products and complete constituent disposition remain open.
- Amino acids, anabolic precursors, membrane-lipid precursors, vitamins and cofactors may be supplied only as justified by the selected genotype/machinery and with explicit abiotic provenance and material/energy accounting. No particular natural *Lactococcus* strain's auxotrophies are imposed on the synthetic organism.
- pH, buffer capacity, temperature, osmolarity/ionic strength and water activity remain profile parameters, with no numerical values or unlimited buffer/product sink approved.
- Complex biological extracts, lysates, external biomass, detritus and biological waste remain excluded as default environmental nutrient sources under EVO-MAT-002.
- Intended M1 modes: glucose uptake, strict homolactic fermentation, configurable lactate retention/export, water/ion availability, and selected precursor acquisition/synthesis only after route closure. A material- and energy-accounted D8 maintenance action remains required for M1 exit; its feasibility is not established by this approval.
- Oxygen-dependent respiration, photosynthesis, alternative fermentation products, motility-driven nutrient search, HGT, dormancy/sporulation, external biological feeding, reproduction and D10-dependent growth are not enabled by this M1 decision.
- Exact nutrient compounds, concentrations, recipe, pH, temperature, genotype-specific nutrient requirements, ATP costs/yields, growth, repair, viability, implementation and tests are not established.
- Next priority: define the R1 water interface, separating environmental availability, organism-associated water, membrane exchange/transport, volume/osmotic consequences and transaction accounting. Do not create a hidden pool or assume all water exchange is energy-free.


### AUD-122 — R1 water ownership, membrane exchange and osmotic interface (2026-12-03)

**Status:** APPROVED by user on 2026-12-04. The bounded M1 ontology, ownership boundary and passive bidirectional membrane-exchange operation are accepted; quantitative physics and calibration remain open. **Authority:** Transformation Matrix Register §13.36; EVO-MAT-001; EVO-CONFIG-001; approved environment integration addendum; AUD-089, AUD-107, AUD-119 and AUD-121.

- Environmental water remains a locally quantified environmental material. It is not an environmental R1 pool. R1 remains the organism-owned functional water pool supporting reaction-medium and transport/processing functions.
- Preserve the approved environment policy: water availability is physical water quantity; organism membrane/capabilities govern accessibility; do not add a separate environmental accessibility field or automatic footprint-wide pooling.
- The selected monoderm architecture exchanges water across its cytoplasmic membrane. The external PG sacculus constrains turgor and cell-volume mechanics; it is not a second selective membrane or water compartment.
- Evidence supports osmotically driven water flux across bacterial cytoplasmic membranes and effects on cell hydration, volume, turgor and wall integrity. A water-permeable aquaglyceroporin has been characterized in *Lactococcus lactis*; it is an optional plausible channel mechanism, not a mandatory founder feature.
- Recommend a supporting atomic operation mvs.water.passive_membrane_exchange for bidirectional passive water flux, with net direction driven by the transmembrane water-potential/osmotic gradient. This must not overload glucose-specific D1 or N/P/S-specific D4, create a new R-type/D-category, or bypass the shared transformation engine.
- For this passive exchange only, direct ATP delta is zero; this does not assert zero total-energy transfer if mechanical work, turgor storage or dissipation is modeled. ATP/ion-gradient use associated with compatible-solute or ion regulation is separate and route-specific. *L. lactis* OpuA-mediated glycine-betaine uptake is a documented ATP-dependent solute-regulation example, not water pumping.
- Every post-t0 influx debits local environmental water and credits R1 by equal quantity; efflux debits R1 and credits the local environment. Each is an atomic AUD-089 transaction. Initial G1 quantities require no prehistory; closed-world exchange conserves finite total water.
- R1 quantity is not identical to cell volume. Water, solute state, membrane permeability, PG mechanics, turgor and volume are coupled but must not be duplicated or assigned arbitrary independent values.
- Exact water quantity basis, source phase, water-activity/osmotic equation, permeability and flux coefficients, time integration, membrane-area scaling, founder R1/environment quantities, turgor/volume limits and optional osmoregulatory machinery remain unresolved.
- Recommended approval scope is limited to the ontology, passive bidirectional exchange operation and ownership/accounting boundaries. Numerical physics, founder values, exact medium, optional channels and active osmotic regulation remain undecided. No quantitative conservation proof, viability, implementation or tests claimed.
- Acceptance cases R1-01–R1-18 are specified in Matrix §13.36.9 and have not been executed.
- Evidence references: Foster et al. 2024 (PMCID PMC11332354; DOI 10.1128/mmbr.00181-23); Bremer & Krämer 2019 (DOI 10.1146/annurev-micro-020518-115504); Froger et al. 2001 (DOI 10.1099/00221287-147-5-1129); van der Heide & Poolman 2000 (PMCID PMC16506; DOI 10.1073/pnas.97.13.7102); Chapot-Chartier & Kulakauskas 2014 (PMCID PMC4155827).


## 2026-12-04 approval — EVO-WORLD-002 uniform patch depth and stacked 3D world

**Status: ESTABLISHED.** Every individual patch has the same invariant world-configured depth h. Three-dimensional space is represented by stacking uniform-depth patches vertically. Patch identity extends to (q,r,k), with axial (q,r) coordinates and discrete layer index k. Different horizontal columns may contain different counts of explicitly present patches, so local vertical extent is represented by stack count rather than by a variable depth field on each patch. Each patch volume is V=A·h, where A=(√3/2)d².

The initial single-cell MVS uses one patch depth in each configured horizontal column; one patch depth is sufficient for the initial ecosystem. This is not a permanent one-layer ceiling. Six axial-hex neighbors remain lateral neighbors within a layer. Explicitly present patches directly above/below at the same (q,r) are vertical neighbors. No implicit patch creation or wraparound is permitted. Vertical adjacency does not imply automatic transport or pooling.

**Supersession:** EVO-WORLD-002 supersedes the 2026-12-02 approval's continuous nonuniform per-patch bathymetric depth field and its 2D-only aggregated-column representation. The approved high-level connected-water equalization by water-surface elevation remains a target, but its discrete-layer reconciliation is open. Bed datum, water-surface derivation, partial top-patch fill, vertical/lateral flow laws, rates, wetting/drying, and numerical integration remain undecided. This does not authorize hydrodynamic runtime implementation.

Uniform h is a world-geometry invariant, not a per-patch genome trait. This approval does not establish organism-driven layer creation or genome control of layer count. Numerical h/d, column gap/overhang rules, differing layer footprints, cross-layer movement/transport/collision/boundary rules, persistence migration and computational scaling remain open. See [EVO-WORLD-002 decision](EVO-WORLD-002-UNIFORM-PATCH-DEPTH-STACKED-LAYERS.md). No implementation, tests, calibration or empirical viability are claimed.


### AUD-123 — Approval of AUD-122 R1 water interface (2026-12-04)

**Status:** APPROVED. **Authority:** User approval recorded 2026-12-04; Transformation Matrix Register §13.36; AUD-122.

The user approved the AUD-122 recommendation. The following are now established M1 architectural decisions:

- Environmental water remains a locally quantified environmental material; it is not an environmental R1 pool.
- R1 remains the organism-owned functional water pool.
- Add the supporting atomic operation **mvs.water.passive_membrane_exchange** for bidirectional passive water exchange across the cytoplasmic membrane, with net direction driven by the transmembrane water-potential/osmotic gradient.
- Influx debits local environmental water and credits R1 by equal quantity; efflux debits R1 and credits the local environment by equal quantity. Post-initialization exchanges are atomic AUD-089 transactions.
- Direct ATP effect of passive water passage is zero. This does not assert zero total-energy transfer if mechanical work, turgor storage or dissipation is represented. Solute/ion-based osmotic regulation remains separately accounted.
- The cytoplasmic membrane is the selective barrier. The PG sacculus mechanically constrains turgor and volume; it is not a second selective membrane.
- Finite membrane water permeability is a structural property. Aquaporins/aquaglyceroporins are optional evolutionary realizers, not required founder machinery.
- No new R-type, D-category or transformation engine is introduced. The operation uses the existing shared transformation/transaction architecture.

**Explicitly unresolved:** water quantity basis, derived water-activity/osmotic relation, flux law, permeability and area scaling, time integration, founder R1/environment quantities, cell-volume/turgor/PG mechanics, osmotic viability limits, optional channels and active solute/ion regulation. These must be closed before numerical simulation or viability claims that depend on them.

Acceptance cases R1-01–R1-18 remain specified but unexecuted. Approval is architectural; it does not claim implementation, quantitative calibration, test passage or organism viability.

## AUD-124 — Supporting atomic operation contract: mvs.water.passive_membrane_exchange

**Status:** Specification-level contract recorded; no implementation or tests claimed. Extends approved AUD-122/AUD-123 without changing their decision scope.

- Canonical ID/version: mvs.water.passive_membrane_exchange v1. Supporting atomic material-transfer operation under AUD-086–089; not a new D-category, R-type or process coordinator.
- Operates between one identified local environment patch's environmental-water inventory and one organism-owned R1 inventory. No environmental R1 pool, separate accessibility scalar, or footprint-wide pooling.
- Request identifies operation/version, stable request and idempotency identity, organism, local patch, water material, R1 pool, cytoplasmic-membrane identity/version and condition/permeability, contact boundary/extent, profile version, state snapshot/version, provenance, and evaluation interval/extent on a declared quantity/time basis. Request is intent only and cannot mutate or reserve resources.
- Evaluator reads a consistent snapshot and uses the profile's explicitly versioned physical model plus relevant local water quantity, R1 quantity, membrane integrity/permeability/contact area, derived transmembrane water-potential gradient, represented solute state, capacities and enabled volume/turgor constraints.
- Signed net transfer q: positive environment→R1; negative R1→same local patch; zero no net transfer. Nonzero passive direction agrees with modeled water-potential gradient. Zero gradient/permeability means zero net flux. Contract v1 records net flux only.
- No flux equation is selected. Missing validated physical relation, units or required state yields unresolved/not evaluable; no invented transfer quantity.
- Influx bounded by local environmental availability and R1 capacity; efflux bounded by R1 availability and modeled local environmental capacity. No overdraw, overflow, or implicit infinite capacity.
- Atomic equal-quantity transfer: influx debits environment and credits R1; efflux debits R1 and credits same local patch. No conversion, synthesis, destruction or other R-pool credit. Bound/chemically incorporated water is not free inventory simultaneously.
- Direct ATP delta is exactly zero. This does not imply zero total-energy transfer; represented mechanical work, turgor storage or dissipation must be separately accounted atomically under the relevant energy model.
- Outcomes: accepted, rejected, deferred, unresolved. Non-accepted outcomes have no debit, credit, partial transfer or implicit reservation. Stale snapshots are reevaluated; commit-time validation prevents overdraw/capacity races; same idempotency key cannot duplicate effects.
- Result records signed realized amount and basis, source/destination, membrane/profile/physical-model/state versions, exact material effects, ATP delta, any modeled non-ATP energy effects, provenance, outcome/reason and commit identity/version.
- D8 may coordinate membrane maintenance but does not own this operation's inventories; D8–D10 remain coordinators. Membrane permeability/area/regulation and optional channels may evolve subject to biological/accounting constraints. Active ion/compatible-solute regulation remains separate.
- Adds acceptance cases R1-19–R1-27 to existing R1-01–R1-18. All 27 are specified, **not executed**.
- Unresolved: quantity units, water-activity/osmotic relation, flux law, permeability/area scaling, temperature/time integration, calibration, founder/environment quantities, cell-volume/turgor/PG mechanics and quantitative energy coupling. No implementation, test passage, quantitative conservation proof, simulation or viability claim.

## AUD-125 — M1 peptidoglycan synthesis, sacculus assembly and maintenance pathway audit

**Status:** Evidence-based pathway architecture and interface gaps documented; no exact PG chemotype or implementation approved.

- PG is a composite glycopeptide mesh of alternating GlcNAc/MurNAc glycan strands and peptide stems/cross-links. It surrounds the cytoplasmic membrane, supports shape and helps resist turgor/osmotic lysis. It is not a selective membrane and cannot be represented by R8 structural carbohydrate alone.
- General pathway: cytoplasmic UDP-GlcNAc/UDP-MurNAc-peptide precursor synthesis (MurA/B, MurC–F and lineage-specific racemases/ligases/side-chain enzymes); membrane carrier loading (MraY → Lipid I; MurG → Lipid II); membrane translocation (appropriate flippase, with MurJ/FtsW as distinct references); extracytoplasmic glycan polymerization and peptide cross-linking (PBPs and, in compatible systems, SEDS polymerase plus partner bPBP); lipid-carrier recycling; controlled hydrolase/tailoring/remodeling.
- LAB chemotypes vary. *L. lactis* commonly uses an L-Lys stem position-three residue and D-Asp interpeptide bridge; *Lactiplantibacillus plantarum* is a contrasting reference with meso-DAP and direct cross-linking in described systems. Terminal stem residues and glycan/peptide modifications also vary. These are lineage-specific alternatives, not a menu to combine indiscriminately.
- D4/D5 do not automatically supply PG precursors. Every source-to-precursor path requires validated acquisition/processing or explicit G1 founder inventory.
- Current D6 target classes R3/R5/R10/R7/R8 do not include a complete PG precursor pool; R8 is insufficient. No new R-type is created. Resolve precursor identities/mappings explicitly rather than silently crediting R pools.
- Current D7 external-support target interface is not chemically sufficient to represent PG. A PG-specific D7 target/assembly interface is required, extending the target-specific contract without creating a new transformation category or double-counting R8.
- Reusable undecaprenyl-phosphate carrier must have explicit synthesis, activation, loaded/unloaded, translocation, release and recycling states. It cannot be duplicated or treated as consumed once per repeat unit.
- D8 coordinates precursor supply, localized PG synthesis, hydrolase remodeling, repair, replacement and dismantling through distinct underlying atomic commits. Released fragments are not automatically recoverable free material; only identified, actually recovered products are credited.
- Route-specific ATP/energy effects must be accounted. Mur ligation includes ATP-dependent steps; no generic ATP cost per repeat or silent zero cost is approved.
- Founder may start with a completed PG sacculus at G1. Post-t0 repair/expansion and all descendant changes use ordinary operations/AUD-089.
- Proposed acceptance cases PG-01–PG-15 are specified, **not executed**.
- Next sequence: choose one coherent chemotype; close precursor supply and ownership; define carrier lifecycle; choose compatible flippase/polymerase/cross-linking/hydrolase machinery for M1 morphology; extend D7 PG assembly target; close D8/energy/constituent accounting.
- Unresolved: exact chemotype, precursors and D4/D5/D6 mappings, enzyme inventory, carrier chemistry/quantities, D7 contract, ATP coefficients, kinetics, geometry, wall thickness and mechanical parameters. No implementation, tests, simulation or viability claim.

**Evidence references:** Delcour et al. 1999, PMID 10532377; Chapot-Chartier & Kulakauskas 2014, PMCID PMC4155827; Chapot-Chartier & Kulakauskas 2020, PMCID PMC7476776; Rohs & Bernhardt 2021, DOI 10.1146/annurev-micro-020518-120056; Kahne & Ruiz 2022, DOI 10.1021/acs.chemrev.1c00773; Galinier et al. 2023, PMCID PMC10216114; Terrak & Kerff 2025, DOI 10.1128/mmbr.00070-25.


### AUD-126 — M1 peptidoglycan chemotype reference target (2026-12-04)

**Status:** The *Lactococcus lactis*-like reference anchor is approved for M1 design. The detailed chemotype bundle is proposed for explicit user review; it is not yet an approved exact strain, genotype, complete recipe, or executable pathway.

**Proposed coherent reference bundle**
- Glycan: alternating GlcNAc–MurNAc backbone with peptide stems on MurNAc.
- Stem reference: L-Ala–gamma-D-Glu–L-Lys–D-Ala–D-Ala. D-Glu versus amidated D-isoglutamine state remains to be selected.
- Cross-bridge: D-Asp attached to the epsilon-amino group of position-3 L-Lys and connecting to D-Ala position 4 of a neighboring stem. D-Asp amidation to D-Asn is a documented *L. lactis* modification; extent is a declared profile property, not a fixed universal percentage.
- D-Ala–D-Ala is the reference terminal dipeptide. Do not import D-Ala–D-Lac, mDAP-direct, L-Orn, or L-Ala-oligomer bridge alternatives without selecting and auditing a different coherent chemotype.
- O-acetylation, N-deacetylation, additional amidation, cross-link density, strand length, and wall thickness remain optional or unresolved; no numerical values or mandatory founder modifications are selected.

**Required precursor classes:** UDP-GlcNAc; UDP-MurNAc-pentapeptide; L-Ala, D-Glu/D-iGln, L-Lys, D-Ala and D-Ala–D-Ala; D-Asp and any selected amidation inputs; undecaprenyl-phosphate carrier; and substrates/cofactors for any enabled modifications. Reference functions include Glm-family UDP-GlcNAc supply, MurA/MurB and MurC–MurF, D-Ala racemase/ligase, RacD/AslA-type D-Asp bridge production/attachment, MraY/MurG lipid I/II formation, compatible translocation/polymerization/cross-linking, and carrier recycling. This is a reference pathway, not a selected gene/enzyme inventory.

**Compatibility rules:** Do not mix the L-Lys/D-Asp bridge with mDAP-direct, L-Orn, L-Ala oligomer-bridge, or D-Lac terminal chemotypes as if they were interchangeable options. Enzyme specificity, stereochemistry, bridge timing, morphology, and precursor availability must agree. No complete natural strain genome, auxotrophy set, or accessory wall system is adopted.

**Accounting and architecture:** PG remains a composite structure-owned glycopeptide, not R8. No PG precursor is silently credited to an R-pool. Each precursor must have a closed D4/D5/D6 supply route or explicit G1 founder inventory. Undecaprenyl carrier is reusable and must have explicit loaded/translocated/released/recycled states without duplicate ownership or per-repeat consumption. A PG-specific D7 assembly target is required; D8 coordinates separately committed synthesis, insertion, remodeling, repair, replacement, and turnover operations. Material, constituent, ATP, and modeled energy effects follow AUD-089.

**Open:** exact D-Glu/D-iGln state; D-Asp/D-Asn amidation extent; modifications; precursor source chemistry and D4/D5/D6 mappings; carrier lifecycle; exact enzyme/gene set and localization; D7/D8 contracts; energy coupling; kinetics; morphology/mechanics; executable validation.

Proposed acceptance cases PG-16–PG-24 extend PG-01–PG-15; all are specified, not executed. No implementation, tests, simulation, or viability claim is made.

**Evidence:** Chapot-Chartier & Kulakauskas 2014 (PMCID PMC4155827; DOI 10.1186/1475-2859-13-S1-S9); Chapot-Chartier & Kulakauskas 2020 (PMCID PMC7476776); Bellais et al. 2009 (PMCID PMC2681893; DOI 10.1128/JB.00126-09); *L. lactis* precursor adaptation study (PMCID PMC2911304); Galinier et al. 2016 (PMCID PMC4900277).


### AUD-127 — Coarse-grained biological representation and adaptive simulation resolution (2026-12-04)

**Status: APPROVED.** EvoSim2.0 is a coarse-grained, functionally explicit, spatially economical biological simulation—not a molecule-by-molecule or molecular-dynamics simulation by default.

- Proteins/enzymes are represented primarily as functional machinery/capability realizers with only consequential aggregate properties (e.g. abundance/capacity, activity, condition, regulation, dependencies, and localization class). Individual protein molecules and coordinates are not instantiated by default.
- Lipids and metabolites are represented as typed aggregate material quantities/pools or explicit intermediate states where chemical identity affects compatibility, pathway order, or conservation. Individual molecules are not tracked by default.
- Membranes are aggregate structural interfaces with composition and relevant functional properties. PG and other polymers are aggregate organized structures with composition, integrity, architecture/mechanical properties and functional state. Individual lipids, glycan strands, peptide stems and cross-links are not spatially instantiated by default.
- The cell is represented through meaningful coarse-grained structures and interfaces. Molecular spatial coordinates, organelles, compartments or subcellular gradients are added only where the selected profile includes them and they materially affect outcomes.
- Existing organism/patch spatial representation remains meaningful; it does not imply intracellular molecular-scale spatial simulation.
- Refine resolution only where a concrete modeled outcome cannot be represented faithfully at the current level. Any refinement must state why aggregate representation is insufficient, the minimum additional state/space needed, its material/energy/ownership consequences, computational cost and validation criteria. Prefer the least detailed adequate representation.
- Coarse-graining does not relax chemical compatibility, constituent conservation, material ownership, energy accounting, dependencies, resource limits, or viable evolutionary transitions. Named chemical species and enzymes establish typed material identities and functional roles, not a requirement for per-molecule objects.
- Heritable variation may affect aggregate machinery capacity/activity/regulation, selectivity, pathway configuration, membrane and wall properties, and alternative realizers without requiring molecular instantiation. Resolution can be selectively refined or simplified and is not a permanent ceiling.

**AUD-126 approval:** The detailed M1 *Lactococcus lactis*-like reference bundle is APPROVED: GlcNAc–MurNAc glycan; L-Ala–gamma-D-Glu–L-Lys–D-Ala–D-Ala stem reference; D-Asp bridge on position-3 L-Lys; D-Asp-to-D-Asn amidation as an explicit variable; D-Ala–D-Ala terminal reference. This is a coarse-grained chemical/structural specification, not a requirement to instantiate every PG repeat or molecular coordinate. Exact strain, modification rules, precursor routes, enzyme inventory, carrier lifecycle, energy, geometry and kinetics remain open.

No molecular-dynamics layer, exact genome/enzyme inventory, quantitative pathway parameters, implementation, tests, simulation, or viability result is approved or claimed by this decision.


### AUD-128 — M1 coarse-grained state and representation architecture (2026-12-04)

**Status: APPROVED.** Operationalizes AUD-127 across M1 subsystems without changing previously approved biological decisions.

- The simulation stores the minimum explicit state needed to preserve selected biological, evolutionary, material, energetic and spatial outcomes.
- Every proposed variable is classified as **authoritative state**, **derived state**, **configuration/trait**, or **observation/diagnostic**. Derived and diagnostic values are not separately spendable or independently mutated.
- Default authoritative domains remain distinct: environment patches and local materials; organism identity/location/lifecycle; one acquired-material inventory; typed functional material/resource states; ATP and any explicitly enabled other energy states; information payload; physical carrier; aggregate machinery/capabilities; aggregate structures; and AUD-089 execution/transaction records.
- R1–R10 remain the approved functional resource framework. A chemically typed precursor/intermediate is not a new R-type merely because it has a chemical identity. N/P/S remain constituent metadata in the single acquired-material inventory.
- Membrane is one aggregate structural interface. PG is one aggregate composite glycopeptide structure with compatible composition, integrity, architecture/cross-link descriptors and mechanical properties. Individual lipids, PG repeats, strands, stems, cross-links, enzymes and molecule coordinates are not represented by default.
- Metabolites/precursors are typed aggregate quantities or explicit intermediate states only where identity, pathway order, compatibility or conservation requires them. Machinery is represented through aggregate functional realizers and consequential capacity/activity/condition/regulation/selectivity/localization-class properties.
- Keep heritable configuration, expressed phenotype, physiological state, environmental state and realized committed outcome distinct. A genetic capacity is not an inventory; expressed capacity is not realized flux; requested work is not committed effect.
- Existing patch-level spatial world and organism/patch relationships remain explicit. Intracellular localization defaults to typed relationships/classes rather than molecular coordinates. Patch-level and intracellular spatial resolution are independent.
- Aggregate conservation, chemical compatibility, provenance, ownership, energy, dependencies, resource limits and atomic transactions remain binding.
- Any refinement must identify the concrete outcome, insufficiency of current aggregate representation, minimum additional state/space, accounting/dependency consequences, computational cost and validation criteria. Refinement is local and only as detailed as necessary.
- PG is the first application: aggregate compatible precursor quantities, typed carrier lifecycle states and aggregate machinery; one aggregate sacculus. Carrier quantities remain conserved across free/loaded/translocated/released/recycled states. This does not close precursor routes, exact chemistry variants, machinery, D7/D8 contracts, energy coefficients or kinetics.
- REP-01–REP-16 are specified, NOT EXECUTED. No runtime schema, implementation, test passage, simulation or viability result is claimed.


### AUD-129 — M1 coarse-grained peptidoglycan representation and pathway interface (2026-12-04)

**Status: APPROVED.** Applies AUD-127/128 to the approved AUD-126 *Lactococcus lactis*-like PG reference without introducing molecular agents.

- PG is represented as one aggregate structure-owned glycopeptide sacculus. No individual molecules, PG repeats, enzymes, glycan strands, peptide stems, cross-links or molecular coordinates are required by default.
- Required chemical precursor identities remain typed aggregate quantities where separate availability, consumption, production, storage, compatibility, pathway order or conservation makes them consequential. Reference classes include UDP-GlcNAc; UDP-MurNAc; UDP-MurNAc-pentapeptide with a chemotype descriptor; compatible L-Ala, D-Glu or selected D-iGln, L-Lys, D-Ala/D-Ala-D-Ala and D-Asp/D-Asn bridge precursor forms; and conditional modification substrates/cofactors. This does not assert environmental supply or founder presence.
- D-Glu versus D-iGln remains unresolved. D-Asp-to-D-Asn amidation remains an explicit profile trait/state with no fixed percentage. Incompatible chemical forms may not be silently merged.
- Undecaprenyl carrier is one conserved aggregate carrier-equivalent inventory partitioned among mutually exclusive states: free UP, lipid I, lipid II, translocated lipid II, released UPP and recycled UP. The carrier scaffold is not consumed per PG repeat. Cargo, carrier, phosphate constituents, location and ownership are accounted without duplication. Carrier loss/inaccessibility requires explicit disposition.
- Functional machinery is represented through aggregate capability realizers for precursor supply, stem/bridge formation, carrier loading, translocation, glycan polymerization, cross-linking, carrier recycling, controlled remodeling and regulation. Exact enzyme/gene inventory and G2 dependencies remain unresolved.
- PG sacculus state includes structure-owned composition, compatible chemotype descriptors, aggregate cross-link/architecture properties, integrity/condition and mechanical/functional properties needed by enabled outcomes. Numeric wall geometry/mechanics remain open.
- D6-compatible interfaces may synthesize explicitly typed PG precursors and support carrier loading/material synthesis with complete input/output/energy accounting. Exact canonical assignment and transaction granularity remain unresolved; no new D-category or R-type is introduced.
- D7 requires a PG-specific structural assembly target distinct from generic R8 support-layer assembly and membrane assembly. Incorporated material is debited from free/carrier-bound inventory and credited to PG structure-owned composition atomically. D6 precursor production does not itself assemble PG.
- D8 coordinates synthesis/insertion, remodeling, repair, replacement, turnover and causal loss as distinct underlying operations; it does not own material/energy ledgers. Released fragments are not automatically recoverable.
- All material, carrier, constituent, ownership and route-specific energy effects remain atomic under AUD-089. No generic ATP-per-repeat coefficient, implicit zero cost, fixed carrier recovery or complete thermodynamic proof is established.
- Evolution may change compatible precursor pathways, machinery capacity/regulation/selectivity, carrier allocation/recycling, bridge modification, PG architecture/mechanics and lifecycle functions, including loss/replacement/specialization, subject to viable transitions and conservation.
- PG-REP-01–PG-REP-20 are specified, NOT EXECUTED. No exact source route, chemistry variant selection, enzyme inventory, numeric parameters, runtime schema, implementation, test passage, simulation or viability result is claimed.

### AUD-130 — Cross-subsystem M1 representation and state-ownership reconciliation (2026-12-04)

**Status: APPROVED.** Cross-audit of the approved M1 environment, spatial world, membrane, PG, material pools, energy, information, machinery, lifecycle and transaction architecture under AUD-127–129.

- No direct contradiction was identified among the reviewed approved contracts. This is architectural consistency, not biochemical route closure or executable validation.
- All variables must be classified as authoritative state, derived state, configuration/trait or observation/diagnostic. Every physical quantity has one authoritative owner; no duplicate spendable representation.
- The world remains patch-spatial. Patch depth is uniform; additional 3D depth is represented by stacking patches/layers. One patch depth suffices for the initial single-cell ecosystem. Intracellular spatial resolution is independent and remains typed/coarse by default.
- Environmental material remains local to its patch; acquired material, functional R1–R10 pools, typed intermediates, carrier states and structure-owned material are distinct ownership locations. N/P/S remain composition metadata, not spendable pools.
- Cytoplasmic membrane and PG sacculus are distinct aggregate structures: membrane is the selective barrier; PG is the mechanical sacculus. Their coupled effects on water/volume/turgor must not duplicate authoritative state.
- Environmental water remains local patch material; R1 is the single organism-owned functional water pool. AUD-124 transfers between them. Bound/chemically incorporated water is not simultaneously free R1.
- ATP (E) remains the single spendable intracellular energy ledger. Material chemical energy is not a shadow currency. Unresolved route coupling is not zero. PG ATP/energy effects remain open.
- Information payload and physical carrier remain distinct. Genotype-configured potential, expressed machinery, physiological activity and realized committed flux remain distinct.
- D8–D10 coordinate underlying atomic operations; they do not own material/energy/structure ledgers. Every state effect follows AUD-089. Founder initialization is distinct from all post-time-zero and descendant operations.
- Open seams explicitly recorded: PG precursor sources/routes, PG operation granularity, machinery/G2 graph, D7/D8 detail, energy closure, membrane/PG mechanics, geometry/units, M2 reproduction and executable schema/tests.
- XSR-01–XSR-20 specified, NOT EXECUTED. No implementation, test passage, simulation, full conservation proof or viability result claimed.


### AUD-131 — Balanced cross-system closure baseline (2026-12-04)

**Status:** User-approved working methodology; first-pass roadmap recorded. **Authority:** [Balanced Closure Roadmap](research/BALANCED-CLOSURE-ROADMAP.md) and Transformation Matrix Register AUD-131.

- Work advances through balanced cycles covering environment/world, material/constituent economy, energy, structures/interfaces, information/genetics, transformations/processes, evolution/lifecycle/reproduction, spatial representation and executable architecture/validation.
- Each gap tracks decision, specification, dependency closure, accounting, implementation, validation and profile scope separately. Unknown is not zero; deferred is not closed; specified acceptance cases are not executed tests.
- The first cycle will produce an integrated gap/dependency inventory and mutually reconciled source-to-function, energy, structure-lifecycle, information, process, lifecycle-boundary, spatial and executable traceability deliverables.
- AUD-131–135 are not a mandated sequential subsystem queue; candidate tasks are re-prioritized inside each balanced cycle.
- Initial baseline is grounded in the current transformation matrix, decision register and category/R1–R10 audit. It is not an exhaustive audit of every repository artifact or live board page. The tldraw Governance & Traceability page now contains a read-back-verified AUD-131 card; full board-wide reconciliation remains outstanding.


### BCC1-WP-01 — Balanced Closure Cycle 1 shared interface packet (2026-12-04)

**Status:** Recorded as a cross-system specification artifact; no new biological decision. **Authority:** [Shared Interface Work Packet](research/BALANCED-CLOSURE-CYCLE-01-SHARED-INTERFACE-PACKET.md).

- Integrates glucose/lactate, passive water exchange, D4–D7 structure-material preparation, PG maintenance, information/carrier, capability/bootstrap, spatial and executable traceability interfaces.
- Confirms that the abstract glucose/lactate and passive-water transaction boundaries are better specified than their full physical/machinery realization. D4→D5→D6→D7 remains a preparation spine with source/recipe/energy gaps.
- Founder t0 initialization does not establish post-t0 maintenance. No M1 structural self-maintenance route is currently closed.
- Only D1, D2 and passive water exchange have the stated direct ATP effects; unresolved route energy effects remain unresolved.
- The next balanced pass classifies the minimum M1 capabilities as founder-seeded, post-t0 route-supported, optional/deferred or unresolved, while retaining material, energy, spatial and schema dependencies.
- All prior acceptance cases remain specified, NOT EXECUTED; no implementation, tests, simulation or viability claim is made.


### BCC1-WP-01 — Board cross-read reconciliation (2026-12-04)

**Status:** Read-back verified for the relevant board cards/pages; documentation corrected. No new biological decision.

- Horizontal axial-hex topology, six neighbors/no wraparound, organism position/heading/explicit footprint, local patch access, adjacent-only redistribution and no automatic pooling were already specified. Uniform patch depth and 3D stacking are recorded in an Environment-page amendment.
- Information Foundation is closed at functional/opaque abstraction. Step 6 state schemas and Step 7 identity, SI units, entity, transformation, persistence and event/observability contracts are specified. Phase-based execution and active-execution state are specified.
- The board records partial Step 0.1 implementation of a patch phase-volume ledger and material-density property. No source-code or executed-test verification is claimed in this pass.
- Governance AUD-131/BCC1-WP-01 cards and the Environment uniform-depth amendment were written and read back. Full board-wide parity remains open.


### BCC1-M1-CAP-01 — M1 capability and seed/maintenance disposition (2026-12-04)

**Status:** Cross-system functional classification recorded; no new biological decision. **Authority:** [M1 Capability and Seed/Maintenance Disposition](research/BALANCED-CLOSURE-CYCLE-01-M1-CAPABILITY-DISPOSITION.md).

- The seven approved essential viability functions are mapped across founder t0 seed eligibility, post-t0 operation requirements and open shared dependencies.
- Growth and reproduction are not essential for continued viability. Spatial movement remains an MVS working-simulation requirement, not an essential viability function. Reproduction/offspring establishment is M2 under AUD-112; D10 growth remains optional for M1 baseline viability.
- A fully formed t0 founder is permitted, but every post-t0 state change uses ordinary operations and AUD-089. No post-t0 structural self-maintenance route is currently closed.
- The combined capability/material/energy/operation graph remains the shared blocker; no M1 viability result is claimed.


### BCC1-M1-GRAPH-01 — Integrated M1 capability-to-realizer graph (2026-12-04)

**Status:** Functional graph and acceptance requirements recorded; no new biological decision. **Authority:** [Minimum M1 Capability-to-Realizer Graph](research/BALANCED-CLOSURE-CYCLE-01-M1-CAPABILITY-REALIZER-GRAPH.md).

- All seven essential viability functions are connected to candidate realizer classes and shared material, energy, structure, information, spatial and transaction dependencies.
- A capability is available only when a compatible realizer is present/functional and all applicable material, energy, structural, environmental and prerequisite conditions are met.
- Founder t0 seeding remains permitted; post-t0 continuity must use ordinary operations. No post-t0 structural self-maintenance route is closed and M1 viability is not demonstrated.
- No exact molecular machinery, gene inventory, precursor recipe, numeric parameter, kinetic law or geometry calibration is selected. Movement remains an MVS scope requirement, growth optional and reproduction deferred to M2.


### BCC1-IFC-01 — Multi-workstream M1 interface closure pass (2026-12-04)

**Status:** Interface specification and dependency disposition recorded; no new biological decision. **Authority:** [Multi-Workstream Interface Closure Pass](research/BALANCED-CLOSURE-CYCLE-01-MULTIWORKSTREAM-INTERFACE-CLOSURE.md).

- Environmental source candidates require abiotic provenance, finite patch-local ownership/quantity and an explicit acquisition/processing route; no source species or recipe is selected.
- The operation-level energy matrix preserves known D1/D2/passive-water effects and marks unresolved required effects as unresolved, not zero.
- Membrane, PG and machinery lifecycle intents distinguish repair, replacement, remodeling, deliberate recovery and causal loss.
- Minimum M1 information-expression functions are described at functional class level; exact machinery and replacement routes remain open. M2 copying/carrier allocation remain separate.
- Vertical adjacency and inter-layer transport must be explicit; horizontal axial-hex adjacency does not imply vertical connectivity. Single-layer M1 remains valid.
- Existing state ownership and AUD-089 transaction contracts are reused; schema/code verification and executed validation remain open.


### BCC1-M1-ROUTE-01 — M1 route feasibility ledger and Step 0.1 source audit (2026-12-04)

**Status:** Route ledger specified; partial Step 0.1 implementation source-verified; no test execution. **Authority:** [M1 Route Feasibility Ledger](research/BALANCED-CLOSURE-CYCLE-01-M1-ROUTE-FEASIBILITY-LEDGER.md).

- D1/D2/passive-water control rows and open D3–D8, source/precursor, structure lifecycle, information replacement, movement and viability rows are mapped to material, realizer, structure, energy, spatial, transaction and acceptance dependencies.
- Repository source confirms PatchPhaseVolumes with explicit phase categories, optional absent-vs-zero semantics, checked sums and world-capacity validation; configuration metadata validation and inline test definitions are present.
- Repository source confirms version-pinned MaterialDensityProperty with basis/phase/reference conditions/source/uncertainty, exact catalog-definition linkage and an explicit prohibition on assuming mass-to-volume conversion without compatible basis/convention.
- Source-level presence is verified on implementation/step-0-foundation. Inline tests are present but were not executed. No build, CI or simulation result is claimed.


### BCC1-CI-01 — Step 0.1 CI verification status (2026-12-04)

**Status:** CI run failed at job level; root cause/step unknown. **Authority:** M1 Route Feasibility Ledger §7.

- Latest push-triggered CI run #1244 reports both Rust engine and GUI jobs failed.
- Job steps/logs were unavailable and commit combined statuses returned no entries. The failing command and whether tests/build started are unknown.
- Source-level phase-volume and density-property implementations remain present; inline test definitions exist. No passing CI, executed test result or specific failing test is established.
- Require an inspectable rerun before marking CI verification complete.


### CI follow-up — run #1248 (2026-12-04)

A subsequent push-triggered CI run #1248 for commit ef96d281ca6a200c33b6f2e811cc0309caf22172 also completed with failure in both Rust engine and GUI jobs. Both job-step queries returned empty arrays; logs were unavailable. This corroborates a repeated job-level failure but still does not identify the failing step or establish whether any format/lint/test/build command began. The cause remains unknown; no specific test failure or infrastructure-only cause is asserted.


### BCC1-M1-ROUTE-02 — evidence-backed route-screen status (2026-12-04)

**Status:** Literature-grounded candidate constraints recorded; no mechanism or recipe selected. **Authority:** M1 Route Feasibility Ledger §8.

- Glucose transport alternatives expose an unresolved D1/D2 conversion and energy boundary.
- D-Asp bridge synthesis requires L-Asp supply and ATP-dependent AslA attachment; amidation remains separately configurable.
- Amino-acid supply remains strain/profile dependent.
- Membrane lipid renewal requires a separate carbon/reducing-power/assembly route.
- These are route constraints, not newly approved biology. M1 viability and all major source-to-structure routes remain unestablished.


### BCC1-CI-01 — retry disposition (2026-12-04)

Run #1248 attempt 2 repeated the job-level failure in both Rust and GUI jobs. Step records were empty and log downloads returned BlobNotFound again. No failing command or infrastructure-only cause can be established. Keep verification status unresolved.


### BCC1-STEP01-02 — Step 0.1 integration boundary status (2026-12-04)

**Status:** Initial configuration support verified; phase-volume ownership subsequently approved as dynamic. Runtime integration unresolved. **Authority:** M1 Route Feasibility Ledger §9; BCC2-VOL-DEC-01; BCC2-VOL-MAP-01.

- Phase-volume values are attached to initial patches/world and capacity-validated; no transaction-facing runtime update API was found in the inspected environment/configuration modules.
- Dynamic patch-owned occupancy is approved; associated material/structure and phase-volume effects must commit atomically under AUD-089.
- Density metadata/catalog linkage exists; conversion operation not found in the inspected material module. Density metadata alone does not authorize conversion.
- Vertical stacking remains conceptually approved, but vertical layer relations were not found in the inspected environment module; single-layer M1 remains sufficient.


### BCC2-EN-ROUTE-01 — balanced energy and cross-route comparison (2026-12-04)

**Status:** Interface/acceptance specification added; no new biological mechanism approved. **Authority:** [Balanced Closure Cycle 2 — Energy and Cross-Route Comparison](BALANCED-CLOSURE-CYCLE-02-ENERGY-AND-ROUTE-COMPARISON.md).

- ATP, PEP, PMF, UTP, NAD(P)(H), acetyl-CoA and reusable carrier states remain distinct; no shadow ATP accounting.
- Glucose transport alternatives have different conversion/energy boundaries. D2's approved +2 ATP is retained with its boundary explicitly unresolved.
- PG precursor and membrane lipid routes expose ATP, nucleotide, redox and precursor dependencies; exact coefficients remain open.
- Added 11 integrated acceptance cases, specified but not executed.
- Phase-volume ownership has since been approved as dynamic patch-owned state; BCC2-VOL-MAP-01 maps its semantic effect to the existing AUD-089 transaction. Runtime integration remains open; no standalone mutator is permitted.
- M1 viability remains unestablished; CI failure diagnostics remain unavailable.


### BCC2-M1-SOURCE-01 — M1 source and precursor candidate inventory (2026-12-04)

**Status:** Coverage checklist added; no source species or recipe approved. **Authority:** [M1 Source and Precursor Candidate Inventory](BALANCED-CLOSURE-CYCLE-02-M1-SOURCE-PRECURSOR-INVENTORY.md).

- Required material families and precursor coverage are mapped to environmental acquisition or internal biosynthesis interfaces.
- Environmental presence does not imply bioavailability; finite source ownership, compatible uptake, conversion and coproduct accounting are required.
- Hybrid uptake/biosynthesis alternatives are allowed only with one authoritative inventory.
- Ten acceptance cases specified, not executed. M1 viability remains unestablished.


### BCC2-VOL-DEC-01 — patch phase-volume ownership (2026-12-04)

**Status:** APPROVED by user. **Authority:** [Approved Patch Phase-Volume Ownership Decision](research/BALANCED-CLOSURE-CYCLE-02-PHASE-VOLUME-OWNERSHIP-PROPOSAL.md).

Patch phase volumes are dynamic patch-owned physical occupancy state initialized by environment configuration. Any post-t0 operation that changes phase occupancy must include an explicit, physically supported aggregate volume effect in the same AUD-089 atomic commit as its associated material/structure effects. Density metadata alone never authorizes conversion. Unknown required effects block quantitative spatial-capacity evaluation. The sum of represented phase volumes may never exceed fixed geometric patch capacity.

Material inventories remain authoritative for material identity and quantity; phase-volume state remains authoritative for geometric occupancy. Phase volume is not a second material inventory. Decision and interface mapping are approved; runtime transaction integration and tests remain unimplemented. See [Phase-Volume Effect Mapping to AUD-089](research/BALANCED-CLOSURE-CYCLE-02-PHASE-VOLUME-EFFECT-MAPPING.md).


### BCC3-M1-INTEGRATION-01 — founder bootstrap and transaction integration (2026-12-04)

**Status:** Approved work package; source mapping and integrated closure in progress. **Authority:** [Balanced Closure Cycle 3 — Founder Bootstrap, Transaction Boundary and Executable Vertical Slice](research/BALANCED-CLOSURE-CYCLE-03-FOUNDER-BOOTSTRAP-TRANSACTION-INTEGRATION.md).

- Advances all nine workstreams together toward an executable M1 founder.
- Consolidates T0 founder-seed eligibility versus ordinary post-t0 continuity requirements.
- Maps material, ATP/cofactor, structure, information, spatial and dynamic phase-volume effects into one AUD-089 transaction boundary; no parallel transaction model is permitted.
- Defines a candidate first executable vertical slice without selecting unsupported transport, nutrient, enzyme, coefficient or kinetic mechanisms.
- Source inspection confirms the Rust kernel currently initializes validated configuration/world state, supports snapshots and advances a clock; `SimulationState::step()` does not execute biological or environmental processes. Strongly typed request/evaluation/transaction IDs exist, but their presence does not establish execution semantics.
- Latest observed CI run #1256 fails both Rust and GUI jobs with empty step arrays and no runner assignment; the same pattern recurred in runs #1254–#1256. No test command is established to have run; cause remains undetermined.
- Acceptance cases are specified, not executed. No post-t0 self-maintenance, M1 viability, reproduction or working biological transaction runtime is claimed.


### BCC3-WP12-TRACE-01 — AUD-089 contract-to-code trace and M1 founder manifest (2026-12-04)

**Status:** Source-verified mapping and profile-scoped manifest checklist recorded; implementation and viability remain open. **Authority:** [Cycle 3 WP1/WP2 Contract-to-Code Trace and Founder Manifest](research/BALANCED-CLOSURE-CYCLE-03-WP1-WP2-CONTRACT-TRACE-FOUNDER-MANIFEST.md).

- Canonical ProcessDefinition, ProcessExecution, ExecutionAttempt, OperationRequest, OperationExecution, TransformationEvaluation, Transaction/Commit and Event responsibilities are mapped against current Rust modules. Existing strong ID wrappers are not misrepresented as runtime records or behavior.
- Current core exports configuration, environment, identity, material and quantity. No operation/transaction execution module is exported. The clock/snapshot foundation does not execute biology.
- Current state ownership is separated into run configuration, patch-local environmental material/conditions, patch phase volumes, material definitions, typed quantities, organism pools, ATP, structures, information/carrier, spatial occupancy and transaction history. Missing runtime owners are recorded rather than silently assumed.
- Founder manifest expanded with T0 seed, post-t0 continuity, M2-deferred, open-blocker and not-enabled classifications. AUD-122, AUD-126 and AUD-129 are incorporated as approved interfaces/representation decisions; actual quantities, precursor sources and maintenance routes remain open.
- CI run #1255: Rust and GUI jobs failed with no step records or log URL. Cause is undetermined; no code failure or passing test is inferred.
- Documentation only. No transaction runtime, biological execution, post-t0 maintenance closure or M1 viability claim.


### BCC3-EQ-AUDIT-01 — Transaction and reaction equation audit (2026-12-04)

**Status:** Shared accounting equations established at specification level; definition-specific equations partial; executable kinetics and runtime not closed. **Authority:** [Cycle 3 Transaction and Reaction Equation Audit](research/BALANCED-CLOSURE-CYCLE-03-TRANSACTION-REACTION-EQUATION-AUDIT.md).

- Shared state-change matrix, material/environment/structure/ATP balance equations, constituent conservation, feasibility constraints and per-definition rate-function interface are recorded.
- D1: equal environmental glucose debit / R6 credit; ATP delta exactly zero; selective passive transfer, not conversion.
- D2: approved aggregate net relationship of one glucose-equivalent to two lactate-equivalents; +2 abstract ATP per glucose-equivalent; no CO2 or O2 input. This is not an atomistic glycolysis model.
- D3: equal lactate source debit / environmental credit; ATP coupling remains unknown, not zero.
- D4–D10: complete route/target-specific equations remain open. D8–D10 are coordinators and own no direct material/ATP effects.
- D1–D3 executable kinetic laws, capacities, time bases and calibration remain unresolved. No transaction/reaction runtime or executed biological operations are claimed.


### BCC4-D1-D10-MATRIX-01 — integrated mathematical definition matrix (2026-12-04)

**Status:** First-pass integrated specification matrix recorded; no new biological mechanism or parameter approved. **Authority:** [Cycle 4 D1–D10 Mathematical Definition Matrix](research/BALANCED-CLOSURE-CYCLE-04-D1-D10-MATHEMATICAL-DEFINITION-MATRIX.md).

- D1–D10 now share a field/effect/dependency/rate/status audit. D1 glucose uptake, D2 homolactic fermentation and D3 lactate export retain their approved effect boundaries; D4/D5 source and constituent processing, D6 target synthesis, D7 structure assembly and D8–D10 coordinator dependencies remain explicitly open where route chemistry is missing.
- AUD-124 passive-water exchange is incorporated as a supporting atomic transfer operation, not a new D category or R pool. Quantitative water physics remain open.
- AUD-126/129 PG chemotype, aggregate sacculus and exclusive undecaprenyl carrier lifecycle are incorporated; precursor synthesis, carrier transitions, polymerization/crosslinking, D7 assembly and D8 remodeling remain open.
- AUD-127–130 coarse-grained state and ownership decisions are preserved. No molecule-by-molecule representation or parallel ledger is introduced.
- Nine-workstream dependencies and T0/post-T0/M2 boundaries are reconciled. No M1 viability, executable kinetics, runtime transaction engine or executed acceptance tests are claimed.


### BCC4-SOURCE-LIFECYCLE-01 — integrated source-to-function and lifecycle comparison (2026-12-04)

**Status:** Evidence-backed candidate comparison; no new source species or biological route approved. **Record:** [Cycle 4 Source-to-Function and Lifecycle Comparison](research/BALANCED-CLOSURE-CYCLE-04-SOURCE-TO-FUNCTION-LIFECYCLE-COMPARISON.md).

- Integrated finite abiotic source candidates with D4/D5 acquisition/processing, D6 synthesis, D7 assembly, D8 maintenance, energy/cofactor and spatial/transaction dependencies.
- Ammonium/GS-GOGAT and orthophosphate remain candidates, not decisions. Reduced-sulfur sources such as cysteine/methionine are better-supported candidates than sulfate-only for a Lactococcus-like reference; sulfate assimilation is strain-variable and absent in many studied/modelled strains.
- Amino-acid requirements are strain-dependent; use a defined abiotic uptake/internal synthesis comparison, not an assumed universal auxotrophy list.
- D1 passive glucose uptake compatibility, D2 +2 ATP boundary, D-Asp/AslA ATP requirement, PG carrier cycle and membrane FASII/phospholipid assembly dependencies are reconciled.
- T0 seeding remains distinct from post-T0 renewal. A complete D8 target-specific maintenance route is still open.
- No recipe, strain, transporter, kinetic constant, runtime implementation, executed test or M1 viability is claimed.


## BCC5-SOURCE-STRATEGY-01 — approved nitrogen strategy and T0 composite-material stock (2026-12-04)

**Status:** APPROVED BY USER at direction/representation level; detailed route chemistry, quantities, implementation and validation remain open.

**Nitrogen strategy:** Adopt a staged hybrid direction. Defined abiotic glutamine and/or glutamate are candidate direct nitrogen sources for M1; ammonium uptake and GS/GOGAT-like assimilation remain an alternative heritable capability. This does not approve a specific transporter, source concentration, amino-acid recipe or executable route. Each enabled route requires explicit source debit/acquired credit, constituent balance, ATP/redox/carbon-skeleton effects and AUD-089 transaction semantics.

**T0 composite founder stock:** The M1 founder may begin with a finite aggregate heterogeneous composite-material stock inside the cell. Seed it once into the authoritative acquired-material inventory at T0. It must include constituents usable by the founder's enabled processing routes and constituents not usable by any currently enabled route. The latter are deliberate test material, not free resources.

**Invariants:**
- Composite composition is not the same as biological usability; usability requires a compatible capability and valid transformation.
- Only supported compatible fractions may be processed; do not treat one usable fraction as making the entire composite usable.
- Debit each consumed constituent once and credit products, coproducts and residuals to authoritative owners once.
- Unusable constituents remain explicitly accounted as unprocessed composite/residual material unless an explicit supported disposition occurs; no silent loss or automatic cleanup.
- T0 seeding is initial-state construction, not a post-T0 D4 acquisition transaction. All post-T0 processing uses ordinary D5/D6 and AUD-089 atomicity, failure and idempotency rules. No founder-only exception.
- No duplicate material ownership or parallel inventory is introduced.

**Open:** exact composite definitions, constituent fractions and amounts; source provenance and quantity basis; which constituents the founder can use; sufficiency for required test transactions; residual/coproduct representation; route chemistry/energy; T0 manifest schema; executable acceptance tests. No implementation, test pass or M1 viability is claimed.


### BCC5-P-DEC-01 — primary environmental orthophosphate source (2026-12-04)

**Status:** APPROVED BY USER at source-direction level; uptake realizer, energetic mechanism, quantitative parameters, implementation and validation remain open.

- Inorganic orthophosphate is the primary defined environmental phosphorus source for M1.
- Alternative phosphate-acquisition routes remain evolvable heritable capabilities; this does not mean they are enabled in the initial founder.
- Uptake is not assumed passive or energy-free. Lactococcus evidence supports energy-coupled uptake, but exact transporter and coupling mechanism are unresolved. Do not assign a direct ATP debit, PMF debit or zero-cost effect before the selected realizer is closed.
- Any eventual uptake operation must debit environmental orthophosphate and credit the authoritative acquired-material inventory equally, preserving constituent accounting.
- The finite T0 composite stock may contain phosphorus-bearing constituents for selective processing/recovery tests. These remain part of the seeded heterogeneous composite and do not replace environmental orthophosphate as the primary environmental source.
- Exact concentration, transporter, energetic coefficient, kinetics, downstream allocation, route chemistry, runtime and executable tests remain open. No M1 viability is claimed.


### BCC5-S-DEC-01 — primary environmental reduced-sulfur source (2026-12-04)

**Status:** APPROVED BY USER at source-direction level; uptake realizer, energetic effect, concentration, kinetics, internal conversion, implementation and validation remain open.

- Cysteine is the primary defined environmental reduced-sulfur source for M1.
- Methionine acquisition and other sulfur-acquisition routes remain evolvable heritable capabilities; this does not mean they are enabled in the initial founder.
- Sulfate reduction is not a hidden M1 prerequisite. Sulfate assimilation remains an optional evolvable capability if a complete route is later selected and closed.
- No transporter, direct ATP/PMF effect, concentration, kinetic law or conversion route is selected. Required energetic effects must not be silently treated as zero.
- Any eventual uptake transaction must debit environmental cysteine and credit the authoritative acquired-material inventory equally, preserving sulfur constituent accounting.
- Downstream allocation to protein, methionine (if synthesized), and sulfur-containing cofactors requires explicit route-specific inputs, outputs, coproducts and energy/redox effects.
- No complete sulfur recipe, executable route, runtime implementation, test pass or M1 viability is claimed.

### BCC5-AA-DEC-01 — selective hybrid amino-acid source strategy (2026-12-04)

**Status:** APPROVED BY USER · source-policy direction only.

Adopt a finite, chemically defined abiotic amino-acid source set sufficient for the selected founder's actual functional-machinery and approved peptidoglycan requirements. Retain internal amino-acid biosynthesis as an evolvable capability wherever a complete route can be supported. Do not assume all 20 amino acids require external supply or impose a universal auxotrophy list. Use aggregate/coarse-grained amino-acid demand; molecule-by-molecule protein or peptide simulation is unnecessary.

The approved PG chemotype requires L-Ala, γ-D-Glu, L-Lys, D-Ala-D-Ala and an L-Asp-derived D-Asp bridge; D-Asp formation and ATP-dependent AslA ligation require explicit route accounting. Exact amino-acid species/amounts, founder machinery demand, transport, biosynthetic routes, energy/cofactor effects, provenance, implementation and tests remain open. T0 composite fractions require valid enabled D5/D6 routes for use. No exact recipe or M1 viability is claimed.

### BCC6-M1-DEMAND-CONTINUITY-01 — M1 founder demand and continuity matrix (2026-12-04)

**Status:** Integrated dependency audit and work plan; not a new biological approval. **Authority:** [Cycle 6 M1 Founder Demand and Continuity Matrix](research/BALANCED-CLOSURE-CYCLE-06-M1-FOUNDER-DEMAND-CONTINUITY-MATRIX.md).

The matrix maps approved M1 capabilities to aggregate T0 requirements and post-T0 continuity across nutrient acquisition, D1–D3 carbon/energy, PG, membrane, nucleotide/cofactor supply, expression and D8 maintenance. It preserves all approved source-policy boundaries and AUD-089 ownership/atomicity.

PG demand is stereochemically explicit: L-Ala, γ-D-Glu, L-Lys, D-Ala-D-Ala and an L-Asp-derived D-Asp bridge. D-Ala, D-Glu and D-Asp conversions or direct sources require explicit realizers; AslA bridge ligation is ATP-dependent. The exact external amino-acid set follows actual aggregate founder machinery and PG demand, not a universal recipe.

Next integrated closure target: bound minimum founder functional-machinery classes and aggregate amino-acid demand, while advancing PG precursor/carrier/repair, membrane renewal, D1–D3 energy, N/P/S/amino-acid transport and processing, machinery renewal and executable AUD-089 trace in parallel. This is a work plan, not route closure. No runtime, test pass, complete D8 maintenance or M1 viability is claimed.

### BCC6-M1-MACHINERY-CONTRACT-01 — M1 minimum functional-machinery contract (2026-12-04)

**Status:** Functional-class contract recorded; no molecular realization or complete route newly approved. **Authority:** [M1 Minimum Functional-Machinery Contract](research/BALANCED-CLOSURE-CYCLE-06-M1-MINIMUM-FUNCTIONAL-MACHINERY-CONTRACT.md).

Defines 13 minimum aggregate capability classes: selective boundary/passive exchange; glucose acquisition; homolactic metabolism; lactate disposition; defined-source acquisition; constituent processing; amino-acid supply; PG precursor/carrier/sacculus lifecycle; membrane lipid synthesis/renewal; nucleotide/cofactor supply; information expression/machinery renewal; ion/pH/osmotic homeostasis; and FM-13 D8 maintenance coordination/AUD-089 execution.

The founder may be fully seeded at T0, but post-T0 renewal uses ordinary operations. M1 does not require genome replication/D9, D10 growth, motility, sporulation, dormancy or excluded metabolic modes. Exact realizers, source quantities, aggregate demand vectors, energy/cofactor effects, D8 graph, runtime and executed tests remain open. No M1 viability is claimed.


### BCC6-FM-D1-D10-XREF-01 — FM / transformation / transaction cross-reference (2026-12-04)

**Status:** Architecture cross-reference; no new biological mechanism or executable route approved. **Authority:** [FM / D1–D10 / Transaction Cross-Reference](research/BALANCED-CLOSURE-CYCLE-06-FM-D1-D10-TRANSACTION-CROSS-REFERENCE.md).

The matrix maps FM-01–FM-13 to primary and conditional D1–D10 dependencies and clarifies three distinct concepts: functional-machinery capability (what the organism can do), transformation/operation category (what kind of state change is performed), and AUD-089 transaction integrity (how requests are evaluated, validated, atomically committed and safely retried).

“Seven transactions” refers to the seven functional transformation categories (1–7), not D1–D7 and not seven atomic transaction instances. D1–D7 are the seven named fundamental transformation definitions in the initial profile; D8–D10 are ProcessDefinitions. D8–D10 coordinate processes; underlying operations own direct material and ATP effects. D1/D4 and D2/D5 remain distinct according to actual state transition and ownership boundaries. D9 replication and D10 growth are not M1 baseline requirements, but their omission is not a permanent evolutionary prohibition.

The cross-reference is a dependency map only. Exact realizers, typed inputs/outputs, constituent and energy/cofactor accounting, capacities, executable vertical slices, tests and M1 viability remain open.


### BCC6-FM-D1-D10-XREF-01 — namespace correction (2026-12-04)

**Correction to the initial cross-reference wording:** D1–D7 are not the seven functional categories. D1–D7 are the seven named fundamental transformation definitions in the initial profile; D8–D10 are ProcessDefinitions. The seven functional categories are a separate classification system. The canonical mapping is D1/D3/D4 → category 1; D5 → category 2; D2 → category 3; D6 → category 4; D7/D10 → category 5; D9 → category 6; D8 → category 7.

The corrected [cross-reference](research/BALANCED-CLOSURE-CYCLE-06-FM-D1-D10-TRANSACTION-CROSS-REFERENCE.md) supersedes the earlier statement. FM classes, D definitions, functional categories and AUD-089 transaction integrity remain distinct. No biological decision or runtime behavior is changed by this documentation correction.


### BCC7-M1-CROSS-SYSTEM-VERTICAL-SLICE-01 — representative membrane-renewal vertical slice (2026-12-04)

**Status:** Interface and dependency contract only; no lipid chemistry, source compound, route or quantitative parameter newly approved. **Authority:** [Cycle 7 M1 Cross-System Vertical Slice](research/BALANCED-CLOSURE-CYCLE-07-M1-CROSS-SYSTEM-VERTICAL-SLICE.md).

Selects membrane renewal as the representative connected chain: D4 whole-source acquisition → D5 constituent processing → D6 functional-material synthesis (R4→R5 category-level relationship) → D7 structural assembly → D8 maintenance coordination. The relevant functional categories are 1, 2, 4, 5 and 7 respectively. Symbolic conservation and ownership equations are specified, but exact abiotic source, R4/R5 chemistry, coproducts, stoichiometry, energy/cofactor effects, kinetics and capacity remain open.

The cycle advances PG precursor/carrier/sacculus renewal, D1–D3 carbon/energy/lactate/pH, nutrient acquisition/processing, machinery renewal and spatial/material conditions in parallel. Each child operation uses AUD-089 atomicity; D8 process coordination does not imply a single atomic commit across the whole multi-step process. Acceptance cases are specified, not executed. No closed route, runtime implementation, test pass, complete D8 maintenance or M1 viability is claimed.


### BCC59-PROJECT-DIRECTION-01 — coarse-grained biology, finite bootstrap, and pre-evolution acceptance (2026-12-05)

**Status:** User-approved project direction. **Authority:** [BCC59 — Approved Project Direction and Pre-Evolution Acceptance](research/BALANCED-CLOSURE-CYCLE-59-APPROVED-PROJECT-DIRECTION-AND-PRE-EVOLUTION-ACCEPTANCE.md).

Approved principles: (1) generalized quantitative biology using evidence-backed mechanisms, coarse-grained equations, explicit uncertainty/provenance and no arbitrary values; (2) a finite explicit initial environment with no spontaneous material, hidden input or implicit replenishment; (3) a finite heterogeneous T0 composite founder stock sufficient to bootstrap enabled essential processes but not to replace environmental acquisition indefinitely; (4) organism proof requires sustained essential-function maintenance and, before the pre-evolution gate passes, successful reproduction and viable descendant establishment; (5) evolution is sequenced after reproduction is demonstrated.

Milestone distinction is preserved: M1 = viable self-maintaining founder; M2 = reproduction and viable offspring establishment; M3 = evolution. The combined pre-evolution proof requires M1 and M2 acceptance. M3 cannot begin before M2 passes. Exact founder composition/quantities, biological routes, reproductive strategy and scientific parameters are not newly selected. Assistant may resolve implementation details within these boundaries and must escalate material scientific/scope decisions. No implementation or checklist completion is implied by this decision record.


## BCC76 — Implementation-status reconciliation — 2026-12-06

No scientific decision is introduced or modified. The live board remains authoritative. This addendum corrects implementation-status interpretation only: D1–D7 are fundamental transformation definitions; D8–D10 are coordinating ProcessDefinitions; seven functional categories are separate classifications; all definitions use the shared Transformation Engine and universal transformation contract; AUD-089 applies to each concrete state-changing operation. ProcessDefinitions coordinate child operations but do not own direct material/ATP ledgers or impose process-wide atomicity across multiple commits.

At source head `4646b5f37b1d2750800571d1354e6965be6c6427`, BCC70–BCC75 establish the phase-partitioned source inventory, finite free-substrate guards, public D1 atomic SimulationState commit, stale-proposal rejection, BCC74 fixture contract, and exact functional membrane-host guard. BCC75 focused regression passed CI #47688836506. The public-path end-to-end test specified by BCC74 remains open. This does not establish D1 physical feasibility, complete D1–D3 chemistry/energy closure, or M1 viability. See [BCC76](research/BALANCED-CLOSURE-CYCLE-76-BOARD-DOCUMENTATION-SOURCE-RECONCILIATION.md).


## BCC100 — Target-demand completeness implementation status — 2026-12-07

No scientific decision changed. The implementation now compares profile target-demand declarations against an independently supplied required-slot set and distinguishes missing from unresolved slots. This is a validation capability, not an approved target manifest. AUD-113's approved synthetic unicellular phenotype remains the governing scope; no single extant species is selected. Code commit `2dbd543e6ed15325f8b17e1dbafba8e6846df346`; CI/test verification pending. See [BCC100](research/BALANCED-CLOSURE-CYCLE-100-TARGET-DEMAND-COMPLETENESS-CONTRACT.md).


## BCC100 verification update — 2026-12-07

The target-demand completeness implementation is CI verified: run #47858054214 passed formatting, Clippy with warnings denied, 296 Rust workspace tests and GUI typecheck/build on code commit `454b5fac5e620aa46e2f52d72c0b37bf60a63ca1`. No scientific decision changed. AUD-113's synthetic unicellular phenotype remains approved; no fixed extant species or biological target values are selected. The profile-owned required-slot manifest remains an implementation/evidence task, not a settled numerical target. See [BCC100](research/BALANCED-CLOSURE-CYCLE-100-TARGET-DEMAND-COMPLETENESS-CONTRACT.md).


## BCC101 implementation status — 2026-12-07

No scientific decision changed. The versioned profile can now own an optional required target-demand slot manifest, and founder preflight enforces that manifest against the declaration when supplied. No concrete M1 manifest or target values have been approved/populated. AUD-113's synthetic unicellular phenotype remains authoritative. CI #2342 passed 299 Rust tests, formatting, Clippy and GUI build. See [BCC101](research/BALANCED-CLOSURE-CYCLE-101-PROFILE-OWNED-TARGET-REQUIREMENTS-AND-FOUNDER-GATE.md).


## BCC102 implementation status — 2026-12-07

No scientific decision changed. The shared accounting layer can now balance elemental masses for mass-basis conversions when complete elemental mass fractions are explicitly recorded on all chemically defined leaves. No molecular-weight conversions or inferred composition are permitted. This is not an approved source recipe or D5 pathway. CI #2350 passed 301 Rust tests, formatting, Clippy and GUI build. See [BCC102](research/BALANCED-CLOSURE-CYCLE-102-ELEMENTAL-MASS-BASIS-CONSERVATION.md).


**BCC102 provenance/verification update — 2026-12-07:** Elemental mass compositions require source and evidence-context strings, stored with the composition. This is traceability metadata only; it does not certify source quality or uncertainty. CI #2362 passed 301 Rust tests, formatting, Clippy and GUI build on `a87d2b6057f8695a8843222c2f3e358fde90f17b`. No biological source recipe or D5 pathway is approved by this implementation.


**BCC102 public-engine verification — 2026-12-07:** The shared Transformation Engine public path now has a regression proving mass-basis elemental conservation for a chemically distinct product and rejection of an imbalanced elemental distribution. CI #2371 passed 301 Rust tests, formatting, Clippy and GUI build. No biological source recipe or D5 route is selected.


## 2026-12-07 — M1 scientific baseline decision package approved

**User approval:** The user approved recommendations A–N without exception. This entry records the approved M1 reference-profile direction and clarifies its boundaries; it does not claim that scientific parameterization, pathway implementation or viability validation is complete.

### Established M1 profile decisions

- **Cell architecture — ESTABLISHED:** M1 reference founder is monoderm: one selectively permeable cytoplasmic membrane and one external peptidoglycan (PG) sacculus. Internal organization is predominantly cytosolic. This is the selected initial profile, not a universal restriction on future organisms.
- **D1 glucose acquisition — ESTABLISHED:** initial D1 realizer is facilitated passive glucose uptake, driven down an inward glucose-specific free-activity/concentration gradient. It transfers intact glucose, has no conversion and direct ATP delta 0. The transporter identity, exact rate law, coefficients, selectivity, capacity calibration and expression costs remain evidence/calibration tasks. A Glf-like system is a research precedent, not an approved fixed species or mandatory transporter.
- **D2 fermentation — ESTABLISHED:** initial D2 is strict homolactic fermentation with one glucose-equivalent converted to two lactate-equivalents and net +2 abstract ATP per glucose-equivalent. The version-specific boundaries (lactate-only product, no CO2, no oxygen input, aggregate redox recycling) remain as previously recorded. Kinetics, operating range, machinery and quantitative calibration remain open.
- **D3 lactate export — ESTABLISHED direction; physical implementation open:** initial D3 uses facilitated, gradient-driven lactate export from the organism-associated lactate inventory to the same local environmental patch. The exact driving-force definition, transporter, ion/proton coupling, stoichiometry, energy consequences, rate law and capacity must be established from the selected physical realizer. Unknown coupling is not zero ATP and must block quantitative execution until resolved. D2 and D3 remain separate atomic operations.
- **D4 source strategy — ESTABLISHED at source-direction level:** minimum initial source strategy comprises defined abiotic glutamine/glutamate inputs for nitrogen, inorganic orthophosphate for phosphorus, cysteine for reduced sulfur, and a finite chemically defined amino-acid set derived from actual founder machinery and approved PG chemotype demand. Ammonium/GS-GOGAT and other acquisition routes remain optional evolvable alternatives. Exact species, source recipes, transport mechanisms, amounts and energetic consequences remain open.
- **D5 processing scope — ESTABLISHED:** select only nitrogen-, phosphorus- and sulfur-processing routes required by the initial founder's actual material demands. Every route must conserve and disposition all constituents, coproducts and residuals. No unnecessary pathways or universal nutrient-processing set is required.
- **D6/D7 construction scope — ESTABLISHED:** baseline synthesis and assembly are limited to functional materials and structures required by the selected M1 architecture: essential functional proteins/machinery, membrane lipids/proteins, PG precursor materials and the PG sacculus. Storage carbohydrate and reproductive R10 carrier synthesis are not baseline M1 requirements. R10 remains a distinct information-bearing material category; this is a milestone-scope exclusion, not a permanent evolutionary prohibition.
- **D8 maintenance — ESTABLISHED direction:** condition-based maintenance/repair is the governing initial approach, coordinated through the four previously approved D8 modes. No universal fixed maintenance interval is authorized. Trigger predicates, condition metrics, operation graph, repair/replacement recipes, loss/recovery routes and resource costs remain open.
- **Founder seed — ESTABLISHED:** initialize one fully formed, explicitly declared T0 founder with finite ATP reserve and finite heterogeneous abiotic composite stock. All seed contents, quantities, material identities, provenance, phase/location, and sufficiency must be explicit and evidence-backed. T0 construction is not post-T0 acquisition and does not authorize hidden biological biomass, hidden synthesis, unlimited bootstrap material or recurring replenishment. Essential capabilities must have post-T0 renewal routes.
- **Environment — ESTABLISHED profile direction:** use a finite, static-initialized, chemically defined, low-oxygen freshwater reference environment with no hidden or automatic replenishment. This refines the operating scenario for M1; it does not erase the established lake-like reference-data/evidence framework. Exact oxygen regime, temperature, pH, ionic composition, source concentrations, spatial distribution, water quantity, phases and provenance remain to be researched and specified. The low-oxygen condition is not itself a numerical oxygen concentration or a license to assume anaerobiosis for every process; D2's approved oxygen-independent boundary is specific to D2 v1.
- **Water/ion/pH regulation — ESTABLISHED scope:** passive membrane water exchange remains the baseline. Add ion or pH regulation only when required by the selected phenotype and supported by a complete physical/chemical mechanism and accounting contract. No arbitrary active pumping, proton-motive-force or ATP cost is authorized.
- **Capability/machinery graph — ESTABLISHED requirement:** build the minimum coherent capability-to-machinery dependency graph for all enabled M1 functions, including essential post-T0 renewal of machinery and structures. A capability declaration alone is not proof of functional machinery or viable operation.
- **Spatial acceptance scope — ESTABLISHED:** movement and cross-layer transport are not prerequisites for baseline M1 viability acceptance. Existing world topology, explicit footprints and movement-capability architecture are not deleted or universally prohibited; M1's stationary single-layer acceptance case is sufficient.
- **M1 exit criterion — ESTABLISHED:** M1 exits on demonstrated sustained self-maintenance of the founder under finite resources, not growth, reproduction or viable descendant establishment. Reproduction and descendant establishment remain M2. This is consistent with the previously approved pre-evolution gate: the combined pre-evolution proof requires M1 and M2, while M1 alone does not require M2 outcomes.

### Research/implementation boundary

The approvals above settle profile direction and scope, not the numerical or mechanistic details. The following remain UNDECIDED until evidence-backed specification is completed: exact molecular/source species where not named; stoichiometric vectors and constituent fractions; founder and environment quantities; transport/reaction kinetic equations and calibrated coefficients; D3 coupling; D4 uptake realizers and their energy effects; D5 route chemistry; D6 precursor/cofactor/energy recipes; D7 assembly chemistry and mechanics; D8 trigger thresholds and lifecycle routes; capability expression/renewal costs; water-potential/osmotic equations; ion/pH regulation; and scientifically justified acceptance horizon/tolerances.

**Implementation rule:** unknown required effects remain unresolved and block quantitative execution; they are never silently treated as zero. Continue balanced cross-system closure across environment, materials, energy, structures, information, transformations/processes, lifecycle, spatial state and executable validation. Do not reopen previously approved architecture or invent biological values to clear a software gate.


## 2026-12-07 — General biological simulation foundation approved

**User-approved architectural requirement:** M1 must implement a general biological simulation foundation. Prokaryotic biology is the first organism configuration/reference profile, not the universal organism model and not a hardcoded limit on future life.

The simulation kernel and shared contracts must remain organism-architecture agnostic. Biological architecture belongs in versioned organism/profile/genome configuration and explicit structures, compartments, membranes, machinery, capabilities, transport routes and lifecycle processes. The initial M1 founder remains the approved monoderm, predominantly cytosolic heterotrophic reference organism; this approval does not expand M1's scientific scope or require eukaryotic biology to be implemented now.

Future configurations must be able to represent, without replacing the core transaction engine: multiple and nested membranes; membrane-bounded compartments and organelles; distinct genetic organization; cytoskeletal/internal transport machinery; organelle-specific material/energy inventories and processes; endosymbiotic origins and persistent symbiosis; colonies and multicellular individuals; differentiated cell types, tissues and organs; and plant-, fungal- and animal-like architectures. These are future extensibility requirements, not claims that each feature is already implemented or that evolution will follow a predetermined sequence.

**Architecture guardrails:** do not encode one membrane, one PG sacculus, a nucleoid, a fixed organelle set, one cell type, or a single-cell organism as universal kernel invariants. Keep M1-specific constraints in its profile and acceptance contract. Use generalized identity/versioned structure and compartment ownership, shared resource/energy accounting, explicit transport and transformation contracts, and organism/colony composition models. Do not introduce speculative biological values or prematurely implement future biology merely to satisfy this requirement.

**M1 implementation consequence:** audit existing organism, founder, profile and structure contracts for accidental universal assumptions. Generalize only those contracts that are currently hardcoded in shared layers; retain the approved M1 profile restrictions as profile-level requirements. Record future eukaryotic, symbiotic and multicellular support as architectural compatibility work, not as an M1 viability deliverable.


**BCC118 — Conditional homeostasis requirement (2026-12-07):** The M1 default founder machinery manifest no longer unconditionally requires Fm12 ion/pH homeostasis. This aligns the implementation with approved decision K: passive water exchange is baseline; active ion/pH regulation is required only when the selected phenotype/profile needs it and a complete physical mechanism/accounting contract exists. A profile may still explicitly require the machinery. No transport mechanism or energy cost is inferred. CI pending; see [BCC118](research/BALANCED-CLOSURE-CYCLE-118-CONDITIONAL-ION-PH-HOMEOSTASIS.md).


**BCC119 — T0 ATP reserve gate (2026-12-07):** The approved finite ATP reserve is now enforced at M1 founder readiness: zero/non-positive ATP is a blocker in the EnergyReserve domain. This does not invent a quantity or prove that a positive amount is sufficient for bootstrap. Quantitative ATP sufficiency and full bootstrap feasibility remain open. CI pending; see [BCC119](research/BALANCED-CLOSURE-CYCLE-119-T0-ATP-RESERVE-GATE.md).


**BCC130 — Approved initial M1 source strategy (2026-12-07):** The first M1 organism profile will use defined L-glutamine/L-glutamate sources through ATP-coupled GlnPQ-like acquisition, inorganic orthophosphate through ATP-dependent uptake with explicit aqueous speciation, no assumed free-cysteine pool until a supported cysteine/cystine/peptide route and redox/persistence ledger are selected, and demand-derived (not universal) amino-acid source membership after R3/PG/T0/internal-route reconciliation. This approves source strategy only; exact material IDs/versions, transporter/response-law evidence, speciation, ATP coefficients, and source stock remain blockers to executable routes. The shared kernel remains architecture-neutral. See [BCC130](research/BALANCED-CLOSURE-CYCLE-130-APPROVED-M1-D4-SOURCE-STRATEGY.md).


## 2026-12-08 — Adaptive-resolution biological representation approved

**User-approved architectural direction:** EvoSim2.0 will support adaptive, mixed-resolution biological representation. Resolution is contextual to the simulation/experiment, state and process; it is not a permanent property of an organism type. A single run may mix aggregate functional pools, sub-pools, identified materials and selected detailed chemical species, including different resolutions among cells.

**Accounting invariants:** absolute dimensioned quantity remains the conserved basis. Normalized composition fractions, concentration/activity, functional availability/accessibility, capacity and uncertainty/information loss are distinct descriptors with explicit semantics. Percentages never replace absolute quantities. Unknown composition must not be converted into guessed exact species. R1–R10 remain functional accounting categories, not chemical identity classes. Metabolites, cofactors, protons, water and coproducts must retain their proper separate accounting where required.

**Transformation guardrail:** aggregate-level execution is permitted only when the transformation's behavior and all declared conservation constraints are valid at that resolution. If a hidden distinction affects substrate identity, stoichiometry, reaction direction, products or energy, require evidence-backed refinement or fail closed without state mutation. Refinement and coarsening must conserve represented constituents and preserve the existing read-only evaluation and atomic commit boundary.

**Implementation sequence:** pause broad expansion of detailed biochemical inventories; establish the resolution contract and conservative refinement/coarsening; prove transformation compatibility; integrate R1–R10 and migrate D1–D8 incrementally through real resource pathways; use the existing detailed Glm catalog/pathway as a mixed-resolution stress test; then benchmark hundreds and thousands of cells. This is a staged refactor, not a wholesale M1 rewrite. The general-biology foundation remains mandatory, with prokaryotic biology as the first organism configuration.

**Status boundary:** this is an approved architecture direction, not evidence of implementation, chemical pathway closure, M1 viability or performance. Detailed schema fields, algorithms and thresholds remain implementation work and must be justified by existing contracts and evidence. See [Adaptive-Resolution Foundation Plan](ADAPTIVE-RESOLUTION-FOUNDATION-PLAN.md) and tracking [Issue #14](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/14).


**Implementation update (2026-12-08):** The first adaptive-resolution code slice is merged and CI-verified. It introduces versioned resolution policy, aggregate pool quantity, provenance-backed composition and pure mass-refinement proposals with exact material-version checks and explicit partial-composition remainder. This validates only the initial representation/proposal boundary; it does not establish runtime transaction integration, transformation compatibility, D1–D8 migration, sustained flux or population performance. See [PR #15](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/15), merge commit `a3201e5411e674bc44a11ee60d975877b7172be3`, and post-merge CI [48089225672](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48089225672).


**Adaptive-resolution runtime integration (2026-12-08):** PR #16 is merged. The first live R-pool integration, exact-version runtime refinement and atomic-commit test are implemented; PR CI passed for Rust and GUI. Partial/unknown composition remains aggregate and blocks lossy replacement. This is not yet full adaptive simulation: mixed refined/unknown remainder representation, coarsening, transformation resolution contracts and D1–D8 migration remain open. See [PR #16](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/16) and post-merge CI [48092214165](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48092214165).


**Mixed-resolution owner/coarsening increment (2026-12-08):** PR #17 merged as `a40d7e641a42b0ec18b38a53ccac0f3be7ea7325`; PR CI [48094737202](https://github.com/${repo}/actions/runs/48094737202) and post-merge CI [48095003622](https://github.com/${repo}/actions/runs/48095003622) passed Rust and GUI. It adds identified-plus-unresolved R-pool storage, partial aggregate refinement into a mixed owner, evidence-preserving coarsening from mixed and fully identified mass inventory, and revision-bound candidate staging. Unknown remainder is not assigned invented material identity. This is a first bidirectional mass-basis slice, not full ARF-2 completion; generic quantity-basis composition, uncertainty/availability semantics and transformation resolution contracts remain open. See [PR #17](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/17).


**ARF-3 first slice (2026-12-08):** PR #18 adds transformation input minimum-resolution requirements and shared/runtime enforcement. Exact identified material in mixed pools is allowed; aggregate owners request refinement; unknown remainder is not treated as substrate; detailed chemistry defers. Aggregate-native effects and output-side requirements remain open. CI pending. See [PR #18](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/18).


**ARF-3 output-side slice (2026-12-08):** PR #19 adds per-output resolution requirements and checks. Mixed and absent destinations can receive identified material; adaptive aggregate destinations request refinement; unresolved destinations defer. Aggregate-native effect/ledger semantics remain open. CI pending. See PR #19.


**ARF-4 first pathway proof (2026-12-08):** PR #20 merged as `d730cd1638c7ef35c8a58cdcb1feb16565bdd165`. Public D1 acquisition now succeeds with mixed R6, reconciles environmental debit to identified glucose credit, and preserves unknown remainder/evidence. Cytosol validation reads only identified mixed-pool entries. PR CI [48099036304](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48099036304) passed; post-merge CI pending. D2–D8 pathway migration remains open.


**ARF-4 D1→D2 mixed-resolution proof (2026-12-08):** PR #21 merged as `6eedd807b0f70a01360823e643f8411377a5f7cc`. D1 acquisition feeds D2 fermentation through mixed R6. D2 consumes only identified glucose, preserves unknown remainder/evidence, updates cytosolic free glucose, and retains lactate/ATP accounting. PR CI [48099664649](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48099664649) passed Rust + GUI; post-merge CI pending. D3–D8 integration remains open.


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


## BCC162 status update — typed accounting locations (2026-12-08)

Proof-bound aggregate chemistry ports now declare typed `TransformationAccountingLocation` values; proof binding fails closed when any input/output location is absent. CI passed on exact commit `a5eb4dd3c06eb37ffee2118a7da03d9df1da7501` (Rust and GUI jobs, push run 48167802211 and pull-request run 48167818176). This does not authorize or execute a transformation. Runtime owner resolution, run-pinned profile/catalog checks, exact derived feasible-set retention, energy/cofactor/phase-volume staging, atomic publication and rollback remain unresolved. M1 remains paused.


## BCC162 status update — candidate-runtime owner resolution (2026-12-08)

Proof-bound aggregate input/output ports now resolve read-only to authoritative runtime owners using typed accounting locations. A mismatched owner class is rejected, with tests for success and rejection. Exact commit `62ed47db4981614fdb88b51aab24f7170a95a6e3` passed push CI run 48168755254 (Rust engine and GUI typecheck/build). This does not stage or publish effects. Exact inventory stock/quantity validation, run-pinned profile/catalog authorization, derived joint-feasible-set representation, energy/cofactor/phase-volume validation, candidate mutation and atomic rollback remain unresolved. M1 remains paused.


## BCC162 status update — exact derived-composition class (2026-12-08)

A proof-carrying exact derived-composition path now exists for one-to-one, bijective mappings with exact unit mass yield and unique output identities. It preserves the original bounded simplex and correlations by relabeling constituent identities; it preserves partial unknown remainder unchanged. Non-bijective/split/colliding mappings fail closed with `NotExactlyRepresentable`. Exact commit `64b6bd841fb48f98accfc6b167b7085997f8a68d` passed push and pull-request CI runs 48169309031 and 48169324335 (Rust engine and GUI typecheck/build). This does not yet materialize a runtime pool or enable execution. M1 remains paused.


## BCC162 status update — exact output-pool materialization (2026-12-08)

An exact proof-derived output composition can now be materialized as a persistent bounded mixed-resolution pool. The constructor accepts only the verifier-created exact-derived type and preserves total, fractions, joint constraints, characterization, unknown remainder and provenance. Complete and partial cases are tested. Exact commit `02e85213a682da8417f3f36d283b8e215a5485e1` passed push and pull-request CI 48170212877 and 48170230332. No authoritative runtime inventory has yet been mutated; operation authorization, stock validation, complete side-effect staging and atomic rollback remain unresolved. M1 remains paused.


## BCC162 status update — profile authorization and candidate staging (2026-12-08)

Aggregate chemical operation definitions are now registered and resolved through exact profile/definition versions; cross-profile and duplicate definitions fail closed. A narrow VersionedState candidate path validates proof source snapshot, exact material-catalog version, profile-owned definition, point-valued mass inputs/outputs, neutral energy, no cofactor/phase-volume effects, and a single organism R-pool output. It debits consumed inputs on a clone and installs a proof-derived bounded pool, retaining joint composition and unknown remainder. CI passed on commits 2934994a (run 48171183415) and 6306123f (run 48171836136). Candidate is not yet committed; run-pin source integration, complete side-effect validation, aggregate transaction record/atomic commit, and rollback/stale-race tests remain open. M1 remains paused.


## BCC162 status update — end-to-end candidate proof (2026-12-08)

End-to-end candidate staging is now tested for an exact environmental source to organism R6 bounded-pool conversion. The test proves source mass is debited only on the candidate, output pool retains its exact joint composition, and original runtime remains unchanged. Debits derive from exact source simplex fractions and total, not widened LP marginal projections. CI passed on `67d47bf5ceffe84fe2943e07814b17b164593c49` (48172761256). Still not published: run-pinned configuration integration, aggregate transaction/commit coordinator, rollback and stale-race/multi-owner tests remain required. M1 remains paused.


## BCC162 status update — run-pinned candidate staging (2026-12-08)

Aggregate candidate staging is now exposed through SimulationState and uses only its retained run-pinned profile catalog, profile version and material catalog. It rejects profile mismatch and missing pins and stages against the exact proof snapshot. CI passed on `a578483afacbde8fe5be00d4cd5a507a1175ae74` (48173126956). This remains a candidate, not a committed state transition. Aggregate-specific transaction/proof record, commit-scope validation, AUD-089 publication, stale rejection and rollback tests remain outstanding. M1 remains paused.


## BCC162 status update — typed transaction and commit integration (2026-12-08)

Typed `AggregateChemicalEffectRecord` and transaction attachment/matching now retain proof provenance, source/derived joint composition, material ports, exact quantity intervals and side-effect ledger. `SimulationState::commit_aggregate_chemical_effect` validates request/execution/definition/snapshot, proof/method conservation references, all owner scopes and a material state-change reference per port; it stages from run-pinned catalogs and publishes through AUD-089. CI passed on 4efa621 (48174132629) and 19455c8 (48174318002). Full commit, stale-snapshot and late-failure rollback tests are still outstanding; candidate staging is the only end-to-end-proven path. M1 remains paused.


## BCC162 status update — full commit, stale rejection and rollback verified (2026-12-08)

The current narrow BCC162 execution class now has a full `SimulationState::commit_aggregate_chemical_effect` integration test. It uses run-pinned profile/material catalogs and validates proof-bound source snapshot, input/output port records, material state-change references, environment/organism commit scopes and AUD-089 publication. Three cases pass: successful environmental debit plus organism bounded R6 credit with request/execution/transaction history; stale proof snapshot rejected before publication; and late request-outcome failure after candidate staging with runtime, transaction registry and execution history unchanged. Exact head `72d6dc1d334f7f7a5457a9a581fa1953084f7470` passed CI [48179722063](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48179722063) (Rust fmt, Clippy, workspace tests, GUI typecheck/build).

This closes the immediate full-commit/stale/rollback test gap for the supported narrow operation class. It does not close BCC162 for general chemistry: non-bijective/split output mappings, non-neutral energy, cofactors, phase-volume effects, broader owner topologies and adaptive cross-resolution stress tests remain outstanding. M1 remains paused.


## BCC162 typed port semantics hardening — 2026-12-08

`AggregateChemicalPortRecord` now retains `TransformationAccountingLocation` directly and stores disposition as the direction-tagged enum `AggregateChemicalPortDisposition::{Input, Output}`. This removes lossy/debug-string serialization from the in-memory transaction audit record. Commit integration assertions verify `EnvironmentalMaterial + Input(Consumed)` for the source and `OrganismResourcePool(UsableCarbohydrates) + Output(Product)` for the destination. Exact commit `8e769c9f556ee6e795b4b8472b46659ebf1e3524` passed CI run [48180679834](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48180679834) (Rust fmt, Clippy, workspace tests, GUI typecheck/build). Scope remains unchanged; no additional transformation topologies or side effects are claimed.


## BCC162 unsupported energy-effect rejection test — 2026-12-08

A proof-bound aggregate conversion proposal with a non-zero energy debit is now explicitly tested at candidate staging. The runtime returns `UnsupportedSideEffects` and leaves the candidate runtime unchanged. Exact commit `e3abc49862e429fedf316e3e86713b0efb8f3049` passed CI [48181295805](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48181295805). This verifies fail-closed behavior; energy-coupled execution remains unsupported until its owner, evidence and atomic commit ledger are implemented.


## ARF-1 adaptive policy ownership checkpoint — 2026-12-08

The active run may now retain an explicit `AdaptiveResolutionPolicy` through `SimulationConfig` and `SimulationState`; snapshots persist it under schema version 3. State/process override resolution inherits unspecified fields, permits narrowing only, and rejects any attempt to widen run bounds or re-enable disabled refinement/coarsening. Tests cover nested overlays and snapshot round-trip. Exact commit `48decf6ed4829e58882368792b69ada5ea9a96b2` passed CI [48182073445](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48182073445). This is a partial ARF-1 closure only: persistent override ownership at individual states/process definitions and routing all adaptive operations through the run resolver remain open.


## ARF-1 state/process policy ownership follow-through — 2026-12-08

A state-level policy override can now be retained through `SimulationConfig`/`SimulationState` and survives SimulationSnapshot schema v3. A process-level override is retained directly on `ProcessExecution`. The new process resolver applies run → state → process in order and preserves the no-widening/no-reenable rule. Exact code head `87a89803e5a866d807d0507c716184c944f03bb9` passed CI [48182669278](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48182669278). Remaining: route every adaptive operation through the resolver and integrate process execution history into durable snapshot/recovery semantics.


## ARF-1 policy-enforced candidate API checkpoint — 2026-12-08

SimulationState now exposes candidate-stage entry points for bounded refinement, identified refinement, mixed coarsening and identified coarsening. They require the exact ProcessExecution and resolve the pinned run policy plus retained state/process overrides before delegating to snapshot-pinned runtime candidate builders. A regression verifies missing run policy blocks adaptive candidate staging. Exact code head `a4659c5df16c0232d7807817c3db13cb3145693a` passed CI [48183221184](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48183221184). This establishes the authoritative path; migration of all production call sites and durable process-history recovery remain open.


## ARF-1 process-policy candidate integration test — 2026-12-08

A real adaptive R6 refinement now verifies process-level policy enforcement end to end: a process override disabling refinement is rejected without changing authoritative runtime state; an unrestricted process produces an isolated refined candidate and leaves authoritative state untouched. Exact code head `da3e9a34a44648d0607c6bae09f77d904b451aef` passed CI [48183821083](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48183821083). This validates the new SimulationState policy-enforced candidate entry point; migration of all production call sites remains outstanding.


## ARF-1 public adaptive policy bypass removed — 2026-12-08

Low-level runtime mutation and VersionedState candidate methods for adaptive refinement/coarsening are now crate-private. Public callers must use SimulationState entry points that resolve the pinned run/state/process policy before candidate staging. Exact code head `5becb26e7245340363a6204e653a6df2c6ae18ea` passed CI [48184339055](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48184339055). This removes the external bypass; internal call-site discipline remains required.


## ARF-2 explicit quantity-basis composition checkpoint — 2026-12-08

Added a separate `BoundedQuantityComposition` representation carrying `MaterialQuantityBasis`, exact constituent identity/version, joint fraction bounds, characterization and unresolved remainder. Amount/count cases and simplex validation are tested. It does not infer cross-basis conversion and is not yet executable through the mass-based feasible-set or transaction path. Exact code head `d04e390efe5d8f3d76e5c2ca703875101a7eee7e` passed CI [48184790073](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48184790073). Basis-specific conservation and operational pathways remain open.


## ARF-2 adaptive-pool basis retention checkpoint — 2026-12-08

AdaptiveMaterialPool now retains an evidence-backed `BoundedQuantityComposition` for amount/mass/count basis only when its basis matches the pool's total quantity. Existing mass refinement rejects this representation rather than converting or ignoring it. Amount/count pool retention, mismatch and fail-closed behavior pass CI [48185218024](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48185218024) on code head `4e8d4fd5b6833b8e8df18247dd1746d1ba70b167`. Executable non-mass pathways remain open.


## ARF-2 amount-basis refinement proposal checkpoint — 2026-12-08

Added a pure amount-of-substance refinement proposal that preserves exact source total, joint constituent intervals, unresolved remainder and evidence while resolving exact catalog material versions. Count-basis refinement remains rejected pending integer-lattice feasibility. Exact code head `ccf25ff19b1b006358a60a1d7ad1325ce5d32f8c` passed CI [48185694907](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48185694907). Runtime staging and transaction publication remain open.


## BCC163 — next aggregate-transformation proof gate (2026-12-08)

PR #38 exact code head `c5fc86d9fb6a2a0d3cf6248233c8b869b2b70c48` passed CI [48185845830](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48185845830); documentation synchronization passed [48185838812](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48185838812). PR #38 remains open/draft.

The next implementation target is **BCC163: a proof-carrying derived feasible-set representation for split/multi-output aggregate transformations**. The current executable path remains narrow (bijective one-to-one, unit-mass-yield, point-valued mass ports, energy-neutral, no cofactor/phase-volume effects, one organism R-pool output). Do not broaden it by reconstructing sibling outputs from marginal intervals.

BCC163 must retain one shared source feasible set and transformation mapping across sibling output projections, preserve unknown remainder and material/version/disposition evidence, and prove complete-feasible-set mass plus directly evidenced elemental-mass conservation. A combination of output maxima that is not jointly feasible must not be spendable. First increment is pure proof/verifier work; runtime publication remains blocked until exact output representation, owner staging, side-effect accounting and atomic rollback are separately verified.

Current related gates remain open: amount-basis runtime staging; count-basis integer-lattice feasibility; production adaptive-operation call-site migration and process-history recovery; general energy/cofactor/phase-volume effects; Glm interoperability; D6–D8; population scaling. M1 remains paused under BCC147.


### BCC163 implementation checkpoint — shared output lineage

Code commit `037e79cce659997221dbe70d3cdf25ff5f21accc` adds `CorrelatedAggregateOutputSet`, which owns one verifier-created feasible-set proof and exposes sibling output bounds only as borrowed views retaining that common proof. A regression demonstrates two 10 kg marginal maxima from one 10 kg source and verifies both views share one source proof. CI [48206148248](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48206148248) was queued at the time of this record.

This is a representation/lineage increment, not a complete joint-output feasibility solver and not a runtime transaction. The next required increment is a query that verifies whether a requested vector of sibling output allocations is jointly feasible under the source simplex and mapping. Until that exists, no output marginal may be treated as independently spendable and no runtime adapter is widened.


### BCC163 implementation increment 2 — joint output feasibility

Code commit `d97fee483b5573b8be56028d3ae23f37318a9e13` adds a conservative exact-vector feasibility classifier over the shared output proof. It reconstructs the output-by-source yield matrix, solves only full-column-rank systems, and checks a common source total against constituent fraction and unresolved-remainder bounds. Tests cover an impossible pair of marginal maxima, a feasible 6 kg + 4 kg vector, and rank-deficient fail-closed behavior.

GUI CI passed. Rust CI attempts [48206644583](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48206644583) and [48206652041](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48206652041) failed during rustup/toolchain download before compilation; retry is queued. Validation is therefore pending. Rank-deficient mappings remain `Underdetermined`; no approximate source allocation or runtime mutation is authorized.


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

Code head `2dbea22998593c0e1a12a7ac309e8aa24afe79ed` passed CI [48322211545](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48322211545). The aggregate proof-bound candidate path now stages exact mol-ATP effects, point-valued cofactor inventory effects with explicit owners and pinned material definitions, and supported phase-volume effects on the same isolated candidate. Durable transaction records retain the detailed cofactor/phase-volume effects and require matching Energy/PhaseVolume state-change references.

This is an implementation increment, not scientific approval of any biological coefficient. Non-neutral physical joule effects remain blocked until a supported physical-energy owner contract exists; ATP is not used as a joule substitute. Interval-valued/retained cofactor effects and uncertain output-polytope inventories remain gated. ARF-3 remains partial and M1 remains paused.


### BCC165 — explicit physical energy ownership (2026-12-09)

Physical joules are not treated as ATP. The only currently supported aggregate physical-energy debit is the organism-owned, profile/snapshot-pinned D3 gradient reserve. Aggregate proposals must carry an explicit owner, Energy state-change reference and evidence; the dedicated versioned commit path verifies exact D3-derived work and publishes the reserve debit atomically with the other effects. Joule production, generic energy owners and inferred conversions remain fail-closed. CI passed [48326137576](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48326137576); a full end-to-end aggregate+D3 transaction regression and broader acceptance remain open. ARF-3 remains partial and M1 remains paused.


### BCC166 — fail-closed aggregate/D3 coupling decision (2026-12-09)

A physical joule debit may not be attached to an aggregate transformation merely by supplying an organism D3 reserve and a proton amount separately. The verified aggregate proposal must itself prove the exact consumed proton material, catalog version, cytosol owner and molar extent used by the D3 work calculation. Exact reserve exhaustion is also rejected; a successful debit leaves a positive balance. The current aggregate proof is mass-basis and cannot yet meet the molar-port requirement, so the combined path remains fail-closed. Add exact molar substrate evidence to the proof model before enabling a successful combined commit; never infer molecular weights or conversions. CI passed [48328823320](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48328823320). M1 remains paused.

## Superseding decision/status checkpoint — 2026-12-09 (BCC162–BCC167)

The BCC162–BCC167 implementation stack is merged into `implementation/step-0-foundation`; final merge `b3c0ac347257f782297985aa6ff64cfb60acc716`; post-merge CI [48351442779](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48351442779) passed.

Decision: preserve explicit quantity bases and evidence. Do not infer mass↔mole or joule↔ATP conversions. The D3 proton identity transfer is a catalog-pinned molar port alongside the mass-basis aggregate proof, and the combined aggregate/D3 transaction is now positively validated.

ARF-1 is sufficient for current foundation use: policy inheritance/overrides, process ownership, snapshot-v4 process-history persistence, and policy-enforced SimulationState adaptive APIs are present; lower-level adaptive mutation APIs are crate-private. A 38-file Rust source audit found no production adaptive call sites outside implementation/tests, so no speculative call-site migration or orchestration layer is required. New production callers must use the policy-enforced APIs.

Defer uncertain output-polytope runtime inventory, interval cofactor execution, count-basis refinement, universal conversions and population-scale benchmarks unless a specific M1 operation demonstrates the need. Keep a focused Glm aggregate/detailed coexistence test as the remaining compatibility gate. Then resume M1 at D6 Gate 1 (BCC141); D1–D3 mixed-R6 and D4/D5 mixed-R2 work are retained, not repeated.

## Sequencing correction — 2026-12-09: defer Glm runtime gate

Existing tests already cover Glm species identity/catalog extension and structural profile transformation definitions/handoffs; existing D4/D5 mixed-R2 tests cover detailed identified processing alongside unresolved aggregate remainder. Glm transformations are intentionally not executable yet. Do not add Glm runtime execution as a prerequisite for D6 Gate 1. Defer ARF-5 runtime compatibility until a selected M1 route requires it.

Resume M1 planning at D6 Gate 1 (BCC141): close the profile-owned mDAP exact ionic/speciation identity and finite supply dependency. BCC146 records possible biosynthesis routes but does not select a route or organism enzyme manifest. No route is inferred; D6 chemistry remains blocked pending that evidence-backed profile choice.

## BCC168 — explicit unresolved peptidoglycan supply route (2026-12-09)

The profile target-demand schema now represents `PeptidoglycanSupplyRoute` as a peptidoglycan-only, profile-versioned descriptor slot. It can be explicitly unresolved without a value. The regression keeps the approved mDAP chemotype while leaving exact material identity and supply route unresolved; the profile remains non-executable until the required slots are evidenced.

PR #54 merged as `69a50f0602c42aa84d432f518567681fd833ef81`; post-merge CI [48353672634](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48353672634) passed. No mDAP species, ionic form, supply route or organism enzyme manifest is selected by this change.


### BCC169 — exact mDAP material candidate (2026-12-09)

The approved first-profile mDAP chemotype now has a version-1 production material candidate for the meso-2,6-diaminopimelic-acid dizwitterion (ChEBI:57791; PubChem CID 1549101; formula C7H14N2O4; net formal charge 0; (2S,6R); InChIKey GMKMEZVLHJARHF-SYDPRGILSA-N). It is the major species at pH 7.3 according to PubChem's ChEBI-sourced annotation. Since the profile has not pinned a numeric intracellular pH, the candidate is not yet treated as an approved profile species convention. PR #55 merged as 09e88b3f7fea71f813f99c0a3da1186e4e482dfa; CI 48360662151 passed. The finite mDAP supply route and profile machinery remain open; no D6 reaction is executable.


## BCC182 — M1 return-to-integration sequencing (2026-12-09)

The generalized transaction foundation has advanced beyond the older sequencing snapshots. PR #38/BCC162, PR #50/BCC164 and PR #53/BCC167 are merged, with post-merge CI 48351442779 passing. Adaptive resolution remains partially generalized, but unsupported uncertain-output and interval-cofactor cases are not universal blockers for M1.

The immediate M1 integration target is Issue #66: combine the existing D1→D2→D3 mixed-R6 proof and D4→D5 mixed-R2 proof into one founder/environment run, preserving finite source accounting, exact identity/version/ownership, state-revision history, ATP, transaction provenance and unresolved pool evidence. Add the required failure rollback cases. Keep all synthetic fixture quantities and response coefficients explicitly test-only. M1 is active but not demonstrated. Issue #67 separately requires an engine-backed renderer; final acceptance still requires D6–D8 and finite-horizon viability.


## BCC183 — Issue #66 positive-path integration verified (2026-12-10)

Draft PR #68 combines the existing D1→D2→D3 mixed-R6 proof and D4→D5 mixed-R2 proof in one founder, one finite environment, one SimulationState and one continuous revision chain. The integrated regression asserts each operation's committed revision and request/execution outcome, transaction history, finite aqueous L-glutamate debit, ATP debit/balance, and final preservation of the unresolved R6/R2 remainders and their evidence. Exact head `a9eb31f3fa2cdd1dbc23ef56beaec671a2cad030` passed CI run `48442183971`: `cargo fmt`, Clippy with warnings denied, all 503 workspace tests, and GUI typecheck/build.

PR #68 remains draft and Issue #66 remains OPEN. Remaining acceptance work: explicit combined-state failure/rollback cases for insufficient source, stale proposal/snapshot, wrong material version and destination, ATP underflow, and late commit failure. Each must assert no changes to affected environmental/organism owners, ATP, state revision, transaction registry, request outcome or execution history. Synthetic fixture quantities and coefficients remain test-only; no biological calibration claim is made.


## BCC192 — approved synthetic M1 L-aspartate field (2026-12-10)

The user approved a first-profile synthetic concentration field over the BCC190 radius-15 axial-hex disk: 721 patches, one layer thick; 663 patches at a uniform 2 nM dissolved L-aspartate background; and 58 patches at 15 nM, arranged in three compact deterministic clusters of 20, 19 and 19 patches centered at (-7,0), (7,0) and (0,7). The 15 nM concentration and cluster geometry/locations are synthetic scenario assumptions, not georeferenced Lake Zurich observations. BCC191's sampling-scale limitation remains in force.

The exact coordinate set and finite-stock calculation are recorded in [BCC192](research/BALANCED-CLOSURE-CYCLE-192-USER-APPROVED-SYNTHETIC-L-ASPARTATE-INITIAL-FIELD.md). The Rust core's `m1_initial_field` module generates the deterministic concentration assignments and requires an explicit aqueous volume for conversion to molar inventory. It does not yet seed the production World or choose material catalog identity/version and environmental conditions. Rendered map, patch export and runtime world-seeding integration remain open. This profile decision does not establish transporter capability, D6 execution or M1 viability.


### BCC193 — M1 patch geometry and aqueous volume standard (2026-12-10)

**Status: USER-APPROVED.** The first M1 reference world uses a uniform 100 µm patch depth and a 1.0 nL geometric volume per patch. For regular pointy-top hexagons, this determines area as 10,000 µm² and centre-to-centre spacing as 107.4569931823542 µm (A=(√3/2)d²; V=A·h). The former 100 µm centre spacing and 0.8660254 nL patch volume are superseded. The radius-15 world remains 721 horizontal patches and has 721 nL total geometric capacity; at T0, with no non-aqueous phase occupancy, total aqueous volume is also 721 nL. BCC192 concentrations and hotspot coordinates are unchanged. Recalculated finite L-aspartate stock is 2.0e-18 mol per 2 nM background patch, 1.5e-17 mol per 15 nM hotspot patch, and 2.196e-15 mol total across the world. Code updates are on branch `m1/standardize-100um-1nl-patches`; implementation and test validation are pending. This geometry choice does not resolve bathymetry, environmental conditions, material identity/version, or runtime initialization.


### BCC194 — M1 finite reference World materialization (2026-12-10)

**Status: ENGINE CONSTRUCTOR IMPLEMENTED; PRODUCTION CATALOG/RUN ADMISSION OPEN.** `build_m1_reference_world` now converts the approved BCC192 field into the engine's actual `World` type. It builds all 721 patches, writes finite molar L-aspartate inventories, creates matching exact-version aqueous phase allocations, and records T0 phase volumes using BCC193's 1.0 nL geometric capacity. The builder requires explicit environmental conditions, boundary, world identity/origin, material ID/version and catalog. It accepts only a catalog definition whose chemically defined identity is CHEBI:29991, and rejects missing versions without fallback. Tests use a constructed fixture catalog; they do not establish that a production catalog entry exists.

The geometry/field materialization layer is therefore implemented and testable, but a configured M1 simulation run is not yet available. Remaining gates: production material catalog admission and run pin; EnvironmentConfiguration metadata/provenance and catalog validation; approved production environmental conditions and boundary; map/export; other finite D6 stocks and reaction ownership; D6–D8; renderer and finite-horizon viability.


**Environmental condition decision (2026-12-10):** The user approved applying the existing initial-MVS overlay to the M1 reference world. The approved values are 20 °C, pH 7.2 and 101.325 kPa, applied uniformly to all 721 patches; the constructor enforces the closed finite-world boundary. This resolves the M1 initial-condition selection only and does not establish a universal lake-like freshwater profile. Implemented in PR #81, merged at `9cb7438108a65ce6db83998488fc25b9eb7c6b5e`; exact-head CI #48595135746 passed Rust and GUI. Production material-catalog admission/version and complete configuration/run pinning remain open.

**Implementation status update:** BCC194 is merged via PR #80 at `dbd988f4b01982581372e7c0d5e572186fb24619`; exact-head CI run 48591338549 passed Rust formatting, Clippy, all workspace tests and GUI typecheck/build. No separate post-merge push run had appeared at update time. The decision remains open only for production catalog admission and complete environment/run configuration, not for the finite World-construction API.


**M1 configuration progress (2026-12-10):** PR #83 is merged at `fe80ac1b9bced86c0f4bf1c88808685185c62417`; exact-head CI #48596543296 passed. It adds a builder for a complete versioned M1 environment configuration using caller-supplied exact catalog/material pins, with per-patch provenance and run/catalog validation. PR #82 closed-boundary enforcement is also merged and CI passed. PR #84 merged at `3c368860271914421aaa1493d2e1ca58cf1e393b`; exact-head CI #48599420969 and post-merge CI #48599579648 passed. PR #85 (BCC200 uptake evidence audit) also merged; exact-head CI #48600264549 and post-merge CI #48600402854 passed.


## BCC198 — M1 reference material catalog

The code now exposes a canonical M1 reference material-catalog builder over the existing version-1 ChEBI identities for L-aspartate, ATP, 4-phospho-L-aspartate and ADP. Catalog revision is caller-pinned, not invented by the builder. End-to-end configuration/run-pin regression is included; CI pending. Catalog definition membership does not imply finite environmental stock or reaction execution. Remaining gates include persistent catalog revision selection, uptake authorization, ATP bootstrap and D6 execution.


## BCC198/BCC199 — M1 material catalog and identity integration (2026-12-10)

PR #84 merged at `3c368860271914421aaa1493d2e1ca58cf1e393b`; exact-head CI #48599420969 and post-merge CI #48599579648 passed Rust fmt, Clippy, all workspace tests, and GUI typecheck/build. The canonical M1 reference catalog assembles version-1 ChEBI definitions for L-aspartate, ATP, 4-phospho-L-aspartate and ADP under a caller-supplied catalog revision. The 721-patch environment configuration and RunConfiguration pin are tested end-to-end. The M1 world validator accepts the exact CHEBI:29991 accession as a delimited token while preserving formula/charge descriptors. This closes catalog species definition and configuration/run-pin integration, not uptake or D6 execution.

## BCC200 — L-aspartate D4 uptake evidence gate

AcaP (YlcA) is a direct L-aspartate uptake candidate in *Lactococcus lactis*, but published uptake evidence is at 2.2 μM, approximately 147× above the M1 hotspot concentration and 1,100× above the background concentration. No execution-ready AcaP response law at M1 nanomolar concentrations is established. Do not enable D4 acquisition or invent kinetics. Keep the approved field unchanged while searching for compatible nanomolar uptake evidence. See `docs/research/BALANCED-CLOSURE-CYCLE-200-M1-ASPARTATE-D4-UPTAKE-EVIDENCE-GATE.md`.

## BCC201 — Nanomolar transporter compatibility audit (2026-12-10)

A new candidate, archaeal GltPh from *Pyrococcus horikoshii*, has a published apparent L-aspartate transport Km of 120 ± 30 nM and Vmax 3.7 ± 0.3 nmol mg protein−1 min−1. This is the first direct kinetic curve found in the M1 concentration order. It is **not** an M1-approved transporter: the assay requires an inward Na+ gradient (at least two Na+ cotransported), used 100 mM external NaCl and 30 °C, while M1 is 20 °C with no Na+ concentration/gradient or sodium-maintenance machinery specified. The source organism is a hyperthermophilic archaeon, and the first M1 profile deliberately has no selected named species. The paper reports minimal uptake at the low end of 0–40 °C and Q10 ≈ 3.7 between 20 and 40 °C. Keep D4 uptake disabled and the approved field unchanged. See BCC201.


**BCC201 refinement:** GltPh is not the only research lead. Ring et al. (1977) describe a high-affinity, proton-conductor-sensitive L-aspartate uptake component (system I) in *Streptomyces hydrogenans* at pH 6.5. The accessible abstract does not provide its aspartate Km/Vmax or molecular transporter identity, so it cannot yet be considered a nanomolar transporter or an execution-ready capability. A separate 1983 paper's 0.081 μM value is for glutamate transport, with aspartate only reported as a competitive inhibitor (Ki 0.164 μM); it is not an aspartate transport Km. This is a more relevant mesophilic lead to investigate, not a basis to enable D4. See BCC201.


**BCC201 implementation status:** PR #86 merged at `7f645db6e5b9d1153aa892d1df83da77ba3f73bd`. CI #48603206643 passed Rust and GUI checks on the immediately prior research/documentation head `e76a44f8604b22eb8be9b338dcd443484ae777cd`; the final pre-merge delta was a three-line roadmap-only note. Post-merge CI is pending. The audit identifies GltPh as a nanomolar kinetic lead but not M1-compatible, and *Streptomyces hydrogenans* system I as a mesophilic PMF-sensitive lead whose numeric aspartate kinetics and molecular identity remain unverified. D4 uptake remains blocked; M1 field and conditions unchanged.


**BCC202 — *Streptomyces hydrogenans* ion-coupling refinement:** the 1976 and 1983 follow-up literature indicates that aspartate anion uptake has K+/membrane-potential interactions: K+ and Rb+ stimulate uptake, Na+ inhibits it, extracellular K+ increases apparent affinity about threefold, and a transient hyperpolarization is followed by secondary K+ influx. This does not establish a simple H+ symport law or quantitative K+/Asp stoichiometry. M1 has no approved K+/Na+ concentrations, gradients, or ion-pump maintenance budget. Do not encode this as PMF-only or enable D4. System-I aspartate Km/Vmax and transporter molecular identity remain open. See BCC201/BCC202.


**BCC202 implementation status:** PR #87 merged at `b2c09e4eec1c70bb26af4dfbaefc635486a3d278`; exact-head CI #48603987972 passed Rust and GUI checks. The follow-up evidence shows K+/Rb+ stimulation, Na+ inhibition, an approximately threefold K+-associated increase in apparent aspartate affinity, and transient membrane hyperpolarization followed by secondary K+ influx. No quantitative K+/Asp stoichiometry or complete energy law is established. Numeric system-I aspartate Km/Vmax and transporter identity remain open. No M1 D4 authorization or field change. Post-merge push CI #48604220029 passed on integration head `fd5215199a754d0e3b393464d68f7ed210299c0f`.


## Superseding integration status — 2026-12-10

PR #87/BCC202 is merged and post-merge push CI #48604220029 passed on `implementation/step-0-foundation` head `fd5215199a754d0e3b393464d68f7ed210299c0f`. Issue #66 is closed as completed by the merged D1–D5 integrated acceptance. Issue #67 remains open for the engine-backed renderer.

The approved M1 T0 convention is 100 µm depth and 1.0 nL aqueous volume per patch, with the radius-15 721-patch world and the approved synthetic 2 nM / 15 nM aspartate field. Suspended mineral solids are explicitly omitted at T0; this does not remove suspended phases from the model. Older BCC186 geometry and earlier unresolved suspended-phase entries are superseded.

D4 L-aspartate uptake remains disabled. BCC202 does not establish a quantitative K+/Asp stoichiometry or transport energy law; no K+/Na+ gradients are approved. System-I numerical L-aspartate Km/Vmax and transporter molecular identity remain unresolved. Do not treat the *S. hydrogenans* lead as an executable transporter.

The next biological closure is the finite D6 input/accessibility ledger under the approved aqueous-volume convention, followed by only those D6 operations whose source, energy/redox, cofactor, coproduct and transaction effects are evidence-backed. D7, D8, Issue #67 and finite-horizon M1 viability remain open. Adaptive-resolution limits already documented as deferred are not prerequisites unless a selected M1 operation demonstrates the need.


## M1 founder body geometry approval — 2026-12-10

**USER-APPROVED, PROVISIONAL, PROFILE-SCOPED:** Adopt the 3L capsule reference as the first M1 founder body geometry: 2.0 µm effective total tip-to-tip length, 0.8 µm diameter (radius 0.4 µm). The spherocylinder has a 1.2 µm cylindrical section, derived volume 0.871268 µm³ and external surface area 5.02655 µm². Use these derived values for geometric placement/coverage calculations only. This is not a universal organism geometry and does not authorize hard-coded global defaults.

The approval explicitly excludes wall thickness, PG/membrane coverage and areal density, wall mass/composition, cross-link density, R8 mass estimate, maintenance interval, and repair/turnover rates. All remain unresolved or comparator-only. Body surface area is not wall mass; do not calculate PG demand until a supported coverage/areal-density and maintenance interval basis exists. This approval supersedes the earlier Issue #88 audit wording that called the 2.0 × 0.8 µm capsule merely provisional/unapproved. Issue #94 remains open for body-to-footprint mapping/movement, regional structural state and atomic operations, snapshot/event and renderer integration.


## BCC203 — approved M1 capsule footprint projection (2026-12-10)

**Status: IMPLEMENTED; EXACT-HEAD CI PASSED.** The profile-scoped analytic capsule can now be projected from continuous world position and 12-way heading into the configured pointy-top axial hex world. Projection is a 2-D capsule/closed-hex polygon intersection: each finite patch whose polygon intersects the body is included; boundary contact includes both patches. The world origin and configured patch centre spacing define the axial-to-Cartesian mapping. The projection is pure and does not mutate or infer stored occupancy. An explicit footprint can be checked against the projection, and a sampled movement pose trace can be projected in order for the existing MovementProposal/SpatialOccupancy validation path.

This closes the deterministic geometric mapping convention and provides a movement-trace projection primitive, not full aggregate movement integration. Existing movement proposals still carry explicit footprints; the aggregate movement commit boundary must invoke/validate this projection for each sampled pose before commit. Snapshot/event persistence and renderer integration remain open. The 2.0 µm × 0.8 µm M1 capsule remains profile-scoped; no wall thickness, PG coverage/areal density, wall mass or maintenance/turnover value is inferred. CI #48632970531 passed Rust formatting, Clippy, all workspace tests, and GUI typecheck/build.


**Aggregate validation follow-up (2026-12-10):** `OrganismStateAggregate::validate_body_footprint` now checks its retained continuous position, heading and explicit footprint against the attached profile geometry and supplied finite `World`. `with_validated_spatial_state` returns a replacement aggregate only when the new spatial state passes that same check. This prevents a geometry-bound aggregate from accepting an inconsistent destination footprint through this API. The existing `SpatialOccupancy` owner still performs collision validation and its own occupancy commit; cross-owner aggregate + occupancy atomic commit and per-sample pose validation remain a separate integration gate. Exact-head CI #48633321792 passed Rust formatting, Clippy, all workspace tests and GUI typecheck/build.


## EVO-SPAT-002 — 3D organism body, 2D non-exclusive patch projection

**Status: USER-APPROVED / IMPLEMENTED (2026-12-10).** Organisms retain profile-scoped 3D body geometry and derived body volume/surface area. Their environmental patch representation is a 2D projection only. Do not calculate or allocate aqueous displacement from organism body volume; patch aqueous-volume ledgers are independent and do not include organism-body occupancy. The 2D footprint is not an exclusive reservation and is not a collision model: multiple organisms may occupy the same patch footprint without conflict. SpatialOccupancy stores a set of organism IDs per patch and registration/movement do not reject overlap. Use `occupants()` to enumerate all organisms on a patch; legacy `occupant()` returns `None` when the patch has zero or multiple occupants. The body-to-hex projection is a geometric/rendering/indexing mapping, not a physical volume allocation. No 3D collision, exclusion, or interpenetration model is asserted; if a future operation needs one, it must be separately justified and approved.


---

## 2026-12-11 — Mechanical structural response extension under EVO-STRUCT-001

**Approval scope:** The project owner approved the following architectural direction in conversation on 2026-12-11. It extends the existing Structures foundation and is recorded as an approved project requirement pending its matching board-card synchronization. It does not approve numeric physical calibration.

- The cell wall and internal structural material are two distinct load-bearing systems.
- Each has independent constituent composition, supporting geometry, organization and derived mechanical resistance.
- Both resistance values can change through mutation of heritable structural traits.
- The same disturbance is evaluated independently against each structure; their responses may differ.
- Resistance is derived from underlying physical state, not maintained as a separate mutable health/strength statistic.
- M1 preserves future mutability but does not implement mutation or reproduction.

**Scientific/parameter status:** Architectural separation and independent derivation are APPROVED. The physical values and selected coarse-grained mechanical law remain UNDECIDED until evidence and profile approval.

**Required derivation inputs:** versioned constituent identities/properties, composition/quantity, load-bearing geometry, organization/connectivity/load path, selected stress/failure mode, and applicable profile/environment conditions. Load and resistance must be compatible (for example, both in Pa for the same declared failure mode). Do not assume constituent strengths can be arithmetically averaged.

**Damage contract:** retain the approved proportional-overload principle (D = k\,\max(0,L-R)) only as a conceptual relation until the dimensional meaning of (D), coefficient (k), and conversion into a finite material deficit are explicitly specified and calibrated. Stress excess is not itself a mass, amount or count. The exact deficit must be recorded as a causal regional material removal through existing atomic transaction ownership.

**M1 boundary:** both structures must be instantiated and independently evaluated; the founder's initial PG structural specification/resistance is uniform across its declared regions; one controlled, discrete disturbance must demonstrate differential response; at least one localized PG region must be damaged and repaired through finite D6/D7 operations coordinated by D8. Internal-structure repair is required only if its approved essential-function role makes it necessary. Mutation execution, reproduction, population evolution and general mechanics simulation remain outside M1.

**Implementation tracker:** [Issue #96](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/96). Full ordered plan and acceptance checks: [M1 Mechanical Structural Response and Damage Plan](research/M1-MECHANICAL-STRUCTURAL-RESPONSE-AND-DAMAGE-PLAN.md).

**Traceability:** `EVO-STRUCT-001` governs the structure model; `EVO-MAT-001` material identity/composition; `EVO-TRANS-001` shared operations and atomic effects; `EVO-EVOL-001` heritable mutability/evolutionary neutrality; `EVO-ENER-001` finite ATP accounting; `EVO-SPAT-001` spatial representation. The board's Structures & Information governing card is `shape:structures-foundation-approved`. Board read-back/edit is pending because the live tldraw editor did not become available during this audit; do not claim full board synchronization yet.


### EVO-STRUCT-001 — M1 internal scaffold function and renderer coupling (2026-12-11)

**Status: APPROVED FUNCTION / APPROVED OWNERSHIP BOUNDARY; physical implementation details remain UNDECIDED.**

The M1 internal structural system is a coarse intracellular structural scaffold whose function is to support internal organization and distribute mechanical loads. This does not select a named cytoskeleton/protein network, constituent identities, topology, dimensions or numerical mechanical properties.

The scaffold must have engine/profile-owned physical spatial geometry and organization. The renderer is a first-class consumer of this physical structure contract: it depicts the same engine-owned geometry and committed condition/damage state, optionally through an interior/cutaway view. It must not invent structure geometry or maintain a parallel structural simulation. The same engine-to-renderer ownership rule applies to the PG wall and localized regions.

The scaffold is in organism physical space, not environmental patch space. This decision does not change the 2D patch projection, introduce footprint collision or aqueous displacement, or require general 3D mechanics. Bring renderer contract requirements forward into structure specification and derived-resistance implementation. Exact constituents, coarse topology, geometry, mechanical data and selected load path remain subject to evidence and later approval.


### M1 regional PG transaction foundation — PR #95 merged (2026-12-11)

PR #95 was refreshed against integration, reviewed at its exact nine-file Rust source/test diff, passed refreshed CI (Rust engine and GUI typecheck/build, run #48793412306), and squash-merged as `03513340bef35efaaf83a7f02b1c06b1130f63eb`. It provides typed regional material/condition effects, exact transaction evidence and commit-boundary matching, preserves regional PG allocation as the authoritative material ledger, preserves geometry through structure-state rebuild, and discovers causal regional PG repair demand from committed damage transactions.

This does not approve or implement mechanical resistance values, a disturbance law, damage-to-material calibration, D6/D7/D8 repair orchestration or production damage quantities. PR #93 remains a separate open documentation-only integration task.


## BCC205 — D6 finite-input budget checkpoint — 2026-12-10

**Status:** dependency/source classes reconciled; quantitative input budget and D6 execution remain blocked.

**Established:** synthetic purpose-designed M1 lake scenario; exact finite L-aspartate field; first-profile mDAP succinylase route; NADPH-dependent DapB; LysC Mg2+, DapC PLP(2−), DapE Zn2+ identity choices; positive-only T0 ATP reserve gate; D1–D5 software integration using synthetic fixtures; approved 2.0 × 0.8 µm founder capsule geometry.

**Unresolved:** aspartate acquisition (D4 disabled); glucose field and production D1 realizer; sufficient T0 ATP reserve; NADPH regeneration; pyruvate and succinyl-CoA production/allocation; glutamate source and shared demand; Mg2+/PLP/Zn2+ occupancy and renewal; coproduct ownership/reuse; PG coverage/areal density/mass and causal production damage quantity. No numeric nutrient or founder pool quantities are selected.

**Next gate:** Issue #94 already has profile-pinned body geometry, 2D hex-footprint projection and surface-region ID binding in Rust. Complete aggregate-level binding regressions and snapshot/restore round-trip; then define the localized production damage operation and exact material deficit. Use that demand to close the finite D6 budget and bootstrap ATP/redox pools. Do not populate speculative source fields or implement a reaction with missing finite inputs. See [BCC205](research/BALANCED-CLOSURE-CYCLE-205-D6-FINITE-INPUT-BUDGET-BOOTSTRAP-CLOSURE.md), [M1 synthetic lake profile](research/M1-SYNTHETIC-LAKE-T0-ENVIRONMENTAL-PROFILE.md), [Issue #88](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/88), and [Issue #94](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/94).


### M1 synthetic lake T0 profile and BCC205 — PR #93 merged (2026-12-11)

PR #93 was refreshed against integration and merged separately as `552ebbbbf2c110dc3ff0ef59108cf77d16d00bb4`. It adds the synthetic lake T0 environmental profile and BCC205 finite-input dependency checkpoint, and synchronizes the roadmap/decision register. The source profile now reflects the merged PR #95 regional PG transaction foundation and the approved internal scaffold/renderer contract. It does not add new production nutrient fields, concentrations, founder pools, reaction yields or D6 execution.

Refreshed PR CI passed (run #48794488434) and post-merge integration CI passed (run #48794653886). PR #93 and PR #95 are both closed/merged. M1 remains NOT DEMONSTRATED.


## M1 integration and ATP accounting checkpoint — 2026-12-11

**Integrated:** PRs #97–#107 have been merged into `implementation/step-0-foundation`. This includes the approved MreB-like scaffold architecture contract, evidence-backed mechanical properties and transverse-bending pipeline, localized regional PG damage with causal repair-demand records, and profile-pinnable mDAP/NADPH pathway definitions. These merges do not assign production mechanical calibration values, finite startup pools, or executable pathway flux.

**ATP accounting correction:** PR #108 introduces an explicit ATP-reserve accounting location. ATP reaction ports remain in chemical stoichiometry but are backed by the single organism ATP reserve; they do not create a parallel cytosolic ATP inventory or double-debit the reserve. ADP remains a cytosolic coproduct. Regression tests cover one ATP debit and insufficient-reserve atomic rejection. Exact-head CI passed; merge and post-merge CI remain pending.

**Still open:** production M1 founder/scaffold allocation and geometry; evidence-backed production mechanical calibration; finite source/startup budget (Issue #88); executable D6/D7/D8 repair; engine-backed renderer and visible M1 qualification (Issue #67). No new resource quantities are approved. M1 remains **NOT DEMONSTRATED**.


## 2026-12-12 approval — biological parameter ranges and emergent viability (EVO-BIO-002)

The user approved the principle that biological variables should generally admit a range of plausible values rather than one fixed, universal correct value. EvoSim should model physical constraints and functional mechanisms so viability emerges from the interaction of parameters and environmental conditions.

The following distinctions are ESTABLISHED:
- Physical/chemical admissibility is a hard constraint.
- Functional viability is an outcome demonstrated by actual modeled operation, not a preferred-value checklist.
- Environmental competitiveness is relative to the environment and is relevant to selection only when the corresponding evolutionary processes are implemented.
- A bounded interval does not imply a probability distribution or authorize random sampling.
- Interdependent parameters must be validated as coherent combinations where their governing relationships are established.
- Every range must retain evidence class, source, applicability, assumptions and uncertainty; exploratory estimates remain explicitly provisional.
- One M1 founder is a concrete viable instance, not the universal template for all viable organisms. Selecting its values must not erase the broader parameter-space metadata.

This decision does not approve numerical bounds, distributions, a founder inventory, or universal biological optima. It does not override the existing environmental-configuration policy of universal physical validity only, nor does it authorize preferred biological operating ranges as hard environmental validation constraints.

The detailed contract, safeguards and staged implementation requirements are in [Biological Parameter Ranges, Viability and Environmental Fit](BIOLOGICAL-PARAMETER-RANGES-AND-VIABILITY.md). The authoritative tldraw card `shape:evo-bio-002-parameter-ranges` is synchronized with the approved principle and the 2026-12-12 implementation status.


## 2026-12-12 — Provisional M1 Founder first-run configuration (EVO-M1-START-001)

**Status: PROVISIONAL EXPERIMENTAL CONFIGURATION.** The user approved using defensible literature comparators and model-derived estimates to prepare and test one complete Founder candidate rather than waiting for exact M1-specific measurements. The user also approved examining the actual failure trace and changing the smallest causal input when the first attempt does not work.

This authorizes a revisable first-run configuration, not universal biological constants and not arbitrary defaults. Every value must retain its evidence class, transfer limitation, assumptions and uncertainty. The first-run candidate is documented in [M1 Provisional Founder Starting Configuration v0.1](research/M1-PROVISIONAL-FOUNDER-STARTING-CONFIGURATION-2026-12-12.md).

Provisional candidate values include:
- Freshwater glucose: 10 nM per 1 nL patch as a provisional allocation within the observed low-nanomolar/tens-of-nanomolar free-sugar pool; 5–20 nM is an exploratory scenario bracket, not a glucose-specific measured interval.
- ATP: 3.5 mM nominal, 2.4–3.5 mM active-state comparator range; amount derived from the estimated intracellular volume.
- Membrane: 16.8 million coarse lipid equivalents; 67% PG headgroup comparator with the remainder retained as an unresolved other-lipid aggregate.
- PG: 31.9 nm whole-wall comparator thickness at pH 7, with its preparation/chemotype limits; 37.5% cross-link index comparator; 32.8 fg nominal model-derived PG mass estimate using the 8.2% amino-sugar comparator and an approximate 2× mDAP pentapeptide mass conversion.
- MReB: approximately 716 single-protofilament contour-equivalent monomers is an exploratory cross-study estimate only. It is not an admissible M1 T0 scaffold quantity: the approved profile reference still leaves scaffold incorporation and organization unresolved. Do not wire it into the Founder or derive mechanical resistance from it.
- PG carrier: 150,000-equivalent whole-cell comparator as a low-confidence first-run point candidate, with an explicit T0 available/engaged/recovery partition now materialized by the provisional structural builder.
- Wet PG mechanics: 3 MPa nominal tensile strength and 10 MPa nominal modulus, with cross-study sensitivity brackets and strong transfer limitations.

The values are experimental inputs only. They do not alter the approved M1 phenotype, D1 passive uptake mechanism, D2 homolactic transformation, DapD→DapC→DapE→DapF route, ATP accounting, material conservation, or milestone boundaries. The heterologous MReB 50% assembled fraction remains rejected as an M1 transfer. The 150,000 carrier estimate and all other comparator values remain provisional, not universal defaults.

This configuration does not close missing mechanisms: D1's passive-realizer law at the chosen freshwater glucose concentration, D3 lactate export, D4 aspartate uptake, finite D6 precursor/cofactor budget, D7 PG assembly lifecycle, production capability definitions/instances, genome/R10 carrier, finite acquired stock, or D8 damage/repair orchestration remain open. No M1 viability claim is made.

**Board synchronization:** repository records are updated; live tldraw synchronization remains pending until the board can be read and edited. Do not claim the board is synchronized yet.


## 2026-12-12 implementation update — provisional T0 values are now typed inputs

The provisional 10 nM glucose scenario is now materialized in the canonical M1 environment configuration as finite D-glucose stock in all 721 aqueous patches: 1.0e-17 mol per patch and 7.21e-15 mol total. The exact catalog identity/version is required. This is finite source stock only; it does not implement or authorize D1 uptake. The authoritative renderer now displays this glucose stock alongside L-aspartate, with exact per-patch and world-total amounts from Rust state. Exact-head CI run #48984934240 passed Rust fmt, Clippy, 645 workspace tests, WASM build/smoke test, GUI production build and browser smoke test; the rendered Founder count remains zero.

The structural T0 builder now creates the 16.8-million membrane-lipid point as 11,256,000 PG-family plus 5,544,000 other-family equivalents; 32.8 fg nominal PG mass with an exact parent-to-`surface:whole` regional allocation; and 150,000 total PG carrier equivalents partitioned as available at T0. The canonical catalog includes an explicit unresolved other-membrane-lipid-family token rather than fabricating a PE/cardiolipin split.

Profile-scoped material parameter ranges are generated alongside these values. The strict Founder initializer validates exact profile scope, material identity/version, quantity basis, interval membership and complete coverage of each actual structural material entry and carrier total. The range records are retained by the initialization result.

**MReB remains a hard blocker.** The 716-equivalent estimate is exploratory only and is deliberately not used. The existing approved profile reference leaves scaffold incorporation and filament organization unresolved; the provisional builder requires caller-supplied MReB composition and the strict initializer remains fail-closed without it. D1 transport execution, D3 disposition, finite D6 precursor/cofactor budget, complete execution-ready machinery/genome inputs and damage/repair orchestration also remain open. No Founder initialization, self-maintenance or M1 pass is claimed.


## 2026-12-12 D1 implementation status — passive-facilitated rate law

The D1 eligibility gate is now paired with an executable provisional passive-facilitated rate-law primitive. It is profile-scoped, pins the response-law ID/version, requires evidence-backed Km/Vmax and dry-mass values, uses the current free-substrate concentrations and relative expression, takes an explicit physical operation duration, and caps uptake at actual finite external glucose stock. The resulting snapshot-pinned proposal retains the kinetic law and duration. D1 remains ATP-neutral. Zero internal glucose activity is accepted for startup.

The first candidate uses the Glf comparator (Km 4.1 mM; Vmax 75 nmol/min/mg dry mass at 15 C) and a reversible occupancy-difference model assumption. At the 10 nM environment point, nominal uptake is approximately 0.37 molecules per second for 200 fg dry mass and expression scale 1.0. This predicts roughly 20 days to import the glucose needed to regenerate the nominal ATP reserve at 2 ATP/glucose, so the environment/transport combination may be too slow for M1. This is a provisional calculation, not a measured viability result. A monoderm Bifidobacterium facilitator comparator has Kt 14.8 ± 3.4 mM and is lower affinity; the 70 µM GlcP comparator is proton symport and remains excluded.

**Remaining D1 gates:** simulation ticks still have no physical duration; the scheduler must provide TimeSeconds per kinetic operation. The M1 transporter expression normalization and production capability instance are not yet configured. The rate-law primitive and its synthetic tests do not establish a production D1 uptake pathway or M1 viability.


Exact-head CI run #48985908512 on f3273ded63a622f9c3fdf17fe4f31d27f8133b7a passed Rust formatting, Clippy with warnings denied, 651 workspace tests, WASM build/smoke, GUI production build and browser smoke. The browser confirms 721 actual world patches, glucose/aspartate rendering and zero Founder organisms. This is software verification only; it does not establish a production D1 capability or M1 viability.


## 2026-12-12 D6 pathway composition update

The canonical M1 profile factory now includes the 12-step Glm/mDAP PG-precursor pathway plus the four-step oxidative PPP NADPH-regeneration route: 16 transformations, 15 catalytic capability definitions (11 FM06 and four FM10), and 18 material handoffs. Exact cross-pathway links now supply Asd and DapB with NADPH and DapC with the L-glutamate coproduct of GlmS. The oxPPP steps have explicit profile-scoped capability definitions; the profile builder appends them without replacing caller-supplied transformations.

This is identity/capability closure, not D6 runtime execution. Finite F6P, glutamine, acetyl-CoA, UTP, L-aspartate, pyruvate, succinyl-CoA and NADP+ source pools remain unassigned; Mg2+, PLP and Zn2+ cofactor quantities and enzyme abundance remain open. GlmU UTP supply/salvage and downstream PG assembly/carrier lifecycle are not closed. The 10 nM glucose/D1 uptake rate may limit NADPH supply severely.

The earlier possible ATP double-debit concern is superseded: the existing runtime regression test confirms ATP material stoichiometry and the matching per-extent ATP effect debit the authoritative reserve once and credit ADP once. This is software accounting evidence only.


Exact code-head CI run #48986921512 on 4063fc421bf1d9851c977dfec2a5fe581d1db495 passed formatting, Clippy with warnings denied, 655 workspace tests, GUI build and browser smoke (721 authoritative patches, tick 0→1, Founder count zero). This verifies software contracts only; it does not establish production D6 flux or M1 viability.

**ATP T0 binding (2026-12-12):** the nominal 3.5 mM ATP concentration and 0.600 fL intracellular-volume estimate produce a 2.10e-18 mol reserve. The code constructs the one authoritative organism ATP reserve and a profile-scoped provisional parameter from the same typed amount; strict Founder initialization rejects a profile mismatch or any difference from the actual ATP reserve. The combined `M1FounderStructuralEnergyT0Bundle` packages this ATP record with the exact-version membrane, PG and carrier inputs/ranges. This is a starting-state configuration contract, not proof of ATP bootstrap sufficiency or regeneration.

**Verification boundary:** the ATP binding and combined structural-energy bundle passed Rust workspace checks and tests in CI run #48987136203 at code commit `6f81607a341a1dde6e3ea6f511a071262a779141`. The branch later advanced with additional capability-layer code not covered by that run. MReB scaffold composition remains unresolved; no Founder is initialized and M1 remains NOT DEMONSTRATED.

## 2026-12-12 canonical D1 profile binding

The canonical M1 profile now includes the approved FM02 passive-glucose capability definition, pinned to the same response-law identity/version as the D1 kinetic primitive. It accepts exact glucose material version 1 and does not select PTS, proton symport or ATP-driven uptake. Duplicate caller-supplied FM02 definitions fail closed. The profile supplies FM02 plus the 15 curated FM06/FM10 catalytic definitions; nine other machinery capability definitions remain caller-supplied (25 required in total).

The actual membrane-protein material/quantity, D1 capability instance/expression and physical tick-duration scheduling remain unresolved. This is a capability-definition integration, not a production transporter or M1 demonstration.


Exact-head CI run #48987430529 on a614d6953f1d9410865a99796dea30e1549e7952 passed formatting, Clippy with warnings denied, 658 workspace tests, GUI production build and browser smoke. The renderer still shows 721 authoritative patches and zero Founder organisms. This verifies software contracts, not production D1/D6 operation or M1 viability.


## 2026-12-12 MReB provisional T0 assignment

The first-run MReB-like scaffold now has a concrete evidence-bounded T0 candidate: 1,432 monomer-equivalents, with a profile-scoped range of 938–1,974. The value derives from 7.3 detected native E. coli polymers per cell × 500 nm mean contour length ÷ 5.1 nm axial spacing × two antiparallel strands; the sensitivity range propagates the 328–690 nm mutant-length bracket. The earlier 716 value counted one strand only and is superseded.

The provisional structural-energy bundle creates the exact material identity/version entry and matching range, which the strict initializer validates. The separate 17,000-molecule total-cellular comparator is not seeded; no soluble MReB pool is initialized, avoiding a second owner. E. coli K-12 MReB is used only as a single-protein mechanism comparator for synthetic M1.

This assigns a starting scaffold quantity, not filament organization or mechanical resistance. Bundle multiplicity, segment locations, pitch, cross-section, membrane attachment and load share remain unresolved. Do not derive strength from count alone.


Exact-head CI run #48988593197 on adfe1e514b91c5172f1cf14f190480d28b7badb0 passed formatting, Clippy with warnings denied, 660 workspace tests, GUI build and browser smoke. The browser still renders 721 authoritative patches and zero Founder organisms. The new MReB T0 point/range and strict initializer checks are software-verified; M1 remains not demonstrated.
