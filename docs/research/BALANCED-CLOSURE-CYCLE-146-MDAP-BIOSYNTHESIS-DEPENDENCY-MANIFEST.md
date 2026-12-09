# BCC146 — mDAP biosynthesis dependency manifest and pathway-variant gate

Date: 2026-12-08
Status: common precursor route established; organism-specific central branch remains unselected
Scope: first M1 prokaryotic profile's mDAP supply

## Purpose

BCC145 selected meso-diaminopimelate (mDAP) as the first profile's MurE substrate. That choice does not identify the biosynthetic route that supplies it. Prokaryotes use multiple mDAP biosynthesis variants. The simulation must not infer enzyme inventory or reaction sequence from the product identity alone.

This manifest separates the common upstream route from the lineage-dependent conversion of tetrahydrodipicolinate (THDPA) to mDAP.

## Common upstream dependency spine

The reviewed literature describes a common sequence:

1. L-aspartate + ATP → 4-phospho-L-aspartate + ADP (LysC; ATP-dependent phosphorylation).
2. 4-phospho-L-aspartate + NADPH + H+ → L-aspartate 4-semialdehyde + phosphate + NADP+ (Asd; NADPH-dependent reduction).
3. L-aspartate 4-semialdehyde + pyruvate → (2S,4S)-4-hydroxy-2,3,4,5-tetrahydrodipicolinate / HTPA + H2O + H+ (DapA).
4. HTPA + NADPH + H+ → (S)-2,3,4,5-tetrahydrodipicolinate / THDPA + NADP+ + H2O (DapB; one curated realization). DapB also has an NADH-dependent realization; the first profile's cofactor variant must be explicitly selected before execution.

Each step still needs exact ionic participant identities, formula/charge-balanced reaction equations, finite substrates/cofactors, enzyme capability/state, kinetic/capacity evidence, profile material IDs/versions, and atomic transaction tests. The commonality of the route does not make these reactions executable.

## Alternative THDPA-to-mDAP branches

| Variant | Core sequence | Evidence / constraint |
|---|---|---|
| Succinylase | DapD → DapC → DapE → DapF | Widely distributed prokaryotic route; uses succinyl-CoA, L-glutamate-dependent transamination, desuccinylation, then LL-DAP epimerization to meso-DAP |
| Acetylase | Acetyl-protected analogue of the acyl route | Present in a narrower phylogenetic distribution; exact enzyme/material identities require profile evidence |
| DapL aminotransferase | THDPA → LL-DAP via DapL → meso-DAP via DapF | Bypasses the acyl-protection/deprotection steps; distribution is lineage-dependent |
| DapDH dehydrogenase | THDPA → meso-DAP via Ddh/DapDH | A shortened route in selected organisms; requires explicit NADPH/NADP+ and ammonium accounting |

These are alternatives, not interchangeable reactions. The selected profile must declare which route machinery it possesses. A pathway cannot be selected solely because it has fewer steps or is easier to implement.

## Evidence-backed invariants

- The mDAP product is a stereochemically specific meso compound.
- LL-DAP and meso-DAP are distinct material identities; the DapF epimerization step must not be elided where the chosen route requires it.
- D-aspartate is not LL-DAP or mDAP and cannot satisfy the MurE substrate port.
- The shared LysC/Asd/DapA/DapB segment has ATP, NADPH and pyruvate dependencies that must be accounted for explicitly.
- Route-specific cofactors and coproducts (including succinyl-CoA/CoA, glutamate/2-oxoglutarate, NADPH/NADP+, ammonium, water/protons where supported) must be included from the exact curated reaction participants, not guessed from enzyme names.
- mDAP may also be a lysine-biosynthesis intermediate, but M1 must not count a lysine-demand route as a source of peptidoglycan mDAP unless the shared inventory and ownership/availability semantics explicitly support that use.

## Profile decision still required before route implementation

BCC145 settles the MurE chemotype, but not the pathway variant or the named organism/phenotype. Before executable mDAP biosynthesis, the profile must provide evidence for the required enzyme machinery (or explicitly model finite environmental mDAP acquisition), including the presence/absence of DapD/DapC/DapE/DapF, DapL, Ddh and any acetyl-pathway enzymes.

The current project has not selected a named bacterial species or supplied a genome/proteome-derived enzyme manifest. Therefore no one of the four THDPA-to-mDAP variants is selected by this document. Keep the branch configurable and the mDAP source route blocked until the profile evidence exists. Do not seed an unbounded mDAP pool.

## Next implementation sequence

1. Add a profile-owned MesoDiaminopimelate target declaration, separate from universal engine types.
2. Add a profile-owned pathway-variant declaration with an explicit unresolved state; reject route execution while unresolved.
3. Build a source manifest from an approved organism/phenotype evidence set, or explicitly configure finite environmental mDAP acquisition with evidence-backed transporter/availability/energy semantics.
4. Pin exact material identities and reaction participants for the chosen route under a consistent ionic convention.
5. Implement the earliest fully balanced reaction from finite inputs, then connect sequential transactions and adaptive-resolution contracts.
6. Connect the resulting mDAP inventory to MurE only after UDP-MurNAc-tripeptide and MurE chemistry are independently closed.

## References

- Hudson et al. (2008), Biochemical and phylogenetic characterization of a novel diaminopimelate biosynthesis pathway in prokaryotes, Journal of Bacteriology. https://pmc.ncbi.nlm.nih.gov/articles/PMC2347407/
- Hudson et al. (2008), PubMed record and abstract. https://pubmed.ncbi.nlm.nih.gov/18310350/
- L,L-diaminopimelate aminotransferase (DapL): a putative target (2014), Frontiers in Microbiology. https://www.frontiersin.org/journals/microbiology/articles/10.3389/fmicb.2014.00509/full
- Otten et al. (2018), Peptidoglycan in obligate intracellular bacteria, pathway overview. https://pmc.ncbi.nlm.nih.gov/articles/PMC5814848/
- Methanogens with pseudomurein use diaminopimelate aminotransferase in lysine biosynthesis (2008). https://pmc.ncbi.nlm.nih.gov/articles/PMC2424127/

## Acceptance boundary

This manifest closes the product-versus-route distinction and the common/alternative dependency map. It does not close the first profile's enzyme variant, exact material catalog, reaction stoichiometry, finite mDAP source, executable biosynthesis, MurE, D6-to-D7 transfer, or adaptive-resolution migration.

## BCC168 — profile-owned unresolved PG supply-route slot (2026-12-09)

The shared profile target-demand schema now includes `PeptidoglycanSupplyRoute`, valid only in the `PeptidoglycanSupport` domain. It is a profile-versioned scalar descriptor slot and can remain explicitly unresolved without carrying a guessed value. The regression records the approved mDAP chemotype while leaving both exact stem-diamino-acid material identity and supply route unresolved; required-slot assessment reports those gaps rather than treating the profile as execution-ready.

Implementation: [PR #54](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/54), merged as `69a50f0602c42aa84d432f518567681fd833ef81`. Post-merge CI [48353672634](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48353672634) passed formatting, Clippy, workspace tests and GUI checks.

This closes only the representation gap. It does not select the mDAP ionic/speciation form, a biosynthesis variant, an environmental source or an organism enzyme manifest. Those remain profile-specific Gate 1 evidence decisions; no route is executable from an unresolved declaration.


## BCC169 — exact mDAP material candidate recorded (2026-12-09)

The first profile's approved mDAP chemotype now has an exact, source-traceable candidate material identity: the meso-2,6-diaminopimelic-acid dizwitterion (ChEBI:57791; PubChem CID 1549101; formula C7H14N2O4; net formal charge 0; InChIKey GMKMEZVLHJARHF-SYDPRGILSA-N). PubChem's ChEBI-sourced annotation identifies this as the major species at pH 7.3.

The candidate is distinct from meso-DAP(2−) and LL-DAP. The project has not yet pinned a numeric intracellular pH, so this closes the exact identity candidate but does not silently approve pH 7.3 as a profile setting. The production material definition is available at version 1 and can be added to a run-pinned catalog through an explicit catalog extension. It does not establish the supply route or make any D6 reaction executable.

**Next route decision:** choose a finite internal biosynthesis route or an evidence-backed finite environmental acquisition route. For internal synthesis, the succinylase branch is the strongest default candidate because it has the widest reported prokaryotic distribution; it still requires an explicit profile machinery set and finite upstream supplies. DapL, Ddh and acetylase remain alternative profile variants, not interchangeable reactions. No route is selected by this note.

Evidence:
- PubChem/ChEBI mDAP dizwitterion: https://pubchem.ncbi.nlm.nih.gov/compound/1549101
- Bacterial cytoplasmic pH homeostasis: https://pmc.ncbi.nlm.nih.gov/articles/PMC10368375/
- Hudson et al. (2008), DAP pathway variants and distribution: https://pmc.ncbi.nlm.nih.gov/articles/PMC2347407/


## BCC170 — first-profile succinylase route approved (2026-12-09)

The first M1 prokaryotic profile now selects the **succinylase mDAP biosynthesis variant** as its profile-owned supply route:

`biosynthesis:mdap:succinylase:v1`

This is a configurable pathway choice for the first profile only. It does not select a named organism, make the pathway universal, or imply that every reaction is already executable. The profile's `PeptidoglycanSupplyRoute` target-demand slot is the authoritative versioned declaration; an unresolved slot remains non-executable.

### Required functional sequence

- Common upstream spine: LysC → Asd → DapA → DapB, producing THDPA.
- Succinylase branch: DapD → succinylated keto intermediate; one succinyl-DAP aminotransferase activity → N-succinyl-LL-DAP; DapE → LL-DAP; DapF → meso-DAP.

The aminotransferase is one functional machinery role. DapC and ArgD are documented alternative enzyme realizations; the profile must not require both or assume a particular gene without a selected organism/genome. The route declaration selects the pathway variant, not the exact gene-level realization.

### Finite dependency closure still required

Before any reaction is made executable, map each input to an existing finite source or an explicitly approved finite T0 stock. The dependency set is:

- Common spine: L-aspartate, ATP, NADPH, pyruvate.
- Succinylase branch: succinyl-CoA, L-glutamate, water.
- Explicit coproduct/recycling destinations: CoA, 2-oxoglutarate, succinate, NADP+ and ATP-derived products, as required by the exact curated participant equations.

No input is assumed to exist merely because it appears in another pathway or a general pool. In particular, ATP/NADPH availability, succinyl-CoA supply and L-glutamate supply must be reconciled against existing D1–D5 inventories and source routes before implementation. Missing finite sources remain blockers; no hidden source, free cofactor regeneration or unbounded seed is permitted.

The exact participant species and balanced equations must be curated under one explicit ionic convention before reaction definitions are added. The mDAP dizwitterion from BCC169 remains a candidate species; this route decision does not silently set intracellular pH to 7.3.

### Scope and next step

This closes the first-profile pathway-variant decision and the profile declaration test. It does **not** close finite precursor supply, enzyme-state/capacity evidence, exact reaction participant identities, reaction balances, kinetics or atomic execution. The next increment is a bounded dependency-to-source reconciliation against existing D1–D5 work, followed by the earliest fully closed reaction. Do not reopen generalization/adaptive-resolution work or D4/D5.

Evidence for pathway structure and distribution: Hudson et al. (2008), https://pmc.ncbi.nlm.nih.gov/articles/PMC2347407/; Otten et al. (2018), https://pmc.ncbi.nlm.nih.gov/articles/PMC5814848/.


### BCC171 chemistry correction — common-spine intermediates and DapB cofactor

The common-spine sequence above is corrected against the curated Rhea equations. DapA's selected reference product is (2S,4S)-4-hydroxy-2,3,4,5-tetrahydrodipicolinate (HTPA), not the earlier generic L-2,3-dihydrodipicolinate label. DapB then reduces HTPA to THDPA. Curated DapB reactions include both NADP(H)- and NAD(H)-dependent variants; the first profile must pin one enzyme/cofactor realization rather than silently treating NADPH as universal.

Reaction references:
- LysC: RHEA:23776 — https://www.rhea-db.org/rhea/23776
- Asd: RHEA:24286 — https://www.rhea-db.org/rhea/24286
- DapA: RHEA:34171 — https://www.rhea-db.org/rhea/34171
- DapB NADP(H)-dependent: RHEA:35331 — https://www.rhea-db.org/rhea/35331
- DapB NAD(H)-dependent alternative: RHEA:35323 — https://www.rhea-db.org/rhea/35323


### BCC171 — explicit first-profile DapB cofactor selection

The first profile now separately pins the DapB cofactor realization in the profile-versioned target-demand declaration:

- Parameter: `pg:mdap:dapb-cofactor`
- Kind: `PeptidoglycanDapBCofactor`
- Approved value: `cofactor:nadph`
- Evidence reference: RHEA:35331, used in the biological reductase direction HTPA + NADPH + H+ → THDPA + NADP+ + H2O.

This is a profile-owned machinery realization, separate from the succinylase route variant. It does not establish a finite NADPH regeneration source or pool quantity. NADPH remains a finite dependency that must be supplied and accounted for. The NADH-dependent alternative remains available for other profiles; it is not selected for this one.

The Rhea reaction page presents its master equation in the opposite orientation; the selected DapB enzyme activity is the reductive HTPA-to-THDPA direction. See https://www.rhea-db.org/rhea/35331 and reviewed UniProt DapB catalytic annotations at https://www.uniprot.org/uniprot/P58209.

## BCC178 — first-profile LysC magnesium cofactor approved (2026-12-09)

The first M1 profile selects magnesium(2+) as the **retained catalytic cofactor** for its LysC/aspartokinase realization:

- Target-demand parameter: `pg:lys-c:cofactor`
- Kind: `PeptidoglycanLysCCofactor`
- Domain: `PeptidoglycanSupport`
- Approved descriptor: `cofactor:mg2+`
- Exact material identity: `material:chebi-18420-magnesium-2-plus`, version 1 (ChEBI:18420).

This is a profile-owned cofactor choice, not a net reaction participant or consumed stoichiometric input. It does not establish a magnesium pool, catalytic quantity, ATP:Mg ratio, pH-dependent speciation, environmental concentration, uptake route, or executable LysC kinetics. Those remain separate evidence and supply gates. The profile declaration records the approved choice without inventing any of those values.

