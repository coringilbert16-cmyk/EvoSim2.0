# BCC27 — PG stereochemical precursor route contracts

**Date:** 2026-12-04  
**Status:** Evidence-backed candidate route decomposition. No organism/strain, enzyme inventory, environmental D-amino-acid source, quantitative coefficient, or complete PG pathway is selected.

## 1. Purpose

BCC25 separated proteinogenic R3 demand from typed PG precursor demand. BCC26 separated PG target quantity, precursor coefficients and bridge occupancy. BCC27 advances the next missing seam: how the required D-form PG precursors can be generated and incorporated without treating stereoisomers as interchangeable or collapsing distinct reactions into one operation.

The model remains aggregate. These route archetypes identify necessary chemical transformations and accounting boundaries; they do not require explicit simulation of individual proteins, residues, active sites, or molecular locations.

## 2. Typed precursor obligations and candidate transformations

| Required PG input/state | Candidate transformation | Evidence-backed dependency | Accounting boundary and unresolved items |
|---|---|---|---|
| D-Ala | L-Ala → D-Ala by alanine racemase (Alr) | Bacterial alanine racemases are generally PLP-dependent; D-Ala is then used in PG precursor synthesis | L-Ala debit and D-Ala credit are distinct typed pools. PLP is a required cofactor for this candidate class; its source, regeneration and ownership are unresolved. No direct ATP debit is assigned to racemization absent a configured realizer. |
| D-Ala-D-Ala | 2 D-Ala → D-Ala-D-Ala by D-Ala-D-Ala ligase (Ddl) | The dipeptide is formed by a distinct ligation operation downstream of D-Ala generation | Debit two compatible D-Ala equivalents and ATP; credit D-Ala-D-Ala with ADP and inorganic phosphate as the supported reaction products for the characterized Ddl route. The model may use this stoichiometry only when that Ddl route is selected; kinetic/capacity limits and assembly handoff remain profile-specific/unresolved. A free D-Ala pool is not a D-Ala-D-Ala pool. |
| γ-D-Glu | L-Glu → D-Glu by glutamate racemase (MurI) | MurI is a cofactor-independent racemase in characterized bacteria; D-Glu is a PG stem component | Debit L-Glu and credit D-Glu. Do not charge PLP or ATP to the racemization step on the evidence screened. Cofactor independence does not mean zero material, enzyme-maintenance or total pathway cost. D-Glu incorporation into the stem is a separate downstream assembly operation with its own substrate/energy ledger. |
| D-Asp | L-Asp → D-Asp by aspartate racemase (RacD) | Characterized RacD is PLP-independent and uses catalytic acid/base residues; this route is distinct from glutamate racemization | Debit L-Asp and credit D-Asp. Do not infer PLP use or direct ATP use for racemization. Enzyme identity and substrate compatibility are strain/profile-specific. |
| PG-bound D-Asp bridge state | D-Asp ligation by AslA/Aslfm to the epsilon-amino group of L-Lys in a UDP-MurNAc-pentapeptide precursor | Characterized D-Asp ligase is ATP-dependent and forms a precursor-bound D-Asp state; the bridge is not created merely by making free D-Asp | Debit D-Asp, compatible Lys-bearing nucleotide precursor and ATP-coupled effects; credit the defined PG precursor state. Exact ATP/coproduct balance, carrier/precursor ownership and bridge architecture remain open. |
| Optional D-Asn-containing bridge | D-Asp amidation by AsnH after D-Asp incorporation | Reported in some species as a distinct modification | Not part of the baseline PG requirement unless the selected chemotype requires it. Do not conflate it with RacD or AslA; its substrate, N donor, energy and requirement are unresolved. |

### Evidence and scope

- Alanine racemases are a common PLP-dependent route to D-Ala; D-Ala-D-Ala is made by a separate D-Ala-D-Ala ligase. [BCC27 sources: broad bacterial D-amino-acid racemase review; PG pathway review.]
- MurI/glutamate racemase produces D-Glu and operates cofactor-independently in characterized bacteria. [BCC27 sources: MurI essentiality study; glutamate-racemase mechanistic review.]
- RacD converts L-Asp to D-Asp without PLP in characterized microorganisms; an ATP-dependent D-Asp ligase then attaches D-Asp to the Lys-containing PG precursor. [BCC27 sources: D-Asp pathway review; AslA functional study.]
- These sources establish plausible bacterial route classes, not that every species carries them or that EvoSim M1 has selected a species-specific genome containing them.\n\n### Source records\n\n- [Bacterial D-amino-acid racemase classes](https://pmc.ncbi.nlm.nih.gov/articles/PMC6770864/) — PLP-dependent alanine racemase and PLP-independent glutamate/aspartate racemase classes.\n- [Glutamate racemase/MurI cofactor independence](https://pubmed.ncbi.nlm.nih.gov/11371180/) — D-Glu production without a cofactor.\n- [D-Ala-D-Ala ligase ATP reaction](https://pubmed.ncbi.nlm.nih.gov/26894530/) — Ddl synthesizes the dipeptide with ATP hydrolysis.\n- [D-Asp synthesis and incorporation review](https://pmc.ncbi.nlm.nih.gov/articles/PMC13631041/) — RacD and ATP-dependent AslA route; AsnH is a distinct species-specific modification.\n- [AslA functional characterization](https://pubmed.ncbi.nlm.nih.gov/16510449/) — D-Asp ligation to the Lys side chain of a PG nucleotide precursor.

## 3. Separation of reaction boundaries

The PG precursor path must not be represented as one generic “make D-amino-acids” transaction. At minimum, preserve these distinct operation boundaries:

1. L-Ala racemization → D-Ala pool.
2. D-Ala-D-Ala ligation → D-Ala-D-Ala pool.
3. L-Glu racemization → D-Glu pool.
4. D-Glu incorporation into the configured PG stem precursor.
5. L-Asp racemization → D-Asp pool.
6. D-Asp ligation onto the configured Lys-bearing nucleotide precursor.
7. Optional D-Asp amidation only if the selected PG chemotype requires it.
8. Downstream precursor transfer/polymerization/crosslinking as separate assembly operations, not implicit consequences of precursor availability.

This is an operation decomposition, not a claim that each numbered item requires a separately simulated enzyme or standalone software object. Compatible operations may later share an aggregate realizer, provided their typed inputs, outputs, energy effects and ownership remain explicit.

## 4. Shared-pool and stereochemical rules

- R3 proteinogenic demand and PG demand for compatible L forms draw from one finite L-amino-acid owner pool.
- Racemization transfers material between L and D typed pools; it does not create amino-acid mass.
- D-Ala-D-Ala is a distinct typed dipeptide product and cannot be inferred from two free D-Ala molecules without the ligation operation.
- D-Glu, D-Ala and D-Asp remain non-interchangeable.
- D-Asp in a PG precursor is a bound structural state, not free D-Asp inventory.
- No environmental D-form source is assumed. External D-form supply may be represented only if the environment profile explicitly supplies it and the uptake route is compatible.
- T0 composite can contribute only where an enabled route can release the exact compatible form/state; a generic “amino acid” fraction cannot be credited to every stereochemical pool.

## 5. Energy and cofactor accounting

| Operation | Evidence-supported energy/cofactor statement | What must not be assumed |
|---|---|---|
| Alanine racemization | PLP-dependent candidate enzyme class | Do not infer PLP availability, synthesis, regeneration, or a direct ATP debit without an explicit route |
| D-Ala-D-Ala ligation | ATP-dependent Ddl ligation; characterized reaction is ATP + 2 D-Ala → ADP + Pi + D-Ala-D-Ala | Apply this stoichiometry only to a selected compatible Ddl route; do not generalize it to AslA |
| Glutamate racemization | Cofactor-independent in characterized MurI enzymes | Do not label the whole PG stem pathway energy-free |
| Aspartate racemization | PLP-independent in characterized RacD enzymes | Do not infer that all aspartate racemases or all organism profiles use this route |
| D-Asp ligation | ATP-dependent AslA/Aslfm ligation | Do not hide ATP cost inside the racemization step or credit bridge occupancy before ligation |
| Downstream PG assembly | Separate precursor assembly/transfer/polymerization operations with their own dependencies | Do not treat precursor formation as completed PG or assign an unsupported energy coefficient |

The eventual finite-horizon ledger must count ATP and PLP/cofactor requirements alongside shared L-amino-acid demand, D-form intermediates, nucleotide precursor and carrier pools. PLP is a cofactor inventory/maintenance dependency, not a carbon/nitrogen source and not an ATP substitute.

## 6. Relationship to PG target and bridge occupancy

BCC26's (q_{PG}), precursor coefficient set and bridge descriptor remain the demand interface. BCC27 supplies candidate route identities that may populate those coefficients only after the target chemotype and architecture are selected.

In particular:
- (q_{PG}) does not imply a fixed number of stems or bridges.
- The D-Asp demand coefficient depends on the declared bridge-bearing target population and occupancy denominator.
- A D-Asp ligation route must credit a precursor-bound state. Only the downstream selected assembly route may convert that state into completed bridge-bearing PG.
- D-Asp amidation to D-Asn is optional/species-specific and must not be included in the baseline coefficient by default.

## 7. Cross-workstream consequences

| Workstream | BCC27 refinement | Remaining closure |
|---|---|---|
| R3/PG shared amino acids | L-Ala, L-Glu and L-Asp are debited once before racemization; R3 and PG compete for the same compatible L-form pools | Target composition and PG target coefficients |
| PG D-form supply | D-Ala, D-Glu and D-Asp are generated by distinct candidate operations; D-Ala-D-Ala and bound D-Asp are distinct products | Selected realizer/profile, cofactor and ATP ledgers, source compatibility |
| PG assembly | D-Asp ligation is separated from D-Asp formation; D-Glu incorporation and D-Ala-D-Ala addition are separate downstream steps | Carrier, nucleotide precursor, assembly/polymerization, membrane interface and final structure balances |
| Membrane/D2 | No new carbon or ATP is credited by BCC27 | Reconcile membrane precursor synthesis and all PG synthesis/renewal ATP against D2's finite glucose-derived energy budget |
| Machinery renewal | Racemase/ligase/assembly capability itself must be represented as part of aggregate machinery demand if required post-T0 | Compare FM-02/FM-03 and shared FM-11 enabling dependency on one finite resource horizon |
| Runtime/D8 | Each effect set must map to BCC21/AUD-089 ownership; D8 coordinates but creates no precursor or energy | Executable atomic child operations, retry and maintenance trace |

## 8. Closure disposition

**Closed by this pass:** evidence-backed candidate transformation boundaries and stereochemical distinctions for D-Ala, D-Ala-D-Ala, D-Glu, D-Asp and the D-Asp-bearing PG precursor. The accounting rules prohibit mass creation through racemization, free-D-Asp-to-bridge shortcuts, and conflation of precursor availability with completed PG.

**Still open:** species/profile selection; actual enzyme/aggregate realizer membership; PLP source and lifecycle; AslA ATP/coproduct ledger (while the characterized Ddl reaction has ATP → ADP + Pi); exact PG chemotype and target/bridge basis; nucleotide precursor and carrier supply; downstream polymerization/crosslinking; all finite-horizon balances; implementation and execution.

No new source species, medium recipe, molecular sequence, numeric coefficient, enzyme inventory, energy yield, reaction kinetics or biological mechanism is selected. No PG renewal route, D8 maintenance cycle, test execution or M1 viability is claimed complete.


## 9. BCC28 shared resource-budget follow-up

[BCC28](BALANCED-CLOSURE-CYCLE-28-MACHINERY-AND-MEMBRANE-ENERGY-COMPARISON.md) places BCC27's PG precursor operations into the same finite-horizon constituent and energy ledger as FM-02/D1, FM-03/D2, FM-11 and membrane synthesis. PG ATP demands cannot be evaluated independently of membrane synthesis and machinery renewal. BCC27's stereochemical route distinctions remain candidate archetypes; no PG target, coefficient, species-specific enzyme inventory or complete route is selected.
