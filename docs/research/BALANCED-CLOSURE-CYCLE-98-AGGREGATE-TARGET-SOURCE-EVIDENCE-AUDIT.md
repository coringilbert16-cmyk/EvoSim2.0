# BCC98 — Aggregate target and source-evidence audit

**Date:** 2026-12-07  
**Status:** Existing MVS evidence reconciled; no new biological quantities, source memberships or compositions approved.  
**Authority:** Board cards 7.11B.3I, 3K, 3M, 3N, 3O, 3P; BCC13; BCC14; BCC42; BCC44; BCC45; BCC96; BCC97.

## 1. Purpose

Complete the source audit preceding BCC45 work-order items 2 and 3. Determine whether the existing MVS decisions actually support populating the symbolic R3, PG, membrane, T0-composite and environmental-source parameter slots.

The key test is whether a value is an approved M1 profile parameter or only a reference comparator, provisional physical anchor, candidate source form or unresolved derivation.

## 2. Evidence disposition

### R3 functional machinery and composition

- The approved functional vocabulary requires protein building blocks (R2) and functional proteins (R3); machinery is an aggregate functional realizer class, not an enzyme/protein inventory.
- BCC6 requires one functional realizer for each FM-01–FM-13 class at T0. BCC97 reconciles this with the D1/D2/D8 first-cycle dependencies.
- Step 7.11B.3O establishes the workload/capacity derivation method: derive service capacity from configured peak/cumulative demand, concurrency and event completion. It explicitly rejects inferring enzyme counts or machinery mass from whole-cell protein percentages.
- Step 7.11B.3M's E. coli B/r protein fraction (55.0% dry mass) is a comparator for a particular aerobic, glucose-minimal, rapidly growing condition. It is not an approved R3 mass fraction or M1 machinery target.
- The R3 aggregate target (q_c), common composition basis, class-specific fractions (f_{c,i}), and exact component set remain unresolved. FM-02 and FM-03 remain unranked as the first renewal target.

**Disposition:** retain R3 target amount, class membership, composition basis and component fractions as unresolved profile slots. Do not use the 55% comparator as a default.

### Peptidoglycan support

- The initial structural contract requires a positive PG carrier and one intact, functional PG sacculus at T0.
- Step 7.11B.3N establishes the geometric/assembly derivation framework but leaves material coefficients and minimum inventories unresolved.
- Step 7.11B.3M's E. coli B/r peptidoglycan fraction (2.5% dry mass) is comparator-only, not an M1 PG target.
- The PG target quantity/basis (q_{PG}), chemotype, bridge descriptor (b), precursor coefficients (
u_i), bridge coefficient (
u_{bridge}(b)), and exact R2 precursor membership are unresolved.
- BCC13/14 do not select an amino-acid source set or a PG chemistry route.

**Disposition:** retain PG amount, renewal mode, chemotype, bridge descriptor, component coefficients and source membership as unresolved. The positive T0 PG carrier requirement is qualitative and does not supply a numeric amount.

### Membrane

- Step 7.11B.3N derives the reference envelope area as approximately 5.03 μm² from the provisional capsule geometry and defines the aggregate membrane relation (M_m = A_m 	imes sigma_m).
- The geometric area is a provisional reference-profile anchor; effective dry areal mass (sigma_m), boundary-associated component allocation, membrane composition and material coefficients remain unresolved.
- Step 7.11B.3M's E. coli B/r lipid fraction (9.1% dry mass) is comparator-only and must not be applied as the membrane allocation.
- BCC14's environmental source matrix does not select lipid source membership or a D6/D7 route.

**Disposition:** geometry may be carried as a provisional configurable reference; it does not resolve membrane mass, lipid fractions, source identities or renewal demand.

### Environmental nutrient sources

BCC13 and BCC14 agree on candidate forms, not closed source routes:

| Constituent need | Candidate/source status | What remains unresolved |
|---|---|---|
| Carbon / energy | Existing finite dissolved glucose pool and D1/D2 path retained | Exact profile quantities, source accessibility and D1 physical response law |
| Phosphorus | Dissolved aqueous orthophosphate candidate; no phosphate mineral | Exact material definition/version, D4 access, usable amount and downstream incorporation |
| Nitrogen | Separate dissolved glutamine/glutamate candidate pools | Selected source membership, exact forms, D4/D5 assimilation and finite usable amounts |
| Amino-acid building blocks | Dissolved R2 source set only after deriving membership from actual founder machinery and PG demand; not all 20 by default | Selected identities/stereochemistry, source forms, uptake and PG-compatible mapping |
| Reduced sulfur | Cysteine placement held pending M1-horizon persistence evidence; oxidation to cystine is a known concern | Stability evidence or another supported source form, acquisition and conversion route |
| T0 composite | Founder-internal seed only; not environmental inventory and not D4 | Exact material membership, quantities, constituent fractions, releasable/usable fractions and compatible routes |

The source placement rule remains finite and local. D4 acquires the whole explicitly declared source material; D5 is conditional on a selected processing route. No direct environmental-to-structure shortcut is allowed.

## 3. Cross-artifact result

The source and calibration cards establish methods and candidate forms but do not authorize a numerical target vector. In particular:

- 3M reference biomass percentages are comparator-only;
- 3N geometric coverage formulas do not resolve effective membrane/support material coefficients;
- 3O provides workload-derived machinery capacity, not a fixed protein fraction or enzyme count;
- 3P requires ordered runtime, transformation, machinery, functional-material, constituent-flow and energy calibration;
- 3I defines nutrient sufficiency at the functional level, not exact source recipes;
- BCC13/14 explicitly leave source membership, quantities and D4/D5 routes open.

Therefore BCC96's unresolved slots are the correct current representation. Filling them with 3M comparator percentages, assumed standard amino-acid repertoires, generic membrane fractions, or arbitrary cysteine/orthophosphate quantities would contradict the approved calibration boundary.

## 4. Required evidence before population

1. Apply AUD-113's approved synthetic unicellular phenotype scope; do not select one extant species as the fixed blueprint. For each mechanism/target coefficient, identify its reference evidence and perform the required cross-taxon compatibility review.
2. Resolve the R3 aggregate composition basis and only the selected FM class/component fractions needed for the first candidate comparison.
3. Resolve the PG target basis, chemotype, bridge denominator and precursor coefficients from the selected structural profile.
4. Resolve membrane areal-mass/composition basis without borrowing the E. coli B/r whole-cell lipid percentage.
5. Select exact version-pinned material definitions and phase/source forms for environmental and T0 composite constituents.
6. Derive finite local quantities and usable fractions from complete compatible D4/D5/D6/D7 routes, not from concentration convenience.
7. Carry the resulting profile values and provenance through the run-pinned profile/catalog and shared transaction accounting.

## 5. Non-claims and next step

No R3/PG/membrane quantity or composition, amino-acid membership, N/P/S source membership, T0 composite composition, source quantity, usable fraction, reaction coefficient, ATP reserve, D4/D5/D6/D7 route or first-renewal ranking is approved by this audit.

The next technically valid step is to establish the M1 reference-profile evidence scope and then populate only source-supported fields. If the project intentionally remains organism-agnostic, the aggregate target coefficients must remain symbolic until an approved functional evidence basis is supplied. M1 viability remains open.


## 5. AUD-113 scope reconciliation — 2026-12-07

The profile-scope question is resolved by AUD-113: M1/M2 use a scientifically constrained synthetic unicellular phenotype; no single extant species is the fixed blueprint. Natural reference systems are evidence sources for mechanisms, not a license to combine traits without review. Every cross-taxon combination must pass architectural, material, energy, machinery, regulatory and lifecycle compatibility checks. BCC98's evidence findings remain unchanged: the cited percentages are comparators, target quantities and component sets remain unresolved, and no source membership or route is selected by this scope decision.
