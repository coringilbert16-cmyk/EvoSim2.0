# M1 Founder T0 Structural Baseline (provisional)

Status: provisional structural baseline. Capsule geometry and the PG repeat-unit estimate are explicit model inputs; membrane-family quantities remain provisional reference allocations; MReB-like architecture is declared but its scaffold composition is unresolved. This document does not establish a publishable or M1-ready founder.

## Scope

This baseline applies to the already selected capsule geometry: total length 2.0 µm, diameter 0.8 µm. The environmental model is 20 °C, pH 7.2 and freshwater-like. The founder is a synthetic monoderm, lactic-acid-bacterium-like heterotroph, not a reconstruction of *E. coli* K-12. Evidence from other organisms is admitted only for narrowly scoped traits with explicit provenance and applicability limits; it does not select the whole organism.

The baseline is deliberately coarse-grained. Membrane lipid-family counts are not exact molecular-species counts. PG repeat-unit equivalents do not resolve glycan strand lengths, peptide crosslink topology, stem variants or carrier lifecycle. MreB molecule count does not establish polymerized fraction, filament geometry or mechanical resistance.

## Geometry-derived quantities

For a capsule with total length L = 2.0 µm and diameter d = 0.8 µm, radius r = 0.4 µm and cylindrical length L-d = 1.2 µm:

- Surface area: A = π d (L-d) + 4πr² = 5.02655 µm².
- Volume: V = πr²(L-d) + (4/3)πr³ = 0.87127 µm³.

These are analytic geometry values, not measured cell dimensions.

## Cytoplasmic membrane

### Packing and count

Use 0.60 nm² per phospholipid as the nominal area per lipid, with 0.50–0.70 nm² as the sensitivity interval. Both bilayer leaflets are counted:

N_lipid = 2 × A / a_lipid.

Nominal: 16,755,160 lipid molecules (2.782 × 10^-17 mol).
Sensitivity interval: 14,361,566–20,106,192 molecules (2.385–3.338 × 10^-17 mol).

The nominal count is the model's initial T0 value. It is not a claim that every membrane lipid occupies exactly 0.60 nm².

### Headgroup-family composition

Use the common actively growing E. coli reference ratio:
- phosphatidylethanolamine (PE): 75% = 12,566,370 molecule-equivalents
- phosphatidylglycerol (PG): 20% = 3,351,032 molecule-equivalents
- cardiolipin (CL): 5% = 837,758 molecule-equivalents

Rounded counts sum to 16,755,160.

These percentages are a defensible E. coli reference composition, not a measured ratio for the proposed freshwater founder at 20 °C. They describe lipid headgroup families. Acyl-chain molecular species are not resolved in this baseline.

Temperature matters: E. coli changes its fatty-acid composition with growth temperature. A published 20 °C dataset reports a substantially higher unsaturated-fatty-acid fraction than at 37 °C. That evidence supports not hard-coding a 37 °C acyl-chain profile into this 20 °C environment, but it does not provide a complete K-12 phospholipid molecular-species distribution for our exact conditions. Therefore no exact PE/PG/CL acyl species or exact molecular masses are asserted here.

### Coarse-grained inventory contract

The material IDs `material:cg-phosphatidylethanolamine`, `material:cg-phosphatidylglycerol`, and `material:cg-cardiolipin` represent one lipid-molecule-equivalent of the named headgroup family. Their `Count` inventory basis means molecule-equivalents in this model; it must not be interpreted as a chemically pure molecular species. The contract is explicit so the renderer and accounting system can show finite membrane composition without pretending that acyl-chain identity is known.

## Peptidoglycan sacculus

Wientjes, Woldringh and Nanninga measured approximately 3.5 × 10^6 DAP molecules per E. coli sacculus and an average surface area of about 2.5 nm² per disaccharide unit, consistent with a basically monolayered sacculus.

Scale that measured areal density to the selected capsule:

N_PG = A / 2.5 nm² = 2,010,619 disaccharide-peptide repeat-unit equivalents
      = 3.338 × 10^-18 mol of repeat-unit equivalents.

Use 2,010,619 as the nominal PG structural count. This is a geometry-scaled estimate. The cited reference's measured sacculus value is 3.5 million DAP-bearing units; the smaller founder geometry explains why the scaled count is lower.

The model material ID `material:cg-peptidoglycan-repeat-unit` represents one disaccharide-peptide repeat-unit equivalent, not a complete chemically resolved muropeptide. Crosslink fraction, peptide-stem variants, glycan strand distribution, wall thickness and carrier allocation remain unresolved. The estimate is suitable for a finite first-pass wall inventory, not yet for deriving a validated failure strength.

Independent literature reports about 2.7–3.5 million GlcNAc-MurNAc-pentapeptide monomers per E. coli cell and a roughly 2.5 nm peptidoglycan layer; other growth-condition measurements report 2.4–5.6 million units per cell. Those values corroborate the order of magnitude, but are not substituted directly for this geometry-scaled estimate.

## MReB-like cortical architecture

The coarse architecture is an approved, discontinuous, membrane-proximal MReB-like cortical filament/patch network. This is a structural-family declaration, not a resolved material inventory or a claim of a continuous load-bearing shell.

### Profile-scoped reference identity and total pool

The current profile uses the *E. coli* K-12 MreB identity as a narrowly scoped molecular reference:
- Material ID: `material:ecoli-k12-mreb-protein`
- Material-definition version: `1`
- Protein length: 347 amino acids
- Molecular mass: 36,958 Da

BCC206 selects approximately 17,000 total cellular MreB molecules per cell as a slow-growth reference estimate (approximately 1.04 fg total cellular protein). This value belongs to the profile's evidence/reference record. It is **not** a finite T0 founder inventory and must not be assigned wholesale or partially to the scaffold.

### Scaffold composition and organization

The scaffold-incorporated fraction remains unresolved. The non-scaffold fraction is consequently unresolved as well. BCC207 also leaves metric filament organization unresolved: no founder filament count, segment locations, lengths, pitch, cross-section, spacing, coverage or load share has been selected.

Therefore:
- retain the MReB-like architecture declaration;
- represent its structure composition as `StructureComposition::Unresolved`;
- do not create a positive scaffold material entry or regional material allocation;
- do not infer scaffold mass, geometry, section modulus, resistance or mechanical load share;
- block any composition-dependent operation and founder structural-readiness gate until the required quantities and geometry are supported by evidence.

The material catalog's MReB definition remains an identity reference only. Catalog membership does not create cellular inventory.

## Reusable peptidoglycan carrier pool

The carrier is undecaprenyl phosphate/pyrophosphate (UndP/UndPP), the C55 lipid carrier used to assemble and move peptidoglycan precursors across the cytoplasmic membrane. Literature reviews report an approximate pool of 1.5 × 10^5 UndP(P) carrier molecules per *E. coli* cell. Independent quantitative HPLC measurements report approximately 75 nmol/g dry weight UndP and 270 nmol/g dry weight UndPP during exponential growth.

Use 150,000 carrier molecule-equivalents as the provisional T0 pool. This is a whole-cell *E. coli* estimate, not a direct measurement at our exact growth conditions. The coarse-grained catalog token `material:cg-undecaprenyl-carrier` deliberately combines phosphorylation states and is not a chemically exact molecular species.

T0 state allocation: 150,000 available, 0 engaged, 0 recovery/recycling. This is an initialization convention: no PG synthesis transaction is in flight at tick zero. It does not claim that a living exponentially growing cell has no carrier engaged in precursors. The pool is finite and is owned once by the PG-carrier subsystem, not duplicated in acquired stocks or resource pools.

This pool closes the local positive-carrier requirement for founder construction, but not the entire PG lifecycle: precursor chemistry, carrier phosphorylation-state transitions, flipping, release, dephosphorylation and recycling machinery still need to be implemented and connected.

## Initial structural inventory summary

| Owner | Material | T0 count | Basis |
|---|---|---:|---|
| Cytoplasmic membrane | coarse-grained PE | 12,566,370 | lipid molecule-equivalents |
| Cytoplasmic membrane | coarse-grained PG | 3,351,032 | lipid molecule-equivalents |
| Cytoplasmic membrane | coarse-grained CL | 837,758 | lipid molecule-equivalents |
| PG sacculus | coarse-grained PG repeat unit | 2,010,619 | disaccharide-peptide repeat-unit equivalents |
| PG carrier | coarse-grained UndP/UndPP carrier | 150,000 | carrier molecule-equivalents; all available at T0 by initialization convention |
| Internal assembly | MReB-like cortical architecture | unresolved | no positive scaffold inventory or metric geometry admitted |

The five positive material entries above are provisional/preassembled structural allocations, not abiotic environmental stock. They are separately owned and must not be duplicated in acquired-material or resource-pool inventories. The MReB-like architecture is declared separately with unresolved composition; it is not a sixth positive material inventory.

## Strict founder initializer contract

The engine now exposes `initialize_m1_founder_t0` in `m1_founder_initializer.rs`. It assembles the approved geometry and finite structural owners with the existing organism aggregate. It does not create missing biological facts.

The caller must supply:
- exact run, organism, profile and profile-version identifiers;
- spatial placement;
- a complete existing `OrganismMaterialState` with positive ATP reserve and positive finite acquired stock;
- intact heritable-information identity and carrier references;
- execution-ready profile capability definitions, all required machinery realizers and exact capability instances;
- a living biological condition;
- complete founder material provenance.

The initializer creates the baseline UndP/UndPP carrier pool from the provisional 150,000 molecule-equivalent estimate, starts it all in the available state at T0, and checks it against the exact pinned material catalog. It declares the MReB-like architecture with unresolved composition and does not create a scaffold inventory. It verifies the profile catalog revision, required M1 structure declarations, all 12 required M1 machinery classes and an exact execution-ready capability definition for each class, binds the genome to the exact profile version, attaches the approved capsule geometry, and runs the existing founder-profile validator.

It refuses to initialize when ATP is zero, acquired stock is absent/non-positive, the genome is compromised, the condition is not Living, the carrier pool is unresolved/non-positive, catalog versions mismatch, required profile declarations are absent, provenance does not match actual owners, or profile validation fails.

This is a local seed-construction gate, not a declaration of M1 success. The existing run-level founder assessor still needs the actual run/world/occupancy and leaves scientific source-provenance/profile-compatibility and bootstrap-feasibility gates open pending their full validation. The initializer does not manufacture a genome sequence, capability definitions, transformation chemistry, environmental stocks, or missing material allocations.

## Explicitly not solved by this baseline

1. Exact acyl-chain molecular species and per-species PE/PG/CL distributions at 20 °C.
2. Exact molecular formula/mass of each coarse-grained family token.
3. PG peptide-stem composition, crosslink distribution, glycan strand lengths and wall thickness.
4. MreB scaffold-incorporated fraction, non-scaffold remainder, filament number/length/pitch, segment locations, membrane attachment and RodZ/Rod-complex coupling.
5. Mechanical failure strengths, bending section moduli and load-sharing calibration.
6. Full PG biosynthesis/turnover carrier identities and finite precursor stocks.
7. Founder ATP, NADPH and other bootstrap resources. This document does not create those inventories.

The founder may be rendered with these explicitly estimated finite structural quantities, but it must not be declared biologically self-sustaining or M1-passing until the remaining resource, mechanical and repair gates are closed.

## Sources

- Rowlett et al. (2017), “Impact of Membrane Phospholipid Alterations in Escherichia coli on Cellular Function and Bacterial Stress Adaptation,” *Journal of Bacteriology*. https://doi.org/10.1128/JB.00849-16
- Wientjes, Woldringh & Nanninga (1991), “Amount of peptidoglycan in cell walls of gram-negative bacteria,” *Journal of Bacteriology*. https://doi.org/10.1128/jb.173.23.7684-7691.1991
- Resource sharing between central metabolism and cell envelope synthesis (2021), review reporting approximately 1.5 × 10^5 UndP(P) carriers per E. coli cell. https://pmc.ncbi.nlm.nih.gov/articles/PMC7988295/\n- El Ghachi et al. (2009), quantitative HPLC analysis of UndP and UndPP pools in bacterial membranes. https://pubmed.ncbi.nlm.nih.gov/19110475/\n- Vollmer et al. (2008), “Cell shape and cell-wall organization in Gram-negative bacteria,” *Molecular Microbiology*. https://pmc.ncbi.nlm.nih.gov/articles/PMC2592989/
- Egan et al. (2020), “Peptidoglycan: Structure, Synthesis, and Regulation,” *EcoSal Plus*. https://doi.org/10.1128/ecosalplus.esp-0010-2020
- Defeu Soufo & Graumann (2003), “Dysfunctional MreB inhibits chromosome segregation in Escherichia coli,” *Molecular Microbiology*. https://pmc.ncbi.nlm.nih.gov/articles/PMC204487/
- “Membrane molecular crowding enhances MreB polymerization to shape synthetic cells from spheres to rods” (2020). https://pmc.ncbi.nlm.nih.gov/articles/PMC6994999/
- “Role of Membrane Fluidity in Pressure Resistance of Escherichia coli NCTC 8164” (2002), temperature-dependent fatty-acid table. https://pmc.ncbi.nlm.nih.gov/articles/PMC134404/


## 2026-12-12 correction — MReB scaffold allocation

The 8,000-molecule MReB cortical-assembly allocation described above is **superseded and must not be treated as an accepted positive scaffold inventory**. BCC206 approves approximately 17,000 total cellular E. coli K-12 MreB molecules as a profile-scoped reference, but explicitly leaves the scaffold-incorporated fraction unresolved. Total abundance cannot be assigned wholesale or partially to the scaffold without evidence.

The current source builder still assigns 8,000 molecules to the internal assembly. That is a code/documentation conflict and must be reconciled before the founder can pass strict initialization. The coarse MreB-like architecture remains approved; its positive constituent inventory, filament geometry and mechanical resistance do not.


## 2026-12-12 implementation correction — unresolved MReB T0 composition

The code-level 8,000-molecule scaffold allocation is removed. The structural builder now retains the approved MReB-like architecture with `StructureComposition::Unresolved`; it does not seed 8,000 or 17,000 molecules, or any other positive scaffold quantity. The existing founder structural-readiness contract explicitly blocks an unresolved required internal-assembly composition, and regression coverage verifies that the resulting structure aggregate is not locally resolved.

This correction does not resolve the membrane-family ratio, PG carrier applicability, or MReB filament geometry. It does not make the founder publishable or demonstrate M1.
