# BCC31 — T0 founder manifest field-to-gate audit

**Date:** 2026-12-04  
**Status:** Requirements-to-configuration audit. No founder values, biochemical routes, realizer composition, or M1 viability are selected.  
**Authority:** BCC3 WP1/WP2 founder manifest; BCC30 T0-to-first-operation gate; Step 0.1 configuration and environment contracts; BCC21/AUD-089 shared operation contract. The Development Checklist remains the sole roadmap.

## 1. Purpose

BCC3 already defines the founder manifest's required domains. BCC30 identifies the first-operation chain that this manifest must make feasible. This pass audits those requirements against the actual Step 0.1 configuration foundation and separates:

1. fields that can already be represented and validated as initial configuration;
2. fields whose environmental/configuration representation is partial;
3. founder-owned biological state that has no executable runtime owner yet; and
4. post-T0 behavior that must not be represented as a static founder declaration.

This is a field-to-gate audit, not a second manifest schema, a universal cell template, or permission to invent profile values.

## 2. Source-verified configuration boundary

The active branch's Step 0.1 configuration foundation establishes:
- immutable, version-pinned environment/run configuration and provenance-bearing typed parameters;
- finite world geometry, patch-local material inventory entries and exact material-catalog/version references;
- patch-local temperature, pH and optional pressure, plus phase-volume metadata/status validation;
- a material catalog capable of representing chemical identity, optional elemental stoichiometry and heterogeneous constituent mass fractions, including partial characterization;
- five material-distribution recipe families and additive recipe-layer representation, without executing their algorithms or resolving their parameters;
- immutable initial-placement ownership contract: configuration records initial location, position, heading and footprint; organism initialization consumes it; live state belongs to organism and occupancy indexing belongs to Environment.

The current implementation remains incomplete for a fully specified initial MVS profile. Inventory/composition status and provenance coverage, exact profile field membership, energy-source metadata, recipe-family parameters, and parts of placement integration remain open. The source does not establish an organism-owned R1–R10 inventory, ATP ledger, aggregate membrane/PG/machinery state, information payload/carrier state, or biological operation runtime.

## 3. Founder manifest field-to-gate matrix

| Founder domain | Minimum declaration needed for a valid M1 profile | Current representation/evidence | Gate disposition |
|---|---|---|---|
| Run/profile identity | Run, profile, schema/model/catalog versions; founder identity; T0 boundary; provenance for seeded state | Run/environment version pins and typed profile/provenance foundations exist. Founder identity and initialization-event linkage are not a biological runtime record. | PARTIAL — configuration pins reusable; founder-specific record/runtime open |
| Initial placement | World/patch reference, position, heading, explicit footprint/occupancy basis | Ownership contract is established. Environment has geometry/occupancy foundations; full configuration-to-organism initialization integration is not demonstrated by this audit. | PARTIAL — contract established; end-to-end founder materialization open |
| Finite local environment | Finite single-layer patch set; boundary conditions; local glucose source quantity and compatible quantity basis; all other enabled source entries with explicit status/provenance | World and patch inventory primitives exist. Exact profile source membership/quantities and complete inventory/composition provenance are open. | PARTIAL — schema primitives exist; actual finite source manifest not populated |
| Environmental source identity/composition | Exact catalog IDs/versions and only the composition characterization needed by enabled operations; preserve unknown/partial characterization | Catalog supports chemical/heterogeneous composition representations and exact references. Profile values and field-level status/provenance coverage are incomplete. | PARTIAL — representation exists; profile closure open |
| Envelope and PG | T0 membrane/PG presence, owner, aggregate condition/capacity/composition descriptor and selected PG reference chemotype | Aggregate requirements and reference PG chemotype are specified. No organism-owned executable structure state or complete initial founder structure record is present in Step 0.1. | OPEN BIOLOGICAL STATE — do not confuse environment configuration with seeded structure state |
| Internal pools R1–R10 | Only profile-required pools, each with typed identity, quantity basis, amount/status and owner; no duplicate constituent ledger | No complete organism-owned aggregate R1–R10 runtime state or founder pool manifest. R1 water ownership is specified conceptually. | OPEN BIOLOGICAL STATE |
| Acquired-material inventory | One organism-owned inventory, distinct from R-pools, structure-owned composition and patch inventory | Patch material inventory exists; organism-owned acquired-material owner does not. | OPEN BIOLOGICAL STATE |
| ATP reserve | Finite initial ATP amount, quantity basis, owner, capacity/reserve-floor semantics sufficient to test the first enabled operation | ATP is approved as the sole intracellular spendable energy ledger, but no executable ATP ledger or reserve field exists. | OPEN BIOLOGICAL STATE |
| D1 realizer and local feasibility | Functional seeded selective passive glucose-entry realizer; local patch source; compatible gradient/physical feasibility basis; capacity; organism-owned R6 destination | D1 effect contract is established (equal compatible local transfer, no conversion, direct ATP delta 0). No realizer state, quantitative gradient/capacity basis, R6 runtime owner or D1 executor exists. | OPEN — D1 cannot execute |
| D2 realizer and co-inputs | Functional seeded homolactic realizer; acquired R6; all compatible co-input/cofactor state; explicit product/residual destinations; finite ATP reserve and complete net effect | Abstract net +2 ATP per glucose-equivalent is established. Complete D2 material/cofactor ledger, ATP owner/runtime and lactate disposition are open. | OPEN — D2 cannot execute |
| Water/osmotic capability | Initial water state and the minimum declared boundary capability required by the profile; avoid unsupported flux law | Patch water/material representation and passive-exchange contract exist in separate specification layers. Quantitative osmotic/flux and organism state mechanics are open. | PARTIAL SPECIFICATION; runtime/quantitative mechanics open |
| Essential machinery/expression | Seeded functional realizer classes needed at T0, with aggregate condition/capacity/ownership and information/payload/carrier distinction | Aggregate candidate expression/production realizer and opaque information abstraction are specified; no complete organism state/runtime owner or target composition is implemented. | OPEN BIOLOGICAL STATE |
| Damage/lifecycle | T0 condition and damage state; capacity/headroom; explicit post-T0 repair/replacement/loss obligations | Abstract lifecycle and loss/repair contracts exist; no live structure/machinery state or maintenance execution. | OPEN — T0 declarations cannot stand in for maintenance |
| Post-T0 operations | D1/D2 and later maintenance as ordinary immutable requests with complete effects and atomic commits | BCC21/AUD-089 semantics are specified; operation records, coordinator, ledgers, scheduler and biological tick are not implemented. | OPEN RUNTIME — not a static manifest field |
| M2/deferred capabilities | Explicitly excluded or marked M2-deferred; reproduction is not required for baseline M1 | M2 boundary established. | NOT AN M1 BLOCKER |

## 4. Minimum manifest organization

The existing BCC3 checklist is sufficient as the governing list of domains. To make it testable without introducing a second schema, the eventual profile-specific manifest needs only four logical sections:

1. **Configuration pins and provenance** — profile/run/schema/catalog/model versions, T0 identity/boundary, and source/provenance for each declared initial value.
2. **Finite environment** — finite world/patch membership, local source inventory and composition declarations, boundary conditions, and initial placement reference.
3. **Founder initial state** — one authoritative owner for each required aggregate pool, acquired material, ATP reserve, structure, machinery/realizer, information payload/carrier, condition and spatial state.
4. **Enabled-operation gate references** — which initial capabilities and finite resources enable D1 first, and which additional state is required for D2. This references operation contracts; it does not duplicate their definitions or encode future effects as initial stock.

Each required entry must distinguish present, explicitly absent, and unresolved; explicit zero remains distinct from absent. Each seeded realizer must be declared as a functioning T0 state with owner/condition/capacity and provenance, not as a bare capability flag. No future D6/D7 product may satisfy a T0 prerequisite unless an independently seeded route exists.

No additional molecule-level inventory, all-20-amino-acid list, invented ATP reserve, numerical glucose concentration, enzyme list, kinetic parameter, or universal medium is authorized by this organization.

## 5. First-operation gate evaluation

### D1 — designated first operation candidate

The manifest can establish only the *declaration requirements* today. Before D1 is executable, the run must actually provide:
- a functioning selective boundary and seeded passive glucose-entry realizer;
- finite glucose in the exact local source patch;
- a supported gradient/physical-feasibility and capacity basis;
- an organism-owned R6 destination and local spatial/occupancy relation;
- an immutable D1 request, read-only evaluation, revalidation and atomic patch-to-organism commit under BCC21/AUD-089.

The D1 effect remains equal compatible glucose transfer, no chemical conversion and direct ATP delta exactly zero. The physical realizer and quantitative feasibility basis remain open; do not substitute PTS or proton-coupled transport.

### D2 — separate downstream gate

D2 additionally requires acquired R6, a functioning seeded homolactic realizer, all required co-inputs/cofactors, explicit lactate/residual destination, and a finite authoritative ATP reserve/ledger that accounts for the approved abstract net +2 ATP/glucose-equivalent exactly once. Missing required effects block execution; they are not zero. Lactate cannot be silently discarded.

### Maintenance — M1 continuity gate

A functioning D1/D2 sequence alone does not prove M1 viability. At least one target-specific D8-coordinated maintenance sequence must use ordinary child operations, finite compatible sources and energy, and renew/repair an essential machinery class (with required envelope continuity) without D8 creating resources or restoring condition.

## 6. Balanced disposition across nine workstreams

| Workstream | Founder-manifest closure needed | What remains beyond the manifest |
|---|---|---|
| W1 Environment/world | Exact finite single-layer world, local source declarations, placement and occupancy references | Complete profile schema/provenance; dynamic occupancy effects in runtime |
| W2 Material economy | Source inventory/composition and founder-owned pool declarations with one owner each | Compatible D4/D5 acquisition/processing and D6/D7 synthesis/assembly routes |
| W3 Energy | Finite ATP reserve declaration and any distinct configured non-ATP stores only if required | Executable ATP ledger and complete D1–D8 energy effects |
| W4 Structures | Initial aggregate membrane/PG/machinery condition and ownership | Complete post-T0 membrane/PG/machinery renewal route |
| W5 Information/expression | Opaque payload, carrier and seeded minimum expression-realizer state | R9 supply and feasible ordinary post-T0 machinery replacement |
| W6 Transformations | D1/D2 enabled-operation references and required T0 prerequisites | Executable operation definitions/effects and D4–D7 route closure |
| W7 Lifecycle | T0 condition/damage and explicit post-T0 obligation | D8 child-operation sequence, repair/replacement and recovery execution |
| W8 Spatial | Initial position/heading/footprint and local D1 source patch | Physical movement and dynamic occupancy/transport effects where required |
| W9 Runtime/validation | Versioned manifest and reproducible finite initial state | Shared coordinator, biological tick, state owners, logs, acceptance execution and CI |

## 7. BCC31 disposition

**Closed by this pass:** the founder checklist is now reconciled to the Step 0.1 configuration boundary and BCC30's D1/D2 gates. The audit identifies which declarations belong in immutable configuration, which belong to founder-owned runtime state, and which are post-T0 operations. It confirms that there is no complete populated or executable founder manifest in the inspected implementation.

**Still open:** profile-specific field membership and values; complete environment inventory/composition provenance; end-to-end placement materialization; founder-owned R1–R10/acquired-material/ATP/structure/machinery/information state; D1 realizer and feasibility inputs; D2 co-inputs/ATP/lactate ledger; post-T0 maintenance; operation runtime; executable acceptance tests and observable CI.

No checklist item is marked complete. No source species, recipe, quantity, ATP reserve, transporter, biochemical route, machinery composition, kinetic law or M1 viability is selected. The next implementation bridge is to define the minimal aggregate founder-state owner/runtime contract that consumes this manifest without duplicating the Step 0.1 environment configuration or creating parallel material/energy ledgers.
