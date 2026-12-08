# M1 PG chemical identity register — candidate species and profile gates

Date: 2026-12-08  
Status: source-backed identity candidates; not yet execution-ready  
Applies to: profile-scoped bacterial peptidoglycan configurations only

## Purpose and use boundary

This register advances BCC141 Gate 1 by separating (a) named pathway species, (b) source-backed molecular identity candidates, and (c) the exact ionic/tautomeric species that a reaction model must represent.

PubChem molecular formulas below are parent-record formulae, not a guarantee that the same protonation state dominates in a configured aqueous compartment. Several PubChem entries explicitly distinguish neutral parent acids from deprotonated species and identify conjugate bases. Consequently, **these records may not yet be inserted into an executable aqueous material catalog or used to balance reactions** until the profile's pH/speciation convention and exact species identities are pinned.

## Source-backed candidate identities

| Pathway role | Candidate identity | PubChem record | Parent formula / identity note | Execution gate |
|---|---|---|---|---|
| GlmS carbon substrate | D-fructose-6-phosphate (keto form) | CID 69507 | C6H13O9P; PubChem describes it as the open-chain keto form and notes the 2− conjugate base | Pin ring/open-chain representation and aqueous charge state |
| GlmS amide donor | L-glutamine | Existing project test entry only | The project fixture formula is C5H10N2O3, but the fixture is explicitly test-only | Re-source a production species record and charge convention before reuse |
| GlmS product | D-glucosamine-6-phosphate | CID 440997 | C6H14NO8P | Pin exact stereochemistry and aqueous charge state |
| GlmU acetylation intermediate | N-acetyl-D-glucosamine-6-phosphate | CID 440996 | C8H16NO9P; PubChem also has a distinct 2− species record, CID 25243963, formula C8H14NO9P2− | Choose exact ionic species; do not conflate parent acid and dianion |
| GlmM product / GlmU substrate | N-acetyl-D-glucosamine-1-phosphate | CID 440272 | C8H16NO9P | Pin exact stereochemistry and aqueous charge state |
| GlmU product | UDP-N-acetylglucosamine | CID 445675 | Parent record C17H27N3O17P2; distinct dianion record CID 44440212 is C17H25N3O17P2²− | Use the chosen exact ionic species, not both as aliases |
| MurA substrate | Phosphoenolpyruvate | CID 1005 | Parent record C3H5O6P; conjugate base is separately identified | Pin the reactive aqueous form |
| MurA product | UDP-GlcNAc-enolpyruvate | No exact profile-ready species record pinned | Pathway intermediate is documented by the PG reviews | Exact structure, formula, charge and stereochemical identity must be verified |
| MurB product | UDP-N-acetylmuramic acid | CID 11006912 | Parent record C20H31N3O19P2 | Pin exact aqueous charge/protonation state |
| MurD stem input | D-glutamate | Existing project test entry only | Test fixture uses C5H9NO4; no production species entry is authorized by this register | Source exact stereochemical/ionic species for selected profile |
| MurE branch A | meso-2,6-diaminopimelate (mDAP) | CID 1549101; dianion CID 5460329 | Parent C7H14N2O4; dianion C7H12N2O4²−. CID 1549101 identifies meso stereochemistry and describes the dizwitterionic form as major at pH 7.3 | Profile must explicitly select meso-DAP and exact charge state |
| MurE branch B | L-lysine | Candidate alternative | Not a universal substitute for every profile; exact source record and ionic form still to be pinned | Profile must explicitly select L-lysine and its stem chemistry |
| MurF substrate | D-alanyl-D-alanine | CID 5460362 | C6H12N2O3; PubChem identifies the D,D stereochemistry | Pin aqueous charge state; also close separate D-Ala supply and Ddl route |
| Membrane carrier | undecaprenyl phosphate (C55-P) | No profile-ready exact material record pinned | Long-chain lipid identity, unsaturation/isomer specification and membrane phase are material | Exact carrier species and profile membrane localization required |
| MraY product | lipid I | CID 129011012 record identifies bacterial lipid I | PubChem record supplies a named structure but this register does not yet validate formula/charge for the selected profile | Confirm exact lipid isomer, structure and ionic state |
| MurG product | lipid II | CID 178334435 (mDAP-containing record); other profile-specific forms exist | One PubChem record formula C95H156N8O28P2; its deposited structure includes the mDAP stem | Do not reuse this exact record for lysine-stem or different carrier variants |

## Profile decision: diamino-acid branch

Both branches remain supported as architectural alternatives, not simultaneous interchangeable substrates:

- **mDAP branch:** MurE accepts meso-DAP in the selected profile. This requires a complete source or synthesis route to meso-DAP. D-aspartate is not mDAP and cannot fill this slot.
- **L-lysine branch:** MurE accepts L-lysine in the selected profile. This requires its own source or synthesis route and exact product/stem chemistry.
- A profile selects one chemotype and its matching material identities, MurE specificity, downstream cross-linking/bridge architecture and D7 assembly machinery. No global Gram-positive/Gram-negative shortcut is encoded.

## Reaction evidence boundary

The reviewed literature supports the enzyme sequence and reaction classes:
- GlmS/GlmM/GlmU produce UDP-GlcNAc from fructose-6-phosphate, glutamine, acetyl-CoA and UTP through glucosamine-phosphate intermediates.
- MurA transfers the enolpyruvyl group from PEP to UDP-GlcNAc and releases inorganic phosphate.
- MurB reduces the enolpyruvyl intermediate using NADPH and a solvent-derived proton, yielding UDP-MurNAc and NADP+.
- MurC, MurD, MurE and MurF sequentially add L-Ala, D-Glu, the profile-selected diamino acid and D-Ala-D-Ala. Each ligase reaction couples peptide-bond formation to ATP conversion to ADP and inorganic phosphate and requires Mg2+ or Mn2+.
- MraY and MurG form lipid I and lipid II using undecaprenyl carrier; carrier recycling and membrane translocation are separate required operations.

These reaction classes do not, by themselves, provide a fully balanced ionic equation. Before implementation, resolve the exact protonation state of every substrate/product at the configured pH, water/proton participation, metal-bound versus free cofactor conventions, and the actual ATP/ADP/Pi species. Do not derive net H+ or water coefficients by mixing neutral parent formulas with physiological anions.

## Implementation policy

1. The PubChem parent formula is an identity cross-check, not a direct runtime formula where charge is relevant.
2. Every executable material needs exact versioned ID, stereochemical identity, protonation/charge state, formula, stable source identifier and profile scope.
3. Every reaction needs atom/element balance using one consistent ionic convention, plus explicit coproducts and cofactor changes.
4. Unknown species or coefficients remain unresolved and block the route. Never use a placeholder formula, test fixture, D-aspartate alias, or generic ATP product.
5. Add the selected profile's production material definitions only after the source and ionic-state decisions are reviewed; then add the reactions and tests.

## References

- PubChem CID 69507, D-fructose-6-phosphate: https://pubchem.ncbi.nlm.nih.gov/compound/69507
- PubChem CID 440997, D-glucosamine-6-phosphate: https://pubchem.ncbi.nlm.nih.gov/compound/440997
- PubChem CID 440996, N-acetyl-D-glucosamine-6-phosphate: https://pubchem.ncbi.nlm.nih.gov/compound/440996
- PubChem CID 440272, N-acetyl-D-glucosamine-1-phosphate: https://pubchem.ncbi.nlm.nih.gov/compound/440272
- PubChem CID 445675, UDP-N-acetylglucosamine: https://pubchem.ncbi.nlm.nih.gov/compound/445675
- PubChem CID 1005, phosphoenolpyruvate: https://pubchem.ncbi.nlm.nih.gov/compound/1005
- PubChem CID 11006912, UDP-N-acetylmuramic acid: https://pubchem.ncbi.nlm.nih.gov/compound/11006912
- PubChem CID 1549101, meso-diaminopimelate: https://pubchem.ncbi.nlm.nih.gov/compound/1549101
- PubChem CID 5460329, meso-diaminopimelate(2−): https://pubchem.ncbi.nlm.nih.gov/compound/5460329
- PubChem CID 5460362, D-alanyl-D-alanine: https://pubchem.ncbi.nlm.nih.gov/compound/5460362
- PubChem CID 178334435, lipid II with mDAP-containing stem: https://pubchem.ncbi.nlm.nih.gov/compound/178334435
- Barreteau et al. (2008), cytoplasmic steps: https://academic.oup.com/femsre/article/32/2/168/2683919
- EcoSal Plus (2020), peptidoglycan structure, synthesis and regulation: https://journals.asm.org/doi/full/10.1128/ecosalplus.esp-0010-2020

