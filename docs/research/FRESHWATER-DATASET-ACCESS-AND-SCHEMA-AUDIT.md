# Freshwater Dataset Access and Schema Audit

**Date:** 2026-12-02  
**Branch:** `research/freshwater-access-schema-audit`  
**Status:** Browser/documentation and source-code audit completed for PHALK, SWatCh v2 and GEMStat v3. This is not a raw-observation extraction or a baseline selection.

## Purpose

Continue the approved lake-like freshwater reference research using current source material. Keep measured observations, site-level summaries, modeled estimates and dataset-derived harmonizations distinct. Preserve lake, pond, reservoir, river and wetland classes rather than pooling them by default.

## 1. PHALK — useful global site-summary cross-check, not an independent raw dataset

**Dataset:** Batalla, Martínez-Artero & Catalan, *Global basin-scale mapping of pH and alkalinity in inland waters* (Scientific Data, 2026).  
**Zenodo:** [10.5281/zenodo.15591825](https://doi.org/10.5281/zenodo.15591825)

The publication and dataset documentation report:
- pH site summaries for 107,896 sites and alkalinity site summaries for 50,916 sites.
- 18 source databases and 55 scientific publications.
- Inland water classes include rivers, lakes/reservoirs and wetlands.
- Source observations were compiled May–July 2022; source records span 1883–2022.
- Repeated observations were summarized to a median per site, with earliest/latest year, observation count and descriptive statistics retained.
- The measured-site files are `pH_SurfaceWaters.csv` and `alkalinity_SurfaceWaters.csv`; `references_SurfaceWaters.csv` links source references through `site_reference`.
- A separate 160.1 MB file contains model-estimated pH/alkalinity by HydroBASINS sub-basin. Those are spatial predictions, not measured site observations, and must not be mixed into measured reference distributions.

### Provenance and quality-control implications

PHALK explicitly uses GLORICH, GEMStat, Waterbase, CESI and WQP among its major source repositories, plus regional repositories and literature. It therefore overlaps directly with several of EvoSim's other candidate sources. Treat PHALK as a harmonized derivative and site-summary cross-check, not an independent replicate to add to source counts. Use its source-reference crosswalk to identify overlap before combining any records.

The publication describes a 1 km site-pair duplicate screen using RMSE of site medians. If paired sites represent different water types (for example, lake versus stream), both are retained; otherwise the record with fewer observations is removed. This is useful provenance information, but does not eliminate the need to reconcile source lineage against the original archives.

Alkalinity quality control has important limitations:
- Only about 13% of sites had complete cation and anion records for direct ionic-balance checks; approximately 87% had incomplete chemistry.
- A Gaussian Naive Bayes classifier was trained on the complete subset (70/30 train/test split; reported test accuracy 78%) to classify records with partial information.
- The study reports 87% of incomplete records were predicted high quality.
- Where detection-limit information was available, below-detection values for measured ions were replaced by 0.1 times the detection limit for the ionic-balance procedure.
- The global upscaling model log-transformed alkalinity and coded negative/zero values as 0.1 for modeling; this modeling transform must not be mistaken for the measured-site values.

**Use in EvoSim:** compare measured-site pH and alkalinity medians after filtering to eligible lake records and retaining reservoirs separately. Do not use basin predictions as observed concentrations. Do not assume the 50,916 / 107,896 counts are lake-only counts. PHALK does not replace raw sample-level sources because it has already collapsed repeated samples to site medians.

### License discrepancy — unresolved

The Zenodo record metadata and 2026 publication state CC BY 4.0, but the dataset's bundled `readme.txt` states CC BY-NC-SA 4.0. This is a direct conflict. Until the authors or repository curator confirm which terms govern the deposited files, record the license as **unresolved** and do not redistribute PHALK files or derived extracts. Attribution is required in either case.

## 2. SWatCh v2 — source schema and processing audit

**Dataset:** Rotteveel, Heubach & Sterling, *The Surface Water Chemistry (SWatCh) database* (2022).  
**Zenodo:** [10.5281/zenodo.6484939](https://doi.org/10.5281/zenodo.6484939)  
**Processing repository:** [LobkeRotteveel/SWatCh](https://github.com/LobkeRotteveel/SWatCh)

The Zenodo record describes 24 variables, 33,722 sites and more than five million samples from 1960–2022 across streams, rivers, canals, ponds, lakes and reservoirs. The v2 CSV is approximately 1.5 GB. The dataset is a multi-source harmonized product, not a set of independent samples from a uniform monitoring design.

### Schema recovered from the published processing code

The repository's `swatch_utils/set_type.py` identifies the standardized sample fields:
- `site_id`, `date`, `timezone`
- `parameter_name`, `parameter_fraction`, `unit`, `value`
- `bdl_flag`, `database`, `method_id`, `status`, `ResultComment`
- `depth`

The standardized site fields include:
- `site_id`, `site_name`, `site_type`
- `latitude`, `longitude`, `coordinate_system`, `elevation`
- `country`, `state_province`, `agency`, `database`
- `water_id`, `water_name`, `water_mrt`, `water_volume`
- `catchment_id`, `catchment_name`, `catchment_area`

The method table retains site/database, parameter fraction, method name/type/description/reference/ID/agency and date range. The schema therefore supports class-aware, source-aware, method-aware and fraction-aware extraction, provided these fields are actually populated in each record.

The underlying DataStream schema distinguishes `Lake/Pond`, `Reservoir`, `River/Stream`, `Wetland`, `Great Lake` and other location types. The combined Lake/Pond category does not by itself separate natural lakes from ponds. Preserve the original category and do not silently treat all Lake/Pond sites as natural lakes.

### Harmonization choices that require explicit review

The published scripts perform several conversions and recodings:
- Nitrite, nitrate and ammonium reported “as N” are converted to ion-mass basis using fixed molecular-mass factors.
- Phosphate reported “as P” is converted to PO4 basis.
- Some carbonate/hardness/alkalinity measures reported “as CaCO3” are converted to carbonate basis for selected characteristic names.
- pH sample fraction is set to unspecified.
- “Total Recoverable” is recoded as “Filtered”.
- Non-positive values are rejected for most parameters, with exceptions for selected alkalinity, temperature and acid-neutralizing-capacity characteristics.
- Potential outliers are flagged using a site/parameter/fraction median and four times the median absolute deviation.

These are dataset processing decisions, not universally valid scientific equivalences. In particular, the Total Recoverable-to-Filtered recoding and CaCO3-to-carbonate conversions must not be accepted as generic material-speciation rules. For EvoSim, retain original characteristic, fraction, speciation, units and status wherever possible; audit the scripts' normalized outputs against source records before using them as canonical observations.

### Coverage and license constraints

The paper reports that 7,401 GEMStat sites (21.95% of sites) are omitted from the public SWatCh release because of publication restrictions. Thus SWatCh is not a complete replacement for GEMStat v3 or a substitute for obtaining permitted GEMStat records.

The SWatCh paper states CC BY-NC-SA 4.0. The repository README contains conflicting license wording: an earlier line says CC BY-SA 4.0, while its disclaimer says CC BY-NC-SA 4.0. Until clarified, apply the more restrictive noncommercial/share-alike terms and do not redistribute source-derived records beyond permitted use. Preserve contributing-database lineage and its own restrictions.

**Use in EvoSim:** prioritize a class-filtered extract for lake/pond and reservoir records, retaining sample fraction, method, detection-limit flag, source database and depth. The 1.5 GB CSV does not need to be loaded whole: use a browser-hosted or remote query/streaming workflow, or extract only required columns and classes in a controlled environment. No SWatCh observation rows have been parsed in this audit.

## 3. GEMStat v3 — current archive and targeted extraction plan

**Dataset:** UNEP GEMS/Water Global Freshwater Quality Archive v3.  
**Zenodo:** [10.5281/zenodo.18459694](https://doi.org/10.5281/zenodo.18459694)

The current v3 record was published 2026-02-02 and includes submissions from 2025: over 50 million measurements, 622 parameters, 22,982 stations, 42 countries and years 1906–2024. The archive is a 201.3 MB ZIP containing 80 parameter-group CSVs, station metadata, parameter metadata, method metadata and an output-format README. The preview inventory confirms directly relevant files including Alkalinity, Bicarbonate, Calcium, Chloride, Magnesium, Sodium, Potassium, Carbon, Phosphorus, Oxidized_Nitrogen, Other_Nitrogen, pH, Temperature, Water, Salinity, Dissolved_Gas and Electrical_Conductance.

Only records available under the open data policy (CC BY 4.0 or equivalent) are in the public Zenodo archive. Additional records under CC BY-NC 4.0 or equivalent require use through the GEMStat portal or request to the data centre. Do not infer that the public archive is the complete GEMStat database.

**Targeted extraction should include:**
1. `GEMStat_station_metadata.csv`, `GEMStat_parameter_metadata.csv`, `GEMStat_method_metadata.csv`, and `README_output_format.txt`.
2. Relevant parameter groups for major ions, carbonate/alkalinity, inorganic carbon, nitrogen, phosphorus, pH, oxygen and temperature.
3. Station-class filtering to inland surface-water lakes and rivers; retain reservoirs separately and exclude groundwater, marine/estuarine and other out-of-scope classes.
4. Parameter identifiers, units, fractions/speciation, method IDs, entry classes, flags, dates, depth, station class and source/provider metadata.
5. A source-lineage comparison against SWatCh, PHALK, GLORICH, WQP and Waterbase before any cross-source pooling.

The archive preview establishes the member inventory and file sizes only. No GEMStat observation CSV has been downloaded or parsed in this audit.

## 4. Research consequences and next actions

The most useful immediate order is:

1. **PHALK:** obtain the measured-site CSVs and field descriptions through the browser/data API; inspect waterbody type, source reference, site count, observation period and uncertainty fields. Filter measured lake records and keep reservoir records separate. Resolve the license conflict before retaining or redistributing any extracted data.
2. **SWatCh:** use its recovered schema and scripts to design a targeted lake/pond and reservoir extraction. First inspect the small metadata workbook and site shapefile metadata, then query only selected parameter groups/columns. Preserve original and harmonized fields so transformations are auditable.
3. **GEMStat v3:** extract the metadata tables and only relevant parameter-group CSVs, with station filtering and license status attached to every row.
4. **Cross-source reconciliation:** link PHALK references and SWatCh source database identifiers to the original source archives. Report overlaps rather than summing their record counts.
5. **Only then** calculate lake-level distributions and co-occurrence for pH, alkalinity, major ions, inorganic carbon and dissolved nutrient species. Keep sample-level records, site medians and modeled basin estimates in separate tables.

## 5. Current evidence boundary

This audit adds source-schema, processing-method, provenance, license and archive-inventory findings. It does **not** add raw observation counts from PHALK, SWatCh or GEMStat, does not estimate any new constituent distribution, and does not select a nominal reference concentration, source weighting, waterbody subtype, salinity metric or numerical initialization parameter.

## Sources

- Batalla et al. (2026), [PHALK paper](https://doi.org/10.1038/s41597-026-07028-2); [PHALK Zenodo record](https://zenodo.org/records/15591825), especially the bundled `readme.txt`.
- Rotteveel et al. (2022), [SWatCh paper](https://essd.copernicus.org/articles/14/4667/2022/); [SWatCh v2 Zenodo record](https://zenodo.org/records/6484939); [SWatCh processing code](https://github.com/LobkeRotteveel/SWatCh).
- Heinle et al. (2026), [GEMStat v3 Zenodo record](https://zenodo.org/records/18459694).
