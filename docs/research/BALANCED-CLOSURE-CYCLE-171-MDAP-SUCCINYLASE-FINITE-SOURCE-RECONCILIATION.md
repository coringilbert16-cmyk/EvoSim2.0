# BCC171 — finite-source reconciliation for the approved mDAP succinylase route

Date: 2026-12-09  
Status: source audit completed; multiple required dependencies remain open  
Scope: first M1 prokaryotic profile's `biosynthesis:mdap:succinylase:v1` route only

## Decision boundary

BCC170 selects the profile-owned succinylase route. This audit maps its required inputs against the existing M1 source and D1–D5 work. It does not create sources, promote synthetic test materials into production chemistry, or make any D6 reaction executable.

The route requires the common LysC → Asd → DapA → DapB sequence and the DapD → succinyl-DAP aminotransferase → DapE → DapF branch. The aminotransferase is one functional role with DapC and ArgD as alternative realizations; neither both enzymes nor a named organism is implied.

## Input-to-source reconciliation

| Required input | Existing M1 evidence | Closure status |
|---|---|---|
| L-aspartate | BCC174 selects finite environmental uptake for the first profile. BCC192/BCC193 define the synthetic 2 nM / 15 nM field and 1.0 nL aqueous patch volume; BCC194 materializes finite exact-version patch stock; BCC198 provides the versioned catalog identity. | **Finite external stock implemented/configurable (2.196e-15 mol total); D4 access remains blocked.** No compatible execution-ready transporter at 2–15 nM. |
| ATP | BCC119 requires a positive explicit T0 ATP reserve. BCC123 demonstrates glucose → lactate + ATP in an integrated D1/D2 test, but its quantities and material chemistry are synthetic. | **Partial.** A reserve gate and mechanism test exist; no production-profile quantity or D6 route budget is established. |
| NADPH | Asd and the approved NADPH-dependent DapB realization consume NADPH. The profile now explicitly pins DapB as `cofactor:nadph`; the NADH-dependent DapB alternative is not selected. BCC2 leaves reducing-equivalent regeneration open. | **Open.** Cofactor realization selected, but no finite NADPH production/regeneration route or pool integration is established. ATP is not a substitute. |
| Pyruvate | BCC2 identifies glucose-derived central-carbon metabolism as a candidate source and names pyruvate as a required intermediate. BCC123's tested D1/D2 endpoint is lactate, not a production-pinned pyruvate supply. | **Open.** No exact production identity, finite allocation or route handoff is established. |
| Succinyl-CoA | The approved route requires it at DapD. Existing source inventory identifies glucose-derived acetyl-CoA as a candidate but does not close a succinyl-CoA production route. | **Open.** No exact material, producer route, finite stock or regeneration path. |
| L-glutamate | BCC130 approves an ATP-coupled GlnPQ-like acquisition direction. BCC137 connects D4 acquisition to D5 MurI conversion, but its source amount, material identity/speciation and ATP coefficient are synthetic test values. DapC/ArgD also consumes L-glutamate as its amino donor. | **Partial.** Mechanism-level acquisition exists; exact M1 stock/route and shared demand allocation across D5, D6 and R3 remain unresolved. |
| Water | The M1 source inventory recognizes the environmental aqueous phase as the water source. BCC146 identifies water as a DapE participant. | **Source class identified.** Exact participant identity/speciation and finite phase/quantity binding must be pinned with the reaction catalog. |

## Required coproduct accounting

The selected sequence must retain all reaction coproducts in the same accounting system. At minimum, curate and assign destinations for CoA, 2-oxoglutarate, succinate, NADP+, ADP and phosphate where present in the exact reaction equations. These are not assumed to be automatically regenerated or harmless waste. Reuse is allowed only through an explicit finite producer/consumer route and ordinary transaction accounting.

## Machinery requirements

The profile needs functional machinery for LysC, Asd, DapA, DapB, DapD, one succinyl-DAP aminotransferase realization (DapC or ArgD), DapE and DapF. This is a functional-role list, not a claim that a particular genome or named organism has been selected. Exact profile capability definitions, catalytic state, capacity/response evidence and replacement support remain open.

## Immediate implementation order

1. Pin exact production material identities for the substrates, intermediates, products and coproducts using one consistent participant convention. Keep the mDAP dizwitterion as a candidate until the profile's pH/speciation convention is explicitly selected; do not silently set pH 7.3.
2. Reconcile L-aspartate, ATP, NADPH, pyruvate, succinyl-CoA and L-glutamate against exact finite T0 stocks or enabled producer/acquisition routes. A missing source is a blocker, not a zero-cost or unlimited pool.
3. The first profile's DapB cofactor realization is approved and profile-pinned as `cofactor:nadph`. Pin exact ionic species for the common spine. Close and balance LysC first with ATP/ADP accounting, then proceed sequentially through Asd, DapA (HTPA product) and DapB (THDPA product). Do not skip an intermediate.
4. Add profile-pinned capability and transformation definitions only when their exact material participants, balances, source dependencies and coproduct destinations are closed.
5. Verify each reaction with finite debit/credit, exact-version resolution, constituent conservation, cofactor/energy effects, stale-snapshot rejection and atomic rollback.

Do not reopen D1–D5 or generalization/adaptive-resolution work. Reuse their verified contracts, but do not treat synthetic integration fixtures as production source inventories.

## Existing project records

- BCC2 — M1 source and precursor candidate inventory.
- BCC119 — positive T0 ATP reserve gate.
- BCC123 — integrated D1/D2 carbon-energy pathway.
- BCC130 — approved M1 D4 source strategy.
- BCC131–133 — demand-derived source-deficit accounting.
- BCC136 — RacD aspartate processing vertical slice.
- BCC137–138 — D4/D5 glutamate and glutamine acquisition vertical slices.
- BCC141 — D6 precursor material/dependency closure audit.
- BCC146 — mDAP biosynthesis dependency manifest.
- BCC170 — approved first-profile succinylase route.

## References

- Hudson et al. (2008), DAP pathway variants and distribution: https://pmc.ncbi.nlm.nih.gov/articles/PMC2347407/
- Rhea RHEA:23776, L-aspartate + ATP → 4-phospho-L-aspartate + ADP: https://www.rhea-db.org/rhea/23776
- Rhea RHEA:24286, 4-phospho-L-aspartate + NADPH + H+ → L-aspartate 4-semialdehyde + phosphate + NADP+: https://www.rhea-db.org/rhea/24286
- Rhea RHEA:11960, succinyl-DAP aminotransferase reaction: https://www.rhea-db.org/rhea/11960
- Rhea RHEA:22608, N-succinyl-DAP hydrolysis: https://www.rhea-db.org/rhea/22608
- Rhea RHEA:34171, DapA HTPA product: https://www.rhea-db.org/rhea/34171
- Rhea RHEA:35331 and RHEA:35323, DapB NADP(H)/NAD(H) variants: https://www.rhea-db.org/rhea/35331 and https://www.rhea-db.org/rhea/35323
- Rhea RHEA:15393, LL-DAP ↔ meso-DAP epimerization: https://www.rhea-db.org/rhea/15393
- UniProt/HAMAP DapD catalytic activity and Rhea RHEA:17325: https://hamap.expasy.org/rule/MF_00811

## Acceptance boundary

This audit establishes which inputs have existing mechanism-level support and which remain finite-source blockers. It does not close exact production chemistry, pH/speciation, source quantities, route flux, enzyme kinetics, executable D6 reactions, MurE or the complete D6-to-D7 pathway.


## BCC172 — DapB NADPH realization approved and profile-pinned

Approval received 2026-12-09. The first M1 profile uses the NADPH-dependent DapB machinery realization.

The implementation adds a distinct profile-versioned target-demand parameter:
- ID: `pg:mdap:dapb-cofactor`
- Kind: `PeptidoglycanDapBCofactor`
- Value: `cofactor:nadph`
- Domain: `PeptidoglycanSupport`

This is deliberately separate from `PeptidoglycanSupplyRoute`: route selection and enzyme cofactor realization are independent profile decisions. The new slot is explicit, evidence-bearing, and unresolved until supplied by a profile declaration. A regression verifies an approved NADPH value is retained by the profile declaration.

The selected biological reaction direction is HTPA + NADPH + H+ → THDPA + NADP+ + H2O. RHEA:35331's master equation is displayed in the reverse orientation; reviewed UniProt DapB annotations identify the reductive conversion of HTPA to THDPA and list the NADP(H)-dependent reaction. NADPH regeneration remains an open finite-source dependency.


## BCC173 — first common-spine reaction identity pinned

RHEA:23776 supplies exact participants for the first common-spine step, LysC:

`L-aspartate + ATP → 4-phospho-L-aspartate + ADP`

The core now defines the exact ChEBI species (L-aspartate CHEBI:29991, ATP CHEBI:30616, 4-phospho-L-aspartate CHEBI:57535, ADP CHEBI:456216) with formulas, formal charges and elemental stoichiometry, plus explicit versioned catalog extension and duplicate rejection tests.

This does not yet permit execution. The production profile still lacks a finite L-aspartate source/stock and a quantitative ATP budget for this route. The canonical Rhea participant species are pinned without selecting a cytosolic pH. Next: close the finite input allocations and profile capability evidence before wiring the LysC transaction.


## BCC174 — approved first-profile L-aspartate source and ATP bootstrap policy

Approval received 2026-12-09.

### L-aspartate source

The first M1 profile will obtain L-aspartate through **finite environmental uptake**. Internal L-aspartate biosynthesis remains a future profile-configurable alternative and is not part of this first D6 implementation.

Implementation constraints:
- The environmental source must be an explicit, finite, profile-pinned stock of the exact L-aspartate material identity already registered for LysC (ChEBI:29991; `material:chebi-29991-l-aspartate`).
- Uptake requires explicit organism acquisition/transport capability and an authorized source-to-organism transfer. A source stock is not automatically intracellular substrate.
- Source debit, organism credit, transport/processing costs, and any coproducts must be accounted for atomically using the existing transaction contracts.
- No amount, concentration, uptake rate, transporter identity, or pH/speciation is inferred by this approval. These remain evidence-backed profile/source values to be pinned before execution.
- The RacD processing test remains a processing test; it is not promoted into evidence of environmental source membership or uptake.

### T0 ATP bootstrap reserve

The first M1 organism begins with a **finite ATP startup reserve** sufficient to activate the complete, required startup sequence and bridge the organism until its ATP-regeneration pathway is operating.

The reserve is not an arbitrary fixed allowance and is not an unlimited energy source. Its quantity must be derived from the actual startup dependency graph:
1. enumerate the functions that must operate before ATP regeneration is available;
2. include the ATP cost of each required startup operation, including acquisition/transport and the first metabolic steps;
3. account for any ATP produced before the regeneration system becomes self-sustaining;
4. size the initial reserve to cover the maximum cumulative startup deficit, with an explicitly declared safety margin;
5. debit every use from the same finite ATP inventory, and demonstrate that the post-bootstrap system can regenerate ATP from finite environmental inputs.

The calculation must use compatible ATP quantity bases and exact material identity. Do not reuse synthetic D1/D2 fixture quantities as production values. Do not count ATP generated after the regeneration handoff as part of the initial reserve. The reserve must not be sized to cover every conceivable future function—only the defined, necessary startup sequence.

### Closure status

This approval fixes the source strategy and reserve-sizing rule; it does **not** yet establish an executable uptake route or a numeric ATP reserve. The remaining implementation evidence is:
- a finite, exact-version environmental L-aspartate stock and source context;
- the first profile's acquisition machinery/capability and atomic uptake contract;
- the required startup dependency/cost inventory and resulting quantitative ATP reserve;
- finite ATP regeneration and its handoff condition.

LysC remains non-executable until its L-aspartate source, ATP allocation and Mg/catalytic capability evidence are all pinned. Do not set pH, invent stocks or quantities, or reopen D1–D5/generalization work.


## BCC175 — environmental dissolved L-aspartate evidence and D4 compatibility

Research follow-up to the approved BCC174 environmental-uptake decision.

### Environmental evidence

Freshwater studies support dissolved free aspartate as a plausible, biologically used environmental amino-acid source:

- Krempaska et al. (2021) measured dissolved free amino acids in the upper epilimnion of Lake Zurich over 14 campaigns. Aspartate was among the consistently important dissolved free amino acids and was disproportionately represented in local high-DFAA samples. Across three tracer campaigns, reported aspartate averaged about 2 nM and reached 12–18 nM in peak samples. The study also found strong centimetre-to-metre scale heterogeneity and cautions against extrapolating its surface-layer observations to the whole water column.
- Horňák et al. (2016) measured total dissolved free amino acids in Lake Zurich at 30–330 nM and found that amino-acid composition varied spatially; aspartate contributed materially to that compositional variability.

These observations establish plausibility and useful scale context, not a universal freshwater concentration or an approved M1 numeric value. They come from specific Lake Zurich sampling periods and conditions. The existing freshwater dataset register also does not approve a representative DFAA estimator or concentration baseline.

### M1 source representation

For the first profile, represent the selected source as **free dissolved L-aspartate in the patch aqueous inventory**, using the exact registered identity material:chebi-29991-l-aspartate, version 1. It belongs to R2 after acquisition. Source presence, free aqueous availability, transport capability and internal ownership remain separate facts.

The evidence supports allowing patch-to-patch variation and localized availability rather than assuming a uniform, unlimited dissolved amino-acid pool. The observed low-nanomolar values are candidates for profile calibration only; no concentration, patch volume, source amount, uptake rate or hotspot frequency is selected by this research note.

### Existing D4 boundary reused

The existing D4AqueousSourceMatch already:
- matches only the exact material ID/version in the patch aqueous-phase inventory;
- excludes non-aqueous phase stock from available uptake;
- caps the match at both finite source stock and derived demand;
- retains unmet demand explicitly; and
- authorizes only a positive acquisition amount within the matched source bound.

This remains a source-inventory authorization, not a transport law or committed transfer. The D4 module explicitly leaves free fraction, activity, transporter compatibility, uptake kinetics and energy coupling as separate evidence gates. BCC175 adds no special L-aspartate transport mechanism and does not convert the existing RacD processing test into uptake evidence.

### Implementation disposition

A focused regression now exercises the existing D4 matcher with the exact L-aspartate catalog identity, a finite aqueous amount, additional non-aqueous stock and a different aqueous material. It verifies that only the exact L-aspartate aqueous amount is matched and that unmet demand remains explicit.

Still required before L-aspartate uptake can execute:
- an approved first-profile concentration/stock and patch-volume binding;
- a profile-owned amino-acid acquisition capability accepting the exact L-aspartate identity;
- its supported transport response and energy-coupling evidence; and
- the atomic patch-debit/R2-credit transaction integration.

### References

- Krempaska, N. et al. (2021), *Spatial microheterogeneity and selective microbial consumption of dissolved free amino acids in an oligomesotrophic lake*, Limnology and Oceanography 66(10):3728–3739. https://doi.org/10.1002/lno.11912
- Horňák, K. et al. (2016), *High-throughput determination of dissolved free amino acids in unconcentrated freshwater by ion-pairing liquid chromatography and mass spectrometry*, Journal of Chromatography A 1440:85–93. https://doi.org/10.1016/j.chroma.2016.02.045


## BCC176 — T0 ATP reserve boundary reconciled to the approved D1/D2 contract

The quantitative reserve must follow the **currently approved operation effects**, not a more detailed glycolysis model that M1 has not selected.

- D1 whole-glucose acquisition has an explicit direct ATP delta of zero.
- The current D2 abstract homolactic conversion consumes zero ATP and credits the approved net +2 ATP per glucose-equivalent extent. This is the narrow approved MVS boundary, not a complete biochemical glycolysis ledger.
- Therefore, do not add an assumed gross 2-ATP investment debit to D2 or require T0 ATP to fund that unmodeled debit. BCC99 explicitly leaves the complete D2 biochemical co-input/cofactor/redox boundary open and forbids expanding the abstract net-yield rule into an assumed full biochemical ledger.
- The initial reserve must cover the maximum cumulative ATP deficit of required operations that actually occur **before the first successful D2 ATP credit**, plus the declared safety margin and positive-reserve gate. Count only explicit, profile-pinned ATP debits and credits in that sequence. An unknown required debit remains a blocker; it is not zero.
- ATP-consuming operations that can validly occur after D2 has begun producing ATP are budgeted against the same growing finite ATP reserve at their execution time. They do not need to be prepaid at T0 unless the dependency order requires them before the first D2 credit.

This keeps the startup reserve sufficient without arbitrarily inflating it or double-counting ATP investment that is absent from the approved D2 abstraction. If a future profile deliberately replaces the abstract D2 operation with a full biochemical reaction, its gross ATP investment and generation must be separately sourced, balanced and approved before the reserve calculation changes.

References: BCC30 §4; BCC119; BCC123; BCC99 §§3–4. The D1/D2 synthetic integration quantities remain test-only and are not production reserve values.


## BCC177 — LysC catalytic magnesium candidate identity

The LysC/aspartokinase reaction uses ATP to phosphorylate L-aspartate. Evidence supports magnesium-bound nucleotide as a plausible catalytic realization:

- The IUBMB EC 2.7.2.4 record confirms the aspartate-kinase reaction identity: ATP + L-aspartate → ADP + 4-phospho-L-aspartate.
- The E. coli aspartokinase III crystallization study reports the enzyme with its natural substrate and Mg-ADP.
- The BRENDA EC 2.7.2.4 evidence record reports Mg2+ as essential for aspartokinase activity in Pseudomonas aeruginosa, with partial replacement by Mn2+ and Fe2+ reported for that enzyme. This is species-specific evidence, not a universal rule for every aspartokinase.

The leading candidate for the first M1 LysC realization is therefore **Mg2+ associated with ATP as MgATP**, with magnesium treated as a retained catalytic cofactor rather than a net-consumed LysC reaction substrate. This is a profile-level candidate, not yet an approved M1 cofactor selection. No Mg2+ concentration, intracellular amount, ATP:Mg ratio, pH-dependent speciation or environmental uptake route is selected.

The core now registers the exact candidate species:
- ChEBI:18420; formula Mg; formal charge +2.
- Material ID: material:chebi-18420-magnesium-2-plus; version 1.
- Explicit versioned material-catalog extension with duplicate-identity rejection.

This catalog addition does not assert that magnesium is present in the patch or founder, does not create a magnesium pool, and does not add Mg2+ as a stoichiometric reactant or product. The first profile still needs an explicit cofactor-realization decision and sufficient available magnesium state before LysC can execute.

References:
- IUBMB EC 2.7.2.4, aspartate kinase reaction: https://iubmb.qmul.ac.uk/enzyme/EC2/7/2/4.html
- Blanco & Viola (2002), *Purification, crystallization and preliminary X-ray analysis of aspartokinase III from Escherichia coli*: https://doi.org/10.1107/s0907444901020728
- BRENDA EC 2.7.2.4, magnesium requirement and metal-ion alternatives: https://www.brenda-enzymes.org/enzyme.php?ecno=2.7.2.4


## Superseding finite-source status — 2026-12-10

This section updates the input-to-source table above against the current M1 implementation and approved BCC192–BCC202 decisions. The historical table is retained as a source audit snapshot; use this section for current status.

| Dependency | Current state | Remaining closure |
|---|---|---|
| L-aspartate | Approved finite external source is now materialized in the 721-patch M1 world: 663 × 2 nM and 58 × 15 nM, 1.0 nL aqueous volume each, total 2.196e-15 mol. Exact ChEBI:29991 version 1 and caller-pinned catalog/configuration/run path exist. | D4 remains disabled. No compatible execution-ready transporter at 2–15 nM. Preserve stock as externally present but inaccessible until evidence closes. |
| Glucose (upstream carbon/energy) | Glucose is the approved initial carbon source class in BCC2. D1→D2 tests prove software transaction flow only, using synthetic fixture materials and quantities. The production M1 world builder currently materializes only L-aspartate; the canonical M1 catalog contains L-aspartate, ATP, 4-phospho-L-aspartate and ADP, not glucose. | Exact production glucose identity/version, finite patch stock/distribution, D1 realizer/response evidence and run-pinned source configuration remain open. |
| ATP / ADP / phosphate | LysC consumes ATP; D2's abstract glucose-equivalent operation credits net +2 ATP. D1 direct ATP effect is zero. The positive T0 reserve rule is established, but no production ATP reserve or full D6 allocation is configured. | Derive the minimum startup reserve from the actual pre-first-D2 dependency sequence; pin exact stock and all LysC/Mur ligase demands. Do not reuse synthetic test quantities. |
| NADPH / NADP+ | Asd and the selected NADPH-dependent DapB realization consume NADPH. DapB cofactor choice is profile-pinned. | No finite NADPH pool, oxPPP execution, glucose allocation, NADPH regeneration capacity or NADP+ disposition is closed. |
| Pyruvate | Required by DapA; glucose-derived central carbon is a candidate source. | No production route, finite quantity, material owner or allocation from the shared carbon source. |
| Succinyl-CoA / CoA | Required by DapD; exact succinyl-CoA identity is catalogued and CoA is a coproduct. | No finite production/source route, quantity, renewal or CoA disposition/reuse route. |
| L-glutamate / 2-oxoglutarate | BCC130 selects ATP-coupled GlnPQ-like source direction; D4/D5 software tests exist with synthetic fixture quantities. DapC consumes glutamate and produces 2-oxoglutarate. | No production M1 environmental glutamate stock, exact source/response law/ATP coefficient, shared demand allocation or coproduct owner. |
| Retained catalytic cofactors | LysC Mg2+, DapC PLP(2−), and DapE Zn2+ identities are profile-selected and exact material identities exist. | No finite pool quantities, occupancy convention, source/acquisition, availability, regeneration or replacement/renewal. |
| Water | The approved 1.0 nL aqueous phase is present in every T0 patch; water is an identified D6 participant. | Bind exact water identity and solvent/phase amount semantics to the selected reaction accounting convention. |
| Coproducts / residuals | Exact identities exist for CoA, 2-oxoglutarate, succinate, NADP+, ADP and phosphate as applicable. | Assign explicit owner, accumulation/reuse or disposition for every product/residual; none may disappear implicitly. |

### Important distinction

The current M1 world is a configured **reference aspartate field**, not a complete chemically populated M1 environment. The current production world builder seeds only the finite L-aspartate field. The canonical material catalog contains four identities (L-aspartate, ATP, 4-phospho-L-aspartate, ADP); catalog membership does not create environmental stock. Glucose, glutamine/glutamate, orthophosphate, magnesium, zinc, and other source inventories are not thereby present.

Issue #66's combined D1–D5 test is an engine integration acceptance using synthetic fixtures. It does not establish production glucose stock, a production D1 uptake realizer, or executable production D4 sources. Therefore D1–D5 software-path verification and production-environment resource closure must remain separate status dimensions.

### Immediate order

1. Extend the finite environmental source manifest from the current L-aspartate-only field to the minimum approved M1 source families, beginning with glucose (carbon/energy), glutamine/glutamate (nitrogen-bearing precursor), and orthophosphate (phosphorus), without assigning quantities absent evidence/approval.
2. Close exact identity/version, finite patch allocation and transport evidence for each selected source. A source class approval is not a stock or a transporter.
3. Reconcile the source set with the actual D6 common spine and succinylase branch. Derive shared allocations for glucose-derived pyruvate, acetyl-CoA/succinyl-CoA and NADPH; do not count one carbon or reducing-equivalent unit twice.
4. Derive the positive T0 ATP reserve and post-D2 allocation from the actual startup dependency graph and approved D2 abstract yield.
5. Only then implement the smallest route operations with exact owners, coproducts, energy/cofactor effects and atomic rollback.
