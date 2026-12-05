# Balanced Closure Cycle 6 — M1 Minimum Functional-Machinery Contract

**Record:** BCC6-M1-MACHINERY-CONTRACT-01  
**Date:** 2026-12-04  
**Status:** Minimum functional-class contract and dependency boundary; not a gene list, protein inventory, selected strain, complete biochemical pathway, numeric recipe, runtime implementation or M1 viability claim.  
**Authority:** AUD-089, AUD-112, AUD-117–130; BCC4-D1-D10-MATRIX-01; BCC4-SOURCE-LIFECYCLE-01; BCC5-SOURCE-STRATEGY-01; BCC5-AA-DEC-01; BCC6-M1-DEMAND-CONTINUITY-01.

## 1. Purpose and modeling level

Define the minimum aggregate machinery classes required for the approved M1 founder and its post-T0 continuity.

The simulator represents each class as a functional capability with declared inputs, outputs, dependencies, capacity/condition bounds, material and energy effects, and a set of compatible physical realizers. It does not need to represent every protein, peptide, ribosome subunit, lipid molecule or enzyme molecule as a spatial agent.

A class may be realized by one or many molecular components in biology. The model only distinguishes components when their independent behavior changes a modeled outcome or transaction. A named enzyme below is an example of a biochemical function or known route anchor, not a decision to instantiate that exact protein, gene, isoform or strain-specific machinery.

## 2. M1 scope boundary

M1 includes:
- A fully formed founder at T0 with finite declared material, ATP, typed cofactors/carriers, information, structures and functional machinery.
- The approved single cytoplasmic membrane and external aggregate peptidoglycan sacculus.
- Selective passive glucose uptake and aggregate homolactic fermentation.
- Defined-source nutrient acquisition and precursor processing only for routes actually selected and closed.
- Functional expression/translation capability sufficient to maintain essential machinery.
- At least one complete D8-coordinated post-T0 maintenance action, with all child operations using AUD-089.
- A real post-T0 material- or energy-changing transaction and explicit failure/retry/accounting tests.

M1 does not require:
- Genome replication, reproduction, D9 or offspring establishment.
- D10 net growth or a complete cell-division program.
- Motility, chemotaxis, HGT, sporulation, dormancy or oxygen-dependent respiration.
- Photosynthesis, alternative fermentation products or undefined environmental feeding.
- A gene-by-gene genome reconstruction, individual protein-agent simulation, explicit molecular coordinates or subcellular organelles.

No excluded capability is silently needed by an included route. If a chosen realizer depends on an excluded capability, choose a compatible alternative or explicitly revise the M1 boundary.

## 3. Minimum functional-machinery classes

### FM-01 — Selective cell boundary and passive exchange

**Required T0 capability**
- One selective bacterial-type cytoplasmic membrane separating organism-owned pools from the local environment.
- Permeability/selectivity sufficient for the approved unchanged-glucose D1 transfer realizer and passive water exchange.
- External aggregate PG sacculus that mechanically supports the boundary.

**Continuity**
- Maintain barrier integrity, permeability and compatible membrane/PG state.
- Permit controlled repair/replacement through ordinary material and structure operations.

**Dependencies**
- Aggregate membrane composition and assembly; PG sacculus; water/ion state; membrane-associated transport capabilities.

**Open**
- Exact lipid chemistry, membrane composition, quantitative permeability, water-potential law, mechanics, volume/turgor coupling and renewal route.

### FM-02 — Glucose acquisition

**Required T0 capability**
- Selective, non-group-translocating passive glucose transfer compatible with D1: environmental glucose debit equals R6 credit; chemical identity unchanged; direct ATP effect zero.

**Continuity**
- Preserve or renew transporter/interface functionality.

**Dependencies**
- FM-01; local environmental glucose; R6 capacity.

**Open**
- Exact transporter realizer, driving relation, permeability/capacity and kinetics. PTS and PMF-coupled uptake are not drop-in realizers for the approved unchanged, passive D1 contract.

### FM-03 — Homolactic carbon and ATP metabolism

**Required T0 capability**
- Aggregate glucose-to-lactate homolactic conversion with the approved net boundary: one glucose-equivalent produces two lactate-equivalents and +2 abstract ATP units.
- Functional redox/cofactor regeneration within the selected aggregate pathway boundary.

**Continuity**
- Maintain/renew the carbon-processing and redox functions required for the declared flux.

**Dependencies**
- R6; FM-02; ATP reserve; typed redox cofactors if exposed; lactate disposition; pH/operating envelope.

**Open**
- Specific pathway realizer, internal stage abstraction, rate law, capacity, operating limits and any cofactor state made explicit by implementation. Apply +2 ATP once, net of the pathway's internal investment; do not add a second ATP credit.

### FM-04 — Lactate disposition and local acid/base tolerance

**Required T0 capability**
- A finite, explicit way to handle the lactate generated by FM-03: either bounded intracellular retention with declared product/pH tolerance, or a selected export route to the same local environmental patch.

**Continuity**
- Keep product accumulation and local environmental effects within the selected operating envelope.

**Dependencies**
- FM-03; membrane; organism lactate capacity; local environmental destination; acid/base and ion state where modeled.

**Open**
- Whether M1 retains or exports lactate; export mechanism and ATP/PMF/proton coupling (unknown, not zero); buffering, product inhibition, local pH dynamics and quantitative limits. This contract does not silently approve passive lactate export.

### FM-05 — Defined-source acquisition interfaces

**Required T0 capability**
- Selective uptake capabilities for each environmental source that is actually part of the finalized M1 source manifest.
- At minimum, the source manifest must support glucose and the approved primary nutrient-source directions: orthophosphate for P and cysteine for reduced S; nitrogen and amino-acid source species are finalized from the approved staged-hybrid/ selective-hybrid policies and actual demand.

**Continuity**
- Maintain each enabled uptake interface and its source-specific capacity.

**Dependencies**
- FM-01; local finite environmental inventories; typed acquired-material inventory; source provenance and quantity basis.

**Open**
- Exact N source species (glutamine and/or glutamate direct supply versus ammonium assimilation), exact amino-acid source set, transporter identities, selectivity, uptake coupling and kinetics. Phosphate uptake is not presumed energy-free; cysteine transport coupling is also unresolved.

### FM-06 — Constituent processing and precursor interconversion

**Required T0 capability**
- Functional processing routes for every acquired source that the founder relies on, converting only compatible fractions into typed precursor pools.
- Carbon/nitrogen transformations required to supply PG sugar precursors and other selected essential materials.
- Explicit stereochemical operations for any D-amino-acid PG precursor not supplied directly as a validated source.

**Continuity**
- Renew processing machinery and replenish precursor pools through ordinary D5/D6 operations.

**Dependencies**
- FM-05; glucose-derived carbon skeletons; nitrogen, phosphorus and sulfur sources; water/ions; ATP and typed cofactors as required by each route.

**Open**
- Full route chemistry, coefficients, cofactors, energy effects and kinetic bounds. A source's presence or a constituent's presence in T0 composite stock does not make it usable without a compatible enabled route.

### FM-07 — Amino-acid supply and allocation

**Required T0 capability**
- An aggregate amino-acid supply system sufficient for the actual selected founder machinery and approved PG chemotype.
- A finite defined abiotic external amino-acid set for demand not met by complete enabled internal biosynthesis.
- Only those internal biosynthetic capabilities that have complete supported routes are enabled.

**Continuity**
- Replenish amino-acid pools for functional-machinery renewal and PG precursor production.

**Dependencies**
- FM-05/06; nitrogen/carbon/sulfur allocation; ATP and redox effects of selected routes; translation and PG precursor assembly.

**Open**
- Actual aggregate amino-acid demand vector until the minimum machinery realization is bounded; exact source species/amounts; amino-acid transport; complete biosynthetic route coverage.

**PG stereochemistry constraint**
- Approved PG stem/bridge chemistry includes L-Ala, γ-D-Glu, L-Lys, D-Ala-D-Ala and an L-Asp-derived D-Asp bridge on L-Lys³.
- L-Ala supply does not itself provide D-Ala; L-Glu supply does not itself provide γ-D-Glu; L-Asp supply does not itself provide D-Asp. Each conversion or direct-source route needs an explicit compatible realizer.
- D-Ala-D-Ala formation is a distinct precursor operation.
- D-Asp bridge installation by AslA is ATP-dependent. Do not treat the bridge as free insertion or assume environmental D-Asp.
- The exact energetic coefficients and route realizers remain open.

### FM-08 — Peptidoglycan precursor, carrier and sacculus lifecycle

**Required T0 capability**
- One aggregate structure-owned sacculus of the approved chemotype.
- Functional capability to produce/obtain compatible UDP-GlcNAc, UDP-MurNAc and completed stem/bridge precursors.
- Functional lipid-carrier loading, lipid I/lipid II progression, translocation, glycan polymerization, peptide crosslinking and carrier recycling.
- Controlled remodeling capability so the sacculus can be repaired without losing envelope integrity.

**Continuity**
- At least one complete D8-coordinated PG maintenance/repair route must be closed for an M1 continuity demonstration if PG is the selected maintenance target. The complete M1 plan should also show how membrane and essential machinery maintenance are supported.

**Dependencies**
- FM-06/07; phosphate and nucleotide/UTP supply; acetyl-CoA and redox/energy as required; conserved undecaprenyl carrier; membrane interface; assembly and hydrolase/remodeling functions.

**Open**
- Exact precursor chemistry and coefficients; carrier synthesis/recycling effects; lipid I/II transitions; translocation realizer; polymerization/crosslinking; hydrolase specificity; D7 and D8 effects/kinetics.

### FM-09 — Membrane lipid synthesis, assembly and renewal

**Required T0 capability**
- One aggregate cytoplasmic membrane with composition sufficient for barrier, transport and metabolic functions.
- A coherent capability to make or acquire compatible membrane lipids and incorporate them into the existing membrane.

**Continuity**
- At least one route for lipid replacement/repair/turnover must be available through ordinary post-T0 operations.

**Dependencies**
- FM-01 and transport functions; carbon/acetyl-CoA; phosphate; glycerol-phosphate/headgroup precursors; ATP and reducing equivalents; any selected fatty-acid or lipid uptake routes.

**Open**
- Selected fatty-acid synthesis/acquisition route; downstream acyl transfer and phospholipid synthesis realizer; headgroup composition; insertion/assembly and turnover effects. FASII upstream capability alone does not close the membrane route.

### FM-10 — Nucleotide and typed cofactor supply/regeneration

**Required T0 capability**
- Finite pools and/or complete regeneration routes for the nucleotide and cofactor species required by the enabled M1 routes and expression machinery.
- Strict separation between ATP as the single abstract spendable energy reserve and other typed nucleotide/cofactor/carrier states.

**Continuity**
- Replenish consumed/converted nucleotide and cofactor states without free environmental appearance or double counting.

**Dependencies**
- Carbon, nitrogen, orthophosphate, sulfur where relevant; FM-03/06/08/09/11; route-specific ATP, redox and carrier effects.

**Open**
- Minimum species list, source versus de novo/salvage routes, regeneration, quantities and coupling. UTP/GTP/CTP, NAD(P)(H), PEP, acetyl-CoA, ACP and undecaprenyl carrier are not interchangeable with ATP.

### FM-11 — Information expression and functional-machinery renewal

**Required T0 capability**
- A functional information payload and expression/translation apparatus sufficient to produce the selected essential functional machinery.
- Aggregate transcription, RNA handling, translation, amino-acid charging and protein maturation/localization functions, represented at the functional level.

**Continuity**
- At least one essential machinery class must be renewable after T0 using the ordinary material, energy and information operations.
- The maintenance demonstration must show finite amino-acid, nucleotide, cofactor and energy use and explicit product ownership.

**Dependencies**
- Information payload; FM-07 amino-acid supply; FM-10 NTP/cofactor supply; ATP and other required energy currencies as explicit route effects; functional ribosomal/translation and RNA-processing capabilities.

**Open**
- Minimum aggregate expression capacity, expression energy boundary, aminoacylation/translation cofactor accounting, machinery renewal target and route. No gene-by-gene expression model or individual ribosome-agent simulation is required.

**Boundary:** M1 does not require genome replication or D9. The existing information payload can serve as the T0 template for expression and replacement of machinery. This does not imply unlimited information or RNA availability; every RNA/material state that is explicitly modeled needs an owner and lifecycle.

### FM-12 — Ion, pH and osmotic homeostasis

**Required T0 capability**
- A bounded operating state for essential ions, acid/base conditions and osmotic balance compatible with the selected membrane, transport and metabolic realizers.
- Explicit active ion/solute regulation only where required by the chosen route or selected environmental profile.

**Continuity**
- Keep local and intracellular conditions within the functional envelope of enabled capabilities; account for the associated material and energy effects.

**Dependencies**
- FM-01; water exchange; fermentation/lactate disposition; nutrient transport; Mg-dependent precursor/assembly functions and other route-specific ion requirements.

**Open**
- Exact ion species, concentration ranges, buffering, transporters, active versus passive regulation, ATP/PMF effects and quantitative osmotic/pH laws. Passive water exchange does not substitute for solute or ion homeostasis.

### FM-13 — Maintenance coordination and transactional execution

**Required T0 capability**
- Functional D8 coordination capability able to select and sequence a declared maintenance target's child operations.
- Underlying operation definitions and realizers needed for at least one complete maintenance route.

**Continuity**
- Every child operation is independently evaluated and atomically committed under AUD-089; earlier commits persist if a later child fails; retries are idempotent; no process-level hidden material or ATP effect.
- At least one maintenance route must change real material/structure/machinery state after T0 and demonstrate feasibility from the declared reserve and sources.

**Dependencies**
- The relevant target class (PG, membrane or machinery); FM-05–FM-12 as required by that target; immutable requests/definitions; snapshot evaluation; owner validation; commit/reconciliation.

**Open**
- First complete M1 target-specific graph, ordering, rate/priority conditions, executable runtime integration and acceptance-test results.

## 4. Minimum T0 inventory and machinery manifest contract

The T0 manifest must declare, in the authoritative owner model:

1. One functional cytoplasmic membrane and one aggregate PG sacculus with declared composition/condition.
2. The functional capability bundle FM-01–FM-13, with explicit enabled/disabled status. A capability can be represented as an aggregate class, not a molecular inventory.
3. Finite organism-owned material inventories and precursor pools required for the first feasible action and selected first maintenance route.
4. One ATP reserve with a declared quantity basis and finite amount; no assumed free ATP.
5. Finite typed nucleotide/cofactor/carrier states needed by enabled capabilities; no conflation with ATP or material constituent ledgers.
6. A functional information payload and expression capability, without requiring genome replication.
7. The finite heterogeneous T0 composite stock under the single acquired-material inventory ownership rule. Usable and unusable fractions remain distinct by route compatibility; all residuals and co-constituents remain accounted.
8. A declared first action and a complete feasible resource path to it; initial reserve and all relevant capacity bounds must support it.
9. The local environment's finite source species/quantities and patch-local accessibility for each enabled acquisition route.

T0 initialization creates this starting state once. It does not mint duplicate inventory entries or bypass post-T0 operations.

## 5. Dependency and circularity controls

- **Metabolism ↔ expression:** the founder is seeded with functioning metabolic and expression machinery at T0. The first post-T0 actions must be feasible from the declared reserve and existing machinery. Renewal then uses expression/translation and finite precursors. Do not claim the system bootstraps from zero machinery or zero energy.
- **Expression ↔ amino acids/nucleotides:** aggregate demand is computed from the selected machinery renewal target and expression model. Do not hardcode all 20 amino acids or assume biosynthesis without complete routes.
- **PG ↔ membrane:** lipid carrier and PG assembly use the membrane interface; membrane and PG are distinct structures with coupled maintenance, not duplicate owners of the same material.
- **Carbon ↔ precursor supply:** D2's +2 ATP is a net aggregate boundary. Any carbon branch to PG, amino acids, membrane or nucleotide synthesis must conserve carbon and must not create a second ATP credit.
- **ATP ↔ non-ATP cofactors:** ATP is the only abstract spendable energy reserve. GTP/UTP, NAD(P)(H), PEP and other carriers have their own typed states and conversions.
- **Source ↔ usability:** source identity and constituent presence are not functional capability. D4 uptake, D5 conversion and D6 synthesis require valid route-specific definitions and machinery.
- **T0 ↔ post-T0:** a fully formed founder may be seeded once, but all later repair, synthesis, acquisition and replacement use ordinary operations and AUD-089.

## 6. Functional-class minimum versus selected realization

This contract defines the minimum functional classes, not the final set of molecular realizers. A class becomes executable only when the following are all selected and closed:

- The target function and boundary.
- Compatible realizer or explicitly abstracted route.
- Typed source/input and destination/output states.
- Route-specific constituent balance and coproduct/residual disposition.
- ATP and non-ATP cofactor/carrier effects.
- Capacity, condition and quantity/time basis.
- AUD-089 request, evaluation, validation, commit and retry behavior.
- Acceptance cases that execute and verify conservation, bounds, ownership, atomicity and determinism.

Alternative realizers remain possible as versioned heritable capabilities where biologically supported. They do not silently alter an already-approved operation's semantics or the M1 baseline.

## 7. Minimum continuity gate for M1

M1 may not be declared viable until all of the following are demonstrated:

1. T0 manifest contains the finite materials, ATP reserve, typed cofactors, information, structures and functional machinery needed for the first action.
2. D1 glucose acquisition and D2 homolactic conversion are executable under their approved boundaries, with +2 ATP applied once.
3. Lactate disposition and local operating conditions are bounded by a selected, coherent route.
4. Every nutrient source required by enabled routes has a closed acquisition/processing path with source debit, destination credit, constituent and energy accounting.
5. PG and membrane structures have coherent precursor/assembly/renewal paths; the first selected D8 maintenance target is complete.
6. At least one essential functional-machinery class can be renewed post-T0 through the aggregate expression route.
7. All operations commit atomically across affected owners under AUD-089; failure leaves no partial effects and retry is idempotent.
8. Tests actually execute and pass for material conservation, constituent balance, ATP/cofactor accounting, capacities, owner exclusivity, T0 composite partial processing/residuals, failure atomicity, retry/idempotency and deterministic replay.
9. The first action and selected maintenance route are quantitatively feasible from declared finite inventories and conditions.

This gate is deliberately stricter than a schema check or a fully populated founder manifest.

## 8. Conclusion and next closure work

The M1 minimum is a small set of integrated functional classes: boundary/exchange, glucose acquisition, homolactic metabolism, lactate disposition, defined-source acquisition, constituent processing, amino-acid supply, PG precursor/carrier/sacculus lifecycle, membrane lipid renewal, nucleotide/cofactor supply, expression/machinery renewal, homeostasis and D8 transactional maintenance.

This does not mean every class has a closed molecular route. The next balanced closure work should:
- Bound the aggregate minimum founder machinery and the one or more selected physical realizers per enabled class.
- Derive aggregate amino-acid, nucleotide/cofactor, PG and membrane demands from those selected capabilities.
- Close a PG precursor/assembly/repair route and a membrane renewal route in parallel with D1–D3, nutrient acquisition and expression/maintenance.
- Define one complete D8 vertical slice with an executable AUD-089 trace.
- Only then derive exact T0/environment quantities and acceptance tests.

No exact gene set, protein inventory, transporter, strain, recipe, kinetic constant, runtime implementation, executed test or M1 viability is claimed by this contract.


## 9. Cross-reference to transformation and transaction architecture

The companion [FM / D1–D10 / Transaction Cross-Reference](BALANCED-CLOSURE-CYCLE-06-FM-D1-D10-TRANSACTION-CROSS-REFERENCE.md) maps FM-01–FM-13 to D1–D10 and clarifies the separate seven functional categories (1–7) and ten initial-profile D1–D10 definitions. It distinguishes functional capability from operation category and from AUD-089 transaction integrity. The cross-reference is a dependency map, not proof that any mapped route is executable or closed.


## 10. BCC26 renewal-target comparison cross-reference

[BCC26](BALANCED-CLOSURE-CYCLE-26-M1-RENEWAL-TARGET-AND-PG-DEMAND-BASIS.md) compares aggregate FM candidates for the first post-T0 essential-machinery renewal demonstration. FM-03 is identified only as a leading candidate for further common-basis feasibility comparison; FM-02 and shared FM-11 enabling dependencies remain unresolved comparators. No first renewal target is approved or selected. The common comparison basis requires a versioned aggregate target, declared renewal unit, evidence-backed R3 composition, complete typed input/output and energy effects, dependency order, common finite horizon and AUD-089 trace.

The PG demand basis separately requires a declared target amount/unit, chemotype/architecture, precursor coefficients and bridge-occupancy descriptor with denominator. Repair, partial renewal and full replacement are distinct target purposes. These requirements refine the minimum machinery contract but do not select a molecular realizer, PG basis, coefficient, route or runtime implementation.
