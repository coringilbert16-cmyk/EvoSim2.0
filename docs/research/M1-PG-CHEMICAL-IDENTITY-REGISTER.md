# M1 PG chemical identity register — candidate species and profile gates

Date: 2026-12-08  
Status: reaction identities and formal balances resolved for GlmS/GlmM/GlmU; production pathway still not execution-ready  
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


## Resolved Glm reaction species — one Rhea ionic convention

The following four reactions now have source-curated participants with explicit formulae and formal charges. These are reaction participants from Rhea/CHEBI records, not a claim that each species is the sole dominant form at every intracellular pH. They establish a self-consistent reaction equation convention for this selected chemistry; a profile must still pin its pH/speciation mapping and exact material IDs.

| Step | Reaction (forward direction) | Evidence |
|---|---|---|
| GlmS / EC 2.6.1.16 | D-fructose-6-phosphate + L-glutamine → D-glucosamine-6-phosphate + L-glutamate | RHEA:13238 |
| GlmM / EC 5.4.2.10 | α-D-glucosamine-1-phosphate ⇌ D-glucosamine-6-phosphate | RHEA:23424 |
| GlmU acetyltransferase / EC 2.3.1.157 | α-D-glucosamine-1-phosphate + acetyl-CoA → N-acetyl-α-D-glucosamine-1-phosphate + CoA + H⁺ | RHEA:13725 |
| GlmU uridyltransferase / EC 2.7.7.23 | N-acetyl-α-D-glucosamine-1-phosphate + UTP + H⁺ → UDP-N-acetyl-α-D-glucosamine + diphosphate | RHEA:13509 |

### Exact species identities and balance checks

| Species | ChEBI | Formula | Formal charge |
|---|---:|---|---:|
| D-fructose-6-phosphate | 61527 | C6H11O9P | −2 |
| L-glutamine | 58359 | C5H10N2O3 | 0 |
| D-glucosamine-6-phosphate | 58725 | C6H13NO8P | −1 |
| L-glutamate | 29985 | C5H8NO4 | −1 |
| α-D-glucosamine-1-phosphate | 58516 | C6H13NO8P | −1 |
| acetyl-CoA | 57288 | C23H34N7O17P3S | −4 |
| N-acetyl-α-D-glucosamine-1-phosphate | 57776 | C8H14NO9P | −2 |
| CoA | 57287 | C21H32N7O16P3S | −4 |
| proton | 15378 | H | +1 |
| UTP | 46398 | C9H11N2O15P3 | −4 |
| UDP-N-acetyl-α-D-glucosamine | 57705 | C17H25N3O17P2 | −2 |
| diphosphate | 33019 | HO7P2 | −3 |

Balance checks using these exact participant records:
- **GlmS:** both sides C11H21N2O12P; total charge −2 on each side.
- **GlmM:** both sides C6H13NO8P; total charge −1 on each side.
- **GlmU acetyltransferase:** both sides C29H47N8O25P4S; total charge −5 on each side.
- **GlmU uridyltransferase:** both sides C17H26N3O24P4; total charge −5 on each side.

These checks are exact atom-count and formal-charge comparisons of the cited Rhea participant records. They do not account for enzyme-bound species, ionic-strength effects, Mg/Co binding, or equilibrium distributions beyond the selected curated species.

### GlmM catalytic-state blocker

GlmM's net mutase reaction is chemically balanced without net ATP or phosphate consumption. That does **not** establish that the enzyme is ready to catalyze it. The E. coli enzyme is active in a phosphorylated form and proceeds through a glucosamine-1,6-bisphosphate intermediate. The cited mechanistic work reports in-vitro autophosphorylation with ATP and a divalent cation, while noting that the in-vivo initial phosphorylation mechanism remains unresolved. Therefore the M1 route must not treat GlmM as an automatically available catalyst. The approved M1 founder model may seed the active phosphorylated GlmM machinery state at T0 with explicit provenance; this avoids inventing a post-T0 activation reaction. The enzyme's catalytic phosphate-transfer cycle is internal to the mutase mechanism, so the net GlmM substrate reaction remains phosphate-neutral. What remains required is an explicit founder machinery-state declaration and evidence that the enzyme returns to its active phosphorylated state during turnover, plus ordinary D8 replacement/repair if that machinery is damaged or lost. The in-vivo mechanism that establishes the initial active state before T0 is outside the modeled prehistory and must not be fabricated.

### What this closes — and what it does not

- **Closed at reaction-identity level:** exact Rhea participant identities, elemental formulae, formal charges and net stoichiometric balance for GlmS, GlmM and both GlmU activities.
- **Still open:** production material IDs/versions; intracellular pH and species mapping; GlmM catalytic phosphorylation provenance; Mg2+ availability/occupancy and GlmU cofactor state; kinetic laws and capacities; finite source routes for F6P, glutamine, acetyl-CoA and UTP; coproduct sinks/retention for glutamate, CoA, H+ and diphosphate.
- **Not implemented:** no production catalog entries, transformation definitions, inventory transfers or executable Glm pathway are claimed by this register.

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

## BCC144 — production Glm species catalog implementation

The Rust core now has `crates/evosim-core/src/pg_chemistry.rs`, which defines the 12 exact Glm-route participant species as production `MaterialDefinition` records. Each record pins a stable ChEBI identity, formula, formal charge and elemental stoichiometry. The species are not neutral-parent aliases. The module exposes an immutable Glm-only catalog and an explicit extension function that adds these species to an existing production material catalog under a caller-supplied new catalog version. Duplicate material ID/version pairs are rejected; the base catalog is not mutated.

The code includes regression tests for exact identity/formula/charge metadata, exact-version resolution, catalog extension and duplicate rejection. These tests are authored; execution/CI status is tracked separately.

This closes the production material-identity representation gap for the four Glm reactions. It does not yet pin a profile intracellular pH/speciation model, instantiate the combined catalog in a production run configuration, add Glm transformation definitions, or establish finite source/coproduct routes. The module deliberately does not claim reaction execution.
\n\n## BCC145 — mDAP chemotype selected for first M1 prokaryotic profile\n\nThe first profile's MurE diamino-acid branch is now user-approved as **meso-2,6-diaminopimelate (mDAP)**. This supersedes the undecided branch selection for this profile only; L-lysine remains a supported alternative for other profiles.\n\nThe identity register already distinguishes PubChem CID 1549101 (parent formula C7H14N2O4) from CID 5460329 (C7H12N2O4²−). Neither record alone settles the configured intracellular species. Before adding mDAP to a production catalog, pin the profile's ionic/speciation convention and exact material ID/version, then independently validate the chosen formula/charge and its reaction participants under the same convention.\n\n**Supply blocker:** no finite mDAP environmental acquisition or complete biosynthetic route is yet established. D-aspartate is not a substitute and must not satisfy MurE demand. MurE remains non-executable until both mDAP supply and the complete upstream UDP-MurNAc-tripeptide reaction context are closed. See [BCC145](BALANCED-CLOSURE-CYCLE-145-APPROVED-MDAP-PROKARYOTIC-PROFILE-DECISION.md).\n

## BCC169 — exact candidate identity for the mDAP MurE substrate

The exact stereochemical candidate for the first profile's approved mDAP chemotype is the **meso-2,6-diaminopimelic-acid dizwitterion**:

- ChEBI: CHEBI:57791
- PubChem: CID 1549101
- IUPAC: (2S,6R)-2,6-bis(azaniumyl)heptanedioate
- Formula: C7H14N2O4
- Net formal charge: 0
- InChIKey: GMKMEZVLHJARHF-SYDPRGILSA-N
- PubChem SMILES: `C(C[C@H](C(=O)[O-])[NH3+])C[C@@H](C(=O)[O-])[NH3+]`

PubChem's ChEBI-sourced annotation identifies this dizwitterionic species as the major form at pH 7.3. That makes it the strongest current candidate for a near-neutral cytosolic convention. A recent bacterial physicochemical-homeostasis review describes internal pH in many cell types as being maintained around 7.0–7.5. The project has **not** yet selected a numeric intracellular pH, so the species is recorded as an exact candidate rather than silently treating pH 7.3 as an approved profile setting.

This candidate must not be conflated with:
- meso-DAP(2−), ChEBI:30308 / PubChem CID 5460329, formula C7H12N2O4, charge −2;
- LL-DAP, which is a distinct stereoisomer and an intermediate in some biosynthetic variants;
- D-aspartate, which is not a diamino-acid substitute.

The core now exposes a version-1 chemically defined material candidate, `material:chebi-57791-meso-dap-dizwitterion`, with the exact formula, charge, stereochemical name, ChEBI/PubChem identifiers and InChIKey. Catalog extension is explicit and versioned; duplicate identities are rejected. This adds the chemical identity only. It does not select the profile's pH, biosynthetic variant, enzyme inventory, finite precursor source or executable MurE route.

Evidence:
- PubChem CID 1549101 / ChEBI CHEBI:57791: https://pubchem.ncbi.nlm.nih.gov/compound/1549101
- PubChem CID 5460329 / ChEBI CHEBI:30308: https://pubchem.ncbi.nlm.nih.gov/compound/5460329
- Poolman (2023), *Physicochemical homeostasis in bacteria*: https://pmc.ncbi.nlm.nih.gov/articles/PMC10368375/


## BCC173 — exact LysC common-spine participant identities

The first common-spine reaction is pinned to the exact ChEBI participant identities in RHEA:23776:

| Participant | ChEBI | Formula | Formal charge | Material ID |
|---|---:|---|---:|---|
| L-aspartate | 29991 | C4H6NO4 | −1 | `material:chebi-29991-l-aspartate` |
| ATP | 30616 | C10H12N5O13P3 | −4 | `material:chebi-30616-atp` |
| 4-phospho-L-aspartate | 57535 | C4H6NO7P | −2 | `material:chebi-57535-4-phospho-l-aspartate` |
| ADP | 456216 | C10H12N5O10P2 | −3 | `material:chebi-456216-adp` |

The curated reaction is:

`L-aspartate + ATP → 4-phospho-L-aspartate + ADP`

The participant formulas and charges conserve atoms and net charge. The core now exposes these as version-1 chemically defined material records and an explicit catalog-extension function. Catalog extension is non-mutating, version-pinned and rejects duplicate identities.

These are the canonical ionic participants of the curated reaction, not a declaration that they are the only species present at every pH. No profile pH is selected. This identity increment does not make LysC executable: finite L-aspartate source membership/stock, ATP bootstrap allocation, Mg/catalytic capability evidence, reaction transaction wiring and quantitative feasibility remain open.

Evidence: RHEA:23776, https://www.rhea-db.org/rhea/23776.

## BCC179 — exact Asd, DapA and DapB common-spine identities

The next three reactions in the selected mDAP succinylase common spine now have exact participant identities, formulae and formal charges registered from Rhea/ChEBI. The proton participant reuses the existing Glm catalog definition `material:chebi-15378-proton`; it is not duplicated.

| Participant | ChEBI | Formula | Formal charge | Material ID |
|---|---:|---|---:|---|
| NADPH | 57783 | C21H26N7O17P3 | −4 | `material:chebi-57783-nadph` |
| L-aspartate 4-semialdehyde | 537519 | C4H7NO3 | 0 | `material:chebi-537519-l-aspartate-4-semialdehyde` |
| phosphate | 43474 | HO4P | −2 | `material:chebi-43474-phosphate` |
| NADP+ | 58349 | C21H25N7O17P3 | −3 | `material:chebi-58349-nadp-plus` |
| pyruvate | 15361 | C3H3O3 | −1 | `material:chebi-15361-pyruvate` |
| (2S,4S)-4-hydroxy-2,3,4,5-tetrahydrodipicolinate (HTPA) | 67139 | C7H7NO5 | −2 | `material:chebi-67139-htpa` |
| water | 15377 | H2O | 0 | `material:chebi-15377-water` |
| (S)-2,3,4,5-tetrahydrodipicolinate (THDPA) | 16845 | C7H7NO4 | −2 | `material:chebi-16845-s-tetrahydrodipicolinate` |

The selected biological reaction directions are:

1. **Asd / RHEA:24286:** 4-phospho-L-aspartate + NADPH + H+ → L-aspartate 4-semialdehyde + phosphate + NADP+.
2. **DapA / RHEA:34171:** L-aspartate 4-semialdehyde + pyruvate → HTPA + H2O + H+.
3. **DapB:** HTPA + NADPH + H+ → THDPA + NADP+ + H2O. RHEA:35331 displays the reverse direction; the biological reductase direction is selected from the DapB enzyme evidence and remains distinct from the database master orientation.

Formula and formal-charge balance tests now cover all three directions. The core exposes the eight additional version-1 material definitions through an explicit catalog extension layered after the existing Glm and LysC identities. Duplicate identities are rejected.

This closes participant identity and reaction-balance evidence only. It does not make the reactions executable, establish kinetics/capacity, supply NADPH regeneration, or create finite precursor stocks. No profile pH or intracellular speciation distribution is selected.

Evidence:
- RHEA:24286, aspartate-semialdehyde dehydrogenase: https://www.rhea-db.org/rhea/24286
- RHEA:34171, 4-hydroxy-tetrahydrodipicolinate synthase: https://www.rhea-db.org/rhea/34171
- RHEA:35331, 4-hydroxy-tetrahydrodipicolinate reductase: https://www.rhea-db.org/rhea/35331
- UniProt DapB enzyme records supporting the NADPH-dependent reductase realization: https://www.uniprot.org/uniprot/O86836

## BCC180 — approved oxidative pentose phosphate NADPH regeneration route

The first M1 profile now selects the **oxidative pentose phosphate pathway (oxPPP)** as its NADPH regeneration route for the selected mDAP succinylase pathway. This is a profile-owned route choice, not a universal engine pathway.

Profile declaration:
- Parameter: `pg:mdap:nadph-regeneration-route`
- Kind: `PeptidoglycanNadphRegenerationRoute`
- Domain: `PeptidoglycanSupport`
- Approved descriptor: `route:oxidative-pentose-phosphate`

The selected oxidative sequence is the three-step core:

1. **Zwf / glucose-6-phosphate dehydrogenase — RHEA:15844:** D-glucose 6-phosphate + NADP+ → 6-phospho-D-glucono-1,5-lactone + NADPH + H+.
2. **Pgl / 6-phosphogluconolactonase — RHEA:12557:** 6-phospho-D-glucono-1,5-lactone + H2O → 6-phospho-D-gluconate + H+.
3. **Gnd / 6-phosphogluconate dehydrogenase — RHEA:10116:** 6-phospho-D-gluconate + NADP+ → D-ribulose 5-phosphate + CO2 + NADPH.

The combined oxidative sequence therefore consumes one glucose-6-phosphate, two NADP+, and one water; it produces one D-ribulose-5-phosphate, one CO2, two NADPH, and two protons. Both NADP(H) species are reused from the existing common-spine catalog rather than duplicated.

New exact version-1 identities registered:
| Participant | ChEBI | Formula | Formal charge | Material ID |
|---|---:|---|---:|---|
| D-glucose 6-phosphate | 61548 | C6H11O9P | −2 | `material:chebi-61548-d-glucose-6-phosphate` |
| 6-phospho-D-glucono-1,5-lactone | 57955 | C6H9O9P | −2 | `material:chebi-57955-6-phospho-d-glucono-1-5-lactone` |
| 6-phospho-D-gluconate | 58759 | C6H10O10P | −3 | `material:chebi-58759-6-phospho-d-gluconate` |
| D-ribulose 5-phosphate | 58121 | C5H9O8P | −2 | `material:chebi-58121-d-ribulose-5-phosphate` |
| carbon dioxide | 16526 | CO2 | 0 | `material:chebi-16526-carbon-dioxide` |

Formula and formal-charge balance regressions cover Zwf, Pgl, Gnd and the combined oxidative sequence. Catalog tests verify the exact species versions, reuse of existing NADP(H)/water/proton definitions, and duplicate rejection.

**Still unresolved before oxPPP can execute:** a finite source and acquisition route for glucose-6-phosphate; a finite NADP+ pool or biosynthesis/replenishment route; enzyme machinery/capacity and operating conditions. NADPH remains a finite recyclable pool, not a free source. The route produces ribulose-5-phosphate and CO2 as accounted outputs; downstream ribulose-phosphate use is not prescribed. This does not alter the approved D2 abstract homolactic ATP boundary or imply that D2 supplies glucose-6-phosphate.

Evidence:
- RHEA:15844, Zwf: https://www.rhea-db.org/rhea/15844
- RHEA:12557, Pgl: https://www.rhea-db.org/rhea/12557
- RHEA:10116, Gnd: https://www.rhea-db.org/rhea/10116
- Bacterial NADPH-generation review (oxPPP as a major source; alternative routes are species/context-dependent): https://pmc.ncbi.nlm.nih.gov/articles/PMC4518329/
- EcoSal Plus pathway review: https://journals.asm.org/doi/full/10.1128/ecosalplus.3.5.1



## BCC181 — approved glucokinase entry to the oxPPP glucose-6-phosphate pool

The first M1 profile selects an ATP-dependent **glucokinase** step to convert D1-acquired whole glucose into the glucose-6-phosphate required by the approved oxPPP NADPH-regeneration route.

Profile declaration:
- Parameter: `pg:mdap:g6p-entry-route`
- Kind: `PeptidoglycanG6pEntryRoute`
- Domain: `PeptidoglycanSupport`
- Approved descriptor: `route:atp-dependent-glucokinase`

Selected reaction (RHEA:17825):
`D-glucose + ATP → D-glucose 6-phosphate + ADP + H+`

Exact participants:
| Participant | ChEBI | Formula | Formal charge | Material ID |
|---|---:|---|---:|---|
| D-glucose | 4167 | C6H12O6 | 0 | `material:glucose` (existing D1 identity) |
| ATP | 30616 | C10H12N5O13P3 | −4 | `material:chebi-30616-atp` |
| D-glucose 6-phosphate | 61548 | C6H11O9P | −2 | `material:chebi-61548-d-glucose-6-phosphate` |
| ADP | 456216 | C10H12N5O10P2 | −3 | `material:chebi-456216-adp` |
| proton | 15378 | H | +1 | `material:chebi-15378-proton` |

The reaction is balanced: both sides contain C16H24N5O19P3 and net charge −4. The ATP debit is one ATP per glucose phosphorylated, with one ADP and one proton accounted as products.

The D-glucose production identity is deliberately registered under the existing D1 material ID/version (`material:glucose`, version 1). This refines the identity of the already-acquired whole-glucose inventory; it does not create a second glucose source, duplicate stock, or change D1's passive, identity-preserving uptake. PTS/group translocation is not selected.

The glucose-6-phosphate product reuses the exact identity already registered for oxPPP. ATP, ADP and proton likewise reuse the existing catalog entries. No new copies of those materials are introduced.

**Boundary:** this increment selects and registers the entry chemistry and its stoichiometric ATP debit. It does not make glucokinase executable by itself. Finite D1 glucose acquisition remains governed by the existing D1 source and uptake gates; ATP must be available in the shared finite ATP pool at the point of conversion. The D2 abstract homolactic +2 ATP boundary is unchanged, and a glucose molecule allocated to glucokinase/oxPPP cannot also be spent by D2. Enzyme machinery, operating conditions, quantitative flux and atomic runtime execution remain separate implementation gates.

Evidence:
- RHEA:17825, glucokinase reaction and exact participant identities: https://www.rhea-db.org/rhea/17825
- ChEBI:4167, D-glucose: https://www.ebi.ac.uk/chebi/searchId.do?chebiId=CHEBI:4167


## BCC182 — mDAP succinylase participant identities

The first-profile mDAP branch now has exact version-1 ChEBI participant definitions for the DapD–DapF succinylase steps in `crates/evosim-core/src/pg_chemistry.rs`. The new species are succinyl-CoA (CHEBI:57292), N-succinyl-2-amino-6-oxoheptanedioate (CHEBI:15685), 2-oxoglutarate (CHEBI:16810), N-succinyl-LL-DAP (CHEBI:58087), LL-DAP (CHEBI:57609), and succinate (CHEBI:30031). Existing THDPA (CHEBI:16845), CoA (CHEBI:57287), water (CHEBI:15377), L-glutamate (CHEBI:29985), and meso-DAP (CHEBI:57791) are reused.

Formula and formal-charge regression tests cover DapD (RHEA:17325), DapC (RHEA:11960, with the route operating in the reverse direction of the Rhea master equation), DapE (RHEA:22608), and DapF (RHEA:15393). The profile target-demand regression binds ChEBI:57791 at material version 1 and the approved succinylase route, but deliberately leaves the required amount unresolved. This is still reaction participant identity/balance and profile-binding evidence only. It does not make the pathway executable or establish finite sources, enzyme machinery, PLP/Zn2+ pool renewal and occupancy, kinetics, pH distribution or runtime flux.


## BCC183 — DapC retained PLP cofactor

The first-profile DapC aminotransferase now has a profile-owned retained PLP(2-) cofactor decision (ChEBI:597326; C8H8NO6P; charge −2). Its exact material/version is bound in the target-demand contract and checked against the catalog. This is not a net reaction debit. PLP pool quantity, source, renewal and enzyme turnover remain open. See BCC183.

## BCC184 — DapE retained zinc cofactor

The first profile selects Zn2+ (ChEBI:29105; formula Zn; charge +2) as DapE's retained catalytic metal identity. The exact version-1 material is catalogued and bound in the profile target-demand contract. Co2+ remains an alternative-profile option. Metal occupancy (one versus two ions), finite pool, source and replenishment remain unresolved. See BCC184.
