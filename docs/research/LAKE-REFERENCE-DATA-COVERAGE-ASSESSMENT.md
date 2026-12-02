# Lake-Like Reference Profile — Dataset Coverage Assessment

**Status:** Source-level coverage assessment; no source is approved as the exclusive authority and no chemistry values are selected.  
**Date:** 2026-12-02  
**Governing decisions:** See [Decision Status Register](../DECISION-STATUS-REGISTER.md), including the 2026-12-02 approval for a lake-like initial reference, eligible reservoir evidence, and a deliberately selected scientifically plausible baseline.

## 1. Assessment objective

Identify which available datasets can support construction of the initial lake-like freshwater reference condition, and how reservoir observations contribute as a distinct evidence stratum while preserving chemistry and context.

The target is not a pooled global mean. It is a deliberately selected, chemically coherent static baseline supported by multiple comparable sources. The established aggregate-inventory model remains unchanged: source chemistry is evidence for the selected environmental materials and identified dissolved species, not a requirement to model every measured parameter or ion.

This assessment reviews dataset documentation, published coverage, parameter groups, sampling context, and source lineage. It does not claim raw records have been downloaded, merged, or statistically analyzed in this environment.

## 2. Executive assessment

The best evidence strategy is **complementary, lake-first triangulation**:

1. **LAGOS-US LIMNO** is the strongest currently identified lake chemistry dataset for detailed surface/epilimnetic chemistry and contextual metadata, but it is geographically restricted to the conterminous United States.
2. **SWatCh** is the strongest standardized multi-source cross-waterbody chemistry product for major ions, carbonate/alkalinity, dissolved nutrient species, carbon, pH and temperature. It explicitly separates lake/pond, reservoir, and riverine site classes, but lake/reservoir sample counts are much smaller than river counts and geographic coverage is uneven.
3. **AWQDFGL (Naderian et al. 2024)** is an important global lake-specific complement for nutrient/trophic variables, oxygen, carbon and lake morphology. It is not a comprehensive major-ion/carbonate chemistry source.
4. **GEMStat v3** is a broad primary monitoring archive with station, parameter and analytical-method metadata. It should be queried for lake/reservoir stations and used as corroborating primary evidence; overall holdings are river-dominated and geographically uneven.
5. **PHALK** provides a valuable measured-site pH/alkalinity compilation plus modeled basin estimates. Measured-site values are potential corroboration; modeled estimates must remain separately identified.
6. **WQP, EEA Waterbase, LAGOS-NE, and source literature** are targeted corroboration and gap-filling sources, subject to method, source-lineage and duplicate checks.
7. **GLORICH and river-focused derivatives** are not primary lake evidence. Use them for secondary cross-checks or for understanding inflow/source-water context, not as direct substitutes for lake observations.

No one dataset covers every target variable, region, time period, and lake/reservoir context at adequate depth. A multi-source design is necessary.

## 3. Candidate-by-candidate assessment

### 3.1 LAGOS-US LIMNO — priority A for detailed lake chemistry

**Coverage and structure**
- In situ epilimnetic/surface-water physical, chemical and biological observations for a subset of LAGOS-US lakes.
- Sampling period: 1975–2021.
- Data harmonized from USGS Water Quality Portal, NEON, and US EPA National Lakes Assessment.
- Variables include nutrients, chlorophyll-a, DOC, color, temperature, dissolved oxygen, pH, alkalinity, conductivity, numerous ions, contaminants, and turbidity.
- Sampling dates, field/laboratory methods, and additional observation metadata are provided.
- The broader LAGOS-US platform provides context for 479,950 lakes and reservoirs over 1 ha in the 48 conterminous states, with lake identifiers linking chemistry to location, morphology, watershed and ecological context.

**Strengths**
- Best currently identified integrated lake-specific surface chemistry source with relatively rich contextual and analytical metadata.
- Provides an explicit epilimnetic/surface-water sampling frame, useful for constructing a coherent lake-surface reference rather than accidentally mixing surface and deep-water observations.
- Can be linked to lake morphology, watershed, connectivity and reservoir classification products.

**Limitations**
- United States only; cannot establish global central values by itself.
- Surface/epilimnetic observations do not characterize the whole water column or a stratified hypolimnion.
- Chemistry coverage is a subset of the much larger lake inventory; lake count is not chemistry sample count.
- Underlying WQP/NEON/NLA observations can overlap with other derivative products. Deduplicate by source observation and lineage.

**Assessment:** Core lake chemistry anchor; regional representativeness must be checked against independent global and other regional sources.

Sources:
- [LAGOS-US platform](https://lagoslakes.org/lagos-research-platforms/lagos-us/)
- [LAGOS-US LIMNO v5, DOI 10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c](https://doi.org/10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c)

### 3.2 SWatCh — priority A for harmonized chemistry and class comparison

**Coverage and structure**
- 33,722 sites and 5,062,980 samples across seven continents, 1960–2022.
- 24 water-chemistry variables, with separate sample fractions/speciation and data for streams, rivers, canals, ponds, lakes and reservoirs.
- Includes Ca, Mg, K, Na, alkalinity, acid neutralization capacity, carbonate, bicarbonate, sulfate, nitrate, nitrite, chloride, fluoride, phosphorus, phosphate, ammonium, pH, temperature, CO2, TIC, DIC, TOC and DOC, plus Al and Fe.
- Distinguishes lake/pond, reservoir and river/stream/canal classes.
- Standardizes variable naming and units; provides detection-limit/censoring information; removes duplicate site/sample records and flagged poor-quality data.
- Some records lack analytical-method metadata; the article reports 565 distinct methods among records where methods were available.

**Published lake/reservoir coverage counts**
The article's Table 3 reports site counts by minimum time-series length and progressively stricter variable groupings. These are site counts, not sample counts. The groupings are cumulative: a site in a later group also meets the preceding group requirements.

| Site class | Acidity (pH) | Basicity | Acid anions | Metallic cations | Weak acids | Other |
|---|---:|---:|---:|---:|---:|---:|
| Lake/pond, at least 1 year | 6,490 | 2,474 | 1,989 | 447 | 242 | 242 |
| Lake/pond, at least 5 years | 1,635 | 408 | 371 | 73 | 73 | 73 |
| Lake/pond, at least 10 years | 735 | 71 | 66 | 44 | 44 | 44 |
| Lake/pond, at least 15 years | 420 | 55 | 55 | 1 | 1 | 1 |
| Reservoir, at least 1 year | 210 | 33 | 31 | 5 | 1 | 1 |
| Reservoir, at least 5 years | 137 | 27 | 19 | 3 | 1 | 1 |
| Reservoir, at least 10 years | 75 | 14 | 11 | 2 | 0 | 0 |
| Reservoir, at least 15 years | 26 | 4 | 3 | 0 | 0 | 0 |

For interpretation:
- “Acidity” means pH.
- “Basicity” includes alkalinity, hardness, ANC, carbonate, bicarbonate, calcium and magnesium.
- “Acid anions” includes sulfate, nitrate and nitrite.
- “Metallic cations” includes Al and Fe.
- “Weak acids” includes CO2, TOC/DOC and ammonium.
- “Other” includes temperature, K, Na, Cl, F, P, PO4 and DIC.

**Strengths**
- Excellent cross-class comparison because lakes/ponds and reservoirs are explicitly separated.
- Broad chemical scope aligns unusually well with the already approved major dissolved ion, inorganic carbon, nutrient, pH and optional oxygen evidence needs.
- Explicit fraction/speciation and censoring metadata reduce the risk of mixing dissolved and total/unfiltered quantities.
- Published methods describe deduplication across GEMStat, GLORICH and Waterbase inputs.

**Limitations**
- Built primarily to support freshwater acidification research, not to represent the full range of lake ecological conditions.
- Lake/pond coverage falls sharply as additional chemistry groups and long time series are required. Reservoir coverage is much thinner, especially for full chemistry.
- Geographic coverage is concentrated in North America, South America and Europe; the article identifies important gaps in Africa, Asia and Australia.
- Reservoir sites are concentrated in equatorial and arid regions in this release, so their pooled values may be geographically biased.
- The article reports a large number of analytical methods and incomplete method metadata; harmonized units do not make all methods analytically equivalent.
- The archive excludes some GEMStat data because of publication restrictions.
- The article's database release is 2022-era; newer primary datasets should be checked before treating it as current.

**Assessment:** High-priority standardized backbone for lake/reservoir chemical comparisons, especially major ions and carbonate/alkalinity. Do not treat the combined lake/pond class as natural lakes without checking pond records, or its global distribution as geographically balanced.

Sources:
- Rotteveel, Heubach & Sterling (2022), [SWatCh paper](https://doi.org/10.5194/essd-14-4667-2022)
- [SWatCh dataset DOI 10.5281/zenodo.6484939](https://doi.org/10.5281/zenodo.6484939)

### 3.3 AWQDFGL — A Water Quality Database for Global Lakes — priority A for lake nutrient/ecological context

**Coverage and structure**
- 866,390 water-quality records from 13,876 lakes in 77 countries, 1933–2022.
- Includes 55,629 morphometric records.
- 264,061 unique chlorophyll-a records; the paper also reports total phosphorus and total nitrogen in 138,591 locations.
- Additional variables include ammonium, nitrate/nitrite, dissolved oxygen, oxygen saturation, DOC, TOC, total organic nitrogen, total suspended solids, total iron, turbidity, and lake surface-water temperature.
- Lake morphology includes surface area, perimeter, maximum depth and altitude, with country/region context.

**Strengths**
- One of the largest identified global lake-specific water-quality compilations.
- Broad geographic coverage and long time span.
- Nutrient and ecological indicators can help select a plausible lake trophic/organic context and avoid an initial baseline that is accidentally eutrophic or unusually oligotrophic.
- Morphometric fields can support stratification by lake size/depth.

**Limitations**
- Strongly oriented toward chlorophyll-a, nutrients and ecological/trophic condition.
- Does not provide a comprehensive major-ion and carbonate-system inventory suitable as the sole chemical source.
- Measurement density varies by constituent and lake; chlorophyll-a coverage is much larger than some supporting variables.
- Compilation uses multiple repositories, published articles, maps, government/private reports and earlier lake databases. Audit source lineage and duplicated records before pooling with source datasets.
- Verify variable-specific sample dates, depth, method, fraction, and access/licensing conditions in the actual files.

**Assessment:** Essential complementary global lake dataset for nutrient, oxygen, DOC/TOC and trophic-context evidence; not a substitute for LAGOS/SWatCh major-ion chemistry.

Sources:
- Naderian et al. (2024), [A water quality database for global lakes](https://doi.org/10.1016/j.resconrec.2023.107401)
- [AWQDFGL repository](https://github.com/roohollahnoori/AWQDFGL)

### 3.4 GEMStat v3 — priority A/B for primary global monitoring corroboration

**Coverage and structure**
- Open archive v3: more than 50 million measurements, 622 parameters, 22,982 stations, 42 countries, 1906–2024.
- Archive is 201.3 MB and contains 80 parameter-group CSV files plus station, parameter and analytical-method metadata.
- Full GEMStat portal is larger, reporting more than 61 million entries, over 31,000 stations and more than 90 participating countries (January 2026 portal summary).
- Station metadata include waterbody type; the portal reports river stations dominate, followed by groundwater and lakes.

**Strengths**
- Primary national monitoring submissions and detailed station/parameter/method metadata.
- Potentially valuable for lake and reservoir-specific corroboration, particularly where local monitoring networks are strong.
- Versioned archive and explicit license/access distinctions.

**Limitations**
- Open archive is a subset of the full portal and is not geographically balanced.
- River stations dominate the full portal; lake-specific coverage must be queried rather than inferred from overall totals.
- Provider methods, station classifications, units and sample fractions require parameter-specific harmonization.
- GEMStat is also an upstream source for SWatCh and other compilations; observations must not be counted twice.

**Assessment:** Important primary source for targeted lake/reservoir extraction and corroboration, but not a stand-alone representative lake dataset.

Sources:
- [GEMStat v3 archive](https://doi.org/10.5281/zenodo.18459694)
- [GEMStat data availability](https://gemstat.org/about/data-availability/)

### 3.5 PHALK — pH and alkalinity site-summary synthesis — priority B for cross-checking, B for modeled spatial context

**Coverage and structure**
- Compiles measured pH and alkalinity from repositories and literature for rivers, lakes/reservoirs and wetlands.
- Includes site-level median summaries (not original repeated sample rows) and modeled basin-scale estimates across 1,034,083 HydroBASINS units.
- Associated ions and conductivity were also collated for quality assurance.

**Strengths**
- Directly relevant to pH and alkalinity.
- Provides broad spatial context and explicit distinction between measured and modeled information.
- Useful for cross-checking source coverage and identifying geographic gaps.

**Limitations**
- Measured and modeled values must remain separate.
- Waterbody type must be filtered to the lake/reservoir target; the measured-site files mix rivers, lakes/reservoirs and wetlands.
- The article and Zenodo record state CC BY 4.0, while the bundled README states CC BY-NC-SA 4.0; data-file reuse rights require author/repository clarification before redistribution.
- PHALK reuses GLORICH, GEMStat, Waterbase, WQP and other sources; it is a synthesis/lineage node, not an independent additional observation pool.
- Modeled basin estimates should not be treated as lake measurements or inserted into a lake sample distribution without a defensible mapping model.

**Assessment:** Use measured-site medians as a pH/alkalinity cross-check after class filtering and lineage audit; use modeled values for coverage context only. Do not count PHALK as independent raw observations or redistribute its files until the license discrepancy is resolved.

Sources:
- Batalla et al. (2026), [PHALK paper](https://doi.org/10.1038/s41597-026-07028-2)
- [PHALK dataset DOI 10.5281/zenodo.15591825](https://doi.org/10.5281/zenodo.15591825)

### 3.6 EPA National Lakes Assessment 2022 — priority A for co-measured US lake/reservoir chemistry

**Coverage and structure**
- Probability-based GRTS survey selected 904 unique lakes across nine aggregated ecoregions and targeted 1,000 visits: 96 sites were revisited within 2022 for QA (808 single visits plus 96 double visits). Of the 904 unique sites, 451 were previously sampled in NLA 2017 and 453 were new. Index period: June–September 2022. National estimates represent the survey target population, not individual lake conditions.
- Sample frame: freshwater waters larger than 1 ha, at least 1 m deep and at least 0.1 ha open water; excludes Great Lakes, mine ponds, retention basins, cooling ponds and tidally influenced lakes.
- EPA's derived LAKE_ORIGIN field (NATURAL/MAN-MADE) and field hydrologic class (seepage/drainage/reservoir) support classification. LAKE_ORIGIN is a weight-of-evidence assignment, not perfect ground truth; preserve original class and uncertainty. Keep ponds separately classified.
- EPA publishes a dedicated water-chemistry CSV and metadata, plus site-information, sample-grid and hydrographic-profile files linked by UID/Unique ID.
- Twenty parameters are measured from each bulk water-chemistry sample, including pH, conductivity, ANC, DOC, ammonia-N, nitrate-nitrite, TN, TP, TDN, TDP, sulfate, chloride, nitrate, Ca, Mg, Na, K, silica and turbidity/true color. Dissolved oxygen and temperature are in the separate hydrographic-profile data, not the 20-analyte bulk panel.

**Strengths**
- Strong sample-level co-measurement design and a probability-based survey frame.
- Detailed laboratory manual documents filtration, preservation, methods, reporting limits, precision/bias objectives, ion-balance checks and conductivity checks.
- Useful for constructing and validating a coherent lake/reservoir reference chemistry sample rather than combining unrelated marginal distributions.

**Limitations**
- United States only and sampled in summer 2022; it cannot alone establish global or year-round representativeness.
- EPA data are public domain unless otherwise specified; confirm the accompanying metadata for any dataset-specific limitations or restrictions.
- ANC is not to be silently relabelled as total alkalinity.
- TN/TP and dissolved totals remain aggregates; they do not provide a complete allocation to dissolved nutrient species.
- The ammonia-N method measures ammonia and ammonium together; the relative proportion depends on pH. Nitrate/nitrite separation is method-dependent.
- Survey-specific QA thresholds are not universal EvoSim data-admissibility rules.
- Raw data bytes have not yet been parsed in this research pass.
- NLA 2012/2017 water-chemistry and site files provide temporal/subtype comparisons. Matched 2022/2017 sites are repeat observations, not independent confirmation; compare only compatible analytes, methods, fractions and reporting limits.

**Assessment:** Highest-priority sample-level extraction for the US lake/reservoir stratum and a key chemical-coherence anchor; use global sources for comparison, not as a substitute for its co-measured sample structure.

Sources:
- [EPA NLA 2022 reports and data](https://www.epa.gov/national-aquatic-resource-surveys/reports-and-data-national-lakes-assessment-2022)
- [EPA NARS data catalogue](https://www.epa.gov/national-aquatic-resource-surveys/data-national-aquatic-resource-surveys)
- [NLA 2022 Laboratory Operations Manual](https://www.epa.gov/system/files/documents/2022-07/LOM%20NLA%202022%20Version1.1_220519_0.pdf) · [NLA 2022 Technical Support Document](https://nepis.epa.gov/Exe/ZyPURL.cgi?Dockey=P101BEJB.txt) · [NLA 2022 Quality Assurance Project Plan](https://nepis.epa.gov/Exe/ZyPURL.cgi?Dockey=P1015CPN.txt) · [NLA 2022 Field Operations Manual](https://nepis.epa.gov/Exe/ZyPURL.cgi?Dockey=P1015CVC.TXT)

### 3.7 LAGOS-NE LIMNO — priority B for regional lake corroboration

- Approximately 10,000 lakes in 17 northeastern/midwestern US states and five tribes; 1965–2013.
- Provides quality-controlled, unit-standardized surface/epilimnetic nutrient, DOC, color and chlorophyll data, with programme, method and observation metadata.
- Useful independent regional comparison with LAGOS-US, but likely overlapping source programmes/records and narrower major-ion coverage.
- Do not count LAGOS-NE and LAGOS-US as independent where underlying observations are shared.

Sources:
- [LAGOS-NE platform](https://lagoslakes.org/lagos-research-platforms/lagos-ne/)
- [LAGOS-NE data paper](https://doi.org/10.1093/gigascience/gix101)

### 3.8 WQP — priority B for targeted US primary-record checks

- Includes lake and reservoir observations alongside streams and other site types.
- Provides sample results and metadata, including site, project, method and detection/quantitation-limit context.
- Valuable for validating LAGOS-derived values and filling gaps, but the portal is an integration of heterogeneous agency submissions, not one harmonized sample design.
- Query API/version and source programme must be recorded; duplicate overlap with LAGOS-US, SWatCh, GEMStat and other products is expected.

Sources:
- [Water Quality Portal](https://www.waterqualitydata.us/)
- [WQP user guide](https://waterqualitydata.us/portal_userguide/)

### 3.9 EEA Waterbase — priority B for European lake corroboration

- Includes European lake and river monitoring data with long temporal coverage.
- Useful for regional triangulation, especially where SWatCh and GEMStat reuse its records.
- Constituent-level coverage, dissolved fraction, methods and sample context must be assessed per parameter and dataset release.
- Do not treat EEA Waterbase and derivatives containing it as independent observations.

Source:
- [EEA Waterbase — Water Quality ICM](https://www.eea.europa.eu/en/datahub/datahubitem-view/fbf3717c-cd7b-4785-933a-d0cf510542e1)

### 3.10 GLORICH and river-focused derivatives — priority C for lake baseline

- GLORICH is a large river chemistry database with major ions, nutrients, carbon, alkalinity, pH, oxygen and temperature.
- It is not a lake dataset. Its role is secondary: cross-checking general freshwater chemistry, understanding inflow/catchment chemistry, and detecting implausible lake-only results.
- Do not use river concentrations as lake values merely to fill a missing lake constituent.

Source:
- [GLORICH overview](https://www.geo.uni-hamburg.de/en/geologie/forschung/aquatische-geochemie/glorich.html)

## 4. Coverage by EvoSim evidence need

| EvoSim evidence need | Strongest candidates | Assessment |
|---|---|---|
| Major dissolved ions | SWatCh; LAGOS-US LIMNO; targeted GEMStat/WQP; global lake literature | Good candidate coverage, but lake-only sample counts and dissolved-fraction/method compatibility require extraction |
| Carbonate system and alkalinity | SWatCh; LAGOS-US LIMNO; PHALK measured sites; GEMStat | Good for alkalinity/bicarbonate/carbonate and pH; direct species-specific CO2 coverage may be sparse and needs exact field audit |
| Dissolved inorganic carbon aggregate/species | SWatCh; LAGOS-US LIMNO; PHALK-associated records; specialized lake datasets | Partial coverage; do not infer all three species from a DIC total without a separately documented calculation and required conditions |
| Dissolved nitrogen species | SWatCh; LAGOS-US LIMNO; AWQDFGL; LAGOS-NE; GEMStat | Useful evidence for ammonium and nitrate/nitrite; variable-specific lake counts, dissolved fractions and detection limits need extraction |
| Dissolved phosphorus species | LAGOS-US; SWatCh (P/PO4); LAGOS-NE; GEMStat; AWQDFGL | Coverage likely fragmented; total P and dissolved/soluble reactive P are not interchangeable |
| Dissolved oxygen | LAGOS-US; AWQDFGL; GEMStat; SWatCh | Good potential surface-water evidence; preserve depth, temperature, time and stratification context |
| Temperature | LAGOS-US; AWQDFGL; GEMStat; SWatCh | Broad coverage, but temperature must match the selected lake-layer/season scenario |
| DOC/TOC and organic context | LAGOS-US; AWQDFGL; SWatCh; LAGOS-NE | Useful complementary coverage; DOC and TOC are distinct and not interchangeable |
| Trace constituents | GEMStat, LAGOS-US and targeted literature | Do not expand initial trace list unless needed; unresolved remains distinct from absent/zero |
| Trophic/ecological plausibility | AWQDFGL; LAGOS-US; LAGOS-NE | Strongest support for selecting a plausible lake ecological context, but trophic status itself is not yet selected |

## 5. Critical interpretation of reservoir evidence

Reservoir observations contribute to the lake-like evidence base as a distinct, traceable stratum. This established contribution does not mean automatic pooling or unweighted mixing with natural-lake observations.

Evidence supports three safeguards:

1. **Preserve identity:** retain the source classification as natural lake, reservoir, lake/pond unresolved, or other. Do not relabel a reservoir as a natural lake in the source data.
2. **Compare context:** assess residence time, depth/morphometry, mixing/stratification, catchment and climate context where metadata permit. Reservoir chemistry can be influenced by operational drawdown, inflow/outflow, age, and artificial mixing; compatibility must be assessed rather than assumed.
3. **Control influence:** do not let reservoir record volume or repeated sampling frequency determine the reference scenario by accident. The reservoir stratum's weighting and constituent-specific comparability rules must be explicit and supported by the chosen target scenario; the fact that reservoirs contribute is already established.

LAGOS-US RESERVOIR offers a useful natural-lake/reservoir classifier for a large US subset, but its published classification accuracy is approximately 80%; its label is therefore useful metadata, not unquestionable ground truth. SWatCh explicitly separates reservoir sites and provides a direct lake/pond-versus-reservoir comparison, but the reservoir sample is much smaller and geographically concentrated in the current release.

Sources:
- [LAGOS-US platform: RESERVOIR module](https://lagoslakes.org/lagos-research-platforms/lagos-us/)
- Rotteveel et al. (2022), [SWatCh](https://doi.org/10.5194/essd-14-4667-2022)
- Dordoni et al. (2023), [Global lake/reservoir hydrochemistry comparison](https://doi.org/10.3389/frwa.2023.1084050)

## 6. Source lineage and double-counting risk

Several apparent “independent” datasets share the same underlying observations:
- SWatCh incorporates GEMStat, GLORICH, Waterbase, WQP and other sources; its authors explicitly removed duplicates using site, date, variable, fraction, speciation and value identifiers.
- PHALK compiles observations from GLORICH, GEMStat, Waterbase, WQP and literature.
- LAGOS-US LIMNO includes observations sourced from WQP, NEON and National Lakes Assessment.
- AWQDFGL compiles from earlier global lake databases, repositories, publications and government/private sources.

Therefore, a row appearing in SWatCh, GEMStat and PHALK is not three independent observations. Likewise, a LAGOS-US record and the underlying WQP record are one observation lineage. Preserve source-observation identifiers, source dataset/version, source programme, and duplicate-resolution decisions.

A practical lineage graph should connect:
- primary monitoring programme or paper;
- original sample/observation ID;
- source archive and version;
- derivative/compiled datasets containing that observation;
- final selected reference-value calculation.

## 7. Recommended extraction order

This is a proposed research workflow, not an approved source exclusivity or weighting rule.

### Pass 1 — coherent lake/reservoir core
1. EPA NLA 2022: extract water chemistry, metadata, site information, sample grid and hydrographic profile; preserve survey weights, class/origin, QA flags, sample IDs and summer-2022 scope.
2. NLA 2017/2012: compare matched sites and compatible analytes/methods as temporal/subtype evidence; do not count resampled sites as independent observations.
3. WQP WQX 3.0: retrieve targeted primary lake-classified observations and current USGS records, preserving service version and source identifiers.

### Pass 2 — broad-source corroboration
4. SWatCh v2: chunked extraction of lake/pond and reservoir records, retaining sample fraction, method, detection-limit flags and source lineage.
5. GEMStat v3: extract relevant open-policy parameter groups with station/parameter/method metadata.
6. LAGOS-US LIMNO and LAGOS-NE: use their lake-specific chemistry/context where authenticated EDI access or public module access permits; avoid double-counting NLA/WQP-derived records.
7. AWQDFGL: use existing lake-linked pH/physical extracts and fill remaining context variables only where source lineage and measurement dates are available.

### Pass 3 — synthesis and gap filling
8. PHALK: site-median pH/alkalinity cross-check after waterbody-class filtering, source-lineage reconciliation and license clarification.
9. EEA Waterbase and peer-reviewed lake studies: fill specific species/depth/season/geographic gaps, retaining study context.
10. GLORICH and other river datasets: secondary comparison and catchment/inflow context only; do not silently pool into the lake-like profile.

## 8. Minimum coverage audit to run after extraction

For every variable and source, produce:
- number of raw rows and unique observations;
- number of unique lakes/reservoirs and sampling sites;
- country, continent, climate/biome and region coverage;
- observation dates and seasonal distribution;
- sample depth and layer (surface/epilimnion/metalimnion/hypolimnion/whole water column/unknown);
- waterbody classification and classification confidence;
- filtered/dissolved/total/unfiltered fraction and speciation;
- analytical method, laboratory/field method, units and detection limits;
- proportion censored, missing or derived;
- repeated samples per lake and per year;
- source lineage and duplicate overlap with other archives.

A dataset's headline total is not a sufficient coverage measure. A 5-million-row archive can still have sparse lake-only coverage for a particular species or a long-time-series subset.

## 9. What this assessment establishes — and what remains open

### Established by user approval
- Lake-like initial reference scenario.
- Reservoir observations contribute to lake-like reference evidence as a distinct, traceable stratum.
- “Typical” means a deliberately selected, scientifically plausible baseline.
- Static initial condition; evidence uncertainty does not automatically create runtime randomness.
- Use multiple comparable published datasets, preserve source conflict, and choose nominal-value methods per constituent.
- Retain geographic, waterbody, seasonal, sampling, measurement/derivation and provenance context.

### Provisional research recommendations
- Use NLA 2022 as the first coherent co-measured lake/reservoir source, with NLA 2017/2012 as matched temporal comparisons.
- Use WQP WQX 3.0, SWatCh, GEMStat, LAGOS-US/LAGOS-NE and AWQDFGL as complementary primary/global/regional sources according to access and coverage.
- Use PHALK as a site-summary cross-check after class/lineage review and resolution of the file-license discrepancy; use EEA Waterbase and river studies for targeted corroboration.
- Keep natural lake and reservoir identity visible through analysis.
- Build a source-lineage/deduplication graph before pooling.

### Still undecided
- Lake subtype, trophic context, climate/geographic reference class, depth/layer and seasonal sampling window.
- Reservoir weighting and constituent-specific comparability rules.
- Exact constituent species and numerical values.
- Variable-specific inclusion, comparability and censoring rules.
- Final estimators and any sensitivity scenarios.
- Initial salinity metric and basis.

No source has been approved as an exclusive authority. No concentration, species list, weight, threshold or estimator is established by this assessment.

## 10. References

1. Rotteveel, L., Heubach, F. & Sterling, S.M. (2022). [The Surface Water Chemistry (SWatCh) database](https://doi.org/10.5194/essd-14-4667-2022).
2. Naderian, D. et al. (2024). [A water quality database for global lakes](https://doi.org/10.1016/j.resconrec.2023.107401).
3. Shuvo, A.K. et al. (2023). [LAGOS-US LIMNO v5](https://doi.org/10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c).
4. Heinle, M. et al. (2026). [GEMStat v3 open archive](https://doi.org/10.5281/zenodo.18459694).
5. Batalla, M. et al. (2026). [PHALK global pH/alkalinity synthesis](https://doi.org/10.1038/s41597-026-07028-2).
6. Dordoni, M., Zappalà, P. & Barth, J.A.C. (2023). [A preliminary global hydrochemical comparison of lakes and reservoirs](https://doi.org/10.3389/frwa.2023.1084050).
7. [LAGOS-NE data paper](https://doi.org/10.1093/gigascience/gix101).
8. [Water Quality Portal](https://www.waterqualitydata.us/).
9. [EEA Waterbase — Water Quality ICM](https://www.eea.europa.eu/en/datahub/datahubitem-view/fbf3717c-cd7b-4785-933a-d0cf510542e1).
10. [GLORICH overview](https://www.geo.uni-hamburg.de/en/geologie/forschung/aquatische-geochemie/glorich.html).


## 11. First raw-file extraction — AWQDFGL pH and lake-surface-temperature tables

**Extraction status:** First direct record-level inspection completed on 2026-12-02 using the public AWQDFGL GitHub repository. This is a limited raw-file extraction, not a complete AWQDFGL audit and not a selected reference condition.

### 11.1 pH table

The repository's `pH.csv` was retrieved and parsed in full (11,331,211 bytes).

| Measure | Result |
|---|---:|
| Total table rows | 264,062 |
| Rows with numeric pH | 38,880 |
| Rows with missing/non-numeric pH | 225,182 |
| Unique lake identifiers among valid pH rows | 4,688 |
| Valid pH rows with parseable sample dates | 30,415 |
| Valid pH rows with a numeric depth entry | 25,690 |
| Valid pH rows with a non-empty pH flag | 1 |
| Valid pH observation years represented | 1956–2022 |

The 264,062 table rows must **not** be reported as pH sample count: only 38,880 rows contain numeric pH. The high missingness reflects the repository's broad lake-observation identifier structure and reinforces the need for variable-specific counts.

**Pooled valid-observation pH distribution** (all valid pH rows weighted equally):
- Minimum 2.00; 5th percentile 6.60; 25th percentile 7.57; median 8.10; 75th percentile 8.50; 95th percentile 9.20; maximum 11.74.

**Lake-balanced distribution** (calculate each lake's median across its valid pH rows, then summarize those 4,688 lake medians):
- Minimum lake median 4.50; 5th percentile 6.30; 25th percentile 7.50; median 8.10; 75th percentile 8.50; 95th percentile 9.10; maximum lake median 10.40.
- Median number of valid pH observations per lake: 1; 95th percentile: 25; maximum: 2,552.
- 939 lakes have at least five valid pH observations; 534 have at least ten.

**Interpretation and caveats**
- The close pooled and lake-balanced medians are a useful first descriptive check, but they do not establish the correct baseline pH. The dataset's observation distribution is highly uneven: most lakes have one valid record, while a small number have many repeated observations.
- The 2,552-observation maximum for one lake makes an unweighted pooled sample statistic vulnerable to repeat-sampling dominance. Lake-balanced summaries are therefore useful diagnostics, not yet an approved estimator.
- The numeric depth field is present, but its units and exact meaning were not established from the CSV header alone (`deepth sample`). Depth-specific use is blocked until the paper/data dictionary and source-level definitions are checked.
- The pH table contains both exact sample dates and a separate sample-year field; 255 rows lacked a parseable year under the extraction parser. Date/year normalization needs a documented rule.
- The pH table includes one non-empty flag among valid pH records. Flag semantics and original-source quality codes still need examination.
- The full source table includes extreme observations (2.00 and 11.74). These are not automatically errors; retain them pending method, lake, date, and source review rather than clipping them.

### 11.2 Lake surface-water temperature table

The repository's `LSWT.csv` was retrieved and parsed in full (420,726 bytes).

| Measure | Result |
|---|---:|
| Rows | 11,966 |
| Numeric temperature values | 11,966 |
| Unique lake identifiers | 1,240 |
| Observation years represented | 1973–2022 |
| Minimum | 0.1 °C |
| 5th percentile | 15.0 °C |
| Median | 25.8 °C |
| 95th percentile | 34.3 °C |
| Maximum | 48.7 °C |

**Interpretation and caveats**
- This is a distinct lake-surface-water-temperature table, not a demonstrated equivalent of in-situ epilimnetic temperature. Its measurement/derivation method, temporal aggregation, spatial source and quality-control rules must be checked before comparison with field measurements.
- The 48.7 °C maximum requires source-level validation; it is not to be silently discarded or treated as a plausible generic lake baseline.
- The table is useful as a candidate lake-surface temperature evidence source, but it cannot yet define the simulation's temperature.

### 11.3 Extraction limits and next checks

- The AWQDFGL repository contains a 3.67 MB `Lake_Metadata.zip`, a 21.44 MB `Measurement_Method.csv`, and additional lake morphology, turbidity, Secchi depth, altitude and history tables. These were identified in the repository inventory but have not yet been fully extracted and audited. A connector decoding error occurred while fetching the morphology table as UTF-8; this is a transport/encoding limitation, not evidence that the data are absent.
- The paper describes additional nutrient, oxygen, organic-carbon and trophic variables, but the repository inventory indicates that some are bundled in `Lake_Metadata.zip`. Their exact table schemas and variable-specific valid counts remain to be extracted.
- The AWQDFGL paper's data acquisition relies heavily on prior lake databases and published sources. Its lake identifiers and original source lineage must be connected before combining its pH observations with LAGOS, SWatCh, GEMStat, PHALK or primary records.
- The repository is publicly readable, but the associated publisher rights/licensing information should be checked before redistributing raw records or incorporating them into a public project data bundle.

### 11.4 Current extraction disposition

**Completed:** Full-file descriptive parsing of AWQDFGL `pH.csv` and `LSWT.csv`, including row counts, valid-value counts, unique lake identifiers, date coverage, depth-field presence, and descriptive quantiles.

**Not completed:** Raw-file extraction or statistical comparison for SWatCh, LAGOS-US LIMNO, GEMStat, AWQDFGL nutrient/oxygen/carbon tables, or the other supporting sources. No cross-dataset deduplication, source weighting, seasonal/depth filtering, or baseline-value selection has been performed.

Sources:
- [AWQDFGL repository and raw data files](https://github.com/roohollahnoori/AWQDFGL)
- [Naderian et al. (2024) paper and data description](https://doi.org/10.1016/j.resconrec.2023.107401)


### 11.5 Retrieval status for the other core archives

- **LAGOS-US LIMNO v5:** The EDI data citation and package are documented, but current LAGOSUS package documentation says only LOCUS and DEPTH are publicly downloadable through the general-user interface; LIMNO and GEO are unreleased modules requiring team access/local exports. Attempts to open the EDI package data endpoint through the available retrieval path were unsuccessful. Thus, LIMNO remains a high-priority target but no raw LIMNO rows have been extracted here. This is an access limitation, not a reason to downgrade its scientific relevance.
- **SWatCh v2:** Zenodo confirms the public `SWatCh_v2.csv` is approximately 1.5 GB, alongside a metadata ODS file and site shapefile. The dataset is publicly available, but the current connector cannot stream or filter this large binary archive into a record-level lake/reservoir subset. The published paper and metadata have been assessed; no raw SWatCh rows have been extracted in this session.
- **GEMStat v3:** The public archive is a roughly 201 MB ZIP with 80 parameter-group CSVs and station, parameter and analytical-method metadata. It is a viable next archive if a binary download/streaming route is available; no raw GEMStat rows have been extracted here.
- **AWQDFGL:** Full raw-file extraction succeeded for `pH.csv` and `LSWT.csv`. Remaining tables include the 3.67 MB `Lake_Metadata.zip`, 21.44 MB `Measurement_Method.csv`, morphology, altitude, turbidity and Secchi-depth files. Their extraction and lineage audit remain outstanding.

This retrieval audit supersedes any implication that the first three datasets have all been extracted. At this point only two AWQDFGL CSV tables have been directly parsed; the other core datasets are still represented by published documentation and repository/archive metadata.


## 2026-12-02 — raw-data extraction follow-up

The initial raw-file extraction and access audit is now recorded separately in [LAKE-RAW-DATA-EXTRACTION-LOG.md](LAKE-RAW-DATA-EXTRACTION-LOG.md). It documents parsed AWQDFGL pH, turbidity, Secchi-depth and lake-surface-temperature CSVs, along with the observed missingness and pooled descriptive statistics. It also records that the SWatCh archive has been verified but its 1.5 GB CSV has not yet been parsed, and that public LAGOS-US LIMNO access remains unresolved. These results do not change the source priorities or establish baseline values; see the extraction log for exact scope and caveats.
