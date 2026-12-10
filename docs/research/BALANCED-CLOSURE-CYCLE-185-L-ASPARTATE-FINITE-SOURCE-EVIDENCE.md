# BCC185 — finite environmental L-aspartate source evidence and volume dependency

Date: 2026-12-10  
Status: environmental uptake strategy approved; concentration evidence available; finite molar stock not yet pinned  
Scope: first-profile L-aspartate input to the mDAP biosynthesis common spine

## Approved route boundary

The first-profile strategy from BCC174 is finite environmental uptake of dissolved free L-aspartate. The existing D4 source-match boundary has a regression requiring exact aqueous L-aspartate identity and finite source stock. This is source compatibility/authorization, not a transporter or a complete acquisition capability.

L-aspartate feeds the LysC → 4-phospho-L-aspartate → Asd → aspartate-semialdehyde → DapA/DapB common spine. The first profile's mDAP succinylase route then continues through DapD–DapF. D-aspartate remains a separate D5 product and is not a first-profile PG bridge.

## Freshwater concentration evidence

A Lake Zurich study sampled the upper epilimnion across 14 campaigns over more than three years. It reports:
- Aspartate mean concentration: approximately 2 nM.
- Aspartate peaks: 12–18 nM in the 40 samples used for the uptake/incorporation experiments.
- Serine averaged 4 nM and peaked 18–42 nM in the same campaigns, illustrating that amino-acid hotspots are spatially heterogeneous rather than a uniform bulk concentration.

Source: Krempaska et al. (2021), *Spatial microheterogeneity and selective microbial consumption of dissolved free amino acids in an oligomesotrophic lake*, Limnology and Oceanography 66:3728–3739, https://doi.org/10.1002/lno.11912

The earlier Lake Zurich method study found total dissolved free amino acids spanning 30–330 nM and large spatial variation in individual amino acids; it established reliable sub-nanomolar measurement but does not supply the same specific aspartate average/peak pair. https://pubmed.ncbi.nlm.nih.gov/26936042/

These measurements are empirical calibration context from a specific lake and season set, not a universal freshwater constant and not automatically the M1 source value.

## Conversion to the finite inventory

The D4/runtime inventory stores absolute moles, not concentration. The source amount must therefore be derived from the explicit aqueous phase volume:

`n_{Asp} = C_{Asp} \times V_{aqueous}`

For a concentration in nM and volume in litres:
- background evidence: `n = 2 × 10^-9 mol/L × V(L)`
- hotspot evidence: `n = (12–18) × 10^-9 mol/L × V(L)`

The environment model supports explicit `WorldGeometry::patch_volume()` and `PatchPhaseVolumes::aqueous()`; however, no production M1 patch geometry/aqueous volume has been approved as the first-profile source basis. Test fixture dimensions are not production calibration.

## Recommended first-profile calibration

Use a patchy freshwater source rather than a uniform global stock:
- Background aqueous L-aspartate concentration: 2 nM.
- Localized source-rich patches: 12–18 nM.
- Keep all patch stocks finite and derive each exact molar inventory from its declared aqueous volume.
- Preserve patch-to-patch heterogeneity; do not average away hotspots before uptake.
- Do not add D-aspartate to the PG source ledger.

This is the adopted evidence-backed concentration range for the first-profile source calibration, but not a uniform patch concentration or an amount to seed without a phase volume. BCC186 pins geometric patch volume; each finite source amount still requires its explicit per-patch aqueous volume.

## Implementation boundary

`d4_source.rs` now exposes `molar_amount_from_nanomolar_concentration`, which converts an explicitly supplied nM concentration and aqueous volume in m³ into absolute moles. Its regression checks the 2, 12 and 18 nM cases for an explicit 1 µL volume and rejects negative/nonfinite concentrations. The 1 µL value is a unit-test fixture only; it is not the selected M1 patch volume and does not seed a production source inventory.

## Recommended geometry candidate — not yet adopted

For a first M1 microenvironment, a useful candidate is centre spacing `d = 100 µm` and effective depth `h = 100 µm`. Under the approved hex formula this gives:
- Planar patch area: `8.660254 × 10^-9 m²`.
- Geometric patch volume: `8.660254 × 10^-13 m³ = 0.866025 nL`.
- At 2 nM L-aspartate: `1.73205 × 10^-18 mol` per full-aqueous patch.
- At 12–18 nM hotspot concentration: `1.03923 × 10^-17` to `1.55885 × 10^-17 mol` per full-aqueous patch.

The 100 µm centre-spacing × 100 µm effective-depth geometry was approved for the first-profile M1 environment under BCC186. It is roughly 50 times the provisional 2 µm cell length in centre spacing and provides about 1.1 × 10^5 provisional 2 µm-cube cell volumes of geometric habitat per patch. A 10 µm patch would be more cell-local but contains only about 10^3 aspartate molecules at the 2 nM background; a 1 mm patch is much coarser and contains about 10^9 molecules. The 100 µm scale is the adopted first-profile reference, not a universal biological constant. Actual aqueous volume remains explicit and will be lower than geometric volume where solids/particles occupy space.

The board's EVO-WORLD-001/EVO-CONFIG-001 geometry calibration gate is closed for d/h by BCC186. Per-patch aqueous volume, phase occupancy and source distribution remain unresolved.

## Remaining gates

1. Pin production M1 patch geometry and aqueous phase volume (not test fixture values).
2. Select whether 2 nM is the default background and how many/which patches receive 12–18 nM hotspots.
3. Convert each selected concentration and phase volume into exact finite molar stock.
4. Add the source inventory to the single finite environment used by the integrated founder path.
5. Execute the approved environmental L-aspartate acquisition capability and atomically debit source/credit acquired inventory; source matching alone is not transport.
6. Reconcile L-aspartate allocation across LysC, Asd/DapA/DapB and all other configured demands.
7. Close ATP/NADPH, pyruvate and succinyl-CoA supply before D6 reaction execution.

No numeric stock, transporter, uptake rate, ATP cost, enzyme capacity or D6 runtime execution is invented by this audit.


## BCC186 geometry decision

The first-profile M1 geometry is now approved at 100 µm centre spacing and 100 µm effective depth. Its geometric volume is 0.866025 nL per regular hex patch. The fully aqueous L-aspartate quantities above are upper-bound calculations only; actual finite source stock is concentration multiplied by the explicit aqueous phase volume. See BCC186.

## BCC188 update — approved T0 aqueous-volume basis

The user approved the BCC188 profile initialization convention. For the first M1 T0 profile, suspended mineral solids and suspended organic particles are absent; dissolved organics remain in solution; founder body volume is treated as sub-grid for environmental patch accounting while intracellular contents remain organism-owned; and no other non-aqueous environmental occupancy is initialized. Therefore the approved per-patch aqueous volume is the full geometric capacity, 0.8660254… nL. This is profile-scoped and does not disable later suspended-phase inputs.

The BCC185 concentration evidence converts to the following finite per-patch amounts when a patch is assigned the respective concentration:
- 2 nM background evidence: 1.73205×10⁻¹⁸ mol (~1.043×10⁶ molecules).
- 12 nM localized peak: 1.03923×10⁻¹⁷ mol (~6.26×10⁶ molecules).
- 18 nM localized peak: 1.55885×10⁻¹⁷ mol (~9.39×10⁶ molecules).

These are per-patch conversions only. They do not define how many patches are background or hotspots, nor the total finite world stock. The mean and localized peaks must not be flattened into a uniform concentration. Explicit hotspot count/locations and world patch count remain necessary before total inventory seeding. See BCC188.

## BCC191 follow-up — spatial-scale qualification

The subsequent source-to-grid audit in [BCC191](./BALANCED-CLOSURE-CYCLE-191-L-ASPARTATE-HOTSPOT-SPATIAL-SCALE-COMPATIBILITY.md) confirms that the study's 2 cm sample spacing is 200 times the approved 100 µm M1 patch spacing. The 2 nM mean and 12–18 nM peak range remain valid evidence, but the study does not provide georeferenced per-sample L-aspartate concentrations or hotspot coordinates. Do not translate the phrase “localized peaks” into specific M1 axial cells or a hotspot count. The 40-sample peak range is from the three incorporation-experiment dates; it is not a world-wide or per-campaign spatial allocation.


## BCC193 supersession — 1.0 nL M1 patch volume (2026-12-10)

The earlier geometry candidate and BCC186 geometry calculations above are superseded for the first M1 reference profile by BCC193. The approved standard is h = 100 µm and V_g = 1.0 nL per patch, which requires A = 10,000 µm² and regular-hex centre spacing d = 107.4569931823542 µm. Under the BCC188 T0 occupancy convention, V_aq = V_g = 1.0 nL per patch.

The BCC192 synthetic field keeps its approved concentrations and coordinate assignments: 663 background patches at 2 nM and 58 hotspots at 15 nM. Recalculated stocks are 2.0e-18 mol per background patch, 1.5e-17 mol per hotspot patch, 1.326e-15 mol background total, 8.7e-16 mol hotspot total, and 2.196e-15 mol total (~1.322462111e9 molecules). The 12–18 nM empirical range remains evidence context; 15 nM is the user-approved synthetic scenario value.
