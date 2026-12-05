# BCC30 — T0-to-first-operation feasibility and bootstrap gate

**Date:** 2026-12-04  
**Status:** Cross-artifact reconciliation and executable feasibility contract. D1 remains the already-approved first-operation candidate in the BCC3 vertical-slice sequence; this record does not select a new transporter, biochemical route, founder quantity, or runtime implementation.

## 1. Purpose and reconciliation

BCC3 already established a candidate vertical slice:

1. initialize a fully declared founder and finite single-layer environment;
2. commit D1 selective passive glucose uptake to organism R6;
3. commit D2 homolactic conversion with complete material/cofactor/ATP disposition;
4. explicitly retain or export lactate;
5. attempt D8-coordinated maintenance only after a target-specific route is closed.

BCC29 subsequently made PG assembly and FM-11 continuity obligations explicit. BCC30 does not replace the BCC3 sequence or reopen approved D1 semantics. It converts the sequence into a strict, dependency-ordered feasibility gate and reconciles it against the founder manifest and current runtime boundary.

**Important distinction:** D1 is the designated first-operation *candidate*, not an executable operation today. Its abstract transfer contract is approved; the realizer, local feasibility inputs, organism-owned R6 runtime state and atomic transaction path remain incomplete.

## 2. First-operation dependency graph

```text
T0 founder + finite local environment
             |
             v
   D1 prerequisites all present?
   - intact selective boundary
   - functional passive glucose-entry realizer
   - local environmental glucose
   - supported gradient / capacity basis
   - organism-owned R6 destination
   - local patch and occupancy scope
             |
       yes /   \ no
          v     v
   evaluate D1  BLOCK; no debit/credit
          |
   read-only feasible evaluation
          |
   revalidate same authoritative basis
          |
   one atomic D1 commit
   patch glucose debit = R6 credit
   direct ATP delta = 0; no conversion
          |
          v
   D2 prerequisites all present?
   - acquired R6 glucose-equivalent
   - seeded functional homolactic realizer
   - finite ATP reserve and defined ATP owner
   - required co-inputs/cofactors
   - product/residual destinations
   - supported D2 extent and energy boundary
          |
       yes /   \ no
          v     v
   evaluate D2  retain R6; BLOCK D2
          |
   atomic material + ATP + cofactor commit
          |
          v
   explicit lactate disposition
   (retention or supported D3 export)
          |
          v
   target-specific post-T0 maintenance
   D8 coordination; ordinary child operations
```

A failed gate does not authorize a substitute route or a hidden default. D1 may be retried after a relevant state/configuration change; no inventory is reserved or debited during evaluation.

## 3. Minimal T0 founder manifest needed for the D1 gate

The manifest is a profile-scoped declaration, not a universal recipe. Every required entry must distinguish present, explicitly absent, unresolved and zero, and identify owner, quantity basis, condition, provenance and version where applicable.

| T0 domain | Minimum declaration needed for first D1 evaluation | Current status |
|---|---|---|
| World and local environment | Finite single-layer patch set; organism footprint/local source patch; patch-owned glucose inventory and quantity basis; boundary/capacity state | Architecture defined; exact profile values/manifest open |
| Boundary structure | One functional selective membrane and compatible PG support, condition and owner | T0 seed permitted; exact functional state and runtime owner open |
| D1 realizer | Aggregate functional passive glucose-entry capability, condition/capacity state and membrane association | Strategy approved; realizer composition/traits and capacity unresolved |
| Gradient/physical feasibility | Explicit supported basis sufficient to determine direction and whether the requested transfer is feasible | Open; no guessed gradient, kinetics or threshold |
| R6 destination | One organism-owned glucose-equivalent pool, quantity basis and initial amount/status | Conceptual ownership specified; executable pool/runtime absent |
| Operation identity | Pinned D1 definition/version, immutable request identity, scope and idempotency identity | Abstract BCC21/AUD-089 contract; runtime absent |
| Transaction owners | Environmental patch inventory, organism R6, and any supported occupancy/structure owner affected | Ownership semantics specified; integrated commit absent |

The D1 operation contract remains exactly the approved boundary: selective passive whole-glucose transfer from the local patch to organism R6; equal compatible transfer amount; no chemical conversion; direct ATP effect exactly zero. Unknown physical/occupancy effects are not silently assigned zero.

## 4. D2 is a separate downstream gate

D1 success establishes acquired R6 material; it does not establish that D2 can execute. Before D2 evaluation, the configured profile must identify:

- the finite R6 amount available to the requested D2 extent;
- the seeded functional homolactic realizer and its condition;
- one authoritative organism ATP ledger and a finite initial reserve/floor sufficient for any required investment;
- all required non-ATP co-inputs/cofactors as distinct typed states;
- product, coproduct and residual disposition, including lactate;
- the approved abstract net +2 ATP per glucose-equivalent boundary, credited exactly once;
- all other supported material and energy effects for the selected D2 extent.

The +2 net yield is not a substitute for a complete operation boundary. Unknown required co-inputs or ATP investment/availability block quantitative execution. ATP is not inferred from PEP, PMF, UTP, NAD(P)(H), acetyl-CoA or any substrate pool.

## 5. First-operation feasibility rule

A candidate is executable only if all of the following are simultaneously true against one authoritative starting-state basis:

1. **Realizer:** the required aggregate capability exists, is functional and is not merely a capability flag.
2. **Source:** each required input is present in a finite founder-owned inventory or accessible local patch inventory.
3. **Compatibility:** material identity, state, composition and quantity basis match the operation contract.
4. **Energy/cofactors:** every required energy and cofactor effect is supported and available; unknown is blocking, not zero.
5. **Destination:** every output, coproduct and residual has an explicit compatible owner and disposition.
6. **Structure/spatial:** the operation has valid membrane/structure condition, local access and any required occupancy effect.
7. **Transaction:** complete effects can be prepared, revalidated and committed atomically across all owners under BCC21/AUD-089.
8. **Failure semantics:** rejection/failed execution produces no partial authoritative effects; idempotent retry cannot duplicate a successful effect.

The evaluator is read-only. It does not reserve inputs or make a partially feasible operation appear committed. The first successful biological operation must change authoritative material and/or energy state after T0; initialization and clock advancement do not count.

## 6. Bootstrap and circularity controls

- T0 may seed a fully formed, functioning founder, including boundary, transport, metabolic and expression machinery, with finite quantities and condition. No prehistory needs to be simulated.
- A seeded realizer may perform the first operation only if its own T0 prerequisites are independently present. It cannot rely on its first output to become functional before that operation.
- D1 transfers glucose; it does not make the transporter, membrane, gradient or R6 state.
- D2 uses acquired R6 material; it does not retroactively justify D1 uptake or create missing D2 machinery/cofactors.
- D8 coordinates maintenance; it creates no materials, ATP, precursors or functional structures.
- D6/D7 outputs cannot satisfy a T0 prerequisite unless the required inputs and independently functional upstream realizer are already available.
- A T0-seeded FM-11 can renew another target only when its own inputs/energy and continuity are supported. Its own renewal remains an explicit obligation under BCC29.
- Reproduction remains M2; no offspring or genome-copy operation is required to pass the first-operation gate.

## 7. Current blocker classification

| Gate | What is already established | What still blocks an executable proof |
|---|---|---|
| T0 manifest | Founder may be fully formed; manifest categories and ownership distinctions exist | No complete profile-specific finite founder/environment manifest with actual compatible quantities and condition |
| D1 | Passive transfer boundary, equal transfer, no conversion, direct ATP delta 0 | Functional realizer state, gradient basis, capacity/kinetics, exact local source/destination quantities, R6 runtime owner |
| D1 transaction | BCC21/AUD-089 all-or-none semantics and owner boundaries | Operation/evaluation/commit runtime and phase-volume integration |
| D2 | Homolactic abstract operation and net +2 ATP/glucose-equivalent | Complete co-inputs, coproduct/residual disposition, ATP ledger/reserve/floor, machinery and runtime |
| Lactate | Separate product disposition recognized | Explicit retention capacity or complete D3 export route and consequences |
| Maintenance | D8 coordination and BCC29 FM-11 continuity obligations | Selected target, compatible source/precursor routes, energy/structure effects and committed post-T0 repair/renewal |
| Verification | Acceptance requirements are specified | CI step/log observability, working toolchain and executed integrated tests |

This classification prevents a false inference that because the founder is allowed to start fully formed, the model has demonstrated a self-sustaining organism.

## 8. Integrated acceptance cases

These cases extend BCC3-BOOT/ROUTE/ENER/STRUCT/TX/EXEC cases. They are specifications, not executed tests.

| ID | Case | Pass condition |
|---|---|---|
| BCC30-T0-01 | Manifest completeness | Every enabled D1 prerequisite has a declared T0 or local environment owner, state, quantity basis, provenance and condition |
| BCC30-D1-01 | D1 prerequisite absence | Missing realizer, local glucose, R6 owner or physical feasibility basis blocks evaluation without effects |
| BCC30-D1-02 | D1 successful transfer | One atomic commit debits local patch glucose and credits equal compatible R6 amount; no conversion; direct ATP delta exactly zero |
| BCC30-D1-03 | D1 revalidation | A changed/consumed source or changed relevant state between evaluation and commit rejects stale plan without partial effects |
| BCC30-D1-04 | D1 retry/idempotency | Retrying a committed request cannot debit or credit twice |
| BCC30-D2-01 | D2 prerequisite gate | Missing ATP reserve, co-input, cofactor, realizer or product destination blocks D2 without changing state |
| BCC30-D2-02 | D2 ledger | Successful D2 commits complete compatible material/cofactor/product effects and approved net ATP yield once |
| BCC30-PROD-01 | Lactate disposition | Product is retained in an owned capacity or exported through a separately feasible D3; it is never silently discarded |
| BCC30-TX-01 | Cross-owner atomicity | Patch material, organism pool, ATP, structure and occupancy effects commit together or none do |
| BCC30-BOOT-01 | No circular seed | First operation's realizer and all prerequisites are independently functional at T0 |
| BCC30-MAINT-01 | Maintenance continuity | At least one post-T0 target-specific maintenance child operation commits; FM-11 continuity is not assumed |
| BCC30-TRACE-01 | Traceability | Request, evaluation, transaction, event and before/after authoritative state can be followed end-to-end |

## 9. Balanced workstream reconciliation

| Workstream | BCC30 contribution | Open consequence |
|---|---|---|
| W1 Environment/world | D1 uses the exact local patch and finite source owner | Final manifest quantities, physical feasibility and occupancy integration |
| W2 Material economy | D1→R6 is the first source-to-pool transfer; D2 is downstream conversion | Full source and precursor routes for PG, membrane, machinery and cofactors |
| W3 Energy | D1 is explicitly ATP-neutral; D2 is a separate net +2 ATP/glucose-equivalent operation | ATP reserve, D2 investment/co-inputs and whole-route energy closure |
| W4 Structures | D1 depends on a functional boundary; later maintenance targets membrane/PG | No post-T0 structural renewal route closed |
| W5 Information/expression | T0 seed can provide first realizer; later replacement must be ordinary | FM-11 target/composition/own-renewal and conditional R9 demand |
| W6 Transformations | D1/D2/D3 boundaries and their process ordering are explicit | Complete D2/D3 and D4–D7 route-specific effects |
| W7 Lifecycle | No founder exemption after T0; D8 only coordinates | Executed maintenance and failure/recovery |
| W8 Spatial | Local patch access and local ownership are mandatory | Actual footprint/patch source and supported physical effect |
| W9 Runtime/validation | First successful operation is a multi-owner atomic commit, not a tick | Transaction engine, process scheduler, state history, replay and test execution |

## 10. Cross-artifact reconciliation and disposition

This record consolidates, rather than replaces:
- BCC3 founder-bootstrap/transaction/vertical-slice sequence;
- BCC3 WP1/WP2 founder manifest and code trace;
- BCC21 shared coordinator and AUD-089 transaction semantics;
- BCC26 common-basis machinery renewal comparison;
- BCC28 D1/D2 and shared energy/resource comparison;
- BCC29 PG assembly and FM-11 continuity.

**Closed by BCC30:** D1 is reaffirmed as the existing first-operation candidate in the BCC3 sequence; its exact approved effect boundary is restated; the dependency gate from T0 through D1, D2 and lactate disposition is made explicit; read-only evaluation, revalidation, atomic commit, no-effect rejection and idempotent retry are tied to the first operation; T0 seeding is distinguished from post-T0 renewal.

**Still open:** actual profile-specific T0 manifest and quantities; D1 realizer/gradient/capacity/R6 runtime; D2 complete co-input and ATP reserve/ledger; lactate disposition; complete D4–D7 source/structure routes; selected post-T0 maintenance target and FM-11 continuity route; transaction runtime; CI diagnosis and executed acceptance tests.

No new biochemical route, transporter, founder quantity, ATP reserve, medium recipe, enzyme inventory, kinetic parameter or M1 viability is selected or claimed. The Development Checklist remains the sole roadmap; no checklist completion count changes by this documentation pass.
