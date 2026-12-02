# Constructing a Representative Static Freshwater Reference Profile

**Status:** Research synthesis and provisional recommendations; no new scientific or implementation decision is approved by this document.  
**Research date:** 2026-12-02  
**Governing scope:** The approved initial reference is a deliberately selected, scientifically plausible lake-like freshwater baseline. Natural lakes are primary; reservoirs contribute as a distinct, traceable evidence stratum; rivers are comparative and are not silently pooled. The simulation's aggregate material representation remains authoritative.

## 1. Purpose

Determine how to construct a scientifically defensible static starting environment from heterogeneous freshwater observations without creating a chemically incoherent "global average" or importing unnecessary molecular detail.

This review addresses:
- what population a reference profile represents;
- how waterbody class, depth, season, geography, and sampling design affect comparability;
- which statistical summaries are defensible for skewed environmental data;
- how to retain uncertainty and provenance without making the initial world stochastic; and
- how to move from a broad evidence base to one coherent static simulation condition.

This is a methodology review, not a concentration dataset. It does not perform sample-level analysis; the limited AWQDFGL extraction is documented separately in `LAKE-RAW-DATA-EXTRACTION-LOG.md` and the dataset research register. No numerical starting values are proposed here.

## 2. Main finding: do not treat all freshwater observations as exchangeable

Freshwater chemistry is structured by waterbody type and environmental context. EPA reference-condition guidance explicitly recommends classifying waterbodies so that natural variability within a class is lower than variability between classes. Relevant lake factors include depth, morphometry, origin, hydrodynamics, residence time, watershed characteristics, alkalinity, color, hardness, iron, pH, silica, and temperature. Stream factors include flow continuity, channel form, slope, substrate, retention, canopy, and system size.

The global lake/reservoir synthesis by Dordoni et al. (2023) also shows that the apparent "typical" major-ion chemistry changes with the weighting method: sample/site summaries and water-volume-weighted summaries do not answer the same question. Lakes and reservoirs should not be silently treated as interchangeable, and reservoirs should not automatically stand in for natural lakes.

River chemistry has its own strong gradients. CAMELS-Chem analysis of 506 minimally impacted US rivers (412,801 data points) found that long-term mean concentrations of 16 major solutes generally decreased with mean discharge, with elevated concentrations in arid climates and lower concentrations in humid climates. This demonstrates that even a screened minimally impacted river population is not a single chemically uniform class.

**Implication for EvoSim:** a pooled all-freshwater mean would combine distinct hydrochemical populations. It could describe the arithmetic average of a particular database, but it would not necessarily describe a real, internally coherent freshwater environment.

Sources:
- EPA, [Reference Condition: Classification](https://www.epa.gov/n-steps-online/reference-condition-classification)
- Dordoni et al. (2023), [A preliminary global hydrochemical comparison of lakes and reservoirs](https://doi.org/10.3389/frwa.2023.1084050)
- Li et al. (2022), [Climate Controls on River Chemistry](https://doi.org/10.1029/2021EF002603)

## 3. Reference population and waterbody classes

The broader evidence frame includes both lakes and rivers, but the user-approved initial reference profile is lake-like. Lake observations are primary; reservoir observations contribute as a distinct, traceable stratum with identity and context retained; reservoir weighting and constituent-specific comparability remain open. River observations remain comparative evidence and are not silently pooled into the lake-like profile.

### 3.1 Separate evidence by class before considering synthesis

At minimum, preserve these distinctions in the research data:
- river/stream;
- natural lake;
- reservoir or impoundment, where present in source data;
- groundwater, estuarine, marine, and wetland observations as excluded or separately classified rather than silently included.

The lake/reservoir distinction matters because hydrology, residence time, stratification, and water-column mixing influence chemistry. The EPA lake guidance identifies depth, surface area, watershed-to-lake ratio, geology, retention time, stratification, and mixing as useful contextual variables.

### 3.2 Do not collapse lake depth and seasonal state

Many lakes stratify for extended periods. Density gradients can create chemically distinct surface and bottom water masses, including differences in oxygen and dissolved constituents. The EPA and lake-monitoring guidance recommend considering both epilimnetic and hypolimnetic conditions and multiple seasonal states when characterizing lakes. A surface-water sample is not a proxy for the whole lake under stratified conditions.

The project already distinguishes optional dissolved oxygen as a constituent and uses a static initial reference condition. The research implication is not to add a full seasonal or vertical runtime model. It is to avoid using bottom-water, surface-water, turnover, and mixed-water observations as if they were identical samples of one population.

### 3.3 Preserve class even if the initial simulation uses one condition

The evidence register should retain the source waterbody class and context. A later initial-world scenario can select one coherent reference condition from that evidence. The selection should be explicit and documented, not an accidental consequence of whichever class has the most records.

Sources:
- EPA, [Reference Condition: Classification](https://www.epa.gov/n-steps-online/reference-condition-classification)
- EPA, [Selection and Characterization of Reference Conditions for Lakes and Reservoirs](https://www.epa.gov/sites/default/files/2019-03/documents/lake-reservoir-tech-guidance-doc-1998.pdf)
- Boehrer & Schultze (2008), [Stratification of lakes](https://doi.org/10.1029/2006RG000210)
- Pennsylvania DEP, [Aquatic Life Assessment Methods — lake physicochemistry](https://www.dep.pa.gov/Business/Water/CleanWater/WaterQuality/Pages/Assessment-Book.aspx)

## 4. What should "representative" mean?

There are at least three different statistical targets. They should not be conflated.

| Target | Question answered | Main limitation |
|---|---|---|
| Typical sampled site | What does the median sampled site look like in this dataset? | Monitoring intensity and site counts can bias representation |
| Typical waterbody | What does a typical lake or river system look like, giving each waterbody a defined unit of weight? | Requires repeated observations to be summarized within waterbody first |
| Typical water volume | What chemistry characterizes the greatest share of water volume? | Large lakes/reservoirs dominate; this may not represent a typical habitat or patch |

Dordoni et al. show why weighting matters for lake/reservoir chemistry. A large number of observations from one heavily monitored system can also overwhelm less-sampled systems if raw samples are pooled without hierarchical aggregation.

**Recommended analytical sequence (provisional):**
1. Summarize repeated measurements within each site or waterbody for a defined time/depth window.
2. Summarize across waterbodies within a class, so heavily sampled sites do not automatically dominate.
3. Report class-level distributions and coverage.
4. If a combined cross-class summary is ever calculated, label its weighting target explicitly; do not call it the universal freshwater average.

A waterbody-weighted summary is a useful default for describing the typical system. It is not automatically the correct weighting for every simulation question. Volume weighting may be relevant to global water inventory, but not necessarily to the typical microbial habitat. The initial EvoSim patch/world is not a global water-volume census.

## 5. Central tendency and distribution shape

Freshwater concentration data are often right-skewed and may span orders of magnitude. EPA water-quality data guidance notes that logarithmic transformations can often make right-skewed water-quality distributions more symmetric. Australian and New Zealand water-quality guidance describes the median as robust to extreme values and the geometric mean as often appropriate for positive, right-skewed data.

No single estimator should be applied blindly to every variable:
- **Median:** robust description of a typical observed value, especially with skew and outliers.
- **Geometric mean:** useful for strictly positive values with multiplicative/log-normal variation; it is not defined for zero or negative values.
- **Arithmetic mean:** useful when the target is an additive mass or concentration average and when the distribution/weighting supports that interpretation; sensitive to high values.
- **Quantiles/ranges:** needed to show environmental spread and uncertainty; a single central value hides meaningful heterogeneity.

EPA reference-condition computation guidance commonly estimates distributions and selects percentiles, often under a log-normal assumption where appropriate. It also stresses that the chosen percentile depends on sample size, homogeneity, and confidence in the reference population. These percentile choices are developed for regulatory nutrient criteria and must not be imported as EvoSim defaults.

**Provisional recommendation:** report median, geometric mean where valid, and selected quantiles for candidate variables during analysis. Select one central value for a static scenario only after checking its distribution, units, detection limits, weighting, and chemical coherence. Do not designate the 75th or 90th percentile as the simulation baseline merely because these appear in regulatory guidance.

Sources:
- EPA, [Reference Condition: Computation](https://www.epa.gov/n-steps-online/reference-condition-computation)
- EPA, [Exploring Water Quality Data](https://www.epa.gov/sites/default/files/2015-10/documents/technote1_exploring_data.pdf)
- Australian and New Zealand Guidelines, [Data preparation and exploration](https://www.waterquality.gov.au/anz-guidelines/monitoring/data-analysis/data-preparation)
- USDA NRCS, [National Water Quality Handbook — Basic Statistics](https://www.nrcs.usda.gov/sites/default/files/2022-10/National%20Water%20Quality%20Handbook.pdf)

## 6. Chemical coherence: avoid independently averaging everything

A collection of individually typical parameter values is not guaranteed to form a chemically plausible water sample. Variables are linked by geochemical processes, hydrology, and analytical constraints. For example, pH, alkalinity, dissolved inorganic carbon, and major-ion composition are related; oxygen varies with temperature, biological activity, mixing, and depth.

Where a source provides major-ion measurements, ionic-balance checks can help assess analytical consistency. Dordoni et al. used a charge-balance criterion to identify a subset for parts of their synthesis. That published criterion is a data-quality precedent, not an EvoSim acceptance threshold.

Chemical composition data can also be subject to constant-sum constraints. Compositional-data literature warns that correlations among proportions can be misleading because components are constrained to sum to a fixed total. For EvoSim, this supports a practical rule: derive composition from coherent quantities and documented bases rather than independently averaging percentages or fractions that were calculated from different totals.

This does **not** require EvoSim to track every ion or molecule. It is an offline research/validation concern. The runtime can retain the established aggregate materials and selected identified dissolved species.

Sources:
- Dordoni et al. (2023), [Global hydrochemical comparison](https://doi.org/10.3389/frwa.2023.1084050)
- Egozcue et al. (2024), [Exploring geochemical data using compositional techniques](https://doi.org/10.1016/j.gexplo.2024.107385)
- Buccianti & Grunsky (2014), [Compositional data analysis in geochemistry](https://doi.org/10.1016/j.gexplo.2014.03.022)

## 7. A static scenario can preserve uncertainty without runtime randomness

The approved design is a static initial reference condition; uncertainty metadata does not automatically create runtime stochasticity. This is compatible with good environmental practice.

Keep separate:
1. **Scenario value:** the fixed concentration, condition, or aggregate inventory used by the initial simulation.
2. **Evidence distribution:** the observed spread across eligible sites/waterbodies.
3. **Uncertainty/provenance metadata:** sample count, geographic coverage, waterbody class, dates, depth, analytical method, source lineage, estimator, and confidence/uncertainty where available.
4. **Sensitivity alternatives:** separately named candidate parameterizations that can be run intentionally, not randomly selected during initialization.

A static scenario therefore remains reproducible while the scientific evidence and uncertainty remain visible. A range in the research record is not itself a runtime random variable.

PHALK is a useful example of why measured and modeled data must remain distinct: it includes measured-site records as well as modeled basin estimates. Modeled values can provide spatial context or gap-filling evidence, but should not be presented as direct measurements or mixed indiscriminately with observations.

Sources:
- Batalla, Martínez-Artero & Catalan (2026), [PHALK: global pH and alkalinity synthesis](https://doi.org/10.1038/s41597-026-07028-2)
- EPA, [Reference Condition](https://www.epa.gov/n-steps-online/reference-condition)

## 8. Proposed workflow for EvoSim reference-profile construction

The following is a provisional research workflow, not an approved implementation contract.

### Stage A — define admissibility and stratification
- Use the already established inland surface-water scope.
- Keep rivers, natural lakes, and reservoirs distinguishable.
- Keep groundwater, marine/estuarine records, and non-target environments out of the pooled reference population.
- Record geography/climate, season/date, depth/layer, sampling type, analytical method, and measured-versus-modeled status where available.
- Track dataset lineage to identify duplicated source observations reused by synthesis products.

### Stage B — characterize coverage before estimating values
For each relevant variable, report:
- number of observations;
- number of unique sites and waterbodies;
- number of countries/regions represented;
- temporal coverage;
- waterbody-class coverage;
- depth/season coverage;
- analytical method and detection-limit coverage;
- proportion measured directly versus derived/modelled.

Do not interpret a large row count as broad representativeness if those rows are concentrated in a small number of sites or regions.

### Stage C — analyze distributions within class
- Summarize within site/waterbody before across-site aggregation.
- Inspect skew, zeros, censored values, outliers, and unit/method harmonization.
- Calculate robust central tendencies and quantiles.
- Compare classes and contexts before considering any pooled statistic.
- Check chemical relationships and applicable quality-control constraints.

### Stage D — choose a coherent initial scenario
- Choose a named, ecologically coherent reference class or scenario from the evidence.
- Set its values using an explicit estimator and weighting rule.
- Check that the selected values can coexist chemically and are supported by the relevant data.
- Record alternative plausible scenarios as named sensitivity cases, not as hidden randomness.
- Keep the initial condition static unless a separate approved decision changes that architecture.

### Stage E — document traceability
Every selected value should link to:
- source dataset and source record/table;
- measurement or derivation status;
- unit conversion and method;
- waterbody class and sampling context;
- aggregation/weighting procedure;
- estimator and uncertainty summary;
- rationale for inclusion/exclusion.

## 9. Provisional recommendations

| Topic | Research recommendation | Status |
|---|---|---|
| Reference-profile target | Lake-like initial reference profile; retain the broader inland-water evidence frame but keep lakes, reservoirs and rivers stratified | Established target; class handling remains a research requirement |
| Waterbody classes | Keep rivers, natural lakes, and reservoirs distinguishable in evidence and analysis | Provisional methodological recommendation |
| Sampling unit | Aggregate repeated samples within site/waterbody before across-waterbody summaries | Provisional methodological recommendation |
| Weighting | Use waterbody-level weighting as a candidate description of a typical system; report volume weighting separately if relevant | Provisional methodological recommendation |
| Central tendency | Compare median, geometric mean where valid, and quantiles; choose per-variable based on distribution and purpose | Provisional methodological recommendation |
| Chemical coherence | Validate joint plausibility; do not independently combine incompatible marginal averages | Provisional methodological recommendation |
| Static initialization | Select one explicit coherent scenario; preserve evidence ranges and alternatives as metadata/sensitivity cases | Provisional methodological recommendation |
| Runtime stochasticity | Do not convert metadata uncertainty into runtime randomness | Consistent with established decision |
| Baseline meaning | Deliberately selected, scientifically plausible baseline; not a global mean or a claim of the statistically most common waterbody | Established by user approval |

## 10. Open questions that still require project-owner decisions

1. **Lake-like scenario subtype:** Which lake subtype, trophic context, climate/geographic reference class, depth/layer and seasonal window should define the baseline evidence stratum?
2. **Reservoir weighting and comparability:** Reservoirs are established as a contributing evidence stratum; the weighting and constituent-specific comparability rules remain open.
3. **Constituent-specific estimator:** Which site/sample weighting and estimator should be selected for each constituent after its distribution, measurement basis, censoring and chemical coherence are assessed?
4. **Sensitivity cases:** Which alternative scenarios, if any, should be retained for later calibration?

The lake-like target, reservoir contribution as a distinct evidence stratum and deliberate-baseline meaning are established by later project-owner approval. The remaining questions concern how to operationalize those decisions from the evidence; no numerical profile or estimator is assumed.

## 11. Relationship to existing project records

This review supplements, and does not replace:
- [Reference Freshwater Dataset Research Register](../REFERENCE-FRESHWATER-DATASET-RESEARCH.md) — candidate datasets, coverage, and retrieval routes.
- [Step 0.1 Research Source Inventory](STEP-0.1-RESEARCH-SOURCE-INVENTORY.md) — source roles across EvoSim's coarse-grained architecture.
- [Step 0.1 Coarse-Grained Modeling Research](STEP-0.1-COARSE-GRAINED-MODELING-RESEARCH.md) — modeling abstraction and complexity boundaries.

The established architecture remains unchanged. No concentration, constituent, runtime process, or environmental scenario is approved by this review. The next evidence step is raw-data extraction and class-stratified descriptive analysis when source files are accessible; documented source routes remain in the dataset register.

## 12. References

1. U.S. EPA. [Reference Condition: Overview](https://www.epa.gov/n-steps-online/reference-condition).
2. U.S. EPA. [Reference Condition: Identify Reference Water Bodies](https://www.epa.gov/n-steps-online/reference-condition-identify-reference-water-bodies).
3. U.S. EPA. [Reference Condition: Classification](https://www.epa.gov/n-steps-online/reference-condition-classification).
4. U.S. EPA. [Reference Condition: Computation](https://www.epa.gov/n-steps-online/reference-condition-computation).
5. Dordoni, M. et al. (2023). [A preliminary global hydrochemical comparison of lakes and reservoirs](https://doi.org/10.3389/frwa.2023.1084050).
6. Li, Z. et al. (2022). [Climate Controls on River Chemistry](https://doi.org/10.1029/2021EF002603).
7. Boehrer, B. & Schultze, M. (2008). [Stratification of lakes](https://doi.org/10.1029/2006RG000210).
8. Pinheiro, R. et al. (2021). [Global patterns in freshwater physicochemical properties](https://doi.org/10.1111/brv.12711).
9. Maranger, R., Jones, S.E. & Cotner, J.B. (2018). [Stoichiometry of carbon, nitrogen, and phosphorus through the freshwater aquatic continuum](https://doi.org/10.1002/lol2.10080).
10. Wymore, A.S. et al. (2021). [Dissolved nitrogen species in streams across biomes](https://doi.org/10.1029/2021GB006953).
11. Egozcue, J.J. et al. (2024). [Exploring geochemical data using compositional techniques](https://doi.org/10.1016/j.gexplo.2024.107385).
12. Batalla, M. et al. (2026). [PHALK: a global synthesis of pH and alkalinity in inland waters](https://doi.org/10.1038/s41597-026-07028-2).
13. Australian and New Zealand Governments. [Data preparation and exploration](https://www.waterquality.gov.au/anz-guidelines/monitoring/data-analysis/data-preparation).
