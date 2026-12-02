# Freshwater Raw-Observation Extraction and Scenario Sufficiency Gate

**Date:** 2026-12-02  
**Branch:** research/freshwater-access-schema-audit  
**Status:** Research plan and evidence gate only. No raw observation rows or scenario concentration profiles are claimed here.

## Purpose

Define the evidence needed before EvoSim specifies its starting freshwater environment and more than one defensible alternative layout. A large total number of unrelated measurements is not enough. Each proposed layout must be grounded in observed waterbody profiles with credible chemistry co-occurrence and physical context.

## 1. Dataset extraction priority

### Priority A — Water Quality Portal WQX 3.0: direct lake-classified observation extraction

The immediate executable route is the Water Quality Portal's WQX 3.0 Result service, rather than assuming the LAGOS-US LIMNO package can be downloaded. WQP supports station, activity and physical/chemical result retrieval. Query lake-classified sites and each characteristic separately; preserve station, activity, method, fraction, result status, units, censoring/detection-limit fields, date and depth. Start with pH, alkalinity/acid-neutralizing capacity, calcium, magnesium, sodium, potassium, chloride, sulfate, bicarbonate/carbonate, dissolved inorganic nitrogen species, phosphorus species, dissolved oxygen and temperature. Do not combine several characteristicName values in a single nested query where the service warns of unexpected behavior.

The legacy WQP interface does not include USGS data added after March 11, 2024. Use the WQX 3.0 beta ResultWQX3 service for current USGS observations, while recording that the service remains in development and should be cross-checked. The legacy and WQX3 result schemas differ; retain the original response fields and document the mapping rather than forcing them into one schema prematurely.

**Waterbody classification limitation:** WQP's common siteType filter groups "Lake, Reservoir, Impoundment". It does not by itself reliably separate natural lakes from reservoirs. Preserve original station type and use a validated external lake/reservoir crosswalk where possible; otherwise report this combined stratum separately.

Sources: [WQP web services guide](https://waterqualitydata.us/beta/webservices_documentation/); [WQP user guide](https://waterqualitydata.epa.gov/portal_userguide/); [dataRetrieval WQX3 examples](https://doi-usgs.github.io/dataRetrieval/articles/Status.html).

### Priority A2 — LAGOS-US LIMNO: ideal integrated target, but access is not confirmed

LAGOS-US LIMNO v5 is an excellent integrated lake-chemistry source: surface/epilimnetic measurements from 1975–2021, with pH, alkalinity, conductivity, ions, nutrients, dissolved oxygen, temperature, DOC and sampling/laboratory metadata. Its observations were compiled from WQP, NEON and EPA National Lakes Assessment.

However, the current LAGOSUS package documentation explicitly says that only the LOCUS module is publicly downloadable through the general-user function; LIMNO is described as an unreleased module requiring local data folders available to development-team members. The LAGOS website still lists the LIMNO data repository, so this discrepancy requires confirmation from the data owners. Do not make the extraction schedule depend on access to LIMNO until a public package download or authorized access is verified.

Data citation: Shuvo et al. (2023), LAGOS-US LIMNO v5, DOI [10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c](https://doi.org/10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c). [LAGOS-US platform](https://lagoslakes.org/lagos-research-platforms/lagos-us/); [LAGOSUS access documentation](https://cont-limno.github.io/LAGOSUS/).

### Priority A3 — LAGOS-NE LIMNO: accessible lake-only complement

LAGOS-NE LIMNO provides quality-controlled, unit-standardized surface/epilimnetic observations for approximately 10,000 lakes in 17 northeastern and midwestern US states, covering 1965–2013 and 87 monitoring programs. Its strongest coverage is Secchi depth, chlorophyll-a, total/dissolved phosphorus and nitrogen, color and DOC. It does not supply the full major-ion/alkalinity suite needed alone to define complete chemistry profiles. Use it for lake-classified nutrient and organic-matter context and for cross-checking, not as a substitute for major-ion datasets.

Source: [LAGOS-NE platform and data description](https://lagoslakes.org/lagos-research-platforms/lagos-ne/); DOI [10.6073/pasta/08c6f9311929f4874b01bcc64eb3b2d7](https://doi.org/10.6073/pasta/08c6f9311929f4874b01bcc64eb3b2d7).

### Priority B — GEMStat v3: global cross-check

Use the open-policy archive's station, parameter and method metadata plus only the chemistry parameter groups needed for lake/reservoir analysis. The public archive contains records under CC BY 4.0 or equivalent; additional CC BY-NC records require portal access or a request. It is a global supplement, not necessarily a complete global census.

Dataset: [GEMStat v3](https://doi.org/10.5281/zenodo.18459694).

### Priority C — SWatCh v2: global multi-source sample-level supplement

Filter sample records to lake/pond and reservoir classes separately. Retain original parameter name, fraction, units, source database, method, detection-limit flag, status, depth and date. Audit published harmonization conversions before accepting normalized fields. Do not count its contributing databases as independent sources.

Dataset: [SWatCh v2](https://doi.org/10.5281/zenodo.6484939).

### Cross-checks — PHALK and AWQDFGL

- PHALK provides pH and alkalinity site summaries and source lineage, but repeated samples are reduced to site medians and it overlaps GEMStat, WQP, Waterbase and other sources. Use it for cross-checking, not as an independent sample pool. Its file-level license conflict remains unresolved.
- AWQDFGL's public GitHub repository exposes lake-linked pH, turbidity and lake-surface-water-temperature CSVs, plus lake-name/coordinate data. Header and initial-row inspection confirms fields for sample date/year, depth (where supplied), flags and measured value. The inspected pH rows include missing values as well as numeric values, so missingness and flags must be retained. The public repository inventory inspected here does not expose a corresponding major-ion/alkalinity suite; AWQDFGL cannot alone define a complete chemistry profile. Its full distributions and provenance still require row-level extraction and paper/license review.

### Extraction execution notes

WQP's documentation confirms separate Result, Station and Activity endpoints and a WQX 3.0 ResultWQX3 service with fullPhysChem, basicPhysChem and narrow profiles. The legacy service supports CSV and site-type filters; the WQX3 guide documents the current beta result schema. Query one characteristic at a time, then join using station and activity identifiers. This is the planned extraction route; no WQP observation rows have yet been retrieved in this audit.

Sources: [WQP legacy services](https://waterqualitydata.us/webservices_documentation/); [WQX 3.0 services](https://waterqualitydata.us/beta/webservices_documentation/); [USGS dataRetrieval status and WQX3 guidance](https://doi-usgs.github.io/dataRetrieval/articles/Status.html).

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

## 2.1 Preliminary raw-row inspection — AWQDFGL

A first limited row-level inspection was completed against the public [AWQDFGL repository](https://github.com/roohollahnoori/AWQDFGL). This is an access/schema and missingness screen, not a representative statistical analysis.

- The pH CSV was inspected in ten 5,000-line blocks distributed across the file (49,999 data rows in total). The inspected blocks contained 6,260 numeric pH values and 43,739 missing/non-numeric entries (87.5% missing in this selected row sample). The numeric subset ranged from pH 4.5 to 11.0, with sample median 8.1, 5th percentile 6.8 and 95th percentile 9.2.
- The inspected rows covered 2,208 distinct lake identifiers and 17 country-code prefixes, but about 80% of the selected rows were from the USA. The file is ordered by source identifiers, and the blocks are a systematic positional screen rather than a probability sample. These quantiles must **not** be presented as a global lake pH distribution or used to set EvoSim values.
- The pH schema preserves unique sample ID, lake ID, sample date/year, sampled depth and a value-flag field. Initial rows include both numeric and missing pH entries; missingness and flags cannot be discarded.
- The LSWT and turbidity files have distinct lake-linked sample records and include date; turbidity also includes sample depth and value flags. Their identifiers make cross-file matching worth testing, but matching a lake ID alone does not establish same-date/same-depth co-occurrence.
- The inspected public repository inventory contains no evident major-ion/alkalinity dataset table. AWQDFGL therefore cannot independently define a complete water chemistry profile.

**Conclusion:** AWQDFGL is a useful raw-data source for pH, surface temperature, turbidity and lake context, but its missingness, source composition and chemistry gaps prevent profile selection at this stage. The sampled pH quantiles are recorded only as a diagnostic of the inspected slice.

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
- [LAGOS-NE LIMNO](https://doi.org/10.6073/pasta/08c6f9311929f4874b01bcc64eb3b2d7).
- [WQP legacy services](https://waterqualitydata.us/webservices_documentation/); [WQX 3.0 services](https://waterqualitydata.us/beta/webservices_documentation/); [USGS dataRetrieval WQX3 guidance](https://doi-usgs.github.io/dataRetrieval/articles/Status.html).


## 6. Execution checkpoint — 2026-12-02

The first extraction pass was initiated against the selected primary sources. This is an access/extraction checkpoint, not a completed raw-data analysis:

- **LAGOS-US LIMNO v5:** confirmed EDI package identifier `edi.1439.5`. EDI announced that REST API access requires authentication and an API access key, effective July 30, 2026. No API key or user credentials were supplied. Do not paste an EDI password, JWT or access key into chat or commit it to the repository. The dataset documentation confirms the required chemistry and sampling/laboratory metadata are present, but no LIMNO observation rows were retrieved.
- **GEMStat v3:** opened the public Zenodo v3 archive and inspected its ZIP preview. It exposes the member inventory, including metadata and relevant Alkalinity, Bicarbonate, Calcium, Chloride, Magnesium, Sodium, Potassium, Carbon, nitrogen, phosphorus, pH, dissolved-gas, temperature and conductance groups. The ZIP is 201.3 MB. The browser preview exposes filenames and sizes, not CSV rows; direct archive retrieval did not complete in this execution. No measurements were parsed.
- **Water Quality Portal:** verified that its public REST interface supports station, result and summary queries, CSV/TSV output, and filtering by site type, characteristic and date. Its guide warns that legacy WQX 2.2 omits USGS data submitted after March 11, 2024; the WQX 3.0 beta must be considered for current USGS observations. The query interface is a viable extraction route, but no result CSV was successfully retrieved in this pass.
- **SWatCh v2 and PHALK:** remain secondary targets after a lake-specific row-level dataset is available. Their documented source overlap and harmonization/licensing caveats remain in force.

### Exact next input needed

To continue with LAGOS as the primary dataset, provide EDI package `edi.1439.5` as a downloaded archive, or its LIMNO chemistry CSVs plus the data dictionary and associated source/method metadata. Do not send EDI credentials or API access keys. Once the files are attached, the next pass can normalize observations, reconcile lake identifiers and source lineage, calculate co-sampled chemistry coverage, and produce evidence-backed candidate profiles.

Until raw rows are available, this extraction pass has produced **zero new concentration distributions and zero validated candidate layouts**. The evidence thresholds remain unchanged; no numerical environment values are selected.
