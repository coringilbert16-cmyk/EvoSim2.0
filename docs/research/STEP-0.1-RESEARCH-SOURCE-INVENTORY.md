# Step 0.1 Research Source Inventory — Coarse-Grained EvoSim Evidence

**Status:** Initial source inventory; source roles assessed, not a claim that every dataset has been extracted or parameterized.
**Scope:** Identify which sources inform which EvoSim model layers while preserving the project's aggregate-inventory abstraction.

## Governing rule

External databases may describe individual compounds, ions, enzymes, and reactions in great detail. EvoSim uses that information as evidence to construct aggregate material definitions, transformation contracts, and calibrated parameter ranges. The simulation does not inherit a requirement to instantiate every molecule or ion.

## Source matrix

| Source | Best use in EvoSim | What to extract | What not to copy blindly |
|---|---|---|---|
| KEGG | Pathway/reaction cross-checking and functional context | Reaction identities, pathway relationships, compound identifiers, enzyme classes | Genome-scale pathway detail as mandatory runtime complexity |
| MetaCyc | High-confidence pathway evidence | Experimentally elucidated pathways, reactions, associated compounds and enzymes, literature citations | Treating every database pathway as applicable to the initial organism or scenario |
| PubChem | Chemical identity and compound properties | Standardized compound identity, formula, molecular weight, selected physical/chemical properties, identifiers | Using it as the authority for biological pathway feasibility or assuming all submitted substances are pure compounds |
| NIST Chemistry WebBook | Thermochemistry and physical-property evidence | Formation/combustion enthalpy, entropy, heat capacity, reaction thermochemistry, phase and fluid properties where relevant | Applying standard-state or gas-phase values directly to aqueous patch conditions without correction |
| BRENDA | Enzyme evidence and kinetic parameter ranges | Substrate specificity, kcat, KM, kcat/KM, inhibition and assay-condition metadata | Treating an enzyme value from another organism, isoenzyme, pH, temperature, or assay as universal |
| BioModels | Existing mechanistic model examples | Published reaction models, equations, parameter sets, model assumptions, reproducible simulations | Importing a model without checking organism, compartment, units, boundary conditions, scale, and evidence status |
| Peer-reviewed primary literature | Mechanism and experimental grounding | Experimental conditions, measured rates/yields, uncertainty, organism context, controls | Generalizing a single experiment beyond its tested conditions |
| Systems-biology and microbial ecology reviews | Model selection and coarse-graining | Validated abstractions, known limitations, resource/energy constraints, scale-bridging methods | Turning broad ecological averages into universal single-organism constants |

## Source-specific evidence and links

### KEGG
- Official resource: https://www.genome.jp/kegg/
- Describes high-level biological-system functions from molecular-level information and provides pathway, compound, reaction, enzyme, and module resources.
- EvoSim use: pathway and reaction cross-reference; not a mandate to simulate all molecular detail.
- Evidence page: https://www.genome.jp/kegg/index.html

### MetaCyc
- Official resource: https://biocyc.org/meta/
- Curated reference for experimentally elucidated metabolic pathways from across domains of life, with associated metabolites, reactions, enzymes, and genes.
- EvoSim use: prioritize experimentally supported reaction/pathway evidence and follow the underlying citations.
- Caution: an experimentally established pathway in some organism is not automatically present or accessible to the initial EvoSim organism.
- Evidence: https://pubmed.ncbi.nlm.nih.gov/24225315/

### PubChem
- Official resource: https://pubchem.ncbi.nlm.nih.gov/
- NIH open chemistry database aggregating information from many contributors; compound records summarize standardized chemical structures and related data.
- EvoSim use: canonical identity, formula, identifiers, and selected properties for chemically defined compounds.
- Caution: heterogeneous extracts/materials may not have a single standardized molecular structure; distinguish a compound from a material.
- Evidence: https://pubchem.ncbi.nlm.nih.gov/docs/about/ and https://support.nlm.nih.gov/knowledgebase/article/KA-03387/en-us

### NIST Chemistry WebBook
- Official resource: https://webbook.nist.gov/chemistry/
- NIST Standard Reference Database 69; provides thermochemical and thermophysical data, including formation enthalpy, entropy, heat capacity, reaction thermochemistry, and fluid properties.
- EvoSim use: thermodynamic constraints and physical-property estimates when state/phase/conditions match.
- Caution: check phase, temperature, pressure, standard state, and aqueous applicability before using values in a patch-level model.
- Evidence: https://webbook.nist.gov/chemistry/ and https://webbook.nist.gov/chemistry/guide/

### BRENDA
- Official resource: https://www.brenda-enzymes.org/
- Enzyme information includes kinetic and functional parameters with linked substrate and assay context.
- EvoSim use: bounded kinetic evidence for selected transformations that require dynamic rates.
- Caution: kinetic values are condition- and enzyme-specific; record organism, enzyme variant, substrate, pH, temperature, units, and assay notes.
- Evidence: https://www.brenda-enzymes.org/datafields.php

### BioModels
- Official resource: https://www.ebi.ac.uk/biomodels/
- Repository of literature-based mathematical models of biological processes; curated models are checked against the source publication and annotated.
- EvoSim use: compare equations, assumptions, model structure, and parameter provenance; adapt only the appropriate aggregate submodel.
- Caution: model availability does not itself imply suitability for EvoSim's scale or scenario.
- Evidence: https://www.ebi.ac.uk/training/online/courses/biomodels-quick-tour/what-is-biomodels/

## Cross-source comparison protocol

For each candidate EvoSim material, reaction, or parameter:
1. Resolve identity across compound/reaction databases.
2. Prefer experimentally elucidated pathways and primary literature for biological mechanism.
3. Use NIST or equivalent evaluated physical-chemistry sources for thermochemical/physical data when conditions are applicable.
4. Use BRENDA and primary enzyme studies for kinetic ranges, preserving assay conditions.
5. Compare any proposed dynamic submodel with relevant curated BioModels examples.
6. Record disagreements, species/condition mismatches, uncertainty, and missing evidence.
7. Translate the result into the minimum aggregate state and rules needed for the EvoSim question.
8. Keep every numerical value tagged as established, provisional, or unresolved according to the project's decision process.

## Immediate research work queue

1. Define the initial scenario's minimal environmental material catalogue at aggregate level; do not attempt an exhaustive periodic-table or metabolome inventory.
2. For each candidate material, decide whether it is a defined compound, mixture, bulk material, or condition variable.
3. Cross-check candidate transformations against KEGG, MetaCyc, primary literature, and enzyme evidence where relevant.
4. Establish composition/stoichiometry and material/energy accounting before selecting rates.
5. Identify only the kinetic parameters that materially affect first-stage viability and reproduction.
6. Build a traceable parameter register with units, conditions, source, confidence, and model use.
7. Expand into membranes/transport, environmental transport, information/inheritance, and evolutionary validation using the same evidence protocol.

## Relationship to the Step 0.1 coarse-grained modeling note

Companion research note:
docs/research/STEP-0.1-COARSE-GRAINED-MODELING-RESEARCH.md

This source inventory is an evidence map. It does not approve new biological mechanisms, set uncalibrated numbers, or alter the board's established/provisional/undecided decisions.
