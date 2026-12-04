# Balanced Closure Cycle 6 — FM / D1–D10 / Transaction-Category Cross-Reference

**Record:** BCC6-FM-D1-D10-XREF-01  
**Date:** 2026-12-04  
**Status:** Corrected architecture cross-reference and dependency audit. This correction supersedes the initial version's mistaken identification of D1–D7 with the seven functional categories. It is not a new biological approval, complete biochemical route, runtime implementation, test pass or M1 viability claim.  
**Authority:** Transformation Matrix Register, §§1–6 and 13.23; Transformation-Category and R1–R10 Relationship and Equation Audit, §§1–9; AUD-078–089, AUD-090, AUD-112, AUD-117–130; BCC6-M1-DEMAND-CONTINUITY-01; BCC6-M1-MACHINERY-CONTRACT-01.

## 1. Purpose

This matrix connects three separate architectural views:

1. **FM-01–FM-13 functional-machinery classes:** the aggregate biological capabilities the organism must possess.
2. **D1–D10 initial-profile definitions:** seven named fundamental transformation definitions (D1–D7) and three named biological ProcessDefinitions (D8–D10).
3. **Seven functional transformation categories (1–7):** orthogonal classifications assigned to individual transformation definitions. Category numbers are not D-identifiers.

AUD-089 supplies the shared transactional integrity contract across concrete operations: immutable requests, non-mutating evaluation, consistent owner validation, atomic commit, explicit failure handling, idempotent retry and reconciliation.

The cross-reference identifies dependencies; it does not close the chemistry or establish executability. Every enabled route still requires compatible realizers, typed inputs/outputs, complete constituent and energy accounting, capacity/condition bounds, owner effects and executed acceptance tests.

## 2. Terminology and non-equivalence

| Term | Answers | Does not mean |
|---|---|---|
| FM capability class | What biological function must the organism be able to perform? | A gene, protein, individual molecule or executable transaction |
| D1–D7 | Which named fundamental transformation definition is this? | A functional category number or universal class of all possible reactions |
| D8–D10 | Which named biological process is being coordinated? | An atomic transformation or direct owner of child-operation material/ATP effects |
| Functional category 1–7 | What broad kind of transformation/process function is represented? | A D-number, individual reaction or separate execution engine |
| Atomic operation / transformation | What specific typed state change is evaluated? | A whole multi-step biological process |
| Transaction/commit record | Which validated state change actually committed? | A capability, category or ProcessDefinition |
| AUD-089 | How is a requested state change evaluated, validated, committed and safely retried? | A biological pathway or eighth functional category |

**Critical numbering rule:** D1–D10 and functional categories 1–7 are different namespaces. The seven categories classify definitions; they are not D1–D7. Multiple D definitions can share one category, and D8–D10 can be ProcessDefinitions assigned to a functional category.

The seven functional categories are:
1. Acquisition & Release
2. Breakdown & Conversion
3. Energy Transformation
4. Synthesis
5. Assembly & Construction
6. Information Copying, Inheritance & Reproduction
7. Turnover, Recycling & Repair

## 3. Canonical D1–D10 to category crosswalk

| D-ID | Canonical initial-profile definition | Hierarchy | Functional category | Meaning / boundary |
|---|---|---|---|---|
| D1 | `mvs.glucose.selective_passive_uptake` | Fundamental transformation | 1 — Acquisition & Release | Selective passive glucose transfer across the organism boundary; ATP delta exactly zero for this approved route |
| D2 | `mvs.glucose.homolactic_fermentation` | Fundamental transformation | 3 — Energy Transformation | Homolactic glucose conversion; approved net abstract result is +2 ATP per glucose-equivalent, applied once |
| D3 | `mvs.lactate.release_export` | Fundamental transformation | 1 — Acquisition & Release | Conserved lactate release/export; transport mechanism and energetic coupling remain open |
| D4 | `mvs.essential_constituent.selective_uptake` | Fundamental transformation | 1 — Acquisition & Release | Whole-source acquisition into one acquired-material inventory; source-specific transport and coupling remain open |
| D5 | `mvs.essential_constituent.processing_conversion` | Fundamental transformation | 2 — Breakdown & Conversion | Processing of acquired material into explicitly mapped usable constituents, products, coproducts and residuals |
| D6 | `mvs.functional_material.biosynthesis` | Fundamental transformation | 4 — Synthesis | Synthesis of a typed functional material from all declared precursors/co-inputs |
| D7 | `mvs.functional_structure.assembly_construction` | Fundamental transformation | 5 — Assembly & Construction | Incorporation/organization of compatible free functional materials into structure-owned composition |
| D8 | `mvs.functional_structure.maintenance_repair_turnover` | Biological ProcessDefinition | 7 — Turnover, Recycling & Repair | Coordinates maintenance/repair/turnover through underlying operations; no direct process-level material or ATP effects |
| D9 | `mvs.heritable_state.copy_inherit_offspring_establishment` | Biological ProcessDefinition | 6 — Information Copying, Inheritance & Reproduction | Coordinates copying/inheritance/offspring establishment; underlying operations own effects |
| D10 | `mvs.functional_structure.conditional_growth` | Biological ProcessDefinition | 5 — Assembly & Construction | Coordinates conditional growth through underlying operations; no direct process-level material or ATP effects |

This is the current initial-profile register, not a universal limit on the evolutionary model. New heritable definitions and category assignments may be added where biologically supported and versioned.

## 4. FM-to-D and category cross-reference

Legend:
- **P** = primary D-definition dependency for the capability as currently scoped.
- **S** = supporting/conditional D-definition dependency, depending on the selected realizer or enabled route.
- Category numbers in parentheses refer to the seven functional categories above.
- **—** = no baseline dependency established by the current M1 contract.

| FM class | Functional capability | Primary D definitions | Supporting / conditional D definitions | M1 interpretation and open boundary |
|---|---|---|---|---|
| FM-01 | Selective cell boundary and passive exchange | D1 (cat. 1) | D4 (cat. 1) for other defined sources; D7 (cat. 5) for membrane construction/renewal; D8 (cat. 7) for maintenance | Passive water/solute exchange is not automatically ATP-driven. Active pumps require separately configured operations. |
| FM-02 | Glucose acquisition | D1 (cat. 1) | — | Environmental glucose debit and organism-associated credit must balance; passive-route realizer, gradient, capacity and kinetics remain open. |
| FM-03 | Homolactic carbon and ATP metabolism | D2 (cat. 3) | D1 (cat. 1) for glucose input; D3 (cat. 1) for lactate output | Approved +2 ATP net boundary is applied once. Carbon/product balance, machinery, limits and kinetics remain open. |
| FM-04 | Lactate disposition and local acid/base tolerance | D3 (cat. 1) | D2 (cat. 3) for lactate generation; D8 (cat. 7) for maintenance of relevant machinery; other operations if active pH regulation is selected | Export/retention, transport mechanism, pH effects and capacity need explicit routes; no free acid disposal. |
| FM-05 | Defined-source acquisition interfaces | D4 (cat. 1) | D5 (cat. 2) for subsequent processing; D8 (cat. 7) for transporter renewal | Source debit and acquired-material credit, provenance, source composition and route-specific uptake effects are required. |
| FM-06 | Constituent processing and precursor interconversion | D5 (cat. 2) | D4 (cat. 1) for acquired source; D6 (cat. 4) where processed precursors feed functional-material synthesis | T0 composite constituents are not automatically usable. Unprocessed and unusable fractions remain accounted. |
| FM-07 | Amino-acid supply and allocation | D4 (cat. 1), D5 (cat. 2), D6 (cat. 4) | D8 (cat. 7) for machinery renewal | Selective hybrid source policy. D-Ala, γ-D-Glu and D-Asp require explicit direct-source or stereochemical conversion routes. |
| FM-08 | PG precursor, carrier and sacculus lifecycle | D5 (cat. 2), D6 (cat. 4), D7 (cat. 5) | D4 (cat. 1) for external precursors; D8 (cat. 7) for remodeling/repair; D2 (cat. 3) only for a selected energy-generating branch, not as a presumed PG reaction | Requires precursor formation, carrier transitions/recycling, translocation, polymerization/crosslinking and remodeling. AslA D-Asp bridge ligation is ATP-dependent. |
| FM-09 | Membrane lipid synthesis, assembly and renewal | D5 (cat. 2), D6 (cat. 4), D7 (cat. 5) | D4 (cat. 1) for external precursors; D8 (cat. 7) for maintenance; D2 (cat. 3) only for separately declared energy supply | Lipid synthesis and membrane assembly are distinct from PG. Structure-owned material cannot remain in free pools. |
| FM-10 | Nucleotide and typed cofactor supply/regeneration | D4 (cat. 1), D5 (cat. 2), D6 (cat. 4) | D2 (cat. 3) for ATP generation where appropriate; D8 (cat. 7) for renewal | ATP is not a proxy for UTP/GTP/CTP, NAD(P)(H), PEP or other typed pools. |
| FM-11 | Information expression and functional-machinery renewal | D5 (cat. 2), D6 (cat. 4) | D4 (cat. 1) for external precursors; D7 (cat. 5) for structural incorporation; D8 (cat. 7) for maintenance coordination; D2 (cat. 3) for declared energy supply | Aggregate expression/renewal is sufficient; no individual protein simulation. T0 may be seeded, but post-T0 renewal uses ordinary operations. |
| FM-12 | Ion, pH and osmotic homeostasis | D1/D4 (cat. 1) for passive or configured acquisition/release interfaces | D5/D6 (cats. 2/4) for compatible-solute processing/synthesis; D7 (cat. 5) for envelope assembly; D8 (cat. 7) for maintenance; D2 (cat. 3) only for separately declared energy supply | Passive water flux has zero direct ATP effect; active solute regulation is separate. Turgor/PG mechanics must not be hidden in water accounting. |
| FM-13 | Maintenance coordination and transactional execution | D8 (cat. 7) | D1–D7 as required by the selected maintenance graph; AUD-089 applies to every underlying operation | D8 coordinates. It does not own direct material/ATP effects; AUD-089 enforces request/evaluation/validation/commit/retry integrity. |

The mapping is deliberately many-to-many. It does not imply that every FM class needs every listed D definition in every organism, nor that every initial-profile D definition is sufficient by itself to realize an FM class.

## 5. M1 coverage and representative operation chain

| M1 requirement | Relevant D definitions | Functional categories represented | Must not be inferred |
|---|---|---|---|
| Glucose-to-lactate/ATP baseline | D1 → D2 → D3 | 1 → 3 → 1 | D2's ATP yield does not close total-energy thermodynamics, lactate transport or pH tolerance |
| Defined nutrient source to usable precursor | D4 → D5 | 1 → 2 | Source presence does not establish uptake, processing, usability or zero energetic cost |
| Functional-material production | D5 → D6 | 2 → 4 | R-pool labels do not supply missing co-inputs or a complete chemical recipe |
| Structural incorporation | D6 → D7 | 4 → 5 | D7 assembles; it does not synthesize missing materials |
| Maintenance/repair | D8 coordinating relevant D4–D7 and supporting operations | 7 plus categories of child operations | D8 has no process-level material/ATP debit or credit |
| Information copying / reproduction | D9 coordinating supporting operations | 6 plus child-operation categories | Not required for initial M1 founder viability gate |
| Conditional growth | D10 coordinating supporting operations | 5 plus child-operation categories | Not required for initial M1 founder viability gate |

D9 and D10 are not M1 baseline requirements, not permanent evolutionary prohibitions.

## 6. Seven categories are not the ten D identifiers

The seven categories are broad functional classifications defined independently of the D-numbered initial-profile register:

| Functional category | General role | Example D mapping in current M1 profile |
|---|---|---|
| 1 — Acquisition & Release | Movement across organism/environment or internal boundary without implying chemical conversion | D1, D3, D4 |
| 2 — Breakdown & Conversion | Changes material form and accounts for all products, coproducts and residuals | D5 |
| 3 — Energy Transformation | Captures usable energy into ATP while accounting for material products/residuals | D2 |
| 4 — Synthesis | Produces a functional material from declared precursors and co-inputs | D6 |
| 5 — Assembly & Construction | Organizes/incorporates existing materials into structures; does not synthesize them | D7 and D10 |
| 6 — Information Copying, Inheritance & Reproduction | Copies information into additional physical information-bearing material and coordinates inheritance/reproduction | D9 |
| 7 — Turnover, Recycling & Repair | Coordinates recovery, repair, replacement and turnover; child operations own direct effects | D8 |

Categories are orthogonal classifications, not hierarchy levels or engines. A ProcessDefinition can be assigned a category while coordinating multiple child operations. The initial-profile register currently assigns D8–D10 to categories 7, 6 and 5 respectively.

## 7. AUD-089 applies across every category and D definition

Every concrete operation, regardless of category or D identifier, must follow the shared transaction-integrity rules:

1. An immutable semantic request identifies the intended operation and pinned definition version.
2. Evaluation reads a consistent snapshot and does not mutate authoritative state or reserve/debit inventory.
3. Every affected owner validates against that same snapshot.
4. Commit is atomic across all affected domains.
5. Failure leaves no partial material, ATP, structure, occupancy or lifecycle effects.
6. Retries are idempotent; duplicate requests cannot duplicate effects.
7. Indeterminate outcomes are reconciled before retry or further mutation.
8. The successful transaction record captures the authoritative state change and provenance.

D8–D10 may create/manage process execution state, but they do not become owners of child-operation effects. Operation definitions, requests, attempts and successful commit records remain distinct.

## 8. Design rules and audit findings

- **No namespace conflation:** D1–D10 identifiers and category numbers 1–7 are separate.
- **No triple-counting:** an FM class is not an extra operation; a category assignment is not an extra transformation or material pool.
- **No category-only execution:** category membership does not close chemistry, typed inputs/outputs, energy effects, capacity or tests.
- **No hidden ownership:** acquired, processed, synthesized and structure-owned material remain distinct authoritative states.
- **No hidden energy:** ATP and non-ATP cofactors/carriers remain typed and distinct; unresolved coupling is not zero.
- **No coordinator side effects:** D8–D10 coordinate; underlying operations own direct state changes.
- **No M1 overreach:** D9 and D10 are not required for M1, but remain potential later capabilities.
- **No molecular over-resolution:** aggregate representations are acceptable when conservation, causality, capacity and evolutionary mutability are preserved.
- **No false closure:** this matrix is a dependency map, not an executed vertical slice or viability proof.

## 9. Next balanced closure work

Use the corrected namespaces and mapping to advance connected workstreams together:

- Define a representative D4 → D5 → D6 → D7 route using a selected, explicitly typed material target; retain unresolved chemistry as a blocking dependency rather than inventing it.
- In parallel, close the PG precursor/carrier/assembly/repair graph and membrane lipid synthesis/insertion/renewal graph at the approved aggregate resolution.
- Reconcile D1–D3 glucose/lactate/ATP and pH interfaces without double-counting the +2 ATP result.
- Connect finite nutrient and composite-source accounting to D4/D5 and preserve unusable residuals.
- Define a D8-coordinated post-T0 maintenance trace that renews at least one essential FM class.
- Bind every child operation to AUD-089 request, snapshot evaluation, owner validation, atomic commit, failure and idempotent retry.
- Convert acceptance cases into executable tests only after the required typed definitions and expected outcomes are closed.

No runtime implementation, executed tests, fully closed D8 maintenance route or M1 viability is claimed by this record.


## 10. Correction and Cycle 7 linkage

This record supersedes its initial version's incorrect equivalence between D1–D7 and the seven functional categories. The authoritative mapping is D1/D3/D4 → category 1; D5 → category 2; D2 → category 3; D6 → category 4; D7/D10 → category 5; D9 → category 6; D8 → category 7. D1–D7 are the seven named fundamental transformation definitions; D8–D10 are ProcessDefinitions. Category numbers 1–7 are a separate orthogonal classification.

The representative membrane-renewal interface is advanced in [BCC7-M1-CROSS-SYSTEM-VERTICAL-SLICE-01](BALANCED-CLOSURE-CYCLE-07-M1-CROSS-SYSTEM-VERTICAL-SLICE.md). It uses D4 → D5 → D6 → D7 coordinated by D8 without claiming route chemistry is closed.
