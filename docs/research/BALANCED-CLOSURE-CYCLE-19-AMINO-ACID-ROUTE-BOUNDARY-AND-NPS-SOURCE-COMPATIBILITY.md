# Balanced Closure Cycle 19 — Amino-Acid Route Boundary and N/P/S Source Compatibility

**Date:** 2026-12-04  
**Status:** Source-versus-biosynthesis boundary and compatibility rules specified. No final amino-acid recipe, source quantity, concentration, new pathway, coefficient or M1 sufficiency is established.

## Purpose

Advance the amino-acid source boundary and environmental N/P/S compatibility without selecting an arbitrary *Lactococcus* strain, expanding molecular detail, or bypassing the approved D4–D7 interfaces. Reuse BCC16–BCC18 and the existing environmental provisioning decision.

## 1. Evidence and limits

A 2026 comparative genome-scale analysis across 439 *Lactococcus* strains reports substantial strain-to-strain variation in amino-acid auxotrophy (predicted one to nine; mean about 3.5). It reports cysteine as essential in 89% of modeled strains, while methionine was essential in about 2%; the cysteine result is linked to the frequent absence of sulfate-reduction capacity, even where a serine-based cysteine route is otherwise present. Other *L. lactis* literature describes common requirements for branched-chain amino acids, histidine, methionine and glutamate/glutamine, with strain and growth-condition dependence.

These results reinforce that species-level statements cannot define this founder's enabled biosynthesis. Genome-scale predictions are evidence for candidate dependencies, not proof that a particular route is active in EvoSim2.0. No natural-strain pathway is inherited by default.

## 2. Source-versus-biosynthesis boundary

Retain the BCC18 complete 20-identity L-proteinogenic reference envelope. Apply one rule consistently:

- An amino-acid identity is externally provisioned when the configured founder's selected aggregate R3 target requires it and no complete enabled internal route supplies compatible material at the required rate and condition.
- An identity may be omitted from external supply only when its internal route is explicitly part of the configured heritable capability set and its material constituents, co-inputs, cofactors/redox, ATP, capacity, coproducts and residuals are accounted.
- A pathway known in a species, strain, database or literature is not an enabled founder capability.
- No assumed auxotrophy and no assumed prototrophy. No pathway is added merely to reduce the environmental source list.
- Do not choose the final external membership before the minimum R3 target composition and enabled internal capabilities are selected. Until then, the 20 identities remain a reference envelope and candidate source set, not a committed 20-source recipe.

This preserves a simple configurable boundary and avoids a strain-specific pathway catalogue.

## 3. Current candidate boundary refinements

| Candidate | BCC19 disposition | Guardrail |
|---|---|---|
| Glutamine / glutamate | Retain as alternative candidate N-bearing amino-acid source inputs | Do not assume either is internally synthesized, that one substitutes for the other, or that interconversion exists unless the configured route and D6/D5 handoff are explicit |
| Isoleucine, leucine, valine, histidine | Retain within the external-source candidate envelope | Common requirements in *L. lactis* do not make them universal founder auxotrophies; omit only with complete enabled routes |
| Cysteine | Retain as the primary reduced-sulfur source direction and a distinct R3 amino-acid candidate | Sulfate presence is not usable reduced sulfur; a serine-based route still needs an explicitly supplied compatible reduced-sulfur input and balanced realization |
| Methionine | Retain as a separate candidate source unless a complete configured route supplies it | Cysteine does not satisfy methionine demand; no cysteine-to-methionine conversion is inferred |
| Other proteinogenic amino acids | Remain candidates under the BCC18 20-identity reference envelope | Do not add a source where the selected target does not require it or a complete enabled route supplies it |

The 2026 strain survey makes cysteine a particularly important external-source candidate for a conservative baseline, but does not justify fixing a universal auxotrophy percentage or choosing a specific strain. Methionine's lower predicted frequency of auxotrophy does not justify omitting it from this founder absent a configured complete route.

## 4. N/P/S source compatibility and environmental form

### Nitrogen
- Amino-acid sources carry their own N and are debited once through the shared source/constituent ledger.
- Glutamine/glutamate remain candidate organic N-bearing sources; source-specific D4 acceptance and explicit D6 acceptance or required D5 conversion are open.
- Ammonium and nitrate already present in the provisional dissolved recipe do not establish assimilation. Ammonium + GS/GOGAT remains an alternative only if explicitly configured and balanced; nitrate reduction is not assumed.
- Do not add a second N-only debit for nitrogen already represented in an acquired amino-acid source.

### Phosphorus
- Retain orthophosphate as the primary environmental P source direction.
- Its presence in the provisional dissolved recipe does not close D4 access, D5 usable-P mapping, allocation, or sufficiency.
- D5-P must account every represented co-constituent and output/residual; D6 consumers must declare compatible usable-P inputs. No direct environment-to-R-pool credit.

### Sulfur
- Retain cysteine as the primary reduced-S source direction; keep methionine separate as above.
- Sulfate is not a substitute for cysteine unless a complete sulfate-assimilation/reduction route is explicitly enabled and balanced. Existing literature shows this capability is strain-variable and frequently absent.
- Cysteine's oxidation/persistence issue in oxygenated aqueous conditions remains unresolved. Do not freeze a static dissolved cysteine pool, silently convert cysteine to cystine, assume cystine uptake/reduction, or invent stabilization.
- Apply the already approved environmental provisioning rule: select the simplest chemically plausible finite source form that preserves the required chemical identity over the configured horizon and is compatible with existing local acquisition. If no supported form/uptake mapping is available, mark the source dependency open rather than inventing a transport mechanism.

### General environmental rule
Environmental provisioning may use dissolved, suspended/free-floating, particulate/composite or another explicitly represented local form where scientifically appropriate and supported by the existing world/acquisition model. These are alternatives, not an instruction to instantiate every phase. No source is accessible merely because it exists somewhere in the world.

## 5. Transaction and ownership boundary

Reuse existing contracts; no new transaction category is required:

1. D4 transfers each selected whole environmental source, including all represented co-constituents, into the single acquired-material inventory. It does not create R2 or strip N/P/S.
2. D5 runs only where a declared conversion/processing step is required. It must account usable products, unmapped intermediates, coproducts, retained/unprocessed material, recoverables, residuals and ATP.
3. A compatible intact amino-acid source may be accepted directly by a configured D6 R3 target under BCC16. This is not a D4-to-R2 shortcut.
4. D6 target mappings declare accepted source identity/composition, co-inputs, target composition, coproducts/residuals and energy/redox effects. A generic N-family label does not establish amino-acid compatibility.
5. D7 remains the separate structure-incorporation step.
6. PG D-form precursors remain separate from the L-proteinogenic R3 envelope. L-form availability does not establish γ-D-Glu, D-Ala-D-Ala or D-Asp bridge precursor. AslA ATP accounting remains open.
7. T0 composite remains a finite abiotic founder-internal seed, distinct from environmental inventory and D4 acquisition.

## 6. Shared ledger and acceptance cases

One finite ledger must reconcile environmental source inventory, acquired whole-source inventory, D5 outputs/residuals, D6 inputs/products/coproducts, D7 incorporation, and shared constituent/ATP allocations across R3, PG/R8, membrane R4/R5, R9/R10 and energy processes.

Add the following acceptance cases to the existing validation plan (specified, not executed):

1. No amino-acid source is omitted unless a complete enabled internal route supplies the selected target demand.
2. A literature pathway or strain-level annotation alone cannot satisfy a missing-source dependency.
3. Each whole source and all co-constituents enter acquired inventory once; constituent allocation across consumers is single-debit.
4. Intact amino-acid direct D6 acceptance succeeds only for an explicit compatible target; otherwise the operation rejects atomically.
5. D5 is invoked only for a declared conversion and balances all represented input constituents and energy.
6. Glutamine/glutamate, ammonium/nitrate, orthophosphate and sulfate each fail to confer an unconfigured assimilation route.
7. Cysteine and methionine demands remain distinct; cysteine/cystine equivalence or conversion is never implicit.
8. Environmental cysteine source form preserves the required chemical identity for the declared horizon or remains explicitly unavailable; no hidden stabilization or replenishment.
9. PG D-form precursors and AslA energy remain separately validated.
10. Missing source, route, co-input, ATP, capacity or condition rejects atomically without partial debit.
11. Environmental pools remain finite and local; T0 composite remains separate.
12. No numerical source sufficiency claim is made before target composition, workload and complete balances are available.

## 7. Balanced check across all nine M1 workstreams

- **Environment/world:** source-form selection is constrained by persistence, local accessibility and existing acquisition; no new environmental pools or quantities are instantiated.
- **Material/constituent economy:** source membership is conditional on target demand and complete internal routes; whole-source and single-debit rules retained.
- **Energy:** internal biosynthesis and D5/D6 costs remain explicit dependencies; no ATP or redox effects assumed zero.
- **Structures/interfaces:** R3, membrane-associated R3, PG and other owned structures remain distinct; no duplicate material.
- **Information/genetics:** internal routes are heritable configured capabilities, not inferred from species identity.
- **Transformations/processes:** D4/D5/D6/D7 interfaces reused; source-specific mappings remain open.
- **Evolution/lifecycle:** alternative source and biosynthesis strategies remain evolvable; no fixed natural strain blueprint.
- **Spatial representation:** all environmental sources remain finite and locally accessible; no global pool or nonlocal acquisition.
- **Executable architecture/validation:** shared-ledger and atomic-rejection cases specified; no implementation or tests claimed.

## Closure result

**Specified:** a uniform rule for external amino-acid membership; no assumed auxotrophy/prototrophy; cysteine and methionine remain distinct; sulfate/ammonium/nitrate/orthophosphate presence does not imply assimilation; environmental form must preserve chemical identity and use existing compatible acquisition; D4–D7 ownership/processing boundaries retained.

**Still open:** final R3 composition and source membership; exact enabled internal routes; source-specific D4/D5/D6 mappings; cysteine source form and persistence; glutamine/glutamate source choice; orthophosphate usable-pool mapping; PG precursor realizers and AslA ATP; complete target balances, ATP/redox/coproducts, quantities, workload/capacity; implementation and executed tests.

**Non-claims:** No final amino-acid recipe, new pathway, source quantity/concentration, chemical stabilization, uptake machinery, coefficient, route closure, maintenance-cycle feasibility or M1 viability is approved or demonstrated.

## Research basis

- High-throughput generation and comparison of genome-scale metabolic models reveal strain-specific metabolic diversity in 439 *Lactococcus* strains (2026), *mSystems*. https://doi.org/10.1128/msystems.01517-25
- Relative Rates of Amino Acid Import via the ABC Transporter GlnPQ Determine the Growth Performance of *Lactococcus lactis* (2016), *Journal of Bacteriology*. https://pmc.ncbi.nlm.nih.gov/articles/PMC4719449/
- Sulfur Amino Acid Metabolism and Its Control in *Lactococcus lactis* IL1403 (2005), *Journal of Bacteriology*. https://pmc.ncbi.nlm.nih.gov/articles/PMC1112055/
- From meadows to milk to mucosa – adaptation of *Streptococcus* and *Lactococcus* species to their nutritional environments (2012), *FEMS Microbiology Reviews*. https://academic.oup.com/femsre/article/36/5/949/660401
