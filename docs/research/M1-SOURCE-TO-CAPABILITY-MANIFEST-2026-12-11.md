# M1 source-to-capability manifest — 2026-12-11

Status: audit artifact; not a claim of production closure.

This manifest separates (1) production definitions, (2) executable transaction machinery, (3) test-only fixtures, and (4) missing evidence or founder inputs. A material identity is not a stock; a transformation is not a calibrated flux; a capability definition is not an expressed founder instance.

## Existing implementation map

| Class | Existing production source / owner | Existing test or generic machinery | Production gap before founder use |
|---|---|---|---|
| FM01 Boundary/passive exchange | Membrane/structure declarations and passive-exchange contracts in the core | D1 transfer boundary | Select exact passive realizer, substrate/domain evidence, production capability and T0 instance. |
| FM02 Glucose acquisition | Glucose material identity and glucokinase chemistry in `pg_chemistry.rs` / `m1_catalog.rs` | D1 atomic acquisition transaction | Exact transporter realizer, finite glucose source stock, response law, capability binding and founder instance. |
| FM03 Homolactic carbon/ATP | Existing D2 conversion and ATP-accounting primitives | D1→D2 integration regression; synthetic +2 ATP/glucose-equivalent fixture | Production homolactic reaction route, exact co-input/coproduct boundary, energetics, kinetic/operating evidence and machinery instance. Do not substitute oxPPP: it is an NADPH branch. |
| FM04 Lactate disposition | Product inventory and generic transaction primitives | D3 product-to-environment transaction/conservation coverage | Select retention or export; establish transporter, product/pH tolerance, destination and energetic coupling. |
| FM05 Defined-source acquisition | Source strategy and material identities | D4 glutamine and glutamate acquisition fixture paths | Exact species/material IDs, finite environmental stock, transport response law, uptake extent/ATP evidence and production instance. |
| FM06 Constituent processing | `pg_pathway.rs`: 11 catalytic capability definitions and 12 PG precursor transformations; chemistry identities in `pg_chemistry.rs` | Existing pathway and transformation tests | Calibrated evaluator, active abundance, cofactor activation and assay-condition reconciliation; extend beyond precursor spine to complete PG precursor route. |
| FM07 Amino-acid supply | Demand/ownership abstractions; glutamine/glutamate source strategy | D4/D5 processing regression | Demand-derived required amino-acid set, source mix, stereochemistry, internal biosynthesis closure and production capability instances. |
| FM08 PG lifecycle | PG structure/material owner, repeat-unit and carrier state; precursor chemistry; regional damage accounting | Mechanical damage transaction and repair-demand discovery | MurA/B/C/D/E/F completion, UDP-MurNAc-pentapeptide, lipid I/II loading/translocation/recycling, polymerization, crosslinking, remodeling and repair. |
| FM09 Membrane lipid renewal | Coarse PE/PG/cardiolipin composition and membrane owner | Structure/owner accounting primitives | Precursor supply and synthesis, fatty-acid/headgroup route, insertion, turnover and renewal/repair. |
| FM10 Nucleotide/cofactor supply | ATP owner/reserve; NADPH, Mg, PLP, Zn and other cofactor identities; oxPPP transformation helper | Existing transaction/resource accounting | Finite typed pools, nucleotide synthesis/salvage, cofactor regeneration, and fully bound route-specific consumption/production. oxPPP still needs production catalytic capability bindings and finite stocks. |
| FM11 Information expression/machinery renewal | Genome/information aggregate, profile binding and expression-state types | Founder/profile validation and capability-state checks | Executable transcription, RNA processing, translation, aminoacylation, maturation and machinery renewal; exact expression-to-realizer mapping. |
| FM13 Maintenance coordination | Mechanical load/resistance damage, committed PG damage adapter, repair-demand discovery | Generic process/transaction machinery and synthetic end-to-end damage test | Production D8 coordinator/ProcessDefinition, target selection, child-operation graph, resource feasibility and committed repair. |

## Fixture boundaries that must be preserved

- D1→D2, D4 glutamine acquisition, and D4 glutamate acquisition→D5 processing are valuable integration regressions over shared transaction machinery.
- Their synthetic quantities, ATP coefficients, response-law references and capability instances are not production M1 parameters.
- Generic D3 export support does not select a biological lactate-export strategy.
- The FM06 precursor pathway is production definition code, but its existence does not prove active enzyme abundance, calibrated kinetics, complete peptidoglycan synthesis or flux.
- The oxPPP helper is a separate NADPH-producing branch, not a homolactic ATP route.
- The mechanical damage/repair-demand vertical slice is real transaction proof but remains synthetic and does not yet close a production repair cycle.

## Immediate evidence/implementation queue

1. Run Rust and GUI CI after the MReB factory change; then add a real strict-validator regression when a complete founder fixture can be assembled without fake biological values.
2. Use the existing D1→D2 and D4/D5 integration tests as the baseline while promoting only evidence-backed definitions and finite stock bindings.
3. Resolve FM06 kinetic prerequisites: GlmM activation, DapB cofactor alternatives, active enzyme abundance, and assay-condition mismatch at the selected M1 condition.
4. Select and close the finite glutamine/glutamate and orthophosphate source routes. Keep cysteine blocked absent supporting evidence.
5. Extend existing PG ownership and transformation staging through the missing Mur/lipid-carrier/assembly steps; do not create a second inventory or transaction system.
6. Close membrane renewal, expression renewal and D8 coordination using existing owner/process/transaction abstractions.
7. Assemble the exact T0 founder, publish it in the finite world, and render the authoritative engine snapshot.

## Acceptance statement

This manifest is a source map, not an M1 pass. M1 remains **NOT DEMONSTRATED** until a complete founder is initialized, accepted by strict validation, published into the finite environment, and visibly rendered from authoritative runtime state.


## 2026-12-12 implementation and scope reconciliation

The strict T0 constructor now exists in `m1_founder_initializer.rs`; the current gap is a production-complete input bundle and publication flow. The Rust/WASM bridge and Chromium browser smoke test now render the real 721-patch environment, but the browser still has zero founders and does not demonstrate biological operation.

D1's approved mechanism remains selective passive/facilitated whole-glucose transfer with zero direct ATP effect (BCC57). Do not substitute E. coli PTS. The approved M1 profile is synthetic monoderm lactic-acid-bacterium-like; no exact species is adopted.

Important profile/material caveat: the code currently assigns 8,000 E. coli-reference MreB molecules to the cortical structure, but BCC206 leaves the scaffold-incorporated fraction unresolved. This is a conflict requiring correction before founder construction. The 75/20/5 PE/PG/cardiolipin baseline also needs an explicit applicability check against the approved M1 profile; see the 2026-12-12 cross-artifact audit.
