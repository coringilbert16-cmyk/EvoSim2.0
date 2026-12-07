# BCC57 — M1 Reference-Profile Identity and D1 Realizer Abstraction Resolution

**Date:** 2026-12-05  
**Status:** Reconciled against the Master Charter; no species or transporter selected  
**Scope:** Resolve the abstract-profile versus named-reference-organism ambiguity exposed by BCC56, and state how the Glf evidence may inform the generalized M1 D1 capability without hard-coding a species.

## 1. Authoritative profile interpretation

The Master Charter explicitly defines the MVS as a **reference profile**, not a universal biological limit: one genome-configured heterotrophic prokaryotic organism in a finite freshwater environment. It also states that EvoSim supplies mechanisms and conditions rather than scripting organisms/species, and that genome-configured capabilities/rules determine what an organism can attempt.

Therefore the current M1 target is **not a named bacterial species**. The reference profile defines a bounded initial simulation capability set and environment, while organism identity and detailed biological realizers remain configurable/evolvable. Selecting *Zymomonas mobilis* or another species solely to obtain a glucose transporter would be inconsistent with this charter boundary.

This resolves BCC56's first next action. A named reference organism is not required to define the initial M1 profile.

## 2. D1 realizer abstraction

Retain the approved D1 functional operation:
- selective passive/facilitated whole-glucose transfer;
- net inward transport driven by a compatible free-glucose activity gradient;
- no chemical conversion during D1;
- direct ATP effect exactly zero;
- destination is the organism's glucose-bearing R6 state, with internal free glucose separately identifiable where needed for the gradient.

Represent the physical realizer at the **aggregate functional-trait level**, not as a fixed species-specific protein:
- membrane-hosted glucose-facilitating capability;
- functional expression/abundance state;
- glucose recognition and substrate selectivity/competition profile;
- affinity/response and turnover/rate characteristics;
- effective membrane exchange area/condition;
- source and internal free-glucose activity basis;
- supported environmental/internal operating conditions.

These are capability/structure traits configured by the organism's genome/profile. They do not require a runtime entity for every transporter molecule, a named gene sequence, or a fixed enzyme inventory.

## 3. How Glf evidence is used

BCC56's Glf literature is a **mechanistic precedent and calibration reference**, not an M1 identity assignment.

It supports:
- the biological plausibility of passive carrier-mediated glucose transport in bacteria;
- separation of glucose transport from glucokinase/phosphorylation;
- use of an inward concentration/activity gradient and non-concentrative transport behavior;
- the need to represent substrate competition/selectivity rather than assume perfect specificity.

It does not authorize:
- selecting *Z. mobilis* as M1;
- assigning Glf as a fixed M1 protein/gene;
- copying a reported Km/Vmax across experimental systems;
- assigning expression, membrane density, area, phase volume, or operating conditions from unrelated assays;
- importing the organism's central carbon pathway or energy yield.

If future evidence supports a coarse-grained profile parameter, its source, context, uncertainty and calibration mapping must be recorded. The abstraction may remain generic even when its scientific calibration uses a named organism as one reference dataset.

## 4. Generalization boundary

The project should not add a special-case Glf simulation mechanism. The shared transformation engine evaluates a general passive facilitated-transport realizer whose traits are declared by the selected organism profile.

For M1, the profile must identify enough evidence-backed trait values or supported ranges to evaluate D1. Where only qualitative knowledge exists, the evaluator returns Unresolved rather than fabricating a numeric flux. The model may use a calibrated aggregate response law, but the law must be explicitly tied to its profile and evidence; no opaque independent uptake-capacity knob is added.

Substrate selectivity is a required capability trait. If the M1 environment includes competing sugars that the chosen trait profile would also transport, their transfers and effects must be represented or excluded by a sourced profile rule. The D1 definition must not silently assume glucose exclusivity.

## 5. Implementation consequences

No code change is made in this resolution. It prevents premature species-specific modeling and narrows the later schema to reusable aggregate traits:
1. profile-pinned passive transport-realizer definition and version;
2. membrane structure reference and effective area/condition representation;
3. expression/abundance and functional state;
4. substrate acceptance/selectivity and competition semantics;
5. source-backed transport response/kinetic law with units and operating range;
6. external/internal free-glucose state and compatible phase/volume basis;
7. immutable evaluation-context revision and interval.

The BCC55 read-only Eligible/Blocked/Unresolved evaluator remains the next code boundary after profile evidence is supplied. BCC53 remains a candidate accounting primitive only.

## 6. Status

- M1 profile identity: **genome-configured reference profile; no named species required**.
- D1 route: **approved passive/facilitated whole-glucose transfer**.
- Glf: **literature-backed mechanistic/calibration precedent only**.
- M1 realizer identity and trait values: **unresolved; no species-specific implementation**.
- Read-only D1 evaluator: **not implemented**.
- D1 execution: **not enabled**.
- Checklist completion/M1 viability: **unchanged; not demonstrated**.

## 7. Next actions

1. Define the profile-level aggregate passive-realizer trait record using only evidence-backed fields and explicit unresolved states.
2. Determine the minimum environmental sugar competition state required by the chosen selectivity abstraction.
3. Close the external/internal free-glucose and phase/volume basis.
4. Select or derive a sourced aggregate transport response law and supported operating range without importing an unrelated species' values.
5. Implement dimensional/identity validation and the read-only D1 evaluator.
6. Integrate eligible proposals with BCC53 accounting and BCC51/BCC52 atomic transaction publication.

No named organism, transporter protein, gene, numerical parameter, or M1 viability claim is selected by this cycle.


## 8. Later decision reconciliation — AUD-113 (2026-12-07)

AUD-113 is the later, authoritative design-direction decision for M1/M2: use a scientifically constrained synthetic unicellular phenotype, with no single extant species as the fixed blueprint and maximum evolutionary flexibility as a primary objective. BCC57 remains valid for its narrower D1 conclusion: the glucose-facilitating realizer is represented at an aggregate functional-trait level, and *Zymomonas mobilis* Glf remains a mechanistic/calibration precedent only. The phrase "heterotrophic prokaryotic reference profile" in this record describes the original M1 baseline interpretation; it must not be read as overriding AUD-113 or forbidding evidence-backed alternative modules. Any cross-taxon combination requires the explicit architectural, material, energy, machinery, regulatory and lifecycle compatibility review specified by AUD-113. No species-specific D1 realizer or parameter is authorized.
