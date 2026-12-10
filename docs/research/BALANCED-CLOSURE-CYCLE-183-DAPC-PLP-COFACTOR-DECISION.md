# BCC183 — DapC retained PLP cofactor decision

Date: 2026-12-10  
Status: profile cofactor identity selected; pool/quantity/renewal remain unresolved  
Scope: first-profile mDAP succinylase pathway

## Decision

The first-profile succinyl-DAP aminotransferase function (DapC activity; EC 2.6.1.17) requires pyridoxal 5'-phosphate (PLP) as a catalytic cofactor. The profile therefore pins the retained cofactor descriptor to `cofactor:plp(2-)` and binds it to exact material version 1:

- ChEBI:597326 — pyridoxal 5'-phosphate(2-)
- Formula: C8H8NO6P
- Formal charge: −2
- Material ID: `material:chebi-597326-pyridoxal-5-phosphate-2-minus`

The choice follows the Rhea/ChEBI participant convention used by the D6 reaction identity records. It does not set intracellular pH or the full PLP speciation distribution.

## Evidence

- Rhea:11960 identifies EC 2.6.1.17 succinyldiaminopimelate transaminase and links the Fuchs et al. 2000 characterization. The paper describes a characteristic PLP-binding motif and the DapC conversion from the DapD keto intermediate to N-succinyl-LL-DAP: https://www.rhea-db.org/rhea/11960
- Fuchs et al. (2000), *Characterization of a Bordetella pertussis diaminopimelate biosynthesis locus identifies dapC*, J. Bacteriol. 182:3626–3631: https://pubmed.ncbi.nlm.nih.gov/10850974/
- Ledwidge & Blanchard (1999) describe the DapATase activity as PLP-dependent, including the E. coli ArgD enzyme's DAP aminotransferase activity: https://pubmed.ncbi.nlm.nih.gov/10094635/
- ChEBI:597326 is the PLP dianion (the Rhea pH-7.3 species): https://www.ebi.ac.uk/chebi/searchId.do?chebiId=CHEBI:597326

## Implementation

- `pg_chemistry.rs` registers the exact PLP(2-) identity and provides an explicit catalog extension with duplicate rejection.
- `target_demand.rs` adds the profile-owned `PeptidoglycanDapCCofactor` slot.
- The profile target-demand regression selects `cofactor:plp(2-)`, binds the exact ChEBI:597326/version-1 material, and validates it against the run-pinned catalog.

PLP is a retained catalytic cofactor, not a net stoichiometric reactant or a per-turnover debit in the Rhea reaction. The target-demand decision does not declare a PLP amount, T0 pool, environmental source, synthesis/recycling route, turnover, enzyme abundance or runtime capability.

## Still open

1. Quantitative PLP occupancy/reserve for the DapC machinery target.
2. Finite T0/abiotic or internal PLP supply and renewal/recycling route.
3. Exact profile-level pH/speciation model beyond the selected Rhea species convention.
4. DapE's divalent-metal requirement: BCC184 selects Zn2+ for the first profile; occupancy and a finite pool remain unresolved. Co2+ remains an alternative-profile choice.
5. DapD–DapF enzyme capability, catalytic turnover and atomic runtime transactions.
6. Finite L-aspartate, pyruvate, succinyl-CoA, ATP and NADPH budgets remain separate D6 dependencies.

No D6 reaction execution or M1 viability is claimed.
