# Lake Reference Raw-Data Extraction Log

**Status:** Initial raw-file extraction completed for a limited AWQDFGL subset; broader extraction remains in progress.  
**Extraction date:** 2026-12-02  
**Project branch:** `implementation/step-0-foundation`  
**Purpose:** Record what was actually retrieved and parsed, without treating pooled descriptive statistics as an approved EvoSim baseline.

## 1. Scope and interpretation

The user-approved reference target is a deliberately selected, scientifically plausible **lake-like freshwater** baseline. Reservoir observations contribute to the lake-like evidence base as a distinct, traceable stratum. Natural lakes, reservoirs, ambiguous lake/pond records, depths, seasons, and other relevant strata must remain distinguishable during analysis; reservoir weighting remains open.

This log records source access and initial descriptive extraction only. It does **not** select:
- a lake subtype, trophic state, climate class, or depth/stratification regime;
- a source weighting or estimator;
- a chemistry concentration or final environmental baseline;
- a runtime distribution or stochastic initialization rule.

All statistics below are pooled summaries of the available rows in the named CSV file. They are not lake-balanced, seasonally standardized, depth-standardized, reservoir-adjusted, or source-lineage deduplicated estimates. They must not be interpreted as representative lake chemistry.

## 2. AWQDFGL repository: raw files retrieved and parsed

Repository: https://github.com/roohollahnoori/AWQDFGL  
Repository tree commit inspected: `e0995944ec2c843afbaa7236b6f6b0469e22e511`  
Raw files were retrieved through the public GitHub raw-file interface and parsed in-memory. The CSVs below were actually read; this is more than a literature-level coverage assessment, but it is not a full extraction of the complete AWQDFGL archive.

### 2.1 File-level results

| File | Rows | Unique lake IDs | Valid numeric values | Missing/non-numeric | Year coverage | Pooled value summary |
|---|---:|---:|---:|---:|---|---|
| `pH.csv` | 264,062 | 13,876 | 38,880 | 225,182 | 1933–2022 | min 2.00; Q1 7.57; median 8.10; Q3 8.50; max 11.74; mean 8.011 |
| `Turb.csv` | 14,614 | 1,011 | 14,614 | 0 | 1980–2022 | min 0; Q1 2.21; median 6.21; Q3 19.50; max 3,100; mean 25.293 |
| `SDD.csv` | 199,944 | 9,954 | 199,944 | 0 | 1937–2022 | min 0; Q1 1.20; median 2.30; Q3 3.81; max 61.7; mean 2.757 |
| `LSWT.csv` | 11,966 | 1,240 | 11,966 | 0 | 1973–2022 | min 0.1; Q1 21.44; median 25.85; Q3 29.90; max 48.7; mean 25.332 |

Units are as named in the source headers: turbidity in NTU, Secchi depth in metres, and lake surface water temperature in °C. pH is dimensionless. Values and units have not been independently harmonized against original contributing datasets in this extraction.

### 2.2 Immediate data-quality findings

- **pH completeness is a major limitation.** Only 38,880 of 264,062 rows contain a numeric pH value (about 14.7%); 225,182 rows are missing/non-numeric in the pH value column. The apparent row count therefore substantially overstates usable pH observations.
- The pH file contains a separate value-flag field. Flag semantics and their relationship to valid values need to be audited before filtering or interpreting records.
- Turbidity is strongly right-skewed in the pooled extract (median 6.21 NTU; mean 25.29; maximum 3,100 NTU). The upper tail requires source/method/unit and plausibility review; the mean is not a suitable default summary.
- Secchi depth is available for many more lake IDs than the other parsed variables, but its sampling depth/conditions and date completeness still need review before using it as a lake-clarity descriptor.
- All four files use a stable-looking `Unique ID` field; no duplicate IDs were found within each individual parsed file. This does not establish cross-file or source-lineage uniqueness.
- The pH, turbidity and Secchi files contain depth-related fields, but these fields are not uniformly populated. The source spelling is `deepth sample`; preserve the original field and document any normalized alias.
- Pooled records are not independent lake replicates. Repeated sampling, unequal lake sampling effort, temporal clustering, and source-programme effects remain unresolved.
- The repository's accessible tree contains pH, turbidity, Secchi depth, lake surface temperature, morphology/altitude, lake-name, history, and method-related files. It does not expose separate nutrient or dissolved-oxygen CSVs in the inspected tree. Do not infer that those variables are absent from the full publication/database; verify against the paper's complete supplementary materials and archive.

### 2.3 Raw-file locations

- pH: https://raw.githubusercontent.com/roohollahnoori/AWQDFGL/main/pH.csv
- Turbidity: https://raw.githubusercontent.com/roohollahnoori/AWQDFGL/main/Turb.csv
- Secchi depth: https://raw.githubusercontent.com/roohollahnoori/AWQDFGL/main/SDD.csv
- Lake surface water temperature: https://raw.githubusercontent.com/roohollahnoori/AWQDFGL/main/LSWT.csv
- Lake names/coordinates: https://raw.githubusercontent.com/roohollahnoori/AWQDFGL/main/Unique_Lake_Name.csv
- Repository: https://github.com/roohollahnoori/AWQDFGL

The GitHub repository metadata currently reports no declared repository license. Confirm reuse rights for the individual database and contributing sources before redistributing extracted records or derived files.

## 3. SWatCh: archive verified, raw CSV not yet extracted

Zenodo record: https://doi.org/10.5281/zenodo.6484939  
Record page: https://zenodo.org/records/6484939

The record exposes `SWatCh_v2.csv` at approximately 1.5 GB, plus a site shapefile and metadata. The record describes 33,722 sites, 24 variables, and more than five million samples across rivers, streams, canals, ponds, lakes, and reservoirs.

**Status:** Archive and file inventory verified, but the 1.5 GB CSV has not yet been downloaded or parsed in this run. No raw SWatCh row counts, lake/reservoir subset statistics, or chemistry summaries are claimed here.

Next extraction must:
1. retain waterbody class and classification confidence;
2. separate lake/pond, reservoir, and riverine records;
3. retain parameter, fraction/speciation, units, dates, depth, method, detection limit, censoring, and quality flags;
4. identify repeated site/sample records and source lineage;
5. quantify lake and reservoir coverage by variable, time period, and geography;
6. compare source lineage with LAGOS, GEMStat, WQP, Waterbase and other derivative datasets before combining records.

The published paper notes that a portion of GEMStat observations is not redistributed in SWatCh because of publication restrictions. Therefore, SWatCh is not a complete substitute for a targeted GEMStat extraction.

## 4. LAGOS-US LIMNO: access limitation identified

The LAGOSUS public retrieval documentation and package README indicate that the public package currently exposes LOCUS and DEPTH modules, while LIMNO and other modules are not generally available through the ordinary public retrieval function. The LIMNO data may be available through the EDI package pathway or to authorized project-team members, but successful raw LIMNO download was **not** established in this extraction.

References:
- LAGOSUS retrieval documentation: https://cont-limno.github.io/LAGOSUS/reference/lagosus_get.html
- LAGOSUS package README: https://rdrr.io/github/cont-limno/LAGOSUS/f/README.md
- LAGOS-US platform: https://lagoslakes.org/lagos-research-platforms/lagos-us/
- LIMNO v5 DOI previously identified: https://doi.org/10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c

**Status:** No LIMNO chemistry rows have been extracted or statistically analyzed in this run. Do not describe LAGOS-US LIMNO as extracted.

## 5. Current extraction status

| Source | Source documentation reviewed | Raw files accessed | Raw rows parsed | Current status |
|---|---|---|---|---|
| AWQDFGL | Yes | pH, turbidity, Secchi, LSWT, lake-name file | Four measurement CSVs | Partial raw extraction completed |
| SWatCh v2 | Yes | Zenodo file inventory only | 0 | Raw archive download/parsing outstanding |
| LAGOS-US LIMNO v5 | Yes | No LIMNO data file | 0 | Public access/authorization pathway unresolved |
| PHALK | Yes | Zenodo record, file inventory and README only | 0 CSV rows | Site-median files identified; class filtering, source-reference audit and license discrepancy unresolved |
| EPA NLA 2022 | Yes | Public water-chemistry CSV/metadata links and laboratory manual | 0 CSV rows | Strong co-measured lake/reservoir source identified; raw CSV parsing outstanding |

No row-level cross-dataset merge or harmonized sample-level comparison has yet been performed. Descriptive comparisons from published summaries and the partial AWQDFGL extraction are documented in the research register. No baseline values or source weights have been selected.

## 6. Next technical steps

1. Obtain the complete AWQDFGL data package/supplementary materials and inspect the measurement-method, morphology, altitude, and lake metadata tables. Confirm licence and variable completeness.
2. Retrieve SWatCh v2 and process it in a streaming/chunked workflow rather than loading the 1.5 GB CSV as one in-memory object. Produce lake/pond and reservoir subsets separately.
3. Resolve the LAGOS-US LIMNO access route. If LIMNO remains unavailable, retain it as a high-priority source not yet extracted rather than silently substituting another dataset.
4. Establish a source-lineage crosswalk and duplicate audit before merging SWatCh with any primary or derivative monitoring archive.
5. Produce per-variable coverage matrices: counts of rows, unique lakes/sites, years, seasons, depths, waterbody classes, fractions, methods, flags, censoring, and geography.
6. Only after these audits, compare robust lake-level distributions and decide whether any candidate baseline construction method is scientifically defensible. Present the method and trade-offs for approval before selecting numerical baseline values.

## 7. References

- Naderian et al. (2024), *A Water Quality Database for Global Lakes (AWQDFGL)*, https://doi.org/10.1016/j.resconrec.2023.107401
- Rotteveel, Heubach & Sterling (2022), *The Surface Water Chemistry (SWatCh) database*, https://doi.org/10.5194/essd-14-4667-2022
- SWatCh dataset, https://doi.org/10.5281/zenodo.6484939
- LAGOS-US LIMNO v5, https://doi.org/10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c


## 8. PHALK and NLA 2022 source verification — raw file status

### 8.1 PHALK measured-site files

The Zenodo record identifies pH_SurfaceWaters.csv (15.2 MB), alkalinity_SurfaceWaters.csv (8.1 MB), references_SurfaceWaters.csv (17.5 kB), and a modeled basin file (160.1 MB). The measured-site files contain site medians, not raw repeated measurements. The files were identified and their README/schema description reviewed, but the CSV bytes were not retrieved or parsed in this pass. A license conflict exists: the article and Zenodo metadata say CC BY 4.0, while the bundled README says CC BY-NC-SA 4.0. Rights must be clarified before redistribution.

### 8.2 EPA NLA 2022 water chemistry

EPA's public NARS data catalogue exposes NLA 2022 Water Chemistry - Data (csv) and its metadata file, with companion site-information, sample-grid and hydrographic-profile data. The laboratory manual documents 20 bulk-sample water-chemistry parameters and a detailed QA workflow. The exact data-file link was identified and the 221-line companion metadata dictionary was opened and reviewed. The probability-based GRTS design selected 904 unique lakes across nine aggregated ecoregions and targeted 1,000 visits: 96 sites were revisited within 2022 for QA (808 single visits plus 96 double visits); 451 unique sites were previously sampled in NLA 2017 and 453 were new. The index period was June–September 2022. The sampling frame excludes Great Lakes, mine ponds, retention basins, cooling ponds and tidally influenced lakes. The Technical Support Document's NATURAL/MAN-MADE origin classification is weight-of-evidence, not perfect ground truth. Dissolved oxygen and temperature are supplied in the separate hydrographic-profile file, not the 20-analyte bulk chemistry file. It defines per-analyte results, units, MDL/RL, NARS and laboratory QA flags, holding times, analysis dates, lab sample IDs, regular/duplicate/split sample codes, and site/visit identifiers. Separate nitrate-N, nitrite-N and nitrate-nitrite-N fields are present in the schema; method/derivation semantics still need to be checked against raw records. The CSV bytes were not retrieved or parsed in this pass. NLA 2022 remains the first priority for raw co-measured lake/reservoir sample extraction.

### 8.3 Extraction order

1. NLA 2022 water chemistry plus metadata, site information, sample grid and hydrographic profile; preserve survey weights, sample IDs, natural/man-made origin, hydrologic class, location and summer-2022 scope.
2. NLA 2017/2012 repeat-wave comparison, matched by site IDs and restricted to compatible methods/fractions/units; do not count resampled sites as independent observations.
3. PHALK pH/alkalinity site medians plus source-reference join, after resolving dataset-file license terms.
4. SWatCh v2 CSV using chunked processing; keep lake/pond and reservoir strata separate and retain fractions/speciation/method/censoring/source lineage.
5. Continue LAGOS-US LIMNO access work and targeted GEMStat v3 extraction where station classes and licensing permit.
