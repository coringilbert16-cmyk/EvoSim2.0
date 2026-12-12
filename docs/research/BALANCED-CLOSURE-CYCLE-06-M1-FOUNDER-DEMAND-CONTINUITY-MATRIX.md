# Balanced Closure Cycle 6 — M1 Founder Demand and Continuity Matrix

**Record:** BCC6-M1-DEMAND-CONTINUITY-01  
**Date:** 2026-12-04  
**Status:** Integrated dependency audit and closure work plan; no new transporter, enzyme set, source recipe, stoichiometric coefficient, kinetic parameter or M1 viability claim is approved.  
**Authority:** AUD-089, AUD-112, AUD-117–130, AUD-126; BCC145; BCC182; BCC4-D1-D10-MATRIX-01; BCC4-SOURCE-LIFECYCLE-01; BCC5-SOURCE-STRATEGY-01; BCC5-AA-DEC-01.

> **PG chemotype supersession — 2026-12-12:** The PG stem/bridge demand statements in this document predate BCC145 and are not valid for the first M1 profile. BCC145 selects mDAP at MurE; BCC182 selects the succinylase mDAP route at the identity/balance level. The older L-Lys³ plus D-Asp bridge/AslA demand is superseded (see AUD-126 and BCC182). D-Asp is not mDAP. No D-Asp bridge, L-Lys stem position, D-Lac terminal residue, mDAP amidation, O-acetylation or specific crosslink architecture is selected by BCC145. The exact remaining stem/terminal chemistry and crosslink configuration must be closed separately.


## 1. Purpose

Translate the approved M1 architecture and source policies into one aggregate founder demand/continuity matrix. The goal is to identify what the fully formed T0 founder must contain, what must be renewed after T0, and which source, energy, structure and transaction dependencies remain open.

This is not a molecule-by-molecule cell model. It uses functional machinery classes, aggregate material demands, typed precursor pools, one aggregate membrane, one aggregate PG sacculus and the existing AUD-089 transaction model. Individual proteins, peptides, lipids or molecular coordinates are not simulated unless a concrete outcome later requires them.

## 2. Governing constraints

1. T0 may contain a fully formed, functional founder with finite declared inventories, machinery and structures. No modeled prehistory is required.
2. T0 seeding is initial-state construction, not a post-T0 acquisition, synthesis or assembly transaction.
3. Every post-T0 change uses ordinary D1–D8/supporting operations and AUD-089. No founder-only exception.
4. Each material, ATP, cofactor/carrier, structure, information, spatial and phase-volume effect has one authoritative owner and participates in the same atomic commit where affected.
5. Unknown is not zero. No uptake, synthesis, assembly, repair or export energy effect is assumed free.
6. Approved source directions are policies, not closed transport or reaction routes: staged hybrid nitrogen; orthophosphate-primary phosphorus; cysteine-primary reduced sulfur; selective hybrid amino-acid supply/biosynthesis.
7. Exact recipes and quantities follow from selected functional demand and complete routes, not arbitrary universal nutrient lists.
8. T0 composite stock remains finite heterogeneous material. Only constituents with valid enabled D5/D6 processing routes are usable; unsupported fractions remain accounted residual/unprocessed material.

## 3. Aggregate founder demand and continuity matrix

| Functional system | Aggregate capability required at T0 | Post-T0 continuity requirement | Material/source demand | Energy/cofactor/structure dependencies | Closure status |
|---|---|---|---|---|---|
| Boundary and water balance | Selective cytoplasmic membrane; external PG sacculus; passive water-exchange capability | Preserve membrane/wall integrity; water and solute state remain feasible; repair or replacement via ordinary operations | Water and ions; membrane lipid precursors; PG precursors | AUD-124 passive water exchange has direct ATP delta 0; quantitative osmotic, volume, turgor and mechanical effects remain open | Interface approved; quantitative physics and renewal open |
| Glucose acquisition (D1) | Selective non-group-translocating passive uptake realizer compatible with unchanged glucose transfer | Maintain/repair the transporter and membrane interface | Patch-local glucose → organism R6, equal quantity | Direct ATP delta exactly 0 for approved passive D1; glucose-specific driving relation, capacity and rate remain open | Transfer equation approved; realizer and kinetics open |
| Homolactic metabolism (D2) | Functional aggregate homolactic pathway and required redox machinery | Maintain/replace essential pathway machinery and cofactors | R6 glucose-equivalent → 2 lactate-equivalents | +2 abstract ATP per glucose-equivalent, applied once across aggregate boundary; redox regeneration abstracted inside boundary | Net equation/yield approved; full route, limits and kinetics open |
| Lactate disposition (D3) | Lactate handling capacity; export capability only if selected | Maintain safe product capacity and local environmental disposition | Organism lactate ↔ same local patch | ATP/PMF/proton coupling remains unknown, not zero; local acidification and capacity consequences need explicit model | Transfer boundary specified; mechanism and energy open |
| Defined nutrient acquisition (D4) | Selective uptake capabilities for each enabled environmental source | Maintain each transporter/interface through ordinary renewal | Approved source directions: glutamine/glutamate candidate direct N inputs with ammonium alternative; orthophosphate primary P; cysteine primary reduced S; finite amino-acid set derived from demand | Every transporter requires route-specific coupling; equal environmental debit/acquired-material credit; no source identity loss | Source policies approved; exact transporters and energetics open |
| Nitrogen and precursor processing (D5) | Required processing capability for selected nitrogen sources and precursor formation | Renew enzymes/cofactors and maintain substrate supply | Nitrogen-bearing acquired compounds; carbon skeletons and other route co-inputs | GS/GOGAT-like alternative requires ATP, reducing equivalents and carbon skeletons; direct glutamine/glutamate route still needs downstream accounting | Candidate route only; species-level chemistry open |
| Amino-acid supply and biosynthesis | Aggregate amino-acid acquisition and only those biosynthetic capabilities actually enabled | Replenish amino-acid pools for machinery renewal and PG precursor synthesis | Finite abiotic amino-acid set sufficient for actual founder machinery and PG chemistry; internal synthesis where complete | Nitrogen/carbon/sulfur allocation; ATP and redox per selected route; no universal auxotrophy list | Policy approved; exact set/amounts and route coverage open |
| PG sugar precursors | Functional aggregate precursor synthesis capability | Replenish UDP-GlcNAc and UDP-MurNAc through ordinary D5/D6 operations | Glucose-derived carbon; nitrogen donor; phosphate/nucleotide and other typed precursors | UTP, PEP, NADPH, acetyl-CoA and route-specific energy/cofactor effects | Qualitative pathway mapped; equations and route realizers open |
| PG stem and bridge precursors | Functional stem assembly for BCC145 mDAP-at-MurE profile; remaining stem/terminal and crosslink chemistry unresolved | Replenish only the precursor vector defined by the later profile closure | UDP-MurNAc-pentapeptide precursor family, L-Ala, γ-D-Glu, mDAP, D-Ala-D-Ala candidate; no L-Lys³/D-Asp bridge demand selected | BCC145 selects mDAP at MurE; BCC182 closes the succinylase route identities/balances but not finite source or execution. Exact terminal residue, stem modifications, crosslink topology, ATP/cofactor and D7 assembly remain open | mDAP identity selected; complete PG precursor/assembly route unresolved |
| PG carrier and sacculus assembly | Aggregate sacculus, reusable undecaprenyl carrier states, lipid I/II loading/translocation and polymerization/crosslinking machinery | Carrier recycling; PG remodeling/repair; preserve exclusive carrier state and sacculus ownership | UDP-sugars, completed stem/bridge precursors, conserved carrier | MraY/MurG-like functions, translocation, PBPs and hydrolase/remodeling capabilities; target-specific energy effects | Aggregate representation approved; complete lifecycle route open |
| Membrane lipid production and renewal | Aggregate membrane and functional lipid synthesis/assembly capability | Produce/assemble/integrate new lipids; repair and turnover without founder-only seed | Acetyl-CoA/carbon, phosphate, glycerol-phosphate/headgroup precursors, required ions | FASII-like synthesis requires route-specific ATP and reducing equivalents; downstream acyl transfer/headgroup route for selected profile is not closed | Candidate architecture only; route and insertion open |
| Nucleotide and cofactor supply | Functional aggregate nucleotide/cofactor pools and regeneration machinery required by enabled routes | Replenish NTPs and redox/transfer cofactors for expression, PG, membrane and metabolism | Carbon, nitrogen, orthophosphate and any defined salvage substrates | ATP is sole spendable abstract energy ledger; UTP/GTP/CTP, NAD(P)(H), PEP, acetyl-CoA and carriers remain distinct typed states | Minimum species and regeneration routes open |
| Expression and machinery renewal | Information payload, physical carrier, translation/expression capability and essential expressed machinery | Replace essential lost/damaged machinery using ordinary D4–D8 operations | Aggregate amino-acid demand, NTPs, cofactors, ions and water | Translation/charging and expression energy must be represented at the chosen coarse-grained boundary; no individual protein agents required | T0 seeding permitted; post-T0 renewal graph open |
| D8 maintenance coordination | Functional maintenance/repair coordination capability | At least one complete target-specific maintenance graph executes; preferably cover PG, membrane and machinery together | All precursor and material demands of selected target operations | D8 owns no direct material/ATP effects; each child operation has its own AUD-089 commit and failure/retry behavior | Coordinator specified; no target-specific M1 graph closed |

## 4. Amino-acid demand: stereochemistry matters

The approved PG chemotype fixes a limited, explicit structural demand, but does not by itself finalize the whole founder amino-acid recipe.

- First-profile stem demand follows BCC145 mDAP at MurE; L-Lys³ is not selected. L-Ala and γ-D-Glu remain candidate stem precursors, while exact terminal chemistry remains open.
- No first-profile D-Asp bridge or AslA ligation is selected. Retain the D-Asp/AslA route only as an alternative-profile branch.
- The route must not assume that D-Ala or D-Glu are automatically available because the corresponding L-amino acid is supplied. Each selected stereochemical conversion or direct source requires an explicit supported realizer. D-Asp is not mDAP and is not a first-profile bridge demand.
- D-Ala-D-Ala formation is a distinct precursor operation; its substrate and energetic accounting must be explicit.
- Protein/machinery demand adds an aggregate composition requirement derived from the actual selected founder functional machinery. No exact amino-acid vector can be specified before that machinery set is bounded.
- Therefore the external source set must cover only the actual founder demand not met by complete enabled internal routes. This is a finite defined set, not a universal 20-amino-acid recipe.

## 5. Cross-system closure sequence

Advance all connected gaps together, without prematurely completing one isolated pathway:

1. **Founder demand contract:** bound the minimum functional machinery classes and their aggregate substrate/cofactor requirements. Do not select individual proteins or a strain genome as a shortcut.
2. **PG precursor graph:** close sugar, mDAP succinylase source/synthesis, remaining stem/terminal chemistry, carrier, translocation, polymerization/crosslinking and remodeling effects at a consistent coarse-grained level. D-Asp/AslA is alternative-profile only.
3. **Membrane renewal graph:** select one coherent profile-compatible fatty-acid/phospholipid assembly and insertion route, or document why an alternative is required.
4. **Carbon/energy integration:** preserve D1 transfer and D2 +2 net ATP boundary; close D3 lactate disposition; ensure precursor carbon branches, ATP and redox carriers do not double-count or appear freely.
5. **N/P/S/amino-acid acquisition:** close source-specific D4 transport and D5 processing with source depletion, destination credit, constituent balance, transport energy and local availability.
6. **Machinery renewal:** connect aggregate expression to finite amino-acid, nucleotide, cofactor, energy and information dependencies; show at least one essential machinery class can be renewed.
7. **AUD-089 executable trace:** for each candidate vertical-slice operation, identify immutable request, pinned definition, snapshot evaluation, complete effect vector, owner validation, atomic commit, history and idempotent retry.
8. **Validation:** turn each closed route into acceptance cases for conservation, capacity, owner exclusivity, energetic feasibility, failure atomicity, retry idempotency and determinism. Tests must actually execute before M1 viability is claimed.

## 6. Explicitly unresolved — do not silently fill

- Minimum selected functional machinery set and aggregate amino-acid demand vector.
- Exact amino-acid source identities, quantities, provenance, transporters and coupling.
- Complete selected L/D stereochemical routes for PG precursors and D-Ala-D-Ala formation, plus mDAP source/synthesis and downstream assembly. D-Asp bridge ligation is not selected for the first profile.
- Full PG sugar precursor stoichiometry, carrier transitions, translocation, polymerization, crosslinking and hydrolase remodeling.
- Coherent membrane fatty-acid, phospholipid headgroup, assembly, insertion and turnover route.
- Exact nucleotide/cofactor species, regeneration routes and typed quantity bases.
- D1 glucose realizer/gradient/kinetics; D2 full machinery/limits/kinetics; D3 transport mechanism/energy/pH behavior.
- Founder ATP reserve, operational energy ledger, quantitative first-action and maintenance feasibility.
- Complete D8 maintenance graph and executable AUD-089 runtime.
- Runtime implementation, acceptance-test execution and M1 viability.

## 7. Cycle 6 conclusion

The approved source policies now constrain the nutrient strategy coherently, and the M1 architecture/chemotype are sufficiently defined to express aggregate demand without molecular-scale simulation. The largest remaining scientific dependency is not a universal amino-acid recipe: it is a bounded minimum founder functional-machinery set connected to PG and membrane renewal, carbon/energy, nutrient acquisition and one real D8 maintenance graph.

This matrix is a dependency and work-sequencing artifact. It does not close the listed routes, select a new biological mechanism or claim that the founder can yet maintain itself.

## 8. Minimum functional-machinery contract

The minimum M1 functional-class definition is now recorded in [BCC6-M1-MACHINERY-CONTRACT-01](BALANCED-CLOSURE-CYCLE-06-M1-MINIMUM-FUNCTIONAL-MACHINERY-CONTRACT.md). It defines FM-01–FM-13: selective boundary/passive exchange; glucose acquisition; homolactic carbon/ATP metabolism; lactate disposition; defined-source acquisition; constituent processing; amino-acid supply; PG precursor/carrier/sacculus lifecycle; membrane lipid synthesis/renewal; nucleotide/cofactor supply; information expression/machinery renewal; ion/pH/osmotic homeostasis; and D8 transactional maintenance coordination.

This is a functional-class contract, not a molecular inventory or closed pathway set. M1 does not require genome replication, D9, D10 growth, motility or excluded metabolic modes. T0 may be fully seeded, but post-T0 renewal uses ordinary operations and AUD-089. Exact realizers, source recipe, aggregate demand vector, energetic coefficients, executable D8 graph, runtime and tests remain open. No M1 viability is claimed.


## 9. BCC25 aggregate amino-acid demand envelope cross-reference

The companion [BCC25-M1-AA-DEMAND-ENVELOPE-01](BALANCED-CLOSURE-CYCLE-25-M1-AGGREGATE-AMINO-ACID-DEMAND-ENVELOPE.md) now formalizes the symbolic split between (a) R3 proteinogenic L-amino-acid demand derived from selected aggregate machinery composition and renewal extent, and (b) separately typed PG L/D precursor demand. It defines one shared finite pool for compatible L forms, distinct D-form/dipeptide states, a source-deficit identity, and rules for counting only T0 composite fractions that a complete enabled route can actually release or convert.

This closes the accounting method only. It does not define the selected machinery renewal target, numerical composition vector, PG target basis/bridge occupancy, source set, route, quantity or energy coefficient. The exact demand vector remains unresolved and must not be replaced by an arbitrary universal amino-acid recipe.

## 2026-12-12 PG chemotype reconciliation

The PG-specific demand statements above are now corrected to the BCC145 first-profile mDAP choice. The previous L-Lys³/D-Asp bridge/AslA path is historical and superseded by BCC145/AUD-126, as confirmed by BCC182. Do not use the old row or narrative fragments as a live T0 amino-acid demand. mDAP source quantity, full stem/terminal chemistry, modifications, crosslink architecture, PG amount and D7/D8 execution remain unresolved.
