# Freshwater Raw-Observation Extraction and Scenario Sufficiency Gate

**Date:** 2026-12-02  
**Branch:** research/freshwater-access-schema-audit  
**Status:** Research plan and evidence gate only. No raw observation rows or scenario concentration profiles are claimed here.

## Purpose

Define the evidence needed before EvoSim specifies its starting freshwater environment and more than one defensible alternative layout. A large total number of unrelated measurements is not enough. Each proposed layout must be grounded in observed waterbody profiles with credible chemistry co-occurrence and physical context.

## 1. Dataset extraction priority

### Priority A — LAGOS-US LIMNO: coherent lake chemistry

LAGOS-US LIMNO is the best next target for the first row-level extraction. It contains in-situ surface/epilimnetic measurements from 1975–2021 and includes pH, alkalinity, conductivity, numerous ions, nutrients, dissolved oxygen, temperature, DOC and detailed sampling/laboratory metadata. Its data come from the Water Quality Portal, NEON and the US EPA National Lakes Assessment and are harmonized in a lake-centred schema.

Limitations: it represents a subset of lakes in the conterminous United States, not global freshwater; the chemistry is surface/epilimnetic rather than a full vertical profile. The LAGOS-US RESERVOIR extension classifies a subset of lakes >=4 ha as natural lakes or reservoirs, with reported accuracy around 80%. Preserve classification confidence and do not treat it as perfect ground truth.

Data citation: Shuvo et al. (2023), LAGOS-US LIMNO v5, DOI [10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c](https://doi.org/10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c). [LAGOS-US documentation](https://lagoslakes.org/lagos-research-platforms/lagos-us/).

**Access caveat:** EDI announced that repository API access requires authentication beginning July 30, 2026. Verify the current access workflow before designing automated extraction. Do not assume the old anonymous API workflow still works.

### Priority B — GEMStat v3: global cross-check

Use the open-policy archive's station, parameter and method metadata plus only the chemistry parameter groups needed for lake/reservoir analysis. The public archive contains records under CC BY 4.0 or equivalent; additional CC BY-NC records require portal access or a request. It is a global supplement, not necessarily a complete global census.

Dataset: [GEMStat v3](https://doi.org/10.5281/zenodo.18459694).

### Priority C — SWatCh v2: global multi-source sample-level supplement

Filter sample records to lake/pond and reservoir classes separately. Retain original parameter name, fraction, units, source database, method, detection-limit flag, status, depth and date. Audit published harmonization conversions before accepting normalized fields. Do not count its contributing databases as independent sources.

Dataset: [SWatCh v2](https://doi.org/10.5281/zenodo.6484939).

### Cross-checks — PHALK and AWQDFGL

- PHALK provides pH and alkalinity site summaries and source lineage, but repeated samples are reduced to site medians and it overlaps GEMStat, WQP, Waterbase and other sources. Use it for cross-checking, not as an independent sample pool. Its file-level license conflict remains unresolved.
- AWQDFGL provides global lake-focused records and morphology, with strong nutrient/trophic coverage but incomplete major-ion/carbonate coverage in its public repository inventory. Its source compilation and rights need review before pooling. It is a complement, not the sole chemistry basis.

### WQP retrieval route

The Water Quality Portal exposes queryable station, activity and result services, including site-type and characteristic filters. Its web-services guide documents direct CSV/TSV downloads and summary queries. USGS dataRetrieval documentation gives an explicit example filtering Lake, Reservoir, Impoundment sites and reports 18 lake sites measuring phosphorus in Dane County, Wisconsin. This demonstrates the query pattern, not national coverage.

Version caveat: the legacy WQP interface does not include USGS data added after March 11, 2024; the WQX 3.0 beta and separate USGS Samples API must be considered for current USGS observations. Do not treat the legacy portal as complete.

Sources: [WQP web services guide](https://www.waterqualitydata.us/webservices_documentation/); [USGS sample-data example](https://doi-usgs.github.io/dataRetrieval/articles/samples_data.html); [WQP user guide](https://www.waterqualitydata.us/portal_userguide/).

## 2. What each candidate layout must be based on

A candidate layout is an observed environmental profile or scenario family, not an arbitrary combination of independent constituent averages. It must have:

1. A defined waterbody class and subtype. Natural lakes, ponds, reservoirs and flowing waters remain separate unless later analysis demonstrates a defensible grouping.
2. A documented population and geography: region, climate/biome where available, waterbody size/depth context and observation period.
3. Co-occurring chemistry, preferably measured at the same site and sampling event. If different dates are joined, define and disclose the temporal matching window.
4. Core chemistry dimensions: pH; alkalinity/ANC and carbonate context; major cations (Ca, Mg, Na, K); major anions (bicarbonate/carbonate, chloride, sulfate); dissolved inorganic nutrient forms where available (ammonium, nitrate/nitrite, orthophosphate); and conductivity or a clearly defined dissolved-solids proxy.
5. Physical context: water temperature, dissolved oxygen, sampling depth and season where available. Surface/epilimnetic measurements must not be treated as bottom-water chemistry.
6. Distributional support: sample and site counts, median and quantiles, spread, censored/below-detection handling, missingness and method comparability.
7. Source lineage and independence. Detect derivative datasets and repeated source records before counting support.

A profile may have gaps in less central constituents, but gaps must be explicit. Do not fill missing chemistry with global means and describe the result as an observed natural profile.

## 3. Working sufficiency threshold

Use this as a screening rule, not a universal statistical law:

- At least 30 reasonably independent waterbodies per proposed profile, after duplicate and source-lineage reconciliation.
- Support from at least two genuinely distinct monitoring programs or primary source families where feasible.
- More than one region, or a clearly stated restricted reference population.
- Enough repeated sampling to identify whether the profile is stable or strongly seasonal; otherwise label it a seasonal snapshot.
- Co-occurrence for the core chemistry dimensions in a meaningful subset of those waterbodies. Marginal distributions assembled from unrelated sites do not pass.
- Report uncertainty and sensitivity to weighting by sample, site and waterbody. Do not let heavily sampled lakes silently dominate a site-level profile.

A rare but scientifically meaningful profile with fewer than 30 independent waterbodies can remain provisional, but must not be presented as equally well-supported as the main starting profile.

## 4. Readiness gates

The research is sufficient to define the **starting environment** when one profile passes the evidence gate, its major chemical relationships are internally consistent (including charge/elemental accounting where measurements allow), and uncertainty is documented.

The research is sufficient to define **more than one viable layout** when at least one additional, materially distinct profile family also passes the gate, or one well-supported family contains at least two robustly separable subtypes with genuine observed co-occurrence. That means at least two evidence-backed layouts in total: the starting environment and one defensible alternative. Alternatives must differ in more than one isolated concentration and must not be assembled by mixing unrelated quantiles.

This establishes evidence-backed environmental starting conditions. It does not by itself prove biological viability. That must later be tested against the organism's encoded capabilities and the simulation's material, energy and reaction constraints.

## 5. Required extraction outputs

The next extraction pass should produce:

- A normalized observation table preserving raw characteristic, value, unit, fraction/speciation, detection-limit/censoring flag, method, date, depth, site and provider identifiers.
- A site/waterbody table with class, location, morphology/context and classification confidence.
- A provenance crosswalk identifying source database, derivative datasets and probable duplicate observations.
- A coverage matrix showing, by waterbody class and source, site counts and co-sampled records for each core chemistry dimension.
- A profile comparison with site-level summaries and joint/co-occurring chemistry, not only independent constituent histograms.

No EvoSim environmental concentration, scenario definition or source weighting is approved by this research plan.

## Sources

- Shuvo et al. (2023), [LAGOS-US LIMNO v5](https://doi.org/10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c); [LAGOS-US platform](https://lagoslakes.org/lagos-research-platforms/lagos-us/).
- Heinle et al. (2026), [GEMStat v3](https://doi.org/10.5281/zenodo.18459694).
- Rotteveel et al. (2022), [SWatCh v2](https://doi.org/10.5281/zenodo.6484939).
- Batalla et al. (2026), [PHALK](https://doi.org/10.5281/zenodo.15591825).
- Naderian et al. (2024), [AWQDFGL paper](https://doi.org/10.1016/j.resconrec.2023.107401); [repository](https://github.com/roohollahnoori/AWQDFGL).
- [Water Quality Portal web services](https://www.waterqualitydata.us/webservices_documentation/); [USGS dataRetrieval sample-data documentation](https://doi-usgs.github.io/dataRetrieval/articles/samples_data.html).
