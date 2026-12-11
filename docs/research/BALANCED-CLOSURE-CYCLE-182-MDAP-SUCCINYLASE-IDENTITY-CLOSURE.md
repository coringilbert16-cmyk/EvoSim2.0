# BCC182 — first-profile mDAP succinylase participant identity closure

Date: 2026-12-10  
Status: DapD–DapF participant identities and net reaction balances implemented; D6 remains non-executable  
Scope: first M1 profile's mDAP biosynthesis branch only

## Decision carried forward

BCC145 selects meso-2,6-diaminopimelate (mDAP) at the MurE diamino-acid position for the first profile. The selection is profile-owned; it does not select a named bacterial species, a universal envelope, or a particular cross-link architecture. The earlier AUD-126 L-lysine/D-aspartate-bridge reference is superseded for this first profile. D-aspartate remains a separate D5 product and cannot satisfy the MurE mDAP substrate.

The first profile's existing DAP route direction is the **succinylase pathway**. It is a four-step sequence from tetrahydrodipicolinate (THDPA) to mDAP:
1. DapD: THDPA + succinyl-CoA + water → N-succinyl-2-amino-6-oxoheptanedioate + CoA.
2. DapC: N-succinyl-2-amino-6-oxoheptanedioate + L-glutamate → N-succinyl-LL-DAP + 2-oxoglutarate (the route direction is the reverse of Rhea:11960's displayed equation, so it consumes the DapD keto product).
3. DapE: N-succinyl-LL-DAP + water → LL-DAP + succinate.
4. DapF: LL-DAP → meso-DAP.

The DapC pathway description is grounded by the Rhea:11960 equation and its linked primary literature; the DapD, DapE and DapF reactions are represented by Rhea:17325, Rhea:22608 and Rhea:15393 respectively. The route order is therefore DapD → DapC → DapE → DapF, with DapC operating in the reverse direction of the Rhea master equation.

## Production species added

`crates/evosim-core/src/pg_chemistry.rs` now provides `dap_succinylase_chemical_species()` and `extend_material_catalog_with_dap_succinylase()`.

Six new exact version-1 ChEBI participants are registered:

| Participant | ChEBI | Formula | Formal charge |
|---|---:|---|---:|
| Succinyl-CoA | 57292 | C25H35N7O19P3S | −5 |
| N-succinyl-2-amino-6-oxoheptanedioate | 15685 | C11H12NO8 | −3 |
| 2-oxoglutarate | 16810 | C5H4O5 | −2 |
| N-succinyl-(2S,6S)-2,6-diaminopimelate | 58087 | C11H16N2O7 | −2 |
| (2S,6S)-2,6-diaminopimelate (LL-DAP) | 57609 | C7H14N2O4 | 0 |
| Succinate | 30031 | C4H4O4 | −2 |

Existing exact catalog entries are reused for THDPA (ChEBI:16845), CoA (57287), water (15377), L-glutamate (29985), and the selected mDAP dizwitterion (57791). Catalog extension rejects duplicate definitions and does not mutate the base catalog.

## Verification added

- Exact ChEBI identity, formula, charge and version checks for all six new species.
- Formula and formal-charge balance regressions for DapD, DapC, DapE and DapF.
- Catalog composition test proving that shared species are reused and duplicate IDs reject.
- The selected mDAP product is explicitly resolved to ChEBI:57791, distinct from LL-DAP (ChEBI:57609).
- The first-profile target-demand regression binds the approved mDAP chemotype, succinylase route and exact mDAP material/version to the profile manifest while leaving the required amount explicitly unresolved.

## Explicit blockers — no reaction execution claimed

1. **Finite precursor supply:** L-aspartate and pyruvate must enter through finite, profile-pinned source routes. The upstream LysC/Asd/DapA/DapB participant identities do not establish those stocks or their transport.
2. **ATP budget:** LysC and later MurC–MurF ligases have ATP requirements. The first profile's quantitative T0 ATP reserve and allocation remain unresolved; do not infer ATP quantities from the D2 abstraction.
3. **Redox supply:** the selected oxPPP route and glucokinase entry identities exist, but finite NADP(H) availability, glucose allocation, operating capacity and executable reactions remain separate gates.
4. **Succinyl-CoA supply:** DapD requires finite succinyl-CoA and produces CoA. Its production/replenishment route and shared carbon/energy allocation are not closed.
5. **Transamination support:** DapC uses 2-oxoglutarate and L-glutamate. BCC183 selects its retained PLP(2-) cofactor identity; finite PLP pool/renewal and finite substrate/co-product availability are not declared executable.
6. **DapE metal support:** the enzyme is metal-activated in characterized systems, but BCC184 selects Zn2+ as the first-profile metal identity; occupancy and pool remain unresolved. Do not reuse the LysC Mg2+ choice as evidence for DapE.
7. **DapF and catalytic machinery:** no DapD–DapF capability/turnover or catalytic-state renewal contracts are yet wired into the profile.
8. **Downstream precursor assembly:** MurE requires the complete UDP-MurNAc-tripeptide context, exact ATP→ADP+Pi reaction, divalent-cation dependency and complete products. MurF, lipid I/II, carrier recycling, translocation, D7 assembly and D8 renewal remain open.
9. **Speciation:** the ChEBI/Rhea participant set is a consistent curated reaction convention. It does not define a complete intracellular pH/speciation distribution for the organism.

The new code is a **material-identity and reaction-balance increment only**. It does not add transformation definitions, kinetics, capability, quantities, hidden seed stocks, ATP costs, metal occupancy, or runtime transactions.

## Follow-on implementation — profile-pinnable NADPH regeneration route

PR #107 now adds four typed pathway definitions for the selected glucose-entry / oxidative pentose-phosphate candidate:

1. Glucokinase: organism R6 glucose + ATP → glucose-6-phosphate + ADP + H+.
2. ZWF: glucose-6-phosphate + NADP+ → 6-phosphoglucono-1,5-lactone + NADPH + H+.
3. PGL: 6-phosphoglucono-1,5-lactone + water → 6-phosphogluconate + H+.
4. GND: 6-phosphogluconate + NADP+ → ribulose-5-phosphate + CO2 + NADPH.

The definitions pin three intermediate handoffs and resolve every material port against the canonical M1 identity catalog. Glucokinase's ATP debit is represented through the shared per-extent ATP contract; glucose is consumed from the organism's usable-carbohydrate (R6) pool. The two oxidative dehydrogenase steps each return NADPH to the cytosolic-solute owner.

This is a profile-pinnable pathway-definition increment. It does not seed glucose-6-phosphate, NADP+, NADPH or any other pool; select numeric flux/capacity; connect D2 carbon allocation; establish enzyme machinery; or execute transactions. Profile inclusion is the explicit route-selection boundary, and finite pools remain required. The oxidative branch is not a free source of reducing power: it consumes finite glucose-6-phosphate and NADP+ and returns finite NADPH, NADP(H) balance must be preserved by downstream use, and carbon exits as ribulose-5-phosphate / CO2.

## Sources

- Rhea:17325, DapD reaction: https://www.rhea-db.org/rhea/17325
- Rhea:11960, DapC transaminase reaction: https://www.rhea-db.org/rhea/11960
- Rhea:22608, DapE desuccinylase reaction: https://www.rhea-db.org/rhea/22608
- Rhea:15393, DapF epimerase reaction: https://www.rhea-db.org/rhea/15393
- UniProt reviewed E. coli DapD: https://www.uniprot.org/uniprot/P0A9D8
- UniProt reviewed E. coli DapE: https://www.uniprot.org/uniprotkb/P0AED7/entry
- Fuchs et al. (2000), characterization of the DapC succinylase-pathway transaminase: https://journals.asm.org/doi/full/10.1128/jb.182.13.3626-3631.2000
- BCC141 D6 dependency audit and BCC145 profile decision remain governing constraints.
