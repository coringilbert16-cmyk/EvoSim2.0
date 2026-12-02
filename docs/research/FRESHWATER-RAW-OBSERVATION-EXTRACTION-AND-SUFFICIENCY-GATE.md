# Freshwater Raw-Observation Extraction and Scenario Sufficiency Gate

**Date:** 2026-12-02  
**Branch:** research/freshwater-access-schema-audit  
**Status:** Evidence gate plus source selection. AWQDFGL's pH file has been scanned row-by-row, but no complete co-occurring chemistry profiles or scenario concentration sets have been established.

## Purpose

Define the evidence needed before EvoSim specifies its starting freshwater environment and more than one defensible alternative layout. A large total number of unrelated measurements is not enough. Each proposed layout must be grounded in observed waterbody profiles with credible chemistry co-occurrence and physical context.

## 1. Dataset extraction priority

### Priority A — EPA National Lakes Assessment 2022: primary coherent lake/reservoir chemistry dataset

Use the NLA 2022 water-chemistry file as the first complete profile dataset. The survey selected 904 lakes and reservoirs larger than 1 ha across the lower 48 states and nine aggregated Omernik Level III ecoregions, targeting 1,000 site visits including QA revisits. Approximately half of the selected lakes were resampled from NLA 2017. The sample is a probability survey, not a convenience sample, and includes both lakes and reservoirs. The sample frame covers natural or man-made freshwater lakes, ponds and reservoirs larger than 1 ha, at least 1 m deep, with at least 0.1 ha of open water; the 2022 survey excludes the Great Lakes, mine ponds, retention basins, cooling ponds and tidally influenced lakes. NLA 2022's Technical Support Document provides a derived LAKE_ORIGIN field (NATURAL or MAN-MADE), and field metadata record hydrologic type (seepage, drainage or reservoir). This makes natural/man-made and hydrologic subsetting possible, but the origin assignment is a weight-of-evidence classification based on field observations, maps, imagery and waterbody history—not a perfect binary ground truth. Preserve the original class and any uncertainty rather than treating every reservoir-like feature as equivalent.

The NLA 2022 laboratory protocol measures 20 bulk-water chemistry parameters, plus chlorophyll-a from a separate sample: pH, conductivity, turbidity, acid-neutralizing capacity (ANC), DOC, ammonia-N, nitrate/nitrite, TN, TP, dissolved TN/TP, sulfate, chloride, nitrate, calcium, magnesium, sodium, potassium, silica and true color. It also records dissolved oxygen and temperature in the water-column profile. This provides the joint chemistry and physical context required for the first profile comparison.

A major advantage is that EPA explicitly calculates an ion-balance difference for each sample from Ca, Mg, Na, K, ammonium, chloride, nitrate, sulfate, ANC and pH. Use the original measured values and EPA's ion-balance result as a quality-control cross-check; independently recompute equivalents and inspect flagged or poor-balance samples rather than treating every reported concentration as equally reliable. Keep filtered and unfiltered fractions distinct: the protocol filters the cation/anion and dissolved nutrient aliquots at 0.4 µm, while pH, ANC, conductivity and turbidity are measured on unfiltered water. Total and dissolved nutrient forms must not be conflated.

Required files: NLA 2022 Water Chemistry, Site Information, Hydrographic Profile and their matching metadata. Join by the survey's site/sample/visit identifiers, not lake name. Keep revisit samples separate for QC and repeatability; they are not independent lakes. Use survey design weights for national prevalence estimates, but also report unweighted site-level chemistry distributions for scenario construction.

Dataset landing page: [NLA 2022 archive, DOI 10.23719/1531936](https://catalog.data.gov/dataset/national-lakes-assessment-2022-datafiles-for-report-national-lakes-assessment-the-fourth-c); [EPA NLA data files](https://www.epa.gov/national-aquatic-resource-surveys/data-national-aquatic-resource-surveys). Scope and lake-origin definitions: [NLA waters included](https://www.epa.gov/national-aquatic-resource-surveys/what-waters-are-included-national-aquatic-resource-surveys); [NLA 2022 Technical Support Document](https://www.epa.gov/system/files/documents/2024-11/national-lakes-assessment-2022_tsd_august2024.pdf).

### Priority A2 — NLA 2017 and 2012: temporal and subtype comparison

Use the 2017 and 2012 water-chemistry and site-information files to identify repeatable chemistry patterns and support distinct lake/reservoir subtypes. The NLA 2022 design deliberately resampled about half of the 2017 lakes, so matching those sites allows within-lake comparison across survey years. Do not treat the 2017 resamples as independent confirmation of the 2022 observations. Compare only analytes with compatible methods, fractions, reporting limits and units; keep survey wave and sampling season explicit.

Sources: [NLA 2017 archive](https://www.epa.gov/national-aquatic-resource-surveys/reports-and-data-national-lakes-assessment-2017); [NLA 2012 archive](https://www.epa.gov/national-aquatic-resource-surveys/national-results-and-regional-highlights-national-lakes).

### Priority A3 — Water Quality Portal WQX 3.0: expansion and independent monitoring-program coverage

After the NLA baseline is analyzed, use WQP to extend profiles beyond the survey's geographic and temporal scope. WQP supports station, activity and physical/chemical result retrieval. Query lake-classified sites and each characteristic separately; preserve station, activity, method, fraction, result status, units, censoring/detection-limit fields, date and depth. Start with pH, ANC/alkalinity, major ions, nutrient species, dissolved oxygen and temperature.

The legacy WQP interface does not include USGS data added after March 11, 2024. Use the WQX 3.0 beta ResultWQX3 service for current USGS observations, while recording that the service remains in development and should be cross-checked. The legacy and WQX3 result schemas differ; retain original response fields and document the mapping rather than forcing them into one schema prematurely.

**Waterbody classification limitation:** WQP's common siteType filter groups "Lake, Reservoir, Impoundment". It does not by itself reliably separate natural lakes from reservoirs. Preserve original station type and use a validated external lake/reservoir crosswalk where possible; otherwise report this combined stratum separately.

Sources: [WQP legacy services](https://waterqualitydata.us/webservices_documentation/); [WQX 3.0 services](https://waterqualitydata.us/beta/webservices_documentation/); [USGS dataRetrieval WQX3 guidance](https://doi-usgs.github.io/dataRetrieval/articles/Status.html).

### Priority B — GEMStat v3: global cross-check

Use the open-policy archive's station, parameter and method metadata plus only the chemistry parameter groups needed for lake/reservoir analysis. The public archive contains records under CC BY 4.0 or equivalent; additional CC BY-NC records require portal access or a request. It is a global supplement, not necessarily a complete global census.

Dataset: [GEMStat v3](https://doi.org/10.5281/zenodo.18459694).

### Priority C — SWatCh v2: global multi-source sample-level supplement

Filter sample records to lake/pond and reservoir classes separately. Retain original parameter name, fraction, units, source database, method, detection-limit flag, status, depth and date. Audit published harmonization conversions before accepting normalized fields. Do not count its contributing databases as independent sources.

Dataset: [SWatCh v2](https://doi.org/10.5281/zenodo.6484939).

### Cross-checks — PHALK and AWQDFGL

- PHALK provides pH and alkalinity site summaries and source lineage, but repeated samples are reduced to site medians and it overlaps GEMStat, WQP, Waterbase and other sources. Use it for cross-checking, not as an independent sample pool. Its file-level license conflict remains unresolved.
- AWQDFGL's public GitHub repository exposes lake-linked pH, turbidity, lake-surface-water-temperature (LSWT) and Secchi-depth CSVs, plus lake-name/coordinate data. The complete pH CSV has 264,062 records; 85.3% are missing or non-numeric, numeric values range from pH 2.0 to 11.74, and the coarse median is near 8.0. Missingness is strongly position-dependent, so this is not a representative pH distribution. Full scans of the other measurement files found: LSWT 11,966 records across 1,240 lakes (median 25.8 °C; 5th–95th percentiles 15.0–34.3 °C); turbidity 14,614 records across 1,011 lakes (median 6.21 NTU; 5th–95th percentiles 0.7–99.7 NTU); Secchi depth 199,944 records across 9,954 lakes (median 2.3 m; 5th–95th percentiles 0.42–6.71 m). These are pooled global marginal distributions, not matched joint profiles; maxima (LSWT 48.7 °C, turbidity 3,100 NTU, Secchi 61.7 m) need source-level validation before use. Method metadata show heterogeneous protocols: 9,557 pH records with method metadata (including 5,503 pH-POT and 2,712 pH-POT-25), 2,083 turbidity records (1,609 MZWQL-WI-7_2_7 and 474 NEPH), 352 LSWT records (all TEMP-Hg), and 8,032 Secchi records (7,579 SECCHI_VIEW_UNKNOWN). The repository does not expose a corresponding major-ion/alkalinity suite; AWQDFGL cannot define complete chemistry profiles. Preserve flags, source lineage, methods and sampling metadata; do not use these pooled marginals to construct synthetic co-occurrence.

### WQP live-service reconnaissance — first confirmed lake station

A concrete WQP lake station was identified through the current portal: **Pug Hole**, station ID `LEECHLAK_WQX-MH-04000300-PH`, maintained by the Leech Lake Band of Ojibwe in Beltrami County, Minnesota. The portal identifies its monitoring-location type as **Lake** (not merely the combined lake/reservoir/impoundment filter) and reports 2025 records in major inorganics, minor metals, nutrients, physical and biological groups. This is useful as a known-station test case for checking the WQX3 result and activity schemas and retaining waterbody classification. The portal's site page does not expose individual result values in its indexed summary, so this is not yet a chemistry profile.

The WQP WQX3 guide confirms:
- Result endpoint: `/wqx3/Result/search`; station endpoint: `/wqx3/Station/search`.
- Result profiles: `narrow`, `basicPhysChem`, and `fullPhysChem`; sampling activities have their own endpoint.
- Filters include site ID, site type, characteristic name, sample medium, date range, provider, and output format.
- A result request can be checked with a temporary request-status receipt; retain the request ID and provider counts as extraction provenance.
- WQX3 remains a beta/in-development service, so validate returned counts and schema before treating it as complete.

Known test station: [Pug Hole WQP record](https://www.waterqualitydata.us/provider/STORET/LEECHLAK_WQX/LEECHLAK_WQX-MH-04000300-PH/). The current WQP portal search result provides station metadata and characteristic-group date coverage, but this research session has not retrieved the raw WQX3 result rows. Do not describe this as completed observation extraction.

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

## 2.1 Raw-row inspection — AWQDFGL

The full public AWQDFGL pH CSV was inspected by line-range reads rather than downloading the 11 MB file. The scan covered 264,062 data rows across the file.

- 38,880 rows contained numeric pH values; 225,182 were missing or non-numeric: **85.3% missing**.
- Numeric values ranged from pH 2.0 to 11.74. A half-unit-bin summary places the median in the 8.0 bin, the interquartile range in the 7.5–8.5 bins, and the 5th–95th percentile bands in the 6.5–9.0 bins. These are coarse bin-derived summaries, not exact quantiles.
- Missingness is strongly position-dependent: in successive 50,000-row blocks, numeric coverage ranged from about 0.8% to 55.6%; the final partial block had about 42.2% numeric coverage. The file is grouped by source/country identifiers, so missingness is likely structured by source or region rather than random.
- The schema preserves unique sample ID, lake ID, sample date/year, sampled depth and a value-flag field. Missing values and flags must be retained in any later extraction.
- Initial row-range checks of the separate lake-surface-water-temperature and turbidity CSVs confirm lake-linked sample records with dates; turbidity also carries sample depth and value flags. A shared lake identifier alone does not establish same-date/same-depth co-occurrence.
- The public repository inventory does not expose a corresponding major-ion/alkalinity suite. AWQDFGL cannot independently define a complete chemistry profile.

**Conclusion:** AWQDFGL provides substantial pH row volume but high, structured missingness and insufficient carbonate/major-ion coverage. Its current pH file cannot be treated as a representative global pH distribution without source-stratified missingness analysis and validation against primary source records. It is a useful secondary pH/context source, not a basis for selecting an EvoSim starting profile.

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

- U.S. EPA, [NLA 2022 archive](https://catalog.data.gov/dataset/national-lakes-assessment-2022-datafiles-for-report-national-lakes-assessment-the-fourth-c), DOI 10.23719/1531936; [NLA 2022 Laboratory Operations Manual](https://www.epa.gov/system/files/documents/2022-07/LOM%20NLA%202022%20Version1.1_220519_0.pdf); [NLA 2022 Field Operations Manual](https://nepis.epa.gov/Exe/ZyPURL.cgi?Dockey=P1015CVC.TXT); [NLA 2022 Technical Support Document](https://www.epa.gov/system/files/documents/2024-11/national-lakes-assessment-2022_tsd_august2024.pdf).
- U.S. EPA, [NLA 2017 archive](https://www.epa.gov/national-aquatic-resource-surveys/reports-and-data-national-lakes-assessment-2017); [NLA 2012 archive](https://www.epa.gov/national-aquatic-resource-surveys/national-results-and-regional-highlights-national-lakes).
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
