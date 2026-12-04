# Balanced Closure Cycle 20 — PG Stereochemical Precursors and Bridge-Ligation Boundary

**Date:** 2026-12-04  
**Status:** Functional precursor obligations and source/conversion boundaries specified. No molecular inventory, final source recipe, route coefficients, quantities, or M1 sufficiency established.

## Purpose

Close the next coarse-grained gap between the approved R3 amino-acid source framework and the distinct precursor requirements of the PG-like support layer. Use the *Lactococcus lactis*-like PG reference chemotype only as a structural comparator. Preserve alternative chemotypes and routes; do not reproduce an organism's enzyme inventory.

## 1. Evidence and reference limits

The *L. lactis* reference PG stem includes L-Ala, γ-D-Glu, L-Lys and terminal D-Ala-D-Ala, with a D-Asp crossbridge. Literature describes separate functional activities for producing D-Ala, D-Glu and D-Asp from their L-form counterparts, forming D-Ala-D-Ala, and ligating D-Asp into the crossbridge. The D-Asp ligase AslA is specifically associated with D-Asp incorporation; D-Asp amidation is a subsequent, variable modification and is not required to define the base crossbridge descriptor.

This establishes functional chemistry at the level needed for the model. It does not require named enzymes, genes, protein sequences, individual peptide intermediates, or spatial molecular detail in the runtime. The reference chemistry is not a mandate that every alternative PG chemotype use the same precursor set.

Research basis:
- Barreteau et al. (2008), *Cytoplasmic steps of peptidoglycan biosynthesis*, FEMS Microbiology Reviews. https://doi.org/10.1111/j.1574-6976.2008.00104.x
- *L. lactis* IL1403 genome sequence and cell-wall metabolism discussion, including alanine, glutamate and aspartate racemase capabilities. https://pmc.ncbi.nlm.nih.gov/articles/PMC311110/
- Identification of the essential D-Asp ligase responsible for D-Asp incorporation in the *L. lactis* PG crossbridge. https://pubmed.ncbi.nlm.nih.gov/17083466/
- *L. lactis* D-Asp amidation is a distinct modification after AslA incorporation. https://pmc.ncbi.nlm.nih.gov/articles/PMC4900277/

## 2. Minimum PG precursor obligations

Retain the already approved reference demand as separately typed PG material requirements:

| Functional requirement | Compatible product required by reference | Minimum modeled obligation |
|---|---|---|
| Stem alanine | L-Ala | Supply compatible L-Ala material |
| Stem glutamate | γ-D-Glu | Supply or produce the required D stereochemical form; L-Glu alone is insufficient |
| Stem lysine | L-Lys | Supply compatible L-Lys material |
| Terminal stem dipeptide | D-Ala-D-Ala | Supply the compatible dipeptide or produce it through an explicit ligation capability from compatible D-Ala |
| Crossbridge precursor | D-Asp | Supply or produce compatible D-Asp, then perform the distinct bridge-ligation operation |

These are five typed material obligations, not five independent protein inventories or five new transaction categories. L-Ala and L-Lys may share source identities with the R3 reference envelope, but physical material and constituent amounts are allocated once across consumers. D-form PG requirements remain distinct from the L-proteinogenic R3 composition.

## 3. Source versus conversion boundary

For each required PG precursor, preserve two possible strategies:

- **Direct compatible source:** a finite abiotic source with the required identity and stereochemistry is acquired whole through the existing acquisition contract and accepted only by an explicitly compatible consuming operation.
- **Internal conversion or synthesis:** a configured functioning realizer converts compatible source material into the required PG precursor, with all co-inputs, cofactors, constituent changes, energy/redox effects, coproducts, residuals, capacity and failure behavior declared.

Neither strategy is selected merely because it exists in a natural organism. No D-form source is presumed present. No L-to-D conversion is presumed enabled. No generic N/P/S processing family is treated as amino-acid racemization or dipeptide synthesis.

The current minimum closure rule is therefore:
- γ-D-Glu requires a compatible direct source or an explicitly enabled L-to-D functional conversion.
- D-Ala requires a compatible direct source or an explicitly enabled L-to-D functional conversion.
- D-Ala-D-Ala additionally requires a compatible preformed source or an explicit D-Ala ligation capability. Supplying D-Ala alone does not satisfy the dipeptide demand.
- D-Asp requires a compatible direct source or an explicitly enabled L-to-D functional conversion.
- D-Asp crossbridge incorporation additionally requires the distinct AslA-like ligation capability and its energy/material accounting. D-Asp availability alone does not satisfy the bridge requirement.

No D-form conversion is implied by D4 acquisition, D5 N/P/S processing, or D6 R3 protein synthesis. Use existing transformation/PG operation interfaces; do not create a new global amino-acid processing subsystem.

## 4. Bridge ligation and optional modification boundary

The base reference requirement is D-Asp incorporation into the PG precursor crossbridge by the AslA-like ligation function. Represent this as a distinct PG precursor/assembly effect with:
- compatible D-Asp input;
- compatible PG acceptor/target state;
- explicit ATP/energy debit and any other required co-input;
- accounted product and coproduct/residual disposition;
- condition/capacity and failure behavior;
- atomic ownership transition with no duplicated free or structure-owned material.

D-Asp amidation is a separate downstream modification in the *L. lactis* reference and is variable. It is not added as a baseline M1 requirement in this cycle. If a later selected chemotype or modeled outcome requires it, it must be introduced as a separate balanced capability, not silently folded into AslA or generic PG assembly.

## 5. Shared material and energy accounting

The PG pathway must draw from the same finite source and ATP ledgers as R3 machinery, membrane renewal, R9/R10 information maintenance and energy metabolism.

- L-Ala/L-Lys shared source material is debited once and allocated to compatible R3 and PG consumers.
- D-Ala, D-Glu and D-Asp conversions must account for both stereochemical identity and conserved constituent composition; a label change cannot create or destroy material.
- D-Ala-D-Ala formation consumes compatible D-Ala inputs once and accounts the ligated product and energy.
- D-Asp bridge ligation consumes D-Asp and the compatible PG acceptor once and accounts ATP/energy and all products.
- PG precursor formation is distinct from D7-like incorporation into the owned support structure; free precursor material cannot also remain in a free pool after incorporation.
- Carrier-equivalent use/recovery remains under the existing PG carrier contract; the carrier is not consumed per repeat.
- Unknown ATP, cofactor, redox, coproduct or residual effects remain unresolved, never zero.

No numeric stoichiometry, ATP cost, conversion yield, source loading, turnover or machinery capacity is assigned. Those values require a selected target composition and a calibrated M1 workload.

## 6. Acceptance cases — specified, not executed

1. L-Ala and L-Lys source material is shared without duplicate debit when allocated to both R3 and PG.
2. L-Glu cannot satisfy γ-D-Glu demand without a configured compatible conversion.
3. L-Ala cannot satisfy D-Ala demand without a configured compatible conversion.
4. D-Ala availability alone cannot satisfy D-Ala-D-Ala demand.
5. L-Asp cannot satisfy D-Asp demand without a configured compatible conversion.
6. D-Asp availability alone cannot satisfy the crossbridge requirement without the distinct ligation capability.
7. AslA-like bridge ligation debits ATP/energy and all required material inputs; missing inputs reject atomically.
8. D-Asp amidation is not silently required or performed by the base reference model.
9. D4 transfers whole sources; D5 is used only for declared conversion; D6 R3 direct-source acceptance does not imply PG compatibility.
10. PG precursor formation, bridge ligation, assembly, carrier use/recovery and structure ownership are distinct accounted effects.
11. Missing source, capability, capacity, condition or energy rejects without partial debit.
12. Shared finite material and ATP ledgers prevent double allocation with membrane, R3 and R9/R10 workloads.

## 7. Balanced status across all nine M1 workstreams

- **Environment/world:** direct D-form sources remain candidates only; environmental provisioning must be finite, chemically compatible, locally accessible and supported by existing acquisition.
- **Material/constituent economy:** PG precursor identities and stereochemical distinctions are explicit; shared L-Ala/L-Lys material is debited once.
- **Energy:** D-Ala-D-Ala formation and D-Asp bridge ligation require explicit energy accounting; costs and yields remain open.
- **Structures/interfaces:** PG remains one aggregate support structure; precursor, bridge, assembly and carrier states remain distinct without molecular geometry.
- **Information/genetics:** PG capabilities are configurable heritable functional realizers; no specific genes or proteins are mandated.
- **Transformations/processes:** direct-source and internal-conversion alternatives are defined; no generic D5/D6 shortcut or new transaction category.
- **Evolution/lifecycle:** alternative compatible PG chemotypes and source/conversion strategies remain possible; no fixed *L. lactis* blueprint.
- **Spatial representation:** precursor access and PG assembly remain local to the organism; no nonlocal source or spatial molecular simulation.
- **Executable architecture/validation:** rejection, atomicity, conservation, ownership and shared-ledger acceptance cases specified but not implemented or executed.

## Closure result

**Specified:** the minimum PG-specific precursor obligations; the distinction between L- and D-form material; the separate D-Ala-D-Ala formation requirement; the separate D-Asp bridge-ligation requirement; and the optional/non-baseline status of D-Asp amidation.

**Still open:** source-specific D4 acceptance; any selected D-form source inventory; configured D-form conversion realizers; D-Ala-D-Ala formation rule and energy balance; AslA-like bridge-ligation balance; PG precursor/assembly mapping; shared ATP/material ledger; quantities, capacities, workload, implementation and executed tests.

**Non-claims:** No D-form sources, new pathways, named enzyme inventory, quantities, ATP coefficients, final PG recipe, route closure, maintenance feasibility or M1 viability are approved or demonstrated.
