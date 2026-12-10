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

This is the recommended evidence-backed calibration range, not yet an adopted M1 numeric stock. The exact finite amount cannot be committed until the production patch aqueous volume is selected.

## Implementation boundary

`d4_source.rs` now exposes `molar_amount_from_nanomolar_concentration`, which converts an explicitly supplied nM concentration and aqueous volume in m³ into absolute moles. Its regression checks the 2, 12 and 18 nM cases for an explicit 1 µL volume and rejects negative/nonfinite concentrations. The 1 µL value is a unit-test fixture only; it is not the selected M1 patch volume and does not seed a production source inventory.

## Recommended geometry candidate — not yet adopted

For a first M1 microenvironment, a useful candidate is centre spacing `d = 100 µm` and effective depth `h = 100 µm`. Under the approved hex formula this gives:
- Planar patch area: `8.660254 × 10^-9 m²`.
- Geometric patch volume: `8.660254 × 10^-13 m³ = 0.866025 nL`.
- At 2 nM L-aspartate: `1.73205 × 10^-18 mol` per full-aqueous patch.
- At 12–18 nM hotspot concentration: `1.03923 × 10^-17` to `1.55885 × 10^-17 mol` per full-aqueous patch.

This is a scale proposal, not an empirical claim or an approved configuration. It is roughly 50 times the provisional 2 µm cell length in centre spacing and provides about 10^6 provisional cell volumes of aqueous habitat per patch. A 10 µm patch would be more cell-local but contains only about 10^3 aspartate molecules at the 2 nM background; a 1 mm patch is much coarser and contains about 10^9 molecules. The 100 µm candidate is a middle-ground microhabitat scale. Actual aqueous volume will be lower if solids/particles displace water.

The board's EVO-WORLD-001/EVO-CONFIG-001 calibration gate still governs: do not implement this candidate as a default until approved.

## Remaining gates

1. Pin production M1 patch geometry and aqueous phase volume (not test fixture values).
2. Select whether 2 nM is the default background and how many/which patches receive 12–18 nM hotspots.
3. Convert each selected concentration and phase volume into exact finite molar stock.
4. Add the source inventory to the single finite environment used by the integrated founder path.
5. Execute the approved environmental L-aspartate acquisition capability and atomically debit source/credit acquired inventory; source matching alone is not transport.
6. Reconcile L-aspartate allocation across LysC, Asd/DapA/DapB and all other configured demands.
7. Close ATP/NADPH, pyruvate and succinyl-CoA supply before D6 reaction execution.

No numeric stock, transporter, uptake rate, ATP cost, enzyme capacity or D6 runtime execution is invented by this audit.
