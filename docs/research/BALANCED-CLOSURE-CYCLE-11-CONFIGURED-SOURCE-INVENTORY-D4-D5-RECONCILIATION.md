# Balanced Closure Cycle 11 — Configured Source Inventory and D4/D5 Reconciliation

**Date:** 2026-12-04  
**Status:** Inventory-to-transaction audit recorded. No new source species, route, quantity, coefficient, or model detail approved. No route is marked closed; M1 viability remains unproven.

## Purpose and governing constraints

Reconcile the actual configured initial environment and approved T0 composite seed against the already approved source directions and D4/D5 contracts. Preserve the coarse-grained model and existing transaction identities. Do not infer presence, accessibility, usability, conversion, or sufficiency from a source's name alone.

## 1. What is actually specified in the initial environment

| Inventory domain | Current specified content | Reconciliation |
|---|---|---|
| Dissolved inorganic aqueous recipe (7.11B.2B) | Ca, Mg, Na, K, bicarbonate/carbonate, sulfate, chloride, ammonium-N, nitrate-N, orthophosphate-P, dissolved oxygen | Orthophosphate is aligned with the approved primary P source direction. Ammonium/nitrate and sulfate are present as analytical constituents, but no approved assimilatory D4/D5 route follows from their presence. |
| Simple dissolved organic material (7.11B.2C / 3E) | Glucose as the identified finite fermentable substrate; amount remains open | Glucose is acquired through D1 and supports D2 fermentation. Its carbon cannot also be credited to biomass precursors without an explicit conserved partition and valid conversion route. |
| Defined amino-acid source set | Not instantiated in the dissolved recipe or current organic inventory specification | Approved R2 source direction remains absent from the configured source inventory. Exact membership and amounts remain open. |
| Glutamine/glutamate candidate N inputs | Not instantiated in the dissolved recipe or current organic inventory specification | Approved staged-hybrid N source direction remains absent. Ammonium/nitrate are not substitutes without an independently approved complete route. |
| Cysteine reduced-sulfur source | Not instantiated in the dissolved recipe or current organic inventory specification | Approved primary reduced-S source direction remains absent. Sulfate is not equivalent and sulfate assimilation is not established. |
| Complex dissolved organic matter / particulate organic material | Optional aggregate classes; initially unavailable to the starting organism unless compatible capabilities and transformations exist; quantities/compositions open | These do not close the missing approved source directions and must not be treated as hidden usable biomass or detritus. |
| Mineral solids | Quartz, kaolinite and calcite classes; mineral presence does not imply dissolution or biological availability | No nutrient credit or D4/D5 route may be inferred from mineral presence. |

The dissolved recipe is provisional pending its chemistry/speciation validation. Actual patch quantities also remain dependent on aqueous volumes and finite patch-set configuration. This audit does not alter those gates.

## 2. T0 composite seed — separate from environmental inventory

The approved BCC5 source-strategy decision establishes a finite heterogeneous abiotic composite stock initialized once inside the founder into the authoritative acquired-material inventory. It contains processable and currently non-usable fractions; provenance, composition, fractions and amounts remain open.

Important ownership distinction:
- T0 initialization is initial-state construction, **not a D4 environmental uptake event**.
- The seed is not environmental biomass, pre-existing biological detritus, or a continuously replenished pool.
- Its complete represented constituents and non-usable fractions remain accounted in the one acquired-material inventory.
- Post-T0 external environmental acquisition uses ordinary D4. The seeded stock can enter D5 only through an existing compatible processing rule; no usable pool is credited merely because a constituent is present.
- No T0 seed composition, amount, usable fraction, residual fate, or sufficiency is established by this pass.

This clarifies the earlier integration shorthand “ordinary D4/D5 handling”: the T0 seed is already initialized as acquired inventory, so D4 is not replayed on it.

## 3. Existing transaction compatibility

### D4 — essential-constituent selective uptake
The existing contract accepts a locally accessible environmental constituent-bearing source only when an organism-configured acquisition/transport capability is compatible with that source form and the selected constituent. It transfers the complete represented source and co-constituents into one acquired-material inventory. It does not separate elements, reduce nitrate/sulfate, hydrolyze nutrients, create R-pools, or synthesize precursors.

**Finding:** D4 is specified generically, but no source-specific acceptance/transport mapping is established for the approved amino-acid set, glutamine/glutamate, orthophosphate, or cysteine. Do not mark any of these environmental routes D4-closed. Glucose's established D1 uptake is a separate path.

### D5 — essential-constituent processing/conversion
The existing contract accepts acquired, accessible source material with declared composition and a compatible inherited processing capability. N, P and S are separate configurable processing families. Outputs, product identities, R-pool mappings, coproducts/residuals, recovery, ATP effects, capacities and route chemistry remain source-specific and unresolved. D5 is conditional; it is not required when an existing downstream consumer explicitly accepts the acquired source as input.

**Finding:** The D5 interface and N/P/S family structure exist, but no approved source-specific route currently converts the candidate N, P or S sources into declared usable precursor pools. No D4→R-pool shortcut is authorized. No D5 output is established as satisfying D6 input requirements.

## 4. Cross-system consequences

- R2 amino-acid supply remains incomplete at source-inventory, D4/D5 and D6 co-input levels.
- N supply remains incomplete; ammonium/nitrate presence does not establish assimilation, and approved glutamine/glutamate candidates are not configured.
- P has an aligned orthophosphate source class, but accessibility, uptake, processing/compatibility, usable output, quantity and sufficiency remain open.
- Reduced S remains incomplete; cysteine is absent and sulfate assimilation is not established.
- Glucose is available as a finite fermentable source direction, but biosynthetic carbon allocation and conversion to target precursor classes remain open.
- The T0 composite provides an approved founder-seed concept, not a specified composition, calibrated reserve, or post-T0 replenishment mechanism.
- These gaps compete through one finite material/constituent ledger and ATP budget. No independent sufficiency assumptions are permitted.

## 5. What this pass closes — and does not close

**Closed at reconciliation/specification level**
1. Actual specified source classes have been compared with approved source directions.
2. Missing candidate source classes are identified without assigning quantities.
3. T0 composite seed ownership is distinguished from environmental D4 uptake.
4. D4 whole-source transfer and D5 conditional processing are applied consistently.
5. Existing generic D4/D5 contracts are reused; no new route or resource type is needed to record the gaps.

**Still open**
1. Exact finite R2 amino-acid membership and source composition.
2. Whether and how to instantiate the approved glutamine/glutamate and cysteine candidate source materials in the environment and/or T0 composite.
3. Orthophosphate and candidate-source local accessibility and D4 compatibility.
4. Source-specific D5 routes and declared compatible outputs, only where processing is required.
5. D6 target co-inputs, constituent balances, coproducts and ATP/redox effects; D7 incorporation; shared finite ledger and quantities.
6. T0 composite manifest: abiotic provenance, represented composition, processable/non-usable fractions, quantities and residual disposition.
7. Executable source acquisition/processing, conservation tests and post-T0 maintenance demonstration.

No new source species, source quantity, pathway, coefficient, or direct D4→R-pool mapping is approved. Do not resolve these by assumption. The next balanced pass should continue cross-system closure using the existing gaps: source placement/manifest, compatible acquisition, conditional processing, D6/D7/energy handoffs, shared accounting and executable evidence.

## Evidence status

| Evidence level | Status |
|---|---|
| Approved source directions | Established |
| Actual configured environment match | Partially reconciled; identified mismatches |
| T0 composite concept | Approved; manifest unspecified |
| Source-specific D4 mappings | Open |
| Source-specific D5 mappings | Open |
| D5→D6 compatible usable outputs | Open |
| Quantitative material/ATP closure | Open |
| Implementation and tests | Not established |
| M1 viability | Not demonstrated |

**Non-claim:** This pass does not establish nutrient sufficiency, route feasibility, successful post-T0 maintenance, executable implementation, passed tests, or a viable organism.
