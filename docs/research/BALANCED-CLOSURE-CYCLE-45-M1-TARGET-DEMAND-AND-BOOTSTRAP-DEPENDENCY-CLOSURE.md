# BCC45 — M1 target-demand and bootstrap dependency closure

**Date:** 2026-12-05  
**Status:** Existing symbolic demand contracts reconciled into one first-cycle dependency ledger. FM-02/FM-03 remain unranked as first renewal targets; no numeric target, composition, route, source recipe or energy coefficient is selected.  
**Authority:** BCC25–BCC31, BCC1 M1 Route Feasibility Ledger, AUD-089, AUD-112, AUD-126–131, BCC42–BCC44 and the approved M1 founder boundary.

## 1. Purpose

Translate the existing symbolic R3, PG and membrane demand contracts into one dependency-ordered bootstrap test. This is not a second demand model. It identifies the minimum declarations needed before quantities can be derived and distinguishes the first biological operation from the first machinery-renewal target.

The important existing distinction is retained:
- **D1** is the designated first-operation candidate.
- **FM-02 versus FM-03** remains an unranked comparison for the first post-T0 machinery-renewal demonstration.
- **FM-11** is a shared enabling expression/production dependency. It must be counted once in the common budget and cannot be treated as free or assumed to renew itself indefinitely.

## 2. Existing symbolic demand model — consolidated

### 2.1 R3 functional-machinery demand

For selected aggregate machinery classes (c\) and proteinogenic L-amino-acid identities (i\):

`D^{R3}_i = \sum_{c\in C_{R3}} q_c f_{c,i}`

- (q_c\): configured renewal amount of aggregate class (c\), with a declared unit and accounting horizon.
- (f_{c,i}\): evidence-backed, versioned composition fraction on one declared common basis.
- Missing composition is unresolved, not zero. Explicit zero requires evidence.
- The selected classes are functional aggregate realizers, not individual protein agents.
- FM-11 and any shared enabling realizer are counted once in the global demand envelope, not charged independently to each candidate.

No (q_c\) or (f_{c,i}\) value is currently selected.

### 2.2 PG typed precursor demand

For a declared PG maintenance/renewal target (q_{PG}\) and chemotype-specific coefficient set (\nu_i\):

`D^{PG}_i = q_{PG} \times \nu_i`

Bridge demand is conditional on a profile that explicitly selects a bridge architecture. BCC145 does not select a D-Asp bridge for the first M1 profile; its current mDAP-at-MurE demand remains symbolic, with the mDAP coefficient unresolved. The older D-Asp expression is retained only for alternative profiles that explicitly select that bridge.

``

The target basis must say whether it is repair, partial renewal or full replacement. It is not silently equated with sacculus mass, surface area, repeat count or cross-link count.

The first-profile precursor identities include L-Ala, γ-D-Glu, mDAP and a candidate D-Ala-D-Ala terminal precursor; exact full stem/terminal chemistry remains open. BCC182 defines the DapD–DapF mDAP route identities/balances. D-Asp is a separate D5 product, not mDAP or a selected first-profile bridge. Any L-Lys/D-Asp bridge route is conditional on a separately selected alternative profile.

### 2.3 Membrane demand

The membrane remains a separate structure-owned target. Its selected lipid/precursor composition, target amount, source route, glycerol-backbone supply, acyl-chain supply, phosphate demand, ATP and redox effects must be declared on a compatible target basis. The existing FASII/glycerol-backbone candidate family is not an adopted route.

Carbon is shared with D2, PG precursor synthesis and R3 renewal. ATP, PEP, PMF, UTP, NADH, NADPH, acetyl-CoA and ACP remain distinct typed pools/roles. No carbon branch, reducing-equivalent regeneration or zero-cost assumption is inferred.

### 2.4 Shared finite material balance

For each typed material/form or conserved constituent (i\), over one common horizon:

`I_i + B_i + S_i - D_i = R_i`

where:
- (I_i\) is compatible initial founder stock;
- (B_i\) is output from complete enabled internal routes;
- (S_i\) is compatible environmental acquisition;
- (D_i\) is demand across all enabled consumers;
- (R_i\) is the explicitly owned remainder/residual.

The planning deficit remains:

`S^{min}_i = max(0, D_i - I_i - B_i)`

This does not prove a source exists or is accessible. (S_i\) can be credited only through a compatible D4 whole-source transfer and any explicitly required D5 processing. A direct D6 source input is allowed only when its target compatibility is declared. The T0 composite contributes only the fraction that a complete enabled route can actually release or convert into the typed demand; all other fractions remain accounted but unavailable to that demand.

## 3. Bootstrap sequence and acceptance gates

| Stage | Required transition | Required evidence before it can execute | Current disposition |
|---|---|---|---|
| T0 declaration | Publish one complete founder and finite local environment | Run/profile/catalog pins; exact finite owner inventories; membrane/PG/machinery/information/condition; local placement; provenance and quantity bases | Founder representation exists; profile-specific values and all-or-none publication remain open |
| First operation — D1 | Local whole glucose transfers to organism R6 | Functional selective membrane and passive realizer; finite local glucose; supported gradient/physical basis and capacity; R6 owner; local patch access; atomic cross-owner commit | Abstract contract approved; realizer, physical feasibility, R6 runtime and transaction executor open |
| Energy conversion — D2 | R6 glucose-equivalent converts to lactate-equivalent and approved net ATP effect | Functional FM-03; finite compatible R6; complete co-input/cofactor ledger; ATP owner/reserve; product/coproduct/residual destinations; complete effect boundary | Abstract +2 ATP/glucose-equivalent approved; full reaction/co-input/energy and runtime closure open |
| Product disposition | Lactate is retained or exported | Explicit owned retention capacity or separately feasible D3 export route | Open; no silent discard |
| First maintenance process — D8 | At least one selected target-specific post-T0 maintenance child operation commits | Selected target and horizon; complete source/precursor routes; functional child realizers; energy and structure effects; FM-11 continuity; AUD-089 child commits | No post-T0 structural self-maintenance route is closed |
| Continuity | Production capability remains available through and after target renewal | Dependency graph demonstrates uninterrupted producer function or a supported staged handoff; producer own-renewal obligation is explicit | Open; no perpetual free FM-11 assumption |
| Sustained M1 | Essential functions remain supported over a declared finite observation horizon | All required material/constituent/energy balances, maintenance/loss/repair behavior and executable runtime evidence | Not established |

D1's direct ATP effect remains exactly zero. D2's approved abstract net yield remains +2 ATP per glucose-equivalent and is credited once. Neither rule supplies missing physical, material, cofactor or runtime effects.

## 4. First-renewal candidate disposition

BCC26/BCC28 already compare FM-02 and FM-03 on a common qualitative basis. BCC45 confirms that the comparison cannot be collapsed to a preference based on convenience:

| Candidate | What makes it useful | What prevents selection |
|---|---|---|
| FM-02 / D1 realizer | Enables glucose entry; D1 is the first-operation candidate | Selective passive transport realizer, membrane integration, gradient, capacity and renewal composition are unresolved |
| FM-03 / D2 realizer | Produces the approved abstract net ATP contribution and lactate-equivalent output | Aggregate composition, glucose-equivalent basis, co-inputs/cofactors, product disposition, ATP boundary and renewal burden are unresolved |
| FM-11 / expression and production | Shared enabling capability for either target | Its own inputs, energy, assembly, continuity and own-renewal route must be declared and charged once |

**Disposition: keep FM-02 and FM-03 unranked.** A target is selectable only when both candidates are compared using an evidence-backed renewal unit, composition vector, shared FM-11 burden, complete dependency order, typed material/cofactor/ATP effects and the same finite horizon. No arbitrary score or target amount is introduced.

FM-08/PG and FM-09/membrane remain parallel essential structural workstreams. They are not displaced by the first machinery comparison and must be included in the common finite constituent/energy budget before a sustained-maintenance claim.

## 5. Demand-parameter closure ledger

| Parameter family | Must be declared | Evidence/authority needed | Current state |
|---|---|---|---|
| R3 target | Selected aggregate FM classes, renewal amount/unit, composition basis/vector and horizon | Functional target scope plus source-backed aggregate composition | Unresolved |
| PG target | Repair/partial/full-renewal purpose, target amount/unit, chemotype, bridge descriptor/denominator, precursor coefficients | AUD-126/129 reference chemotype and source-backed target/architecture basis | Unresolved |
| Membrane target | Aggregate target amount/unit, lipid/precursor categories and compatible composition | Approved membrane route and source-backed composition | Unresolved |
| T0 stock | Exact material IDs/versions, quantities/bases, owner/origin, processable fraction and residual disposition | Run-pinned catalog, profile source evidence and complete release/conversion routes | Catalog-reference validation implemented; source/profile compatibility and quantities unresolved |
| Environmental supply | Local finite source IDs/versions/quantities, patch placement, D4 acceptance and persistence | Profile-admitted environmental source and operation-specific realizer | Unresolved |
| Internal synthesis | Complete enabled routes and declared outputs/co-products/residuals | D5/D6/supporting operation definitions with compatible machinery | Unresolved |
| Energy/cofactors | ATP and each non-ATP cofactor/carrier balance, including regeneration and coproducts | Operation-specific supported effects, not generic energy equivalence | Unresolved |
| Producer continuity | FM-11 execution, target renewal and producer own-renewal/handoff proof | Dependency graph and committed child-operation trace | Unresolved |
| Runtime | Evaluation, revalidation, atomic multi-owner commits, process history and replay | BCC21/AUD-089 implementation and acceptance tests | Not implemented/verified |

## 6. What this closes and what it does not

**Closed by this reconciliation**
- One shared symbolic demand framework across R3, PG and membrane, with separate target bases.
- One finite typed material/constituent ledger, including T0 composite release limits and whole-source D4 ownership.
- The bootstrap order from T0 through D1, D2, lactate disposition and a D8-coordinated maintenance child operation.
- The distinction between the first operation (D1 candidate) and the first machinery-renewal target (FM-02/FM-03 still unranked).
- Explicit FM-11 shared-cost, continuity and own-renewal obligations.

**Still open**
- Evidence-backed R3 aggregate target and composition vector.
- PG target unit, bridge denominator and coefficients.
- Membrane target composition and route.
- Exact environmental and composite-stock material membership, quantities and usable fractions.
- Complete D4/D5/D6/D7 route instances and cofactor/energy effects.
- FM-02/FM-03 selection, D2 complete ledger and lactate disposition.
- D8 maintenance child operations, FM-11 continuity and own-renewal.
- Transaction/runtime implementation and executed end-to-end acceptance.

## 7. Next work order

1. Reconcile the selected M1 FM-01–FM-13 realizers against the minimum first-operation and first-maintenance dependency graph; identify which are already seeded versus which require post-T0 renewal.
2. Resolve only the aggregate target-composition evidence needed for the first candidate comparison; do not enumerate individual proteins.
3. Close the T0 composite and local environmental source membership/quantity records against the exact run-pinned catalog and profile provenance.
4. Build the minimum D1/D2 material, product and energy effect ledger, retaining unknown required terms as blockers.
5. Advance the selected membrane and PG precursor routes in parallel, then combine them with R3 on the same finite constituent/ATP/cofactor horizon.
6. Implement the smallest transaction/runtime vertical slice only after its full effect contract is closed; verify it with executable tests.
7. Demonstrate one D8-coordinated maintenance child commit and FM-11 continuity before any M1 sustained-operation claim.

## 8. Non-claims

No first-renewal target, aggregate composition vector, PG coefficient/bridge occupancy, membrane recipe, environmental source membership, material quantity, ATP reserve, route, kinetic parameter, runtime behavior, successful transaction, finite observation horizon, Step 0.1 checklist completion or M1 viability is claimed. This document is a reconciliation of existing decisions and does not approve new biology.


## 9. Verification and implementation boundary

BCC45 is a documentation/reconciliation increment; it changes no Rust behavior and marks no acceptance case complete. Push CI run [#47471957101](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47471957101) reports both Rust and GUI jobs failed, but both jobs expose null step lists and log retrieval returns `BlobNotFound`. Therefore this run supplies no command-level evidence and does not establish that formatting, compilation, tests or GUI build began. It is not a code-verification result for BCC45.

Source read-back confirms the current `SimulationState` still owns only run/configuration, `World` and tick; `step()` advances the clock only and explicitly executes no biological or environmental processes. Founder assessment stages occupancy on a private clone but does not publish founders. The D1/D2/D8 transaction runtime and live organism collection are not implemented. This is the next runtime boundary, not a reason to invent biological route parameters.


## 10. BCC97 FM seeding/dependency follow-through — 2026-12-07

BCC97 completes the qualitative FM-01–FM-13 crosswalk requested in §7. All thirteen classes are T0-seeded under BCC42 and BCC6-M1-MACHINERY-CONTRACT-01; post-T0 renewal still proceeds only through ordinary operations. D1 first-operation dependencies distinguish FM-01 boundary context from the FM-02 glucose-acquisition realizer. D2 uses FM-03 and requires explicit FM-04 lactate disposition. FM-02/FM-03 remain unranked as first renewal candidates; FM-11 continuity and own-renewal are shared obligations; FM-08/09 remain parallel structural maintenance workstreams. Concrete realizer definitions, routes and D8 child execution remain open. See [BCC97](BALANCED-CLOSURE-CYCLE-97-FM-SEEDING-FIRST-CYCLE-DEPENDENCY-AUDIT.md).


## 11. BCC98 aggregate target/source evidence follow-through — 2026-12-07

BCC98 reconciles the approved calibration/source cards against work-order items 2 and 3. The E. coli B/r protein/lipid/PG percentages in 7.11B.3M remain comparators only; 3N's geometric coverage formula leaves effective areal-mass/material coefficients unresolved; 3O provides a workload-derived capacity method rather than fixed protein fractions; 3I and BCC13/14 leave exact source membership, quantities and D4/D5 routes open. No R3/PG/membrane numeric target or T0/environmental source membership is supported by the current approved evidence. BCC96's unresolved slots therefore remain the correct representation. The next required scope is an approved organism/reference-profile evidence basis (or an explicit continued organism-agnostic profile with symbolic coefficients). See [BCC98](BALANCED-CLOSURE-CYCLE-98-AGGREGATE-TARGET-SOURCE-EVIDENCE-AUDIT.md).


## 12. BCC99 D1/D2 effect-ledger follow-through — 2026-12-07

BCC99 reconciles the actual first-cycle code. D1 performs the patch aqueous source debit, R6 credit and cytosolic free-glucose reconciliation atomically with direct ATP-neutral effects, but its response-law reference remains metadata and the proposed extent is separately supplied derived evidence. D2 validates the R6 glucose debit, two lactate-equivalent product credit, C/H/O constituent balance and +2 ATP per glucose-equivalent extent through the shared engine and atomic commit. Its current abstract definition has no explicit ADP/Pi/NAD(H)/proton/water co-input or full redox/residual accounting. D1 physical flux, D2 full biochemical boundary, lactate retention/D3 export, intracellular volume, D8 child commit and FM-11 continuity remain open. See [BCC99](BALANCED-CLOSURE-CYCLE-99-D1-D2-FIRST-CYCLE-EFFECT-LEDGER-AUDIT.md).
