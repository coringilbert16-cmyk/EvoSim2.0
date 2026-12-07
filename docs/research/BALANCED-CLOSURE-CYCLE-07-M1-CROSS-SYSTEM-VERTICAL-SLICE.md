# Balanced Closure Cycle 7 — M1 Cross-System Vertical Slice

**Record:** BCC7-M1-CROSS-SYSTEM-VERTICAL-SLICE-01  
**Date:** 2026-12-04  
**Status:** Target-specific interface and closure contract for a representative membrane-renewal slice, with parallel dependency ledger. Not a selected lipid chemistry, closed biochemical route, quantitative recipe, runtime implementation, executed test or M1 viability claim.  
**Authority:** Transformation Matrix Register §§1–13; Transformation-Category and R1–R10 Relationship and Equation Audit §§1–9; AUD-078–089, AUD-096, AUD-100–103, AUD-112, AUD-117–130; BCC6-M1-DEMAND-CONTINUITY-01; BCC6-M1-MACHINERY-CONTRACT-01; corrected BCC6-FM-D1-D10-XREF-01.

## 1. Purpose and selected representative slice

Advance one connected route from environmental material to a renewed cell structure:

**abiotic environmental source → D4 acquisition → D5 constituent processing → D6 functional-material synthesis → D7 structural assembly → membrane-owned composition**, coordinated by **D8** for maintenance/repair and governed by **AUD-089** for each underlying state-changing operation.

The representative target is **membrane lipid renewal** because the established category-level relationship explicitly includes R4 → R5 synthesis, and the initial M1 architecture already requires one aggregate cytoplasmic membrane. This is a choice of work target, not approval of a particular fatty-acid, phospholipid, headgroup or membrane composition.

The same closure method will be advanced in parallel for PG, carbon/energy, nutrient acquisition and processing, and machinery renewal. No subsystem is treated as complete merely because the membrane slice is selected.

## 2. Correct namespace map

The D identifiers and functional categories are distinct:

| D definition | Initial-profile function | Functional category |
|---|---|---|
| D4 | Whole-source constituent acquisition | 1 — Acquisition & Release |
| D5 | Constituent processing/conversion | 2 — Breakdown & Conversion |
| D6 | Functional-material biosynthesis | 4 — Synthesis |
| D7 | Functional-structure assembly/construction | 5 — Assembly & Construction |
| D8 | Maintenance/repair/turnover ProcessDefinition | 7 — Turnover, Recycling & Repair |

The seven category numbers are broad classifications, not seven atomic transactions. D4–D7 are named definitions; D8 coordinates child operations and owns no direct material or ATP effects.

## 3. Membrane-renewal vertical slice: operation contracts

### Stage A — D4 whole-source acquisition (category 1)

**Required state transition**

- Debit an explicitly identified, accessible abiotic environmental source material.
- Credit the same represented whole-source material and composition to the one authoritative organism-owned acquired-material inventory.
- Preserve all represented co-constituents. D4 is transfer, not selective extraction of a single desired atom or constituent.
- Apply the route-specific transport/energy rule. Unknown coupling is not zero.
- Preserve source identity, provenance, patch/location and exact definition version.

**Symbolic accounting contract**

For source material (X_s) acquired at extent (q_4):

[
E_s' = E_s-q_4,qquad Q_a'=Q_a+q_4
]

The represented composition vector is unchanged by transfer:

[
mathbf b(X_s)_{mathrm{environment}}
=mathbf b(X_s)_{mathrm{acquired}}
]

The equation is a transfer identity, not a selected source compound or unit system.

**Open blocker:** no abiotic source compound, source composition, transporter/realizer, transport energetics, quantity basis, capacity or kinetic law has yet been selected for the membrane-precursor route.

### Stage B — D5 constituent processing (category 2)

**Required state transition**

- Debit the acquired whole-source material once.
- Produce only explicitly mapped R4-compatible precursor material and declared coproducts/residuals.
- Preserve non-target constituents in accounted coproduct/residual/unprocessed states; do not discard or silently relabel them.
- Credit R4 only where a valid functional mapping and complete route are declared.
- Declare every co-input, catalyst/cofactor role, energy effect, capacity and condition.

**Symbolic accounting contract**

For acquired input extent (q_5):

[
mathbf b_{mathrm{input}}q_5
=
mathbf b_{R4}q_{R4}
+mathbf b_{mathrm{coproduct}}q_c
+mathbf b_{mathrm{residual}}q_r
+mathbf b_{mathrm{unprocessed}}q_u
]

The composition vectors and coefficients are intentionally unassigned. This is a closure requirement, not a fabricated stoichiometric equation.

**Open blocker:** source-specific chemistry, R4 identity mapping, products, coproducts, residual fractions, co-inputs and energy effects remain unresolved.

### Stage C — D6 functional-material synthesis (category 4)

**Required state transition**

- Debit the complete declared R4 precursor set and every required co-input.
- Credit a typed R5 functional-lipid material only when the target's chemical identity and composition are defined.
- Account for coproducts, residuals, catalysts/cofactors and ATP effects.
- Do not treat R4 as the sole input by default.
- Do not assume a universal ATP cost for synthesis.

**Symbolic accounting contract**

[
Delta R4=-mathbf u_6,qquad
Delta R5=+mathbf v_6
]

with a target-specific constituent balance:

[
B_{mathrm{inputs}}=B_{mathrm{R5}}+B_{mathrm{coproducts}}+B_{mathrm{residuals}}
]

and a route-specific ATP change (Delta A_6), presently unresolved.

**Open blocker:** membrane lipid species, acyl-chain profile, headgroup chemistry, precursor mapping, cofactor requirements, stoichiometry and energy coupling are not selected.

### Stage D — D7 membrane assembly/construction (category 5)

**Required state transition**

- Debit compatible free R5 material from the free pool.
- Credit the same material into membrane-owned composition in one atomic commit.
- Update aggregate membrane composition/condition and any explicitly modeled topology/interface predicates.
- Do not synthesize missing lipid as an assembly side effect.
- Do not count incorporated R5 simultaneously as free material.
- Declare target-specific assembly energy effects; unresolved coupling blocks quantitative execution.

**Symbolic ownership contract**

[
R5' = R5-q_7,qquad
S_{mathrm{mem}}'=S_{mathrm{mem}}+q_7
]

with identical represented material composition transferred from free pool to structure ownership.

**Open blocker:** membrane composition, assembly constraints, insertion/integration mechanism, geometry/area basis, capacity and energy effects remain unresolved.

### Stage E — D8 maintenance coordination (category 7)

D8 coordinates a target-specific membrane-maintenance process using underlying D4–D7 and supporting operations as required. It does not itself debit or credit R4, R5, ATP or membrane material.

The maintenance graph must distinguish:
- new lipid synthesis and assembly;
- insertion/integration into the membrane;
- removal/deconstruction of material being replaced;
- actual recovery versus unrecovered residual/loss;
- membrane condition and continuity updates;
- machinery and cofactor renewal needed to repeat the process.

**Atomicity rule:** each underlying operation has its own AUD-089 atomic commit across all affected owners. D8 process progression is not automatically one all-or-nothing transaction across the entire multi-step process. If a composite all-or-nothing operation is later required, it must be explicitly defined and approved; it cannot be inferred from D8 coordination.

**Open blocker:** no complete D8 membrane-maintenance graph or executable post-T0 renewal trace is yet closed.

## 4. Shared AUD-089 execution contract

Every child operation must have:

1. Immutable semantic request with target and pinned definition version.
2. Consistent snapshot evaluation with no authoritative mutation or inventory reservation.
3. Complete proposed effect vector, including material, constituent, ATP/cofactor, structure, location, capacity and lifecycle effects.
4. Validation by every affected owner against the same snapshot.
5. Atomic commit across those owners.
6. No partial effects on failed commit.
7. Idempotent retry and reconciliation of indeterminate outcomes.
8. Provenance linking source material, precursor/product identities, operation version and commit record.

A D8 process record coordinates these child operations and tracks process progress; it is not a second transaction engine or material owner.

## 5. Parallel balanced-closure ledger

| Workstream | Required next closure | Cross-dependencies | Current boundary / blocker |
|---|---|---|---|
| Membrane renewal (selected vertical slice) | Select evidence-supported source → R4 → R5 → membrane route and its complete balance/energy/assembly contract | D4/D5/D6/D7, D8, FM-05/06/09/13, AUD-089 | No source chemistry, lipid species, stoichiometry, energetics or executable route selected |
| PG precursor and sacculus | Close sugar precursors, L/D stem/bridge chemistry, D-Ala-D-Ala, L-Asp→D-Asp + ATP-dependent AslA, carrier lifecycle, polymerization/crosslinking and remodeling | D4/D5/D6/D7/D8, FM-07/08/13; membrane carrier interface | PG is one aggregate sacculus, not automatically R8; carrier is conserved and has exclusive states; full route open |
| Carbon/energy and lactate | Preserve D1 passive glucose transfer and D2 +2 ATP/glucose-equivalent once; bound product handling, D3 lactate release and pH effects | D1/D2/D3, FM-02/03/04/12; precursor synthesis energy demands | Total-energy/thermodynamic basis, full machinery/kinetics and lactate transport/pH coupling open |
| Nutrient acquisition and processing | Derive abiotic source forms for actual precursor demand; close D4 whole-source acquisition and D5 complete constituent disposition | D4/D5, FM-05/06/07/10; T0 composite stock | N/P/S/amino-acid source policies exist, but exact source species, transporters, uptake energy and route products open |
| Machinery renewal | Select aggregate essential machinery renewal target and close its amino-acid, nucleotide, cofactor, ATP and structural dependencies | D4/D5/D6/D7/D8, FM-07/10/11/13 | T0 seeding allowed; no post-T0 renewal graph is executable yet |
| Spatial/material conditions | Ensure source availability, local patch ownership, receiving capacities, water/ion/pH conditions and environmental residual placement are coherent | Environmental patch inventories, R1, FM-01/12 | Quantities, rates and several local condition laws remain open |

## 6. Cross-system invariants

- **One owner per material quantity:** environmental source, acquired-material inventory, processed precursor pool, synthesized functional-material pool and structure-owned composition are distinct states.
- **No hidden constituent loss:** every co-constituent remains in an explicitly represented product, coproduct, residual, unprocessed input or boundary release.
- **No hidden energy:** route-specific ATP and typed cofactor effects are explicit; unknown is not zero.
- **No double counting:** D2's approved +2 ATP result is applied once; downstream precursor branches do not create a second credit.
- **No assembly-as-synthesis:** D7 incorporates existing material; D6 synthesizes it.
- **No process ownership leakage:** D8 coordinates; child operations own their effects.
- **No molecular over-resolution:** one aggregate membrane and one aggregate PG sacculus remain sufficient unless an outcome later requires more detail.
- **Evolutionary openness:** alternative sources, realizers, routes and regulation remain possible when biologically supported and versioned; closure of the M1 baseline must not create arbitrary permanent ceilings.

## 7. Required acceptance cases (specified, not executed)

1. D4 source debit equals whole-source acquired-material credit, including all represented co-constituents.
2. D4 rejects unavailable source, incompatible capability, invalid condition and receiving-capacity overflow without partial effect.
3. Competing D4 requests cannot spend the same environmental source quantity twice.
4. D5 conserves every represented constituent across R4 products, coproducts, residuals and unprocessed material.
5. D5 cannot credit R4 without an explicit valid product mapping.
6. D6 rejects missing precursors/co-inputs, undefined target chemistry, unresolved required energy coupling and insufficient capacity.
7. D6 produces a complete target/coproduct/residual balance and applies its declared ATP/cofactor effects once.
8. D7 transfers R5 from free inventory to membrane-owned composition without duplication.
9. D7 rejects missing components, incompatible material, invalid assembly constraints and insufficient capacity.
10. A failed child operation leaves no partial owner effects; retry is idempotent.
11. An indeterminate commit is reconciled before retry.
12. D8 coordinates the declared child operations without inventing process-level material/ATP effects.
13. A process interruption preserves already committed child operations and accurately resumes/reconciles remaining work; no false all-or-nothing D8 rollback.
14. The membrane route can renew at least one declared membrane component post-T0 from finite available sources and machinery.
15. Parallel PG, carbon/energy and machinery-renewal transactions cannot double-spend shared material, ATP or cofactors.

These are specifications only. They have not been implemented or executed.

## 8. Closure gates and next decision points

The membrane slice cannot be called chemically closed until all of the following are selected and supported:
- source compound(s) and abiotic provenance;
- source composition and quantity basis;
- compatible D4 uptake realizer, transport coupling and rate/capacity;
- D5 processing chemistry, complete output vector and residual disposition;
- R4 precursor identity and composition;
- D6 membrane-lipid target identity, all co-inputs, stoichiometry and ATP/cofactor effects;
- D7 membrane incorporation/assembly constraints and energy effects;
- D8 repair/renewal process graph and post-T0 feasible target;
- AUD-089 executable traces and actually passing acceptance tests.

The same gates apply to PG and machinery renewal at their respective target boundaries. Exact founder/environment quantities must follow selected routes and aggregate demand, not precede them.

## 9. Cycle 7 conclusion

A representative membrane-renewal pathway has been selected as the cross-system closure target and its operation/ownership interfaces are now explicit. The work makes the D4 → D5 → D6 → D7 → D8 relationship concrete without inventing membrane chemistry. PG, carbon/energy, nutrient acquisition and machinery renewal remain parallel closure workstreams.

**No membrane chemistry or route is yet closed; no runtime implementation, executed test, complete D8 maintenance route or M1 viability is claimed.**


## 10. Verified D1 → D2 integration update — 2026-12-07

A new public-entry-point regression now executes D1 glucose uptake and D2 homolactic conversion sequentially against the same authoritative `SimulationState`. D1 debits the environmental aqueous glucose source and credits the exact glucose material/version to R6 and cytosolic free-substrate state without ATP change. D2 consumes part of that exact R6/cytosolic amount, credits lactate product inventory and credits the declared +2 ATP per glucose-equivalent yield. Each child operation has its own snapshot revision and atomic transaction. CI run 47909005652 passed formatting, Clippy with warnings denied, 330 workspace tests and GUI typecheck/build. This closes the D1→R6→D2 integration seam only; D1/D2 calibration, D3 export and the D4–D8 source-to-structure/maintenance paths remain open. See [BCC123](BALANCED-CLOSURE-CYCLE-123-INTEGRATED-D1-D2-CARBON-ENERGY-PATHWAY.md).


## 2026-12-07 — BCC124: D3 physical-realizer contract added

D3 now has a profile-scoped evidence contract for proton-coupled lactate export, including a configurable positive proton:lactate ratio and fail-closed evidence readiness. It deliberately does not claim runtime execution: state-bound electrochemical-gradient assessment, proton/lactate material-catalog resolution, local phase accounting, pH/energy coupling and atomic D3 commit remain outstanding. See [BCC124](BALANCED-CLOSURE-CYCLE-124-D3-PROTON-COUPLED-EXPORT-CONTRACT.md).


D3 follow-up: proton driving force is now represented as snapshot-bound evidence with exact proton material version and profile scope; positive inside-minus-external electrochemical potential is required. This closes the state-reference/evidence gate only, not thermodynamic derivation or export execution.
