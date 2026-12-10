# BCC191 — L-aspartate hotspot evidence and M1 spatial-scale compatibility

**Date:** 2026-12-10  
**Status:** Source reviewed; measured concentration evidence retained; direct assignment of hotspots to individual M1 patches is not supported.  
**Scope:** Reconcile BCC185 concentration claims with the spatial sampling design and approved BCC193/BCC190 M1 geometry.

## Source reviewed

Krempaska et al. (2021), “Spatial microheterogeneity and selective microbial consumption of dissolved free amino acids in an oligomesotrophic lake,” *Limnology and Oceanography* 66:3728–3739. DOI: https://doi.org/10.1002/lno.11912

The study reports 14 sampling campaigns in Lake Zurich (Switzerland), October 2016–March 2020. Samples were collected near the lake's deepest point (47°19′21″N, 8°33′42″E), at 5 m depth. A sampling device drew ten adjacent samples simultaneously at 2 cm spacing; this was repeated ten times per campaign, with about five minutes between sets. Thus the campaign design comprised 100 samples arranged as ten sets, not a mapped 100 µm-resolution concentration raster.

## What the aspartate evidence actually establishes

- Aspartate averaged approximately 2 nM on the three dates used for incorporation experiments.
- Aspartate reached 12–18 nM among the 40 samples used for those experiments.
- In the broader 100-sample campaigns, the ten samples with the highest total DFAA concentrations were compared with the twenty lowest for amino-acid composition. Aspartate was disproportionately represented in peak samples in five of fourteen campaigns.
- The article describes spatial heterogeneity at centimetre-to-metre scales. It does not publish a set of georeferenced per-sample L-aspartate concentrations that can be transferred to the M1 grid.
- The station coordinates identify the lake sampling station, not the locations of individual concentration peaks within the sampling array.

The phrase “hotspot” therefore means a sample or local water volume with elevated DFAA, with aspartate sometimes overrepresented. It does not identify a persistent, fixed lake coordinate or a known number of contiguous cells. The 12–18 nM figures are observed peak concentrations in the experiment samples, not a measured hotspot-area average.

## Spatial-scale mismatch with M1

BCC193/BCC190 approve 107.4569931823542 µm horizontal centre spacing (100 µm patch depth). The paper's adjacent sample points were 2 cm apart:

20,000 µm / 107.4569931823542 µm = 186.1209718 M1 patch spacings.

The study's sampling design therefore resolves heterogeneity at a scale about 186 times the M1 patch spacing. Its data cannot tell us which individual 100 µm patches should be colored as hotspots, how many adjacent M1 patches comprise one hotspot, or where those patches lie in the 721-patch world.

The 5 m sampling depth is also not a vertical coordinate that can be mapped onto the one-layer M1 world. M1's one-layer geometry is a modeling profile choice; it does not represent the full water column or the study's physical depth.

## Disposition for the M1 map and inventory

1. Retain 2 nM as an evidence-backed concentration reference and 12–18 nM as an observed peak range, with the three-date/40-sample qualification.
2. Do not assign peak values to specific axial coordinates or claim that the study measured a particular hotspot count, shape, duration, or location.
3. Do not compute a single total-world aspartate inventory until a spatial allocation rule is explicitly selected.
4. The current 721-patch rendered map remains a topology-only map. A concentration map must show either measured spatial assignments (not presently available) or a clearly labeled, user-approved modeling scenario.
5. If M1 needs a static deterministic initial condition, a declared scenario can define background coverage and an assumed hotspot fraction/geometry. Those are simulation assumptions, not direct observations from Lake Zurich. A separate scale-aware/sub-grid representation is also possible, but should not be silently substituted for the approved 100 µm patch geometry.

## Quantitative conversion retained from BCC188/BCC190

For one fully aqueous M1 patch, Vaq = 1.0 nL under BCC193:

- 2 nM: 2.0 × 10^-18 mol (about 1.204 × 10^6 molecules per patch).
- 12 nM: 1.2 × 10^-17 mol (about 7.227 × 10^6 molecules per patch).
- 18 nM: 1.8 × 10^-17 mol (about 10.840 × 10^6 molecules per patch).

These remain conditional per-patch conversions. They do not define the number or location of patches at each concentration.

## Decision boundary

No user decision is inferred by this record. The next required choice is the modeling representation of unresolved sub-patch heterogeneity: retain a uniform 2 nM patch-scale initial field with heterogeneity deferred, or approve an explicitly synthetic hotspot scenario for the first M1 world. Any synthetic scenario must be labeled as such in its data, map, and provenance.

## Source

Krempaska, N., Hornák, K., Silva, M.O.D. & Pernthaler, J. (2021). Spatial microheterogeneity and selective microbial consumption of dissolved free amino acids in an oligomesotrophic lake. *Limnology and Oceanography*, 66, 3728–3739. https://doi.org/10.1002/lno.11912


## BCC193 geometry-scale update

The approved patch depth remains 100 µm, but centre spacing is now 107.4569931823542 µm so that each regular hex has 10,000 µm² area and 1.0 nL geometric volume. Therefore the study's 2 cm sample spacing is 186.1209718 M1 centre spacings, not 200. This changes only the grid-scale comparison; the study still does not provide georeferenced patch-scale concentrations or measured hotspot coordinates. Per-patch conversions above are updated to 1.0 nL. BCC192's 15 nM hotspot assignment remains a synthetic scenario value, not a measured local patch average.
