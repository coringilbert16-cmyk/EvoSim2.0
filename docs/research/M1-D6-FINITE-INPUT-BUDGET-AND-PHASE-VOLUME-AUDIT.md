# M1 D6 — finite-input budget and phase-volume audit

Date: 2026-12-10  
Status: dependency inventory established; numeric finite budget and D6 execution remain blocked. Historical geometry/phase-volume assumptions below are superseded by the 2026-12-10 decision update at the end of this file.  
Scope: first-profile mDAP succinylase route and its upstream common spine only

## Purpose

This record consolidates the current D6 material, source, cofactor, energy and phase-volume dependencies after BCC182–BCC187. It is an audit ledger, not a new biological decision. It assigns no concentrations, stocks, stoichiometric coefficients, kinetic values, enzyme capacities or ATP/NADPH yields.

The selected first-profile target remains mDAP-based peptidoglycan (BCC145), using the succinylase route (BCC182). D6 remains non-executable.

## Fixed geometry and environmental evidence

- BCC186 approves first-profile hex centre spacing (d=100\,\mu m) and effective depth (h=100\,\mu m).
- The regular-hex geometric capacity is (V_g=0.866025\,nL) per patch.
- BCC185 uses Lake Zurich, Switzerland, L-aspartate evidence: approximately 2 nM background and 12–18 nM localized peaks. Finite amount remains (n=C\times V_{aq}), with (V_{aq}) unresolved.
- BCC187's original Lake County TSS/NVSS numbers were from Lake Zurich, Illinois, not the Swiss lake. They are non-transferable and excluded from M1 calibration.
- Swiss Lake Zurich particle evidence (Pronk et al. 2006) establishes qualitative clay-particle presence/Al-Si diversity and aggregation, not bulk mineral mass fractions or a usable suspended-solids stock. Wieland et al. 2001 concerns settling-particle composition/flux, not baseline suspended concentration.
- Therefore mineral solid loading, mineralogical split, particle density/size distribution and patch allocation remain unresolved. No aqueous volume may be calculated from the Illinois reports or from settling-trap fluxes.

## Finite-input and coproduct ledger

| Material / state | D6 role | Identity/evidence checkpoint | Finite source or accounting gap |
|---|---|---|---|
| L-aspartate | Entry substrate to LysC → Asd → DapA/DapB common spine | Exact source matching supports aqueous L-aspartate identity; BCC185 supplies Swiss Lake Zurich concentration evidence | Per-patch (V_{aq}), hotspot placement/count, finite stock and real acquisition/transport capability remain open |
| ATP / ADP / phosphate | LysC phosphorylation and downstream MurC–MurF ligation requirements | Shared ATP ledger and transaction machinery exist | Profile T0 ATP reserve, route-specific costs, ADP/Pi products, regeneration and finite-horizon allocation are unresolved; D2's abstract +2 ATP is not a D6 budget |
| NADPH / NADP+ | Asd and DapB reduction; oxPPP is a candidate regeneration route | OxPPP/glucokinase identities are documented | Exact production reactions, finite pools, redox balance, glucose allocation and regeneration capacity remain open |
| Pyruvate | DapA substrate | Required by the upstream common spine | No finite profile source, amount or complete production route established |
| Succinyl-CoA | DapD substrate | Exact version-1 material identity ChEBI:57292 exists (BCC182) | Finite synthesis/source, carbon allocation, pool amount and replenishment remain open |
| L-glutamate | DapC transamination substrate | Exact identity is catalogued; D4 glutamate acquisition has a connected test pathway | No production M1 environmental stock/amount or route allocation is closed; 2-oxoglutarate coproduct ownership/reuse is open |
| PLP(2−) | Retained DapC catalytic cofactor | Exact ChEBI:597326 identity and profile slot are implemented (BCC183) | Finite pool, occupancy, provenance, regeneration and renewal are open; it is not a net stoichiometric debit by default |
| Zn2+ | DapE retained catalytic metal | Exact ChEBI:29105 identity and profile slot are implemented (BCC184) | Mono-/dinuclear occupancy convention, finite pool, source, replenishment and enzyme capacity are unresolved |
| Water | DapD and DapE reactant; aqueous environment phase | Exact water identity exists | Actual aqueous phase volume and any required molar reaction accounting must be explicit |
| THDPA and succinylated intermediates | Sequential DapD → DapC → DapE → DapF substrates/products | Exact version-1 participant identities and balanced net reactions are recorded in BCC182 | Upstream synthesis/finite precursor flow, enzyme capabilities and executable transformation definitions are not complete |
| CoA, 2-oxoglutarate, succinate | DapD/DapC/DapE coproducts | Exact participant identities exist in the catalog | Explicit owner, accumulation/reuse/sink and complete coproduct budget must be declared; no implicit disappearance |
| LL-DAP → meso-DAP | DapF epimerization | Exact identities and reaction balance are registered | DapF capability, turnover and profile execution contract remain open |
| mDAP | MurE diamino-acid product/input to downstream PG precursor assembly | Profile target and exact ChEBI:57791 identity are selected | Required target amount/basis, complete upstream source route and downstream UDP-MurNAc-tripeptide context remain open |

## Phase-volume accounting boundary

For each patch:

`V_aq = V_g - V_mineral - V_organic - V_organism - V_other`

The terms must be mutually exclusive under a declared pore/interstitial-water convention. Accessible interstitial water belongs to (V_{aq}). The geometric capacity (V_g) is not itself an aqueous volume.

The following are not authorized:
- treating the entire Illinois TSS or NVSS value as Swiss Lake Zurich mineral mass;
- splitting NVSS among quartz, kaolinite, calcite or other minerals without direct mineralogical evidence;
- converting settling-particle flux into a suspended concentration without a validated transport model;
- assuming geometric volume equals aqueous volume;
- seeding biological detritus or biomass from an external ecosystem.

## Required decisions and acceptance order

1. **Resolve initial suspended-mineral policy.** Either obtain directly applicable Swiss Lake Zurich water-column concentration plus mineralogical evidence, or explicitly omit suspended mineral solids from the initial M1 state while retaining the engine's suspended-phase capability for later environmental inputs. This is a profile simplification, not a universal rule.
2. **Close patch phase volumes.** Pin any non-aqueous and organism occupancy needed by the chosen initial-state policy, then derive per-patch aqueous volume from the approved geometry.
3. **Close finite L-aspartate stocks.** Select background/hotspot patch allocation and convert the BCC185 concentration evidence using each patch's explicit (V_{aq}).
4. **Close the common-spine inputs.** Establish finite pyruvate, ATP, NADPH/NADP+, glucose and any required coproduct/precursor sources with exact species and owners.
5. **Close the succinylase inputs.** Establish finite succinyl-CoA, L-glutamate, PLP(2−), Zn2+ and water accounting, including CoA, 2-oxoglutarate and succinate disposition.
6. **Declare executable capabilities.** Bind LysC, Asd, DapA, DapB, DapD, DapC, DapE and DapF to exact versioned transformations and profile-owned machinery/turnover requirements.
7. **Only then execute D6.** Acceptance requires a finite-source run with exact material/version/owner accounting, ATP/redox/cofactor effects, coproduct disposition, conservation, atomic commit and failure rollback. No hidden seed stocks.

## Current recommendation

Do not implement D6 reaction execution yet. The highest-leverage next action is to settle the first-profile suspended-mineral initialization policy, because that decision determines whether direct mineral concentration/mineralogy research is still required to derive (V_{aq}). In parallel, keep the non-volume D6 input ledger above as the checklist for closing exact source and budget contracts.

## References

- BCC145 — approved first-profile mDAP decision.
- BCC182 — mDAP succinylase participant identity closure.
- BCC183 — DapC PLP(2−) cofactor decision.
- BCC184 — DapE Zn2+ cofactor decision.
- BCC185 — Swiss Lake Zurich L-aspartate source evidence.
- BCC186 — first-profile reference patch geometry.
- BCC187 — suspended-phase evidence and 2026-12-10 site-provenance correction.
- Pronk et al. (2006), DOI: 10.2166/ws.2006.004.
- Wieland et al. (2001), DOI: 10.1007/PL00001347.


## 2026-12-10 decision update — initial suspended-mineral omission approved

The user approved omitting suspended mineral solids from the initial M1 environment. This is scoped to the T0 starting condition only; suspended-phase representation and later environmental addition remain supported. Therefore, for the selected initial profile, the suspended mineral-solid phase-volume contribution is explicitly set to zero by policy, not inferred from an unmeasured concentration. This does not remove mineral solids from the simulation model.

The approved reference geometry remains d = 100 µm, h = 100 µm, giving V_g = (√3/2)d²h = 8.660254… × 10⁻¹³ m³ = 0.8660254… nL per patch. The aqueous-volume equation for the selected T0 policy is now:

V_aq = V_g − V_organic − V_organism/structure − V_other.

This is a conditional accounting identity, not yet a numeric aqueous-volume result. Source inspection confirms PatchPhaseVolumes stores explicit phase volumes and validates represented volume against geometry, while SpatialOccupancy records patch membership/collision only. No authoritative mapping currently converts organism footprint or structure state into per-patch occupied volume. Nor does the approval to omit suspended minerals establish a measured zero for every organic-particle or other-occupied category. Accordingly, the geometric capacity is closed; the exact per-patch aqueous volume remains unresolved until the initial organic/other occupancy policy and organism/structure volumetric ownership are specified with a non-overlap rule.

Do not substitute V_aq = V_g, infer cell volume from footprint, or seed a guessed other_occupied value. The BCC88 occupancy gap remains active. D6 finite L-aspartate amounts and D6 execution remain blocked on explicit per-patch V_aq and the remaining finite-input/capability gates.

## 2026-12-10 organism-volume scale check (research; no profile decision)

Levin & Angert (2015), “Small but Mighty: Cell Size and Bacteria,” reports approximately 0.4–3.0 µm³ (0.4–3.0 fL) for several widely used bacterial model organisms (doi:10.1101/cshperspect.a019216; https://pmc.ncbi.nlm.nih.gov/articles/PMC4484965/). This is a literature comparison range, not a measured or selected volume for the generic M1 founder; bacterial size diversity is much wider.

Against the approved patch geometric capacity of 866,025.4 fL, that comparison range is approximately 0.46–3.46 parts per million of one patch (0.000046–0.000346%). If the selected founder is explicitly scoped to this ordinary bacterial size class, its body-volume contribution is sub-grid at the current 100 µm patch scale. This supports considering an explicit coarse-grid convention that does not subtract founder body volume from environmental patch V_aq, while retaining intracellular aqueous/structural volumes in organism-owned state. It does not justify an implicit zero, and it does not apply to giant bacteria or establish a universal prokaryote bound.

Decision remains OPEN: no founder volume or sub-grid occupancy convention has been selected. The user must approve a profile-scoped size/occupancy convention before V_aq is assigned numerically. Organic-particle and other-occupied initial-state policy must also be explicit. If the convention is approved and those categories are explicitly absent at T0, the patch aqueous volume may be set equal to the geometric capacity under that declared coarse-grid abstraction; otherwise retain the unresolved formula.
## 2026-12-10 BCC188 — approved T0 aqueous-volume convention

The user approved the complete first-profile T0 convention recorded in [BCC188](BALANCED-CLOSURE-CYCLE-188-APPROVED-M1-T0-AQUEOUS-VOLUME-CONVENTION.md): no suspended mineral solids; no suspended organic particles (dissolved organics remain in aqueous solution); founder body treated as sub-grid for environmental patch volume while intracellular contents remain organism-owned; and no other non-aqueous environmental occupancy at T0. These are explicit profile initialization choices, not universal engine constraints.

Therefore the per-patch environmental aqueous volume is now CLOSED for this T0 profile: V_aq = V_g = 0.8660254… nL. The prior conditional equation and open occupancy notes above are superseded for this selected initialization only. Later introduction of any particle/deposit/other phase must be explicitly represented and update the phase ledger.

Applying the BCC185 Swiss Lake Zurich concentration evidence gives conditional per-patch conversions: 2 nM → 1.73205×10⁻¹⁸ mol (~1.043×10⁶ molecules); 12 nM → 1.03923×10⁻¹⁷ mol (~6.26×10⁶ molecules); 18 nM → 1.55885×10⁻¹⁷ mol (~9.39×10⁶ molecules). These are values for a patch assigned that concentration, not a uniform-world stock. Total world inventory remains open pending patch count and explicit hotspot locations/count. The 2 nM evidence is a reported mean; hotspot peaks are localized observations.

The aqueous-volume gate is closed. The L-aspartate spatial allocation gate remains open. Other finite D6 sources, coproducts, cofactors, energy/redox and executable capabilities remain open; D6 must not execute yet.

## BCC193 — superseding M1 geometry and T0 phase-volume basis (2026-12-10)

The first-profile geometry and aqueous-volume gates are now CLOSED under BCC193, together with the prior BCC188 T0 occupancy convention. The approved values are: uniform depth h = 100 µm; geometric volume V_g = 1.0 nL per patch; regular-hex area A = 10,000 µm²; centre spacing d = 107.4569931823542 µm. Because T0 initializes no suspended mineral solids, no suspended organic particles, no other non-aqueous environmental occupancy, and treats the founder body as sub-grid for environmental patch accounting, V_aq(T0) = V_g = 1.0 nL per patch. The 721-patch one-layer world has 721 nL total aqueous volume. All earlier 0.8660254 nL geometric/aqueous values and 624.4043 nL world totals in this audit are historical and superseded.

BCC192's synthetic field is unchanged: 663 patches at 2 nM and 58 patches at 15 nM. Finite L-aspartate stock is now closed conditionally on that approved scenario: 2.0e-18 mol per background patch; 1.5e-17 mol per hotspot patch; 1.326e-15 mol background total; 8.7e-16 mol hotspot total; 2.196e-15 mol total (~1.322462111e9 molecules). The 15 nM hotspot value and coordinates remain synthetic assumptions, not measured Lake Zurich cell-scale observations.

The phase-volume work remaining for M1 is not the initial T0 aqueous-volume derivation. It is runtime accounting for later introduced particles/structures/other occupied phases, plus proving their material and phase-volume effects update atomically. The remaining D6 blockers are the finite inputs and owners listed above: pyruvate, succinyl-CoA, ATP/ADP/Pi, NADPH/NADP+, glutamate, PLP, Zn2+, water/reaction participants, coproduct disposition, and exact executable capabilities. Do not execute D6 until those close.


## Superseding M1 T0 volume and source-policy update — 2026-12-10

This update supersedes the earlier BCC186 geometry, the unresolved suspended-mineral initialization step, and any statement that the initial aqueous volume is still unknown.

### Approved T0 convention

- Horizontal world: radius-15 axial-hex disk, 721 patches, one layer thick.
- Uniform patch depth: 100 µm.
- Geometric patch area: 10,000 µm².
- Centre-to-centre spacing: 107.4569931823542 µm.
- Geometric capacity and approved T0 aqueous volume: 1.0 nL per patch.
- T0 suspended mineral solids: explicitly omitted by profile policy. Suspended phases remain supported for later environmental inputs.
- Other T0 non-aqueous particle occupancy is absent under the approved initial configuration; do not infer a universal environmental absence.
- Environmental conditions: 20 °C, pH 7.2, 101.325 kPa; closed finite-world boundary.

The 663 background patches at 2 nM contain 2.0e-18 mol L-aspartate each. The 58 hotspot patches at 15 nM contain 1.5e-17 mol each. Total external L-aspartate inventory is 2.196e-15 mol. These are finite synthetic scenario stocks, not measured spatial observations.

### Consequence for D6 source accounting

The old recommendation to first resolve suspended-mineral loading and derive aqueous volume is superseded. The T0 aqueous volume convention is fixed for this reference scenario, so the next work is to close *accessibility and allocation*, not to reopen mineralogical calibration.

L-aspartate's finite external amount is known, but the D4 uptake gate is still blocked. AcaP lacks a validated response law at 2–15 nM; GltPh is incompatible with the current profile/temperature/ion conditions; and the *Streptomyces hydrogenans* system-I lead lacks accessible numeric L-aspartate Km/Vmax and a molecular transporter identity. Therefore no L-aspartate acquisition may be committed on this evidence.

The remaining D6 finite-input ledger must separately account for:
- L-aspartate source and accessibility;
- finite glucose source and D1 access as the upstream carbon/energy input; pyruvate and succinyl-CoA production/allocation;
- glutamate source and D4/D5 allocation;
- ATP, ADP and phosphate balances;
- NADPH/NADP+ production and regeneration;
- retained LysC Mg2+, DapC PLP(2−) and DapE Zn2+ occupancy, availability and renewal;
- water and all DapD/DapC/DapE/DapF coproducts/residuals;
- downstream mDAP ownership and D7 handoff.

No source quantity, transport law, reaction yield, ATP/NADPH coefficient or enzyme capacity is inferred by this update. D6 remains non-executable until the complete finite budget and operation evidence are closed.


## Glucose source candidate — finite-stock evidence, not yet selected (2026-12-10)

The approved source family for M1 carbon/energy is glucose, but the production M1 world builder does not yet populate glucose and no numeric field is approved.

Candidate freshwater evidence:
- Lake Zurich (mesotrophic, spring epilimnion): dissolved free glucose observed around 4–10 nM in the 2014 samples reported by Horňák & Pernthaler (2020), DOI 10.1002/lno.11360. The study emphasizes short-term consumption/release and does not establish a fixed spatial field.
- Freshwater lake-water PAD-HPLC study: individual free saccharides typically 5–50 nM, with glucose among dominant species; total DFCHO 67–224 nM (Jørgensen & Jensen 1994, DOI 10.1111/j.1574-6941.1994.tb00093.x). The range is not glucose-specific.
- Shallow eutrophic Lake Au: total dissolved aldo-/ketohexoses <1–48 nM (mean 13 nM), but glucose was not individually resolved (Meon & Jüttner 1999, DOI 10.3354/ame016281).

For a uniform 4–10 nM field over 721 patches at 1.0 nL each, the candidate total would be 2.884e-15–7.21e-15 mol. This is arithmetic only, not an approved source quantity. No spatial distribution or hotspot policy is supported by these data.

The current source decision must not be made by taking a midpoint or selecting the highest observed value. Keep glucose stock absent/unresolved in the production world until a concentration and distribution are explicitly approved and a D1 realizer compatible with the zero-direct-ATP source-transfer contract is evidenced.


## Glutamate and orthophosphate source evidence screen — 2026-12-10

The following Lake Zurich observations are candidate context for the approved M1 source classes. They are not new M1 source decisions.

### Glutamate / dissolved free amino acids

- Salcher, Posch & Pernthaler (2013), Lake Zurich, describe individual dissolved free amino acids at approximately 10–25 nM and total amino acids around 100 nM in prior in situ measurements. Their natural-community tracer assays added 10 nM final concentrations of aspartate, glucose, glutamate and glutamine; distinct lineages incorporated these substrates, with LD12 Alphaproteobacteria preferring glutamine/glutamate. The 10 nM values are tracer additions, not ambient concentrations. DOI: https://doi.org/10.1038/ismej.2012.162.
- Horňák et al. (2016) measured total Lake Zurich DFAA at 30–330 nM; alanine, serine, glutamic acid, arginine and glycine comprised 65% of the pool. Glutamate was among the most abundant and showed rare spatial peaks, but the accessible abstract does not report an individual glutamate concentration. DOI: https://doi.org/10.1016/j.chroma.2016.02.045.

The 10–25 nM individual-AA range is a **candidate contextual range**, not a glutamate-specific measurement. If uniformly assigned across 721 × 1.0 nL patches, it would imply 7.21e-15–1.8025e-14 mol total glutamate. This is arithmetic only. Do not allocate the total DFAA pool to glutamate or infer glutamine abundance from it.

### Orthophosphate

A Lake Zurich limnological summary reports orthophosphate at 1.6 µg P/L average (0.0–3.2 µg P/L range). Converting elemental phosphorus mass concentration to molar phosphate equivalents using 30.974 g/mol gives approximately 51.6 nM average and 0–103 nM range. Source: https://pmc.ncbi.nlm.nih.gov/articles/PMC8001626/ (Table 1; DOI 10.3390/microorganisms9030549).

At 721 × 1.0 nL, a uniform 51.6 nM field would contain approximately 3.72e-14 mol orthophosphate; the reported 0–103 nM range corresponds to 0–7.43e-14 mol. These are derived candidate totals only. The source is a mesotrophic Lake Zurich summary, not a high-productivity M1 calibration, and does not establish a 721-patch distribution.

### Decision boundary

- Glucose: direct Lake Zurich dissolved-free-glucose observations around 4–10 nM in one sampling period; another Lake Zurich summary describes dissolved carbohydrates around 20 nM, not glucose-specific.
- Glutamate: individual amino acids around 10–25 nM in prior Lake Zurich context; glutamate is a major and spatially skewed DFAA, but no species-specific concentration is available in the accessible source.
- Orthophosphate: mean 51.6 nM with reported 0–103 nM range from the Lake Zurich limnological summary.

No concentration, spatial distribution, hotspot fraction or finite source quantity is approved by this evidence screen. The Lake Zurich reference is mesotrophic; the M1 profile is described as high-productivity lake-like. A deliberate profile decision is still required before materializing these fields. Source presence, transporter compatibility and usable flux remain separate questions.


### Additional glucose context for productive freshwater

Horňák & Pernthaler (2020) summarize prior freshwater studies as commonly observing dissolved free glucose around 5–20 nM, while their Lake Zurich samples measured 4–10 nM. This makes 4–20 nM a defensible **candidate evidence envelope** across the cited freshwater observations, not an M1-selected value. DOI: https://doi.org/10.1002/lno.11360.

At 1.0 nL per patch over 721 patches, a uniform 4–20 nM field would contain 2.884e-15–1.442e-14 mol glucose. The 5–50 nM range for individual free saccharides remains broader and is not glucose-specific. No field or spatial allocation is selected.


## 2026-12-10 source-profile comparison — Lake Zurich vs Lake Au

M1's qualitative "high-productivity lake-like" description does not by itself select a natural-water calibration site. The current source evidence must retain site and analyte specificity.

### Lake Au (eutrophic; Meon & Jüttner 1999)

Lake Au is a shallow, polymictic eutrophic lake connected to Lake Zurich. During the study period, soluble reactive phosphorus (SRP) ranged from below 0.03 to 6.6 µM, while dissolved aldo-/ketohexoses ranged from below 1 to 48 nM (mean 13 nM). The hexose assay reports a combined aldo-/ketohexose fraction, not glucose-specific concentration. SRP is an operational analytical fraction and must not be silently relabeled as chemically pure orthophosphate. The paper describes strong depth, mixing, resuspension and temporal variability; it does not justify a uniform 721-patch M1 field. DOI: https://doi.org/10.3354/ame016281.

The paper therefore improves trophic-context matching but does **not** close either a glucose-specific stock or a chemically resolved orthophosphate stock. Its total hexose and SRP values remain candidate environmental context only.

### Lake Zurich (mesotrophic; source-specific studies)

- Horňák & Pernthaler (2020) report dissolved free glucose around 4–10 nM in sampled Lake Zurich epilimnetic water (DOI: https://doi.org/10.1002/lno.11360). This is glucose-specific but from a mesotrophic setting.
- Horňák et al. (2016) report total dissolved free amino acids of 30–330 nM and identify glutamate among dominant contributors, but the accessible abstract does not provide an individual glutamate concentration (DOI: https://doi.org/10.1016/j.chroma.2016.02.045).
- The 2021 limnological summary's 1.6 µg P/L mean (0–3.2 µg P/L) is elemental-P reporting associated with orthophosphate context; conversion to phosphate-equivalent molarity is a derived comparison, not a directly measured chemical-species distribution (DOI: https://doi.org/10.3390/microorganisms9030549).

### Current source decision

No whole-environment calibration site is selected. Preserve the approved L-aspartate field's Lake Zurich provenance. Treat Lake Au's eutrophic chemistry as a comparative candidate, not a silent replacement or blend. Do not assign a glucose concentration from total hexoses, an orthophosphate concentration from SRP, or a glutamate concentration from total DFAA.

The immediate software task is catalog completeness and explicit per-patch field representation. Scientific stock selection remains a separate profile decision; unresolved source fields must remain unresolved and must not be populated with zero or guessed quantities.


## 2026-12-10 minimum M1 source-class ledger (Issue #88)

This is a classification of current commitments and gaps, not a new stock decision. "Unresolved" is an explicit state; it must not be converted to zero or a free/unlimited pool.

| Material / dependency | Source class for the first-profile ledger | Current state | Remaining closure |
|---|---|---|---|
| D-glucose | Finite environmental carbon/energy source (approved source direction) | Exact material identity already exists; no production M1 stock is populated | Site/profile concentration, patch allocation, finite total, D1 realizer/response law and ATP/redox accounting |
| L-aspartate | Finite environmental stock | Approved 2 nM background / 15 nM synthetic hotspots populated over 721 patches; total 2.196e-15 mol at 1.0 nL per patch | Transport/access remains disabled; do not infer usable flux |
| L-glutamine | Finite environmental candidate; ATP-coupled GlnPQ-like uptake direction approved | Exact identity exists; no production stock or transporter execution is enabled | Species-specific concentration, spatial allocation, GlnPQ-like profile realizer and ATP debit |
| L-glutamate | Finite environmental candidate and DapC substrate; internal synthesis remains a possible route, not selected here | Exact identity exists; no production environmental stock | Individual glutamate concentration, source/route choice, and avoid double-counting with glutamine-derived glutamate |
| Orthophosphate | Finite environmental source direction; ATP-dependent uptake strategy identified | Existing phosphate identity exists in the chemistry catalog; no M1 stock or transport realizer | Environmental concentration/speciation, patch allocation, finite amount and ATP-coupled uptake law |
| ATP / ADP / Pi | Founder-seeded finite T0 nucleotide/energy pools plus internally regenerated pools; split not numerically closed | Identities and reaction accounting exist; no production ATP stock or startup reserve is selected | Derive positive T0 ATP reserve from pre-first-D2 dependency graph; retain approved D1 direct ATP effect = 0 and D2 abstract net +2 ATP/glucose-equivalent |
| NADPH / NADP+ | Internally regenerated redox pool; finite T0 pool only if explicitly approved | Exact identities and oxPPP candidate chemistry exist; no production pool or yield selected | Close oxPPP route, finite redox reserve, glucose allocation and NADP(H) balance |
| Pyruvate | Internally produced central-carbon intermediate | Exact identity exists; no production inventory | Close glucose-to-pyruvate route, amount/flux and competition with other carbon sinks |
| Succinyl-CoA | Internally produced activated intermediate | Exact identity exists; no production inventory | Close precursor route, finite pool and CoA accounting |
| Water | Aqueous environmental solvent / finite patch aqueous phase | 1.0 nL aqueous volume per patch approved; water identity exists | Decide whether reaction-level water inventory is explicitly materialized or represented by the phase solvent contract; avoid double-counting |
| Mg2+ | Retained catalytic cofactor for LysC candidate | Exact identity exists; no selected occupancy or pool | Confirm profile cofactor contract, finite pool, binding/occupancy and renewal |
| PLP(2−) | Retained catalytic cofactor for DapC | Exact identity exists; no finite occupancy/pool | Declare occupancy convention, source/seed class, finite pool and regeneration/renewal |
| Zn2+ | Retained catalytic cofactor for DapE | Exact identity exists; no finite occupancy/pool | Declare mono-/dinuclear occupancy convention, source/seed class and renewal |
| CoA, 2-oxoglutarate, succinate | Reaction coproducts / reusable or accumulating residuals, not free initial stocks by default | Exact identities exist; owners/disposition are not fully closed | Explicit product owner, accumulation/reuse/sink and finite conservation |
| Dap intermediates / mDAP | Internally produced pathway intermediates and product | Exact identities and reaction definitions exist; full executable route is not closed | Close DapD/C/E/F operation, coproducts, cofactor effects, capacities and atomic transaction |

### Important implementation boundary

PR #89 supplies a general 721-patch material-field representation with exact material/version, quantity basis, source provenance and explicit Present / ExplicitlyAbsent / Unresolved patch states. PR #90 composes the existing Glm, glucose, DAP common-spine, oxPPP, succinylase and cofactor chemical identities into the caller-versioned M1 catalog.

Neither PR creates inventory. The catalog remains an identity registry, and the field representation remains a data model. Only the approved L-aspartate field is currently materialized by the production M1 world builder. All other candidate fields remain unpopulated until a source profile and finite budget are selected.

### T0 startup accounting guardrail

Do not add an arbitrary ATP seed or reverse-engineer gross glycolytic investment from the abstract D2 result. The positive T0 ATP reserve must be derived from the actual dependency graph needed before the first D2 transaction can complete. D1's approved direct ATP effect remains zero; D2's approved abstract net effect remains +2 ATP per glucose-equivalent. No extra gross ATP ledger is authorized by those two contracts.


### High-productivity eutrophic-lake dissolved amino-acid context

Jørgensen et al. (1983), studying two eutrophic Danish lakes, measured total dissolved free amino acids (DFAA) at a mean of 275 nM with peaks to 783 nM in Frederiksborg Slotsø, and a mean of 592 nM with a peak of 1,161 nM in Lake Mossø. The five most abundant DFAA included glutamic acid, serine, glycine, alanine and ornithine; the accessible abstract does not report an individual glutamate concentration. The observations also show strong diel variability and rapid turnover (mean pool turnover times 3.2 h and 39 h in the two lakes). Citation: Jørgensen, N.O.G., Søndergaard, M., Hansen, H.J., Bosselmann, S. & Riemann, B. (1983), *Hydrobiologia* 107:107–122.

This is a better trophic-context comparator than mesotrophic Lake Zurich for total DFAA availability, but it does not support a glutamate-specific stock or a static uniform M1 concentration. The total DFAA pool must not be assigned to L-glutamate or L-glutamine. Individual amino-acid composition and the short turnover times reinforce that concentration and bioavailable flux are distinct quantities.

A later study of four productive Swedish lakes found total DFAA values varying by lake/date (approximately 1.9–16.5 µg/L in the reported table), while arginine remained individually low; it likewise supports high productivity and strong community variability, not a glutamate-specific amount (Bertilsson et al. 2007, DOI: https://doi.org/10.1038/ismej.2007.64).

### Source-profile implication

Current evidence supports three separate levels, which must not be collapsed:
1. **M1 approved field:** the synthetic L-aspartate 2 nM / 15 nM field with Lake Zurich provenance remains unchanged.
2. **Eutrophic reference context:** Lake Au total hexoses/SRP and Danish-lake total DFAA measurements are useful high-productivity comparisons, but neither resolves all required molecular source species.
3. **Species-specific source fields:** glucose, glutamine, glutamate and orthophosphate each still require analyte-specific quantities/speciation and a chosen spatial scenario before production fields can be populated.

A source-specific synthetic M1 evidence scenario is a viable future choice if the user prefers not to bind all materials to one natural lake. Such a scenario must state its mixed-site provenance explicitly; it is not a single natural-water sample or a claim that all listed values co-occurred.


### Glucose-specific eutrophic freshwater evidence — Stocksee

Gocke, Dawson & Liebezeit (1981), *Marine Biology* 62:209–216, DOI 10.1007/BF00388184, directly measured dissolved free glucose in five aquatic biotopes. Their table reports 7.20 µg glucose-C/L for eutrophic Lake Stocksee. Converting carbon mass to glucose molarity (6 carbon atoms per glucose molecule) gives approximately **100 nM glucose**. The study also reports a microbiological (K_t + S_n) value of 1.11 µg glucose-C/L for that sample, about 15% of the chemical concentration; the authors discuss that chemically measured dissolved free glucose may include absorbed/complexed fractions that are not equivalently available to heterotrophs.

This is stronger trophic-context evidence for a glucose-specific eutrophic-lake stock than Lake Au's combined dissolved-hexose measurement. It is still one historical sample, not a representative M1 profile or an M1-founder uptake law. The paper found no simple correlation between glucose concentration and trophic character across its five biotopes.

At 100 nM uniformly over 721 × 1.0 nL patches, the arithmetic total would be 7.21e-14 mol. This is a candidate scenario total only; no spatial distribution or production concentration is selected. Environmental glucose stock and biologically accessible glucose remain separate quantities.


### Orthophosphate evidence correction — dissolved bioavailable Pi is not SRP

Hudson, Taylor & Schindler (2000), *Nature* 406:54–56, DOI 10.1038/35017531, used a steady-state radiobioassay across 56 North American lakes. The reported dissolved phosphate range was 27–885 pM (mean 174 pM), approximately 2–3 orders of magnitude below conventional soluble-reactive-phosphorus (SRP) estimates. The authors found phosphate increased with total phosphorus, but its fraction of total phosphorus decreased from oligotrophic to eutrophic lakes. A contemporaneous News & Views summary by Karl (2000) reports the same 27–885 pM range and mean.

This changes the interpretation of prior candidates:
- The Lake Zurich 1.6 µg P/L mean (converted to ~51.6 nM phosphate-equivalents) is an elemental-P mass conversion, **not a direct orthophosphate measurement**. It must not be used as the M1 orthophosphate source concentration.
- Lake Au SRP <0.03–6.6 µM is an operational analytical fraction, not the same as steady-state bioavailable Pi; conventional SRP may substantially overestimate ambient free phosphate.
- The 27–885 pM range is a cross-lake evidence envelope, not a eutrophic-only or M1-specific concentration. It cannot be assigned directly to the M1 founder without profile matching and transport evidence.

**D6 decision:** orthophosphate source quantity remains unresolved. Do not materialize a 51.6 nM or SRP-derived field. The current chemistry catalog's phosphate identity (HPO4²⁻ form) is a chemical definition only; at pH 7.2, species distribution and transporter substrate compatibility still require explicit treatment. Environmental phosphate amount, biological availability and uptake flux remain separate.


## Catalog scope correction — 2026-12-10

PR #90 assembles the existing production chemistry definitions into a caller-versioned M1 catalog. The word "complete" must not be used for the entire D6 or peptidoglycan precursor set. The catalog currently covers the chemistry modules already represented in code: Glm, glucose phosphorylation, oxPPP, DAP common spine, the mDAP succinylase route and selected retained-cofactor identities.

The following D6/PG identities remain absent from the production catalog or not profile-ready, despite candidate records in the research register:
- PEP and the exact ionic/protonation species required by MurA;
- UDP-GlcNAc-enolpyruvate and UDP-MurNAc with profile-compatible aqueous species;
- L-Ala, D-Glu, D-Ala and D-Ala-D-Ala in the selected MurC–MurF reaction convention;
- UDP-MurNAc-L-Ala, UDP-MurNAc-dipeptide, UDP-MurNAc-tripeptide and UDP-MurNAc-pentapeptide;
- undecaprenyl phosphate/carrier, lipid I and lipid II in the selected mDAP envelope topology;
- carrier recycling, translocation and assembly products/coproducts.

The M1-PG identity register has candidate PubChem records for several of these, but parent formulas and named structures are not sufficient: exact charge/speciation, stereochemistry, formula, evidence, and reaction-balanced ionic convention must be independently pinned before runtime admission. The selected mDAP chemotype is approved; the complete PG precursor and envelope route is not.

**Decision:** PR #90 closes composition of existing production identities, not BCC141 Gate 1 for all D6. The next D6 catalog increment must be source-backed MurA/B and MurC–MurF participants, with one consistent pH/speciation convention and formula/charge balance, before any reaction execution.


## D6 / membrane precursor source-class coverage — 2026-12-10

The environmental source ledger alone is not the complete finite-input budget. BCC6 and BCC141 require the following additional internal pools and pathway dependencies. These are source-class assignments and gaps, not claims that their routes or quantities are closed.

| Dependency family | Source class / owner | Current closure |
|---|---|---|
| Fructose-6-phosphate and central carbon intermediates | Internal production candidate from glucose metabolism; organism-owned | GlmS identity exists; D1/D2 executable carbon/energy route and finite precursor allocation remain open |
| PEP | Internal central-carbon intermediate | MurA input identity/speciation and supply route not closed |
| Acetyl-CoA / malonyl-CoA / CoA | Internal metabolic pools and reaction cofactor/coproduct states | GlmU and membrane precursor dependencies identified; finite pools, regeneration and coproduct ownership not closed |
| UTP / GTP / CTP | Founder-seeded finite nucleotide pools plus internal regeneration candidates | UTP is a GlmU substrate; nucleotide species/quantities and regeneration routes not selected |
| NADPH / NADP+ | Finite redox cofactor pool plus internal oxPPP regeneration candidate | OxPPP identities exist; route, yield, pool size and competing biosynthetic allocation remain open |
| UDP-GlcNAc / UDP-MurNAc / UDP-MurNAc-pentapeptide | Internal synthesis products, or explicit finite T0 seed if the profile chooses that alternative | Glm participant identities exist; MurA/B and MurC–F production species and route are incomplete |
| L-Ala / D-Ala / D-Ala-D-Ala / D-Glu | Finite environmental amino-acid inputs and/or internal stereochemical conversions | Aggregate founder demand is symbolic; racemases, Ddl, sources and quantitative routes are not selected |
| mDAP | Internal DapD–DapF succinylase-pathway product in the approved chemotype | Existing Dap route identities/balances are partial; precursor source, complete executable route and MurE context remain open |
| Undecaprenyl phosphate, lipid I and lipid II | Retained membrane carrier plus internally synthesized carrier-loaded intermediates | Exact profile-ready carrier identity, MraY/MurG route, recycling and translocation remain open |
| Fatty acids, glycerol-phosphate and phospholipid headgroups | Internally produced membrane precursors from finite carbon, phosphate and reducing equivalents | Selected coherent membrane synthesis/insertion route remains open |
| Mg2+, PLP and Zn2+ | Retained catalytic cofactors with finite occupancy/pool ownership | Candidate identities exist; quantities, binding/occupancy, renewal and route-specific metal choice remain open |
| Nitrogen and sulfur acquisition | Environmental source or internally synthesized pool, profile-specific | BCC6 requires N/P/S and amino-acid acquisition; no complete source recipe or finite nitrogen/sulfur budget is selected |
| Water / proton equivalents | Aqueous solvent and reaction-specific chemical species | 1.0 nL aqueous phase is approved; reaction water/proton stoichiometry still follows each exact ionic reaction convention |
| Reaction coproducts and reusable carriers | Explicit product/residual owner, not free initial stock by default | ADP, Pi, NADP+, CoA, 2-oxoglutarate, succinate, diphosphate and carrier states need disposition/renewal in their owning routes |

### Scope and implementation boundary

The M1 production catalog now includes current chemistry components from Glm, glucose phosphorylation, oxPPP, DAP common spine, mDAP succinylase and cofactor candidates. It does not yet include all MurA/B, MurC–F, MraY/MurG, carrier, lipid I/II, membrane assembly or D8 remodeling species. Candidate parent records in the identity register remain non-executable until exact ionic/protonation convention, stereochemistry, formula/charge balance and profile ownership are pinned.

**Do not expand this into a molecule-by-molecule inventory of all possible cell chemistry.** The M1 manifest should cover only dependencies of the selected FM/D1–D8 route and its first feasible maintenance target. Unselected branches, universal amino-acid recipes, genome replication, D9/D10 and unrelated metabolic modes remain outside the minimum.


## 2026-12-12 update — glucose source now materialized; D6 budget remains open

The provisional 10 nM D-glucose scenario is now present as finite exact-version environmental stock in all 721 patches (1.0e-17 mol per 1 nL patch; 7.21e-15 mol total) and is visible in the authoritative renderer. The D1 passive-facilitated rate-law primitive now predicts approximately 0.37 glucose molecules/s at the nominal 200 fg dry mass and 10 nM external glucose under the selected Glf comparator. The simulation clock still has no physical tick duration, and no production D1 capability instance is configured.

This resolves only the environmental glucose *starting-stock* field. It does not close the D6 input budget. D6 still lacks production-owned finite intracellular/accessible quantities and execution for L-aspartate (environmental presence does not supply D4 uptake), L-glutamate, pyruvate, succinyl-CoA, NADP+/NADPH, ATP allocation, Mg2+, PLP and Zn2+. The oxPPP route remains a defined NADPH regeneration candidate, not a production executable path with a closed glucose/ATP budget. The PG assembly/carrier lifecycle remains separate from mDAP synthesis. No hidden source, replenishment or free cofactor is introduced by the glucose field.


## 2026-12-12 update — D6 route composition

The canonical M1 profile now composes the existing 12-step Glm/mDAP precursor route with the four-step oxidative PPP NADPH regeneration route: 16 transformations, 15 catalytic capability definitions and 18 explicit material handoffs. Cross-pathway links connect ZWF NADPH to Asd, GND NADPH to DapB, and GlmS L-glutamate to DapC. The four oxPPP enzyme definitions are now explicit FM10 capabilities. This remains pathway identity/capability closure, not finite-budget or runtime-flux closure.

Still missing finite sources: fructose-6-phosphate, glutamine, acetyl-CoA, UTP, L-aspartate, pyruvate, succinyl-CoA and NADP+, plus Mg2+, PLP and Zn2+ cofactors. GlmU UTP supply/salvage is not connected. The route does not yet assemble UDP-MurNAc-pentapeptide or lipid II, or execute carrier cycling, translocation, polymerization or cross-linking.

The earlier ATP double-debit concern is corrected: runtime test atp_material_stoichiometry_debits_the_single_atp_reserve_once_and_credits_adp verifies that ATP material stoichiometry plus the matching per-extent ATP effect debit the authoritative ATP reserve once and credit ADP once.
