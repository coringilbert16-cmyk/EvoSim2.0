# BCC97 — FM-01–FM-13 T0 seeding and first-cycle dependency audit

**Date:** 2026-12-07  
**Status:** Qualitative T0/first-cycle dependency crosswalk reconciled; concrete realizer definitions, renewal amounts, routes and post-T0 maintenance execution remain open.  
**Authority:** BCC6-M1-MACHINERY-CONTRACT-01; BCC6-FM-D1-D10-XREF-01; BCC42; BCC44; BCC45; D1–D10 initial-profile contracts; AUD-089.

## 1. Purpose

Complete BCC45's first next-work item: reconcile the thirteen functional machinery classes against the first-operation and first-maintenance dependency sequence, while distinguishing T0-seeded capability from post-T0 renewal.

This is a dependency crosswalk, not a new biological mechanism or a ranking of renewal targets. FM classes remain distinct from D1–D10 transformation/process definitions and from transformation categories.

## 2. T0 seeding boundary

Two existing requirements combine:

- BCC42's qualitative M1 founder validator requires at least one functional realizer for every FM-01–FM-13 class at T0, hosted by an intact, functionally available structure with positive composition.
- BCC6-M1-MACHINERY-CONTRACT-01 explicitly permits a fully formed founder to be seeded at T0 with finite machinery, structures, information, materials, ATP and cofactors, with no modeled prehistory.

**Disposition:** all thirteen FM classes are required in the T0 founder seed. This does not mean their future replacement is free or that any one class is already renewable.

After T0, all acquisition, synthesis, repair and replacement must occur through ordinary operations. There is no founder-only exemption. The M1 machinery contract requires at least one complete D8 maintenance route and one renewable essential machinery class, together with a feasible first action and closed source/energy/material accounting, before a viability claim.

## 3. FM dependency crosswalk

| FM class | Functional responsibility | First-cycle relationship | T0 disposition | Post-T0 obligation |
|---|---|---|---|---|
| FM-01 | Boundary and passive exchange | Required membrane-host boundary for the D1 passive glucose-entry candidate; distinct from the glucose-acquisition realizer | Seeded | Boundary/passive-exchange maintenance is required; exact renewal route and target remain open |
| FM-02 | Glucose acquisition | D1 realizer; first-operation candidate | Seeded | One of the two unranked first machinery-renewal candidates |
| FM-03 | Homolactic carbon/ATP | D2 realizer after R6 is available | Seeded | One of the two unranked first machinery-renewal candidates |
| FM-04 | Lactate disposition | D2 product must be retained in an explicitly owned inventory or exported through a supported D3 route | Seeded | Product handling cannot be silently omitted; retention/export route and renewal are open |
| FM-05 | Defined-source acquisition | Supports source-specific D4 whole-material acquisition | Seeded | Required for selected environmental source routes; substrate acceptance and acquisition laws remain open |
| FM-06 | Constituent processing / precursor interconversion | Supports D5 only where selected source-to-target conversion is required | Seeded | Conditional on selected routes; chemistry and balanced effects remain open |
| FM-07 | Amino-acid supply | Supports D6/R2 amino-acid supply for R3 machinery targets | Seeded | Internal route coverage and its own renewal burden remain open |
| FM-08 | PG precursor, carrier and sacculus lifecycle | PG target synthesis/assembly and D8 structural maintenance | Seeded | Parallel essential PG maintenance workstream; chemotype, coefficients and child route remain open |
| FM-09 | Membrane lipid synthesis and renewal | Membrane target synthesis/incorporation and D8 structural maintenance | Seeded | Parallel essential membrane maintenance workstream; composition and route remain open |
| FM-10 | Nucleotide/cofactor supply | Supporting inputs for selected D2/D5/D6 routes | Seeded | Exact cofactor set, source, regeneration and route-specific balance remain open |
| FM-11 | Information expression and machinery renewal | Shared enabling dependency for producing/renewing machinery and sustaining either first-renewal candidate | Seeded | Must remain continuously functional through the child operation; count its shared burden once and include its own renewal |
| FM-12 | Ion, pH and osmotic homeostasis | Essential condition-support function; no complete executable operation is selected by this audit | Seeded | Homeostasis and its own material/energy route remain required; quantitative thresholds and transport remain open |
| FM-13 | Maintenance coordination | Coordinates D8 and its ordered child operations under shared transaction rules | Seeded | D8 child-operation coordinator and execution graph remain to be implemented |

The table maps functional responsibilities to existing D-contracts at the level already established by the source cards. It does not invent new capability IDs, internal reaction edges, kinetic laws, exact host structures beyond existing host-validation rules, or operation coefficients.

## 4. First operation: D1

The first-operation dependency is distinct from the first-renewal target:

- FM-01 supplies the intact membrane boundary/passive-exchange context.
- FM-02 supplies the glucose-acquisition realizer and its profile-pinned evidence.
- D1 transfers the configured whole glucose source into R6; it does not create ATP.
- Finite local aqueous source stock, exact material identity/version, supported gradient/physical basis, capacity and atomic cross-owner commit remain required.
- D1 direct ATP effect remains zero.

FM-01 and FM-02 are therefore both part of the first-operation dependency, but FM-02 is the named D1 realizer and candidate renewal target. They are not interchangeable.

## 5. First maintenance: D8 and renewal candidates

The first post-T0 machinery-renewal comparison remains:

- **FM-02/D1 realizer**, versus
- **FM-03/D2 realizer**.

They remain unranked. A selection requires the same evidence-backed renewal unit, aggregate composition basis/vector, shared FM-11 burden, dependency order, complete typed material/cofactor/ATP effects and finite accounting horizon. No score or target quantity is introduced here.

FM-11 is not an independent cost duplicated against both candidates: it is a shared enabling burden counted once in the common budget. Its continuous availability and own-renewal obligation must be demonstrated; it cannot be assumed to renew itself indefinitely.

FM-08/PG and FM-09/membrane remain parallel essential structural workstreams. Choosing a first machinery candidate does not defer them out of the common finite constituent/energy budget or remove their post-T0 maintenance obligation. FM-13 coordinates D8; it is not itself proof that a child operation exists or can commit.

## 6. What this audit closes

- All thirteen FM classes are T0-seeded under the existing qualitative M1 founder gate.
- The first-operation candidate is D1, with FM-01 boundary context and FM-02 glucose-acquisition realizer.
- D2 requires FM-03 and explicit lactate disposition through retention or supported D3/FM-04.
- D8 maintenance is coordinated by FM-13 and requires uninterrupted FM-11 expression/production continuity.
- FM-02 and FM-03 remain unranked as the first machinery-renewal target.
- FM-08 and FM-09 remain parallel structural maintenance obligations.
- Post-T0 acquisition, synthesis, repair and replacement use ordinary operations; no founder-only machinery exemption exists.

## 7. Still open

- Concrete profile-pinned realizer/capability definitions and exact host/structure mappings for every FM class.
- Which selected FM realizers are actually renewed within the first finite maintenance horizon beyond the FM-02/FM-03 candidate comparison.
- Evidence-backed R3 composition/renewal amount, PG target basis/bridge denominator, membrane composition/amount and exact source materials.
- D4/D5/D6/D7 route instances, FM-10 cofactor regeneration, all material/constituent/ATP effects and physical feasibility.
- D1 quantitative extent law and D2 complete co-input/product/energy ledger.
- D8 child-operation coordinator, atomic child commits, FM-11 continuity/own-renewal proof and executable acceptance trace.
- Finite observation horizon and sustained M1 viability.

## 8. Verification and non-claims

This is a source/decision reconciliation record; it changes no Rust behavior and closes no runtime acceptance case. The target-demand declaration contract it follows is implemented and verified separately in BCC96 (CI #47852793615 and readiness-API follow-through CI #47853573482, each 292 Rust tests, formatting, Clippy and GUI build). The BCC97 documentation cross-artifact sync also passed CI #47853342572.

No concrete realizer, source recipe, target quantity, composition coefficient, first-renewal ranking, D8 child operation, successful post-T0 maintenance transaction or M1 viability is claimed.
