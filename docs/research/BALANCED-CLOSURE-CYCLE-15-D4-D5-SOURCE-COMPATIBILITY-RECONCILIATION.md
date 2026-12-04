# Balanced Closure Cycle 15 — D4/D5 Source Compatibility Reconciliation

**Date:** 2026-12-04  
**Status:** Existing abstract contracts reconciled against BCC14 source candidates. Generic D4 and D5 contracts are specified; source-specific compatibility, route chemistry and usable-pool mappings remain open. No new biological route, source species, quantity or coefficient is approved.

## Governing contracts reused

- **D4 — `mvs.essential_constituent.selective_uptake` v1:** Category 1 acquisition/transfer only. Source compatibility, expressed transport capability, boundary passage, local availability, receiving capacity and route-specific coupling are required. AUD-095/AUD-096 govern the authoritative acquired-material inventory: transfer the complete represented source with all co-constituents; N/P/S remain constituent metadata, not independently spendable pools. D4 does not chemically separate, reduce, fix, hydrolyze, synthesize precursors or create R-pools.
- **D5 — `mvs.essential_constituent.processing_conversion` v1:** Category 2 processing after acquisition. Three distinct configurable N, P and S families exist. A configured route must declare accepted acquired-source identity/composition, processing capability, co-inputs/conditions, complete constituent-balanced outputs, usable-pool mapping, coproducts, retained/unprocessed material, residuals and ATP/energy effects. A D5 family name is not itself a source-specific route.
- **D6 — `mvs.functional_material.biosynthesis` v1:** target-specific Category 4 synthesis consumes compatible declared precursor pools plus all required co-inputs. It does not imply that any acquired source can be treated as R2/R4/R9/R6. It does not assemble structures.
- **D7 — `mvs.functional_structure.assembly_construction` v1:** Category 5 assembly incorporates compatible synthesized materials into owned structures. It cannot create matter or bypass D6.

## Source-by-source compatibility matrix

| BCC14 source | D4 status | D5 status | D6/D7 handoff | BCC15 finding |
|---|---|---|---|---|
| Glucose / fermentable substrate | **Separate established D1 path**, not D4. D1 transfers glucose to R6 without conversion and with ATP delta 0 under the approved v1 rule. | D5 is not the glucose-processing route. D2 is the established homolactic fermentation path. | D6 R6→R7/R8 is conditional and target-specific; R7 optional, R8 structural carbohydrate. R6 carbon allocation between fermentation and biosynthesis remains shared-ledger work. | Do not route glucose through D4/D5. Preserve D1/D2 and explicitly partition any configured biosynthetic carbon use. |
| Orthophosphate-P | Generic D4 P acquisition contract applies in principle, but phosphate-specific expressed compatibility, transport, boundary passage and source acceptance are not closed. | P family exists, but no orthophosphate-specific processing rule, product identity or usable-pool mapping is specified. Direct D4→usable-P credit is not established. | D6 target recipes may require P as a co-constituent for information/membrane material; D7 receives only valid D6 products. | **Generic family compatibility only.** Source-specific D4 acceptance and P processing/output route remain open. Do not treat provisional dissolved Pi as usable P automatically. |
| Glutamine / glutamate candidate N | Generic D4 N acquisition contract applies in principle; source-specific transport capability and full-source transfer mapping are open. | N family exists, but no glutamine/glutamate-specific route, nitrogen-product identity, carbon/co-constituent disposition or R-pool mapping is specified. | D6 R2→R3 requires compatible R2 plus other declared co-inputs; no glutamine/glutamate-to-R2 shortcut exists. | **Candidate source, unclosed route.** Need source-specific D4 acceptance and N processing or another explicitly supported direct consumer mapping. Retain all carbon and other co-constituents in accounting. |
| Selected amino-acid source set | Generic D4 acquisition could transfer compatible whole amino-acid source compounds into acquired-material inventory; no selected-member catalogue or member-specific acceptance/transport mapping exists. | D5 N family is not a general amino-acid uptake/conversion route. It cannot be assumed to preserve intact amino acids as R2, nor does N-only processing establish the carbon skeleton or stereochemical form. | D6 R2→R3 requires R2-compatible precursor pools. No source-specific acquired-amino-acid→R2 mapping is established. PG additionally requires its approved stereochemical precursor classes and explicit realizers for conversions/bridge formation. | **Direct R2 supply is a genuine interface gap.** Resolve minimum source membership first, then declare whether a source is accepted directly by a compatible D6 input or requires a separately justified processing rule. Do not force all amino acids through D5-N. |
| Cysteine primary reduced-S source | Generic D4 S acquisition contract applies in principle; no cysteine-specific transport/source-acceptance mapping exists. Environmental persistence remains unresolved. | S family exists, but no cysteine-specific processing/output rule or sulfur-bearing usable-pool mapping is specified. Cysteine cannot be silently equated with oxidized cystine. | D6 R2/R3 or other target recipes may require sulfur only where selected compositions require it; compatible S contribution must be declared in those target rules. | **Both environmental persistence and route closure remain open.** No static dissolved pool until persistence is established; no hidden cystine reduction or automatic D5 mapping. |
| T0 composite founder seed | Not D4: initialized directly into the founder's acquired-material inventory by the approved T0 initialization rule. | May be processed by an existing D5 family only for source fractions and routes explicitly declared compatible; current composition is unspecified. | Any D6 consumer must receive explicitly mapped usable precursor output; D7 only incorporates synthesized compatible material. | **Seed placement approved; downstream route compatibility unassessable until composition is defined.** No bypass or free usable fraction. |

## Interface conclusions

1. The existing generic D4 and D5 contracts are adequate as abstract interfaces. The current gap is not a need for new transaction categories or a molecule-by-molecule model; it is missing source-specific rule instances and receiving-pool mappings.
2. N/P/S family membership does not confer source compatibility. Orthophosphate, glutamine/glutamate and cysteine each still need a configured D4 acceptance rule and, where required, a source-specific D5 rule.
3. D5 must not be applied indiscriminately. In particular, intact amino-acid supply to R2 is not equivalent to generic nitrogen assimilation. The amino-acid source path needs an explicit compatible D6 input mapping or a justified processing route that preserves the required carbon skeleton and stereochemical identity.
4. D4 transfers whole represented source compounds and co-constituents. No constituent may be split into a spendable N/P/S pool while the rest of the source silently disappears or remains double-counted.
5. D5 is conditional: if a consuming D6 instance explicitly accepts an acquired source, a D5 bypass may be specified for that source. No such source-specific direct-consumer mapping is currently established for BCC14 candidates.
6. D6 output and D7 incorporation remain separate atomic operations with separate material ownership. D6 products do not become structure-owned until a valid D7 commit.
7. The same finite acquired material cannot be allocated to multiple D5 families or D6 targets. Shared source, constituent and ATP ledgers must arbitrate competition and preserve all residuals/coproducts.

## Balanced closure effects

- **Environment/world:** BCC14 candidate placements remain candidate; no new pool is instantiated by this pass.
- **Material/constituent economy:** whole-source acquired inventory and co-constituent accounting reaffirmed; no N/P/S side inventories.
- **Energy:** no source-specific uptake, processing or synthesis ATP values inferred; transport coupling and D5/D6 costs remain explicit unknowns.
- **Structures/interfaces:** D6 material outputs remain free pools until D7 incorporates them; PG, membrane and machinery compete for shared finite inputs.
- **Information/genetics:** R9/R10 remains an independent material route; no information precursor source closure is inferred from these sources.
- **Transformations/processes:** D4/D5 generic interfaces reconciled; source-specific routes and D6 co-input recipes remain open.
- **Evolution/lifecycle:** source acceptance and route repertoires remain evolvable; T0 seed is initialization only; post-T0 replenishment uses ordinary transactions.
- **Spatial representation:** acquisition is local to accessible environmental pools and organism footprint; no global pooling.
- **Executable architecture/validation:** source-specific positive/negative acceptance tests can now be specified against the gaps; no runtime implementation or executed test is claimed.

## Next closure work

The next pass should close the minimum amino-acid-to-R2 input interface alongside phosphate, candidate organic-N and reduced-S source mappings, while advancing shared constituent/ATP accounting and executable transaction coverage. Do not add source chemistry or detailed pathway steps unless the compatibility/constituent balance cannot be validated at the approved aggregate resolution.

## Closure result

**Reconciled:** existing D4 whole-source acquisition; conditional D5 N/P/S families; D6 target-specific synthesis; D7 separate structure incorporation; source-by-source compatibility status.

**Not closed:** source-specific D4 acceptance; D5 N/P/S source routes and products; selected amino-acid membership and R2 handoff; cysteine persistence and S route; P/N co-constituent vectors; finite quantities; ATP/redox/coproducts; shared competition ledger; implementation and tests.

**Non-claim:** No new source pool, route, chemistry, coefficient or quantity is approved. No source sufficiency, complete maintenance loop, implementation, test pass or M1 viability is demonstrated.
