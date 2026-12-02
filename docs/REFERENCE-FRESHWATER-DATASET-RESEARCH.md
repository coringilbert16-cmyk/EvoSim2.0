# Reference Freshwater Chemistry — Dataset Research Register

**Research status:** multi-source candidate assessment plus limited raw-data extraction; not an approved source selection, estimator or concentration baseline  
**Research date:** 2026-12-02  
**Governing decisions:** reference chemistry constituent scope and reference-data admissibility decisions recorded in `docs/DECISION-STATUS-REGISTER.md`.

## Purpose and scope

Identify documented evidence sources that may support a static representative inland-surface-water reference profile. The approved reference target is a deliberately selected, scientifically plausible lake-like freshwater baseline: natural lakes are primary; reservoir observations contribute as a distinct, traceable stratum; rivers are comparative evidence and are not silently pooled. Preserve waterbody class, geographic/climate context, sampling date/season, measurement-versus-derivation status, method, inputs, uncertainty, source type, and reasons for pooling or exclusion.

This register records dataset-level metadata and observed parameter coverage stated by source documentation. It does **not** approve any sample concentration, species list, nominal value, estimator, season window, comparability threshold, or exclusion threshold. A limited AWQDFGL raw-data extraction is documented below and in `docs/research/LAKE-RAW-DATA-EXTRACTION-LOG.md`; no cross-source harmonized sample analysis, representative estimator or numerical baseline has been approved.

## Candidate sources

### 1. GLORICH — Global River Chemistry Database

- **Waterbody class:** rivers.
- **Scale:** approximately 1.27 million samples from about 17,000 sampling locations.
- **Documented coverage:** major ions; nutrients (N, P, Si); organic and inorganic carbon; alkalinity; pH; dissolved oxygen; water temperature.
- **Context/quality features:** data gathered mainly from environmental monitoring programmes and scientific literature; homogenized; feasibility checks intended to identify erroneous or implausible values. Catchment information includes lithology, soils, climate, lake abundance, topography, land cover and population density.
- **Assessment:** high-priority river chemistry candidate, particularly for major-ion and inorganic-carbon coverage. It is not a lake dataset, so it cannot independently represent the approved lake-and-river target population.
- **Sources:** [University of Hamburg GLORICH overview](https://www.geo.uni-hamburg.de/en/geologie/forschung/aquatische-geochemie/glorich.html); [PANGAEA dataset record, DOI 10.1594/PANGAEA.902360](https://doi.pangaea.de/10.1594/PANGAEA.902360).

### 2. GEMStat — UNEP GEMS/Water

- **Waterbody class:** global freshwater monitoring; river stations dominate, with lake stations also represented. Groundwater is also present in the wider archive and must be filtered out for this project.
- **Full GEMStat portal coverage:** as of January 2026, the portal reports more than 61 million entries, over 31,000 stations and more than 90 participating countries. Its broad temporal span is reported as 1906–2023, with some 2024–2025 sampling from named countries.
- **Latest verified public archive:** Version 3 (published 2026-02-02; DOI 10.5281/zenodo.18459694) includes over 50 million measurements on 622 parameters from 22,982 stations in 42 countries over 1906–2024. This is the open-data subset, not the full portal holdings.
- **Parameter coverage:** more than 600 parameters in the full portal, classified using the CUAHSI Hydrosphere Ontology; chemical parameters dominate, with inorganics and nutrients among the major groups.
- **Context/quality features:** the downloadable archive includes separate station, parameter and analytical-method metadata files. It contains data available under the open-data policy; additional CC BY-NC records may be available via request. Provider access policies and attribution requirements apply.
- **Assessment:** high-priority global monitoring source and likely useful for both waterbody classes, but parameter-level and station-level coverage must be measured before inclusion. Strong regional imbalance and source/provider heterogeneity require explicit treatment.
- **Sources:** [GEMStat data availability and coverage](https://gemstat.org/about/data-availability/); [GEMStat data policy and access](https://gemstat.org/data-gemstat/); [GEMStat v3 open archive, DOI 10.5281/zenodo.18459694](https://doi.org/10.5281/zenodo.18459694).

### 3. LAGOS-US LIMNO — United States lake chemistry

- **Waterbody class:** lakes and reservoirs in the contiguous United States.
- **Scale and time:** surface/epilimnetic in-situ measurements for a subset of LAGOS-US lakes, 1975–2021. The wider LAGOS-US platform covers 479,950 lakes and reservoirs over 1 ha; this is not the count of chemistry-sampled lakes.
- **Documented coverage:** nutrients, dissolved organic carbon, color, water temperature, dissolved oxygen, pH, alkalinity, conductivity, numerous ions and contaminants, turbidity and other variables.
- **Context/quality features:** harmonized from USGS Water Quality Portal, NEON and US EPA National Lakes Assessment sources. Sampling dates, methods, laboratory methods and other metadata accompany observations. GEO context includes climate, hydrology, geology, land cover and other catchment attributes.
- **Assessment:** high-priority lake candidate with unusually useful chemistry and contextual metadata. Surface/epilimnetic sampling is not interchangeable with whole-water-column or deep-water samples; source programmes and methods still need constituent-level review.
- **Sources:** [LAGOS-US platform and LIMNO description](https://lagoslakes.org/lagos-research-platforms/lagos-us/); [LAGOS-US LIMNO dataset DOI 10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c](https://doi.org/10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c).

### 4. Water Quality Portal (WQP) — USGS/EPA and partner monitoring

- **Waterbody class:** US streams, lakes/reservoirs and other site types; filter to inland surface waters.
- **Coverage:** integrates USGS NWIS and EPA WQX data, including records from state, federal, tribal, local and other organisations. The user guide describes approximately 1.5 million NWIS sites.
- **Data and metadata:** site, project, physical/chemical sample results, sampling activity, detection/quantitation-limit data and related metadata are retrievable.
- **Important access caveat:** the current portal documentation states that the legacy WQX 2.2 interface does not contain USGS data added after 2024-03-11; newer USGS data are available through WQX 3.0 profiles at the beta portal. Query version and provider must therefore be recorded for every extraction.
- **Assessment:** valuable primary observation source and a source for checking US observations, but not a single harmonized scientific sample. Organisation, project, methods, units, censoring and detection limits require careful handling; duplicates may occur across integrated products.
- **Sources:** [WQP portal](https://waterqualitydata.epa.gov/); [WQP user guide](https://waterqualitydata.us/portal_userguide/); [USGS guidance on obtaining water chemistry data](https://www.usgs.gov/faqs/where-can-i-get-usgs-water-quality-water-chemistry-data-surface-water-andor-groundwater).

### 5. GRQA v1.4 — Global River Water Quality Archive

- **Waterbody class:** rivers.
- **Scale and time:** more than 17 million observations, 43 parameter forms, 1898–2023. Version 1.4 (published 2025-05-04) updates the archive with newer GEMStat and Waterbase observations.
- **Documented focus:** nutrient, carbon, oxygen and sediment parameters. It integrates CESI, GEMStat, GLORICH, EEA Waterbase and WQP.
- **Assessment:** useful cross-source river nutrient/carbon/oxygen comparison and an accessible harmonized derivative. It does not replace GLORICH for major-ion coverage or lake-focused sources. Because it reuses underlying archives, do not count GRQA and its component sources as independent evidence without deduplication and lineage checks.
- **Sources:** [GRQA v1.4 dataset, DOI 10.5281/zenodo.15335450](https://zenodo.org/records/15335450); [GRQA methods paper, DOI 10.5194/essd-13-5483-2021](https://doi.org/10.5194/essd-13-5483-2021).

### 6. EEA Waterbase — European water quality

- **Waterbody class:** European rivers and lakes are included in the wider Waterbase water-quality series; confirm site type and dataset-specific coverage in each extraction.
- **Temporal coverage:** the current Water Quality ICM dataset page reports 1900–2025.
- **Assessment:** useful European regional corroboration and a potential source for both rivers and lakes. The current dataset's constituent-level coverage, method metadata and suitability for the approved dissolved-species scope have not yet been assessed.
- **Sources:** [EEA Waterbase — Water Quality ICM](https://www.eea.europa.eu/en/datahub/datahubitem-view/fbf3717c-cd7b-4785-933a-d0cf510542e1).

### 7. LAGOS-NE LIMNO — northeastern/midwestern US lakes

- **Waterbody class:** lakes in 17 northeastern and midwestern US states and five tribes.
- **Scale and time:** approximately 10,000 lakes; 1965–2013.
- **Documented coverage:** total and dissolved phosphorus and nitrogen, water colour, dissolved organic carbon, chlorophyll-a and Secchi depth.
- **Context/quality features:** unit-standardized, quality-controlled; includes sampling programme, sampling methods and metadata.
- **Assessment:** useful historical lake nutrient/carbon and programme-context supplement. Its documented core chemistry coverage is narrower than LAGOS-US LIMNO, and it does not establish comprehensive major-ion coverage.
- **Sources:** [LAGOS-NE platform](https://lagoslakes.org/lagos-research-platforms/lagos-ne/); [LAGOS-NE data paper](https://pmc.ncbi.nlm.nih.gov/articles/PMC5721373/).

## Initial coverage assessment against approved constituent groups

| Approved constituent group | Best candidates identified so far | Current evidence status |
|---|---|---|
| Major dissolved ions | GLORICH (rivers); LAGOS-US LIMNO (lakes); GEMStat/WQP for targeted corroboration | Documented at database level; exact ion-by-ion coverage, method and sample counts not yet extracted |
| Dissolved inorganic carbon species (CO2, bicarbonate, carbonate) | GLORICH; GEMStat; WQP; GRQA for some aggregate carbon forms | Inorganic carbon/alkalinity coverage documented in GLORICH; aggregate DIC appears in GRQA. Direct species-level CO2/HCO3-/CO3-- coverage and derivation pathways remain unverified |
| Dissolved nutrients | GLORICH, GEMStat, LAGOS-US LIMNO, WQP, GRQA, LAGOS-NE | Broad group coverage documented; individual dissolved species and analytical aggregate definitions need mapping |
| Optional dissolved oxygen | GLORICH, GEMStat, LAGOS-US LIMNO, WQP, GRQA | Coverage documented; not a universal inclusion requirement |

## Recommended evidence-gathering sequence (not a scientific approval)

1. Extract EPA NLA 2022 first as the strongest currently identified co-measured lake/reservoir sample source; preserve the survey frame, sample IDs, QA flags, class and site/visit crosswalks.
2. Use NLA 2017 and 2012 as matched temporal/subtype comparisons, not independent replication where the same lakes are resampled.
3. Use WQP WQX 3.0 for targeted primary US lake observations and current USGS data; retain its beta/service and station-class limitations.
4. Extract SWatCh v2 by chunked processing for global lake/pond and reservoir strata; retain fractions, methods, censoring and source lineage.
5. Use GEMStat v3 and LAGOS-NE for global and regional corroboration; retain station classes, parameter/method metadata and access/licence restrictions. LAGOS-US LIMNO remains a high-value lake source but requires authenticated EDI access or a user-provided data package.
6. Use AWQDFGL for lake-linked pH and physical-context evidence, preserving its high structured pH missingness and marginal-only limitation. Use PHALK as a site-median pH/alkalinity cross-check only after class filtering, source-lineage audit and resolution of its file-license discrepancy.
7. Use EEA Waterbase, GLORICH and other river datasets for geographic/constituent gap analysis and river/catchment comparison; do not silently pool them into the lake-like profile.
8. Build a constituent-by-source inventory before selecting any values. For each candidate observation preserve source identifier, station, waterbody class, location/region, date/season, sample depth or layer, parameter name and fraction, value, unit, analytical method, direct/derived status, derivation inputs, detection/quantitation limits, qualifier/censor flag, uncertainty if reported, and source lineage.
9. Resolve duplicate records and incompatible units/fractions/methods before statistical summaries. Keep lake, reservoir, pond and river summaries distinct unless constituent-specific evidence justifies pooling. Preserve conflicting observations and unusual natural values; do not silently remove them.

## Explicitly unresolved

- Which source datasets are finally admissible and selected.
- Exact species/parameter mapping for each approved constituent group.
- Sample-level counts and geographic/seasonal coverage by constituent.
- Minimum metadata/reliability criteria and comparability thresholds.
- Whether and how any DIC species can be derived from pH, alkalinity, temperature and other inputs; no derivation is presumed valid without documented inputs, method and uncertainty.
- The statistical estimator and nominal concentrations.
- The initial profile's salinity metric and basis.

**No concentration values or final dataset selections are approved by this research register.**


## Sample-level research pass — parameter and metadata mapping (2026-12-02)

**Research status:** documentation-level extraction completed for GLORICH; actual raw sample rows have not yet been downloaded or analysed. GEMStat v3 archive contents and scale have been verified. LAGOS-US LIMNO sample-level package and data dictionary remain to be inspected. Do not describe this pass as a statistical analysis or sample-level concentration extraction.

### GLORICH parameter mapping from its official data documentation

The official GLORICH documentation defines the hydrochemistry table as primarily per-sample, with some literature-derived averages. Its observation keys and context include `STAT_ID`, `RESULT_DATETIME`, `SAMPLE_TIME_DESC`, `SAMPLING_MODE`, and `Ref`. The references table resolves `Ref` to full source citations. A separate sampling-location table supplies station name, original station ID, country, state, latitude, longitude and coordinate system.

Documented constituent columns and units:

| Approved scope | GLORICH columns | Documented form/unit |
|---|---|---|
| Major cations | `Ca`, `Mg`, `Na`, `K` | Dissolved; µmol L-1 |
| Major anions | `Cl`, `SO4` | Dissolved; µmol L-1 |
| Other ions | `F`, `DSr` | Dissolved; µmol L-1 |
| Carbonate species / carbon | `HCO3`, `CO3`, `DIC`, `TIC` | µmol L-1; bicarbonate and carbonate explicitly identified; DIC and TIC aggregate carbon measurements |
| CO2 evidence | Separate calculated pCO2 data file | Partial pressure, not a dissolved CO2 concentration column |
| Nitrogen | `NO3`, `NO2`, `NO2_NO3`, `DNH4`, `DIN`, `TIN`, `DN`, `DON`, `TN`, `TON`, `TKN`, `DKN`, `PN`, `PON` | µmol L-1; includes dissolved species and distinct dissolved/total/particulate aggregate forms |
| Phosphorus | `DP`, `DIP`, `TP`, `TIP`, `PP` | µmol L-1; dissolved and total/particulate forms kept distinct |
| Optional oxygen | `DO_mgL`, `DOSAT` | Dissolved oxygen mg O2 L-1; saturation % |

The documented columns provide a strong river-source match for major dissolved ions, DIC, several dissolved nutrient species and optional dissolved oxygen. They do not establish the number of usable observations per column, their joint co-occurrence in the same samples, or regional/seasonal representativeness. The exact parameter names above are the database's documented names, not yet an approved complete model species catalogue.

### GLORICH observation qualifiers and derivation semantics

The official documentation defines these remarks:

- `<`: concentration below detection limit; the stored concentration is half the provided detection limit.
- `>`: value considered higher than the reported value.
- `avg`: value averaged over a sampling period.
- `U`: sample not filtered.
- `LAB`: pH or specific conductivity measured in the laboratory rather than instantaneously in the field.
- `Charge`: alkalinity calculated by charge balance in cited literature.
- `C`: calculated value; examples include alkalinity calculated from reported HCO3 and CO3, DOC/TOC/POC calculated from the other two carbon measurements, and oxygen saturation calculated from dissolved oxygen and water temperature.
- `20°C`: specific conductivity refers to 20°C.

This directly supports retaining qualifiers and distinguishing direct observations from calculated values. The half-detection-limit convention must not be mistaken for an uncensored direct measurement; preserve the original censoring flag and limit. Likewise, GLORICH's calculated alkalinity is not independent of the bicarbonate/carbonate inputs. Avoid counting both inputs and calculated aggregate as independent inventory values.

### GEMStat version correction

The current open archive is Version 3, DOI [10.5281/zenodo.18459694](https://doi.org/10.5281/zenodo.18459694), published 2026-02-02. It includes over 50 million measurements, 622 parameters, 22,982 stations, 42 countries and records from 1906–2024. The archive contains 80 parameter-group CSVs plus station, parameter and analytical-method metadata files. It represents the open-data subset; the full portal reports broader coverage and additional restricted or limited-access data. Version 2 (DOI 10.5281/zenodo.14230628) is superseded for current open-archive work.

### Lake-source constraints

LAGOS-US LIMNO is a harmonized lake source of epilimnetic/surface-water observations from 1975–2021, assembled from WQP, NEON and the US EPA National Lakes Assessment. Its documentation reports nutrients, dissolved organic carbon, dissolved oxygen, pH, alkalinity, conductivity and numerous ions, with sampling dates, methods and laboratory metadata. This makes it a relevant lake counterpart to GLORICH, but only for its sampled subset and surface/epilimnetic layer. LAGOS-US LIMNO does not directly include the separate LAGOS-NE LIMNO data module; some northeastern/midwestern lake observations may therefore require a separate LAGOS-NE check.

### Cross-source synthesis caution

The published GRQA paper demonstrates that multi-source harmonization creates substantive parameter-name, unit and chemical-form ambiguities. It reports different parameter-specific site counts and describes retaining source values and units alongside harmonized forms. Its duplicate-detection method used spatial proximity and matching-date time-series comparisons across overlapping sources. It also found that Europe and North America were best represented overall, while Africa and much of Asia had sporadic coverage. These findings support parameter-specific coverage assessment, lineage tracking, duplicate checks and explicit regional coverage reporting; they do not establish the suitability of any particular nominal concentration.

### Retrieval boundary and next actions

This research pass inspected public source documentation and metadata descriptions. The 150.5 MB GLORICH archive and 201.3 MB GEMStat v3 archive were not successfully retrieved into the analysis runtime in this pass, and the LAGOS-US LIMNO tabular package was not opened. Therefore:

- No raw observation rows were extracted.
- No per-parameter counts, distributions, regional/seasonal stratification, joint-completeness statistics or duplicate records were calculated.
- No concentrations, nominal values, dataset selections, or estimator were approved.

Next, retrieve the official GLORICH CSV archive and LAGOS-US LIMNO package; inspect dictionaries and raw columns; compute parameter-specific and co-occurrence coverage; classify lake/river and surface/depth context; trace derived/censored values; then compare candidate observations and distributions. Only after that should candidate datasets and nominal-value methods be brought forward for approval.

### Sources for this pass

- [GLORICH official PANGAEA record and archive](https://doi.pangaea.de/10.1594/PANGAEA.902360)
- [GLORICH official database documentation PDF](https://oceandata.azti.es/thredds/fileServer/MISSION_ATLANTIC/GLORICH_2019/Documentation_Final_2019_05_24.pdf)
- [GLORICH University of Hamburg overview](https://www.geo.uni-hamburg.de/en/geologie/forschung/aquatische-geochemie/glorich.html)
- [GEMStat v3 public archive](https://doi.org/10.5281/zenodo.18459694)
- [GEMStat data availability](https://gemstat.org/about/data-availability/)
- [LAGOS-US LIMNO description and data citation](https://lagoslakes.org/lagos-research-platforms/lagos-us/)
- [GRQA peer-reviewed methods and coverage analysis](https://essd.copernicus.org/articles/13/5483/2021/)


## Retrieval investigation — direct-access routes and execution boundary (2026-12-02)

A second retrieval investigation tested whether the source archives could be accessed through smaller or programmatic routes. It established the following:

### GEMStat v3 — archive inventory inspected; observations not retrieved

The official Zenodo v3 landing page confirms the open record and the 201.3 MB `GFQA_v3.zip` file (MD5 `00f3ea19ce529753977eb3aeb08fbc47`). Its browser preview exposes the archive member inventory. Relevant member files include `Calcium.csv` (29.6 MB), `Chloride.csv` (36.5 MB), `Magnesium.csv` (27.9 MB), `Sodium.csv` (22.1 MB), `Potassium.csv` (24.0 MB), `Bicarbonate.csv` (20.3 MB), `Carbon.csv` (46.2 MB), `Phosphorus.csv` (85.4 MB), `Oxidized_Nitrogen.csv` (110.6 MB), `Other_Nitrogen.csv` (92.6 MB), and the station, parameter and method metadata CSVs. These are archive-member sizes shown by Zenodo's preview, not downloaded or analysed observations. The preview does not itself expose the full CSV rows. The official download link was identified, but the current analysis runtime could not retrieve it.

### GLORICH — official DOI content-negotiation route

PANGAEA's current access documentation confirms that published dataset data can be retrieved programmatically from its DOI as tab-delimited text using HTTP content negotiation or the `?format=textfile` form. It also documents a PANGAEA Data Download Service for filtering tabular data by DOI and parameter values. This creates a route to request only needed data/columns where supported, rather than requiring a browser download of the full archive. However, this environment could not resolve or fetch the PANGAEA host, so no GLORICH rows were retrieved. The filtered-service syntax and returned data still need to be tested against the GLORICH DOI before it is treated as operational for this dataset.

### LAGOS-US LIMNO — EDI REST API confirmed; R-package shortcut corrected

The EDI documentation confirms that data packages and individual data entities are available through the EDI Data Portal, EDIutils, and the PASTA REST API. It specifically documents reading package metadata and individual data entities, as well as creating a package archive. The LAGOS-US LIMNO package identifier is `edi.1439.5` (DOI 10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c).

Important correction: the current public LAGOSUS R package documentation describes `lagosus_get()` as retrieving flat files, but inspection of its current source shows the LIMNO download block commented out; its active implementation downloads LOCUS and DEPTH, not LIMNO. Therefore `lagosus_get()` must not be represented as a working current LIMNO retrieval route. Use the EDI package metadata and individual-entity REST endpoints directly instead. The package metadata and entity list have not yet been successfully fetched in this runtime.

### Execution boundary and next retrieval actions

The execution container has no working external DNS/network access: direct requests to PANGAEA, Zenodo and EDI fail at hostname resolution. The web research interface can inspect public landing pages and some preview metadata, but it cannot open the raw archive download or the relevant API responses in this session. This is an environment limitation, not evidence that the datasets are private or unavailable.

Next technical routes, to test in an environment with outbound HTTP:
1. GEMStat: request the individual Zenodo archive members or stream the archive and extract only relevant CSVs plus metadata; verify the file checksum before analysis.
2. GLORICH: test PANGAEA DOI text-file retrieval and the filtered data service against the dataset DOI; record exact query, columns and returned row counts.
3. LAGOS-US LIMNO: retrieve EML metadata for package `edi.1439.5`, enumerate its entity identifiers and download only relevant tabular entities through the EDI/PASTA REST API.
4. Parse each source's data dictionary before mapping parameter names; then calculate constituent-specific counts, units/fractions, sample co-occurrence, lake/river coverage, regional and seasonal coverage, censoring/derivation frequencies, and source-overlap/duplicate diagnostics.

No raw observations have been extracted in this second pass. No sample counts, distributions, nominal concentrations, final source selections or statistical estimators have been produced or approved. The earlier documentation-level findings and all approved scientific decisions remain unchanged.

### Additional access-method sources

- [Zenodo GEMStat v3 record and archive-member preview](https://zenodo.org/records/18459694)
- [PANGAEA programmatic data access and HTTP content negotiation](https://wiki.pangaea.de/wiki/Data_Access_and_Reuse)
- [PANGAEA Data Download Service documentation](https://ws.pangaea.de/dds-fdp/)
- [EDI access methods and REST API documentation](https://web-x.edirepository.org/resources/accessing-data)
- [LAGOSUS current `lagosus_get()` source](https://github.com/cont-limno/LAGOSUS/blob/master/R/get.R)
- [LAGOS-US LIMNO package DOI](https://doi.org/10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c)


## Expanded multi-source evidence pass (2026-12-02)

**Status:** expanded documentation/source reconnaissance only. The web research interface exposed source records, papers, archive inventories and access methods. Raw payload retrieval from the execution runtime still fails at DNS resolution. No new raw observation rows or concentration statistics were extracted. No scientific decision or source selection is approved by this section.

### Newly identified global synthesis datasets

#### Caravan-Qual (2026)
- Global **stream/river** integration, not a lake dataset.
- Approximately 96 million observations across 100 constituents, coupled to streamflow, meteorological forcing and catchment attributes; daily time dimension 1980-01-01 to 2025-09-30.
- Zarr format supports chunked/lazy spatial and temporal queries. Observations include detection limits and flags.
- Full data DOI: [10.24416/UU01-39ZXC4](https://doi.org/10.24416/UU01-39ZXC4); latest lite release v1.1 DOI: [10.5281/zenodo.21337532](https://doi.org/10.5281/zenodo.21337532), published 2026-07-13; concept DOI: [10.5281/zenodo.17787065](https://doi.org/10.5281/zenodo.17787065); [paper](https://www.nature.com/articles/s41597-026-07352-7); [code/notebook](https://github.com/SustainableWaterSystems/Caravan-Qual).
- Sources include GEMStat, GRQA, GLORICH, Waterbase, WQP, CESI, CNEMC, UK Environment Agency, NORMAN EMPODAT and other regional datasets.
- **Assessment:** highest-priority integrated stream product identified in this pass. Daily time structure, flags, detection limits and catchment context are useful. It is a derivative integration, not 96 million independent observations. Trace source lineage and deduplicate; do not use as lake evidence. The paper notes geographic and temporal sampling imbalance and inherited source uncertainty.

#### Global river nutrient concentrations, loads and streamflow (2026)
- River-focused compilation of total nitrogen (TN), total phosphorus (TP) and streamflow from 17 databases.
- Approximately 20,000 unique TN sites, 40,000 TP sites and 32,000 streamflow sites.
- Separates (1) harmonized observational site data, (2) WRTDS daily concentration estimates for 1,292 TN and 2,302 TP sites, and (3) random-forest extrapolated concentration/load estimates.
- Data DOI [10.25400/lincolnuninz.30546371](https://doi.org/10.25400/lincolnuninz.30546371); [paper](https://www.nature.com/articles/s41597-026-07625-1); [full-text index](https://pmc.ncbi.nlm.nih.gov/articles/PMC13631266/).
- Uses GEMStat, GRQA and regional/national sources including Waterbase, WQA, Naïades, HMS, ECCC, USGS, Australian and New Zealand monitoring sources. Some source records cannot be redistributed under their original licences.
- **Assessment:** valuable for measured TN/TP coverage and river nutrient context, but TN/TP are bulk analytical totals, not dissolved species. Use observational output for measurement summaries; keep WRTDS and random-forest outputs in a distinct modelled-data layer.

#### PHALK — global inland-water pH and alkalinity (2026)
- Compiles pH and alkalinity from 18 source databases and 55 scientific publications; inland waters include rivers, lakes/reservoirs and wetlands.
- Quality-screened coverage: 50,916 alkalinity sites and 107,896 pH sites (site counts, not sample counts).
- Also collates conductivity, Ca, Mg, K, Na, ammonium, chloride, nitrate forms and sulfate for quality checks.
- Includes source-linked measured/site CSVs, references, and basin-scale estimated pH/alkalinity for 1,034,083 HydroBASINS level-12 basins. The basin predictions include bootstrap variation and environmental-similarity uncertainty indicators.
- Zenodo DOI [10.5281/zenodo.15591825](https://doi.org/10.5281/zenodo.15591825); the Zenodo record README states CC BY-NC-SA 4.0, while the paper describes the compiled PHALK data as CC BY 4.0. Treat this as a licensing discrepancy and resolve it with the repository authors/terms before redistribution or commercial use. The README also clarifies that each site value is a median across records from 1883–2022, not an individual raw sample. [Paper](https://doi.org/10.1038/s41597-026-07028-2).
- Methods include harmonization, duplicate-site detection/removal, ionic-balance quality control for alkalinity, and bootstrap assessment.
- **Assessment:** high-value synthesis for pH/alkalinity and broad spatial comparisons. Use source-linked measured/site files for empirical summaries. Treat basin predictions as model outputs, never as measurements or unqualified nominal values. Keep waterbody classes separate.

#### SWatCh v2 — standardized global surface-water chemistry
- Streams, rivers, canals, ponds, lakes and reservoirs; 24 variables, 33,722 sites, over 5 million samples, 1960–2022, seven continents.
- v2 Zenodo DOI [10.5281/zenodo.6484939](https://zenodo.org/records/6484939); [peer-reviewed ESSD paper](https://doi.org/10.5194/essd-14-4667-2022); [source code](https://github.com/LobkeRotteveel/SWatCh).
- Archive contains a ~1.5 GB CSV, site GIS data and metadata. It standardizes names/units and screens suspect/rejected values. Variables are not all available at every site.
- Published spatial gaps include Africa and Asia. Standardization does not remove original method differences or reporting ambiguity.
- Older v1 DOI 10.5281/zenodo.4559696 is superseded.
- **Assessment:** high-priority cross-waterbody chemistry source, but compiled/overlapping source data must not be counted as independent replication.

### Newly identified lake-focused datasets and literature

#### Global lake water-quality database (2024)
- 866,390 water-quality data points from 13,876 lakes in 77 countries, 1933–2022, plus 55,629 morphometric data points.
- Compiled from repositories, publications, maps and government/private reports; authors report avoiding unconventional/non-standard methods.
- [Paper](https://doi.org/10.1016/j.resconrec.2023.107401).
- **Assessment:** important lake-specific candidate that helps counter river-heavy global sources. Still inspect constituent list, sample/site semantics, depth/layer, units and source lineage before use; the total point count is not the count for any one constituent.

#### Global lake chlorophyll and water-chemistry database (2020)
- 11,959 freshwater lakes across 72 countries, compiled from systematic review of 3,322 manuscripts plus repositories.
- Includes chlorophyll-a, total phosphorus, total nitrogen, dissolved organic carbon, dissolved oxygen, lake morphometry and pH where available.
- Data metadata DOI [10.6084/m9.figshare.12928352](https://doi.org/10.6084/m9.figshare.12928352); [paper](https://www.nature.com/articles/s41597-020-00648-2).
- **Assessment:** useful lake nutrient/ecosystem context; not a major-ion or detailed dissolved-species reference. Total N/P and DOC must not be mistaken for dissolved inorganic nutrient species. Source methods vary and lineage needs review.

#### Global lake/reservoir hydrochemistry review (2023)
- Reviews 1,508 lakes/reservoirs using 485 peer-reviewed publications and five online databases.
- Focuses on Ca, Mg, Na, K, bicarbonate, carbonate, chloride and sulfate.
- [Open paper](https://doi.org/10.3389/frwa.2023.1084050).
- **Assessment:** valuable major-ion literature map and independent cross-check; individual extracted literature observations still need source/method verification.

### Regional and targeted sources added

- **Canada ECCC:** official freshwater data index links National Long-term Water Quality Monitoring, Great Lakes monitoring, automated freshwater monitoring and additional regional datasets. [Official index](https://www.canada.ca/en/environment-climate-change/services/freshwater-quality-monitoring/online-data.html). Use for primary regional observations and checking copies in global derivatives.
- **China CNEMC:** identified as a source in Caravan-Qual and in a published 1980–2022 Chinese surface-water compilation. [CNEMC](https://www.cnemc.cn/); [four-decade dataset paper](https://essd.copernicus.org/articles/16/1137/2024/essd-16-1137-2024.html). Important for Asia coverage; parameter definitions, access and original station/sample metadata require inspection.
- **Germany QUADICA:** regional river water-quality/discharge/catchment data; current RDF conversion includes catchment attributes, monthly climate and discharge/nutrient WRTDS series. [Zenodo](https://zenodo.org/records/17290249); [AquaFetch catalogue](https://water-datasets.readthedocs.io/en/latest/wq.html). Not a global/lake-complete chemistry source.
- **US CAMELS-Chem:** AquaFetch lists 18 variables and 1980–2018 for continental US; useful catchment-context and regional river cross-check. Inspect exact variables and lineage before inclusion.
- **US WQP / USGS Samples API:** primary discrete sample access from USGS, EPA and 400+ state/federal/tribal/local agencies. [API documentation](https://api.waterdata.usgs.gov/docs/).
- **EEA Waterbase/DISCODATA:** current Water Quality ICM release reports 1900–2025 and offers direct download plus filtering endpoint; filter waterbody type and inspect method metadata. [Current release](https://www.eea.europa.eu/en/datahub/datahubitem-view/fbf3717c-cd7b-4785-933a-d0cf510542e1); [DISCODATA](https://discodata.eea.europa.eu/).
- **Australia and New Zealand:** Victoria Water Measurement Information System, Western Australia DWER, River Murray, LAWA and NRWQN appear in 2026 river nutrient/Caravan-Qual source integrations. Retrieve originals where possible to improve regional coverage without double-counting derivatives.
- **Lake LTER, Florida LAKEWATCH, Lake Myvatn LTREB and Estonian high-frequency lake chemistry:** useful targeted/seasonal context, not global representative sources. PHALK's source inventory identifies Estonia high-frequency CO2, temperature, dissolved oxygen, salinity and pH for eight lakes (2014), plus Lake Myvatn long-term limnology.
- **Existing LAGOS-US and LAGOS-NE LIMNO:** retain as key US lake sources; preserve epilimnetic/surface sampling distinction and do not generalize sampled subsets to every mapped lake.

### Cross-source comparison

| Evidence family | Strongest use | Main limitation | Synthesis treatment |
|---|---|---|---|
| GLORICH | River major ions, carbon, nutrient species and detailed metadata | Rivers; literature averages mixed with samples | Primary river chemistry candidate |
| GEMStat v3 | Global breadth and monitoring history | Provider policy, regional imbalance, groundwater filtering | Broad global monitoring source |
| SWatCh v2 | Standardized chemistry across lakes and rivers | Multi-source overlap; regional gaps | Cross-source standardized comparison |
| Caravan-Qual | Very large river observation set, 100 constituents, flags/detection limits and catchment context | River-only derivative, temporal sampling bias | Integrated river evidence; lineage-aware |
| GRQA v1.4 | Harmonized river nutrients, carbon, oxygen and sediment | Reuses GEMStat, GLORICH, WQP, Waterbase and CESI | Secondary cross-check, not independent replicate |
| PHALK | Global pH/alkalinity and quality control | Focused variables; site summaries and basin predictions | pH/alkalinity synthesis; measured vs modelled separate |
| Global lake datasets/LAGOS | Lentic chemistry, nutrients and morphometry | Variable/depth coverage and regional bias | Essential separate lake stratum |
| TN/TP 2026 compilation | Broad river total nutrient site coverage and flow pairing | Bulk totals; includes modelled outputs | TN/TP totals only; separate observed/estimated |
| Regional agency sources | Recent/local observations and geographic gap filling | Different access, methods, units and licences | Targeted validation and gap filling |

### Required synthesis design

Do not concatenate all sources and compute a single global mean. Maintain separate linked layers:

1. **Original observations:** immutable source rows, original values/units/codes, method, fraction, qualifiers, detection/quantification limits, station, coordinates, date/time, depth/layer, waterbody type, provider, licence and source IDs.
2. **Harmonized observations:** canonical parameter mapping and unit conversion with original values and conversion provenance retained. Separate dissolved species from total, particulate, organic, inorganic, unfiltered and aggregate analytical forms.
3. **Lineage and duplicate links:** preserve source-to-source ancestry and stable identifiers; detect exact and probable same-sample duplicates. A derivative copy is not an independent observation.
4. **Derived/model layer:** calculated alkalinity/speciation, WRTDS, random-forest estimates and basin extrapolations stored separately with inputs, method and uncertainty.
5. **Analysis strata:** first lakes/reservoirs versus rivers/streams; then region/climate, waterbody type/size, depth/layer, season, period, method and quality. Pool only constituent by constituent when comparability is supported.
6. **Coverage:** calculate per-parameter counts, unique sites, geographic/time coverage, paired-variable co-occurrence, censoring, method diversity and missingness. Dataset total rows are not useful sample size.
7. **Statistics:** inspect skew, censoring and within-site temporal replication before choosing an estimator. Compare robust summaries and quantiles; evaluate site/region weighting so densely monitored sites do not dominate.
8. **Reference profile:** separate static representative profile from regional distributions and dynamic/seasonal context. Report uncertainty and source composition.

### Retrieval status and next steps

Web research exposed authoritative metadata and archive previews, but not the large raw CSV/Zarr payloads. A direct runtime test against Zenodo and Figshare again failed with DNS name-resolution errors. Thus **no new raw observations or concentration statistics were obtained in this pass**.

Priority retrieval sequence when outbound HTTP is available:
1. PHALK measured site CSVs and references (small and focused).
2. Caravan-Qual lite Zarr (test chunked subset retrieval; streams only).
3. 2026 TN/TP Figshare observational files; keep observed, WRTDS and random-forest products distinct.
4. SWatCh v2 selected variables plus metadata.
5. Global lake chemistry database and lake chlorophyll/chemistry data.
6. GEMStat v3 selected parameter CSVs and metadata; GLORICH filtered PANGAEA retrieval; LAGOS-US EDI entities.
7. ECCC, CNEMC, EEA, WQP/USGS, Australia, New Zealand and Germany where they fill measured geographic/constituent gaps.

**No source is finally selected, no raw-data-derived concentration is approved, and no estimator or comparability threshold is selected.** Previously approved chemistry scope, lake-like reference target (lakes primary; reservoirs contribute as a distinct, traceable stratum; rivers remain comparative), static initial-condition framing, provenance/uncertainty requirements and preservation of conflicts remain in force.


### Follow-up verification — current release and metadata corrections (2026-12-02)

- Caravan-Qual lite version 1.1 is now verified as the latest Zenodo release located in this pass: record [21337532](https://zenodo.org/records/21337532), published 2026-07-13. It reports ~96 million observations from 150,000+ monitoring stations and streamflow from 26,000+ gauges. Files include a 641.3 MB water-quality CSV ZIP, a 1.5 GB Zarr ZIP, site metadata, linkages, constituent metadata and source-license inventory. Version 1.1 adds Hong Kong water-quality data and additional regional streamflow gauge collections. The dataset page states CC BY 4.0. Its Zarr daily period is 1980-01-01 to 2025-09-30; CSV and Zarr packaging should not be assumed to have identical dimensions. [Latest lite record](https://zenodo.org/records/21337532).
- PHALK repository README preview was inspected directly. It confirms site-level values are medians across the compiled period 1883–2022, and source references are linked through the site_reference field. This means PHALK site CSVs are site summaries, not individual time-stamped raw sample rows. It also reveals a license discrepancy: the Zenodo record README states CC BY-NC-SA 4.0, whereas the 2026 paper describes the compiled PHALK data as CC BY 4.0. Treat the more restrictive repository record as controlling until the authors/repository clarify the discrepancy; do not redistribute or assume commercial reuse is permitted. [PHALK Zenodo record and README](https://zenodo.org/records/15591825).
- The PHALK archive includes 8.1 MB alkalinity site CSV, 15.2 MB pH site CSV, 17.5 kB references crosswalk, 160.1 MB basin estimates and a 119.9 kB data dictionary. The small references and documentation files are particularly suitable for an initial metadata audit, but the web preview did not expose CSV rows.


## First successful raw-data extraction — global lake pH observations (2026-12-02)

**Status:** a first sample-level extraction has succeeded through the public GitHub repository for the 2024 global lake water-quality database. This is the first numerical analysis in this research effort. It is a partial constituent extraction, not a complete analysis of that database or the full freshwater source set.

### Source and extraction

- Dataset paper: Naderian et al. (2024), [A water quality database for global lakes](https://doi.org/10.1016/j.resconrec.2023.107401).
- Public data repository: [roohollahnoori/AWQDFGL](https://github.com/roohollahnoori/AWQDFGL).
- Extracted file: `pH.csv`, repository main branch, blob SHA `7e669f90945e4598507fe5ac1ae22099c524571d`.
- Lake context file inspected: `Lake_Morphology.csv`, blob SHA `a0cb224aea3fa37158b0db2dab4cfa72764e47c1`.
- CSV parsing was performed on the retrieved file bytes. The pH column contains 264,062 table rows, but only 38,880 have numeric pH values; 225,181 are explicitly `NA`, and one is blank. This is a key distinction: the paper's 264,061 count describes unique chlorophyll-a datapoints, not pH observations.
- Numeric pH occurs for 4,688 distinct lake IDs. The 13,876 lake IDs in the table/database are not all pH-sampled lakes.

### Descriptive pH results

| Statistic | All numeric pH observations | Median calculated within each lake, then across lakes |
|---|---:|---:|
| Count | 38,880 measurements | 4,688 lake medians |
| Minimum | 2.00 | 4.50 |
| 5th percentile | 6.60 | 6.30 |
| 25th percentile | 7.57 | 7.40 |
| Median | 8.10 | 8.00 |
| 75th percentile | 8.50 | 8.50 |
| 95th percentile | 9.20 | 9.10 |
| Maximum | 11.74 | 10.40 |

The sample-level median and lake-median median are close (8.10 and 8.00), but the upper and lower tails differ. This demonstrates why dense sites should not automatically receive more influence in a representative profile. It does not establish a chosen estimator or a nominal initial pH.

### Sampling context and data-quality cautions

- Calendar years could be parsed for 38,732 numeric-pH rows, spanning 1956–2022; another 115 rows carry multi-year ranges and 33 lack a usable year. The table's year field is inconsistently populated, so date and year parsing require a documented normalization step.
- Sampling depth is present for 25,690 numeric-pH rows and absent/NA for 13,190. The field is named `deepth sample` in the CSV; its units and exact sampling convention must be confirmed from source documentation before interpreting it as metres or assigning surface/deep strata.
- The pH flag column is overwhelmingly NA; one row has a less-than qualifier. A small number of rows have anomalous flag-field content, so row-level validation against original records is needed before censoring analysis.
- Values from pH 2 to 11.74 are retained in the descriptive distribution. No natural extreme has been deleted. The lower tail and any anomalous records require source-level review, not automatic clipping.
- The paper's 866,390 water-quality count combines multiple constituents; it is not the pH sample count. The source paper describes TP, TN, COD, turbidity, chlorophyll-a, conductivity, ammonium, nitrate/nitrite, oxygen saturation, TOC, TON, TSS, iron and other variables. It reports the global dataset spans 13,876 lakes in 77 countries from 1933–2022, but individual variables have different sample counts and coverage.
- The repository is publicly accessible, but a clear reuse license for the extracted CSVs has not yet been verified. Do not redistribute this data or assume unrestricted/commercial reuse until rights are confirmed.

### Interpretation

This is a lake-only pH dataset with broad country coverage but uneven measurement availability. Its sample-level distribution and lake-balanced distribution are both useful descriptive evidence. It cannot alone establish the representative freshwater profile because:
1. it contains lakes, not rivers;
2. only 4,688 of the 13,876 lake IDs have numeric pH in this file;
3. sample depth and date fields are incomplete/inconsistent;
4. source methods and pH measurement context still need inspection;
5. no source-lineage deduplication against PHALK, LAGOS, GEMStat, SWatCh or other derivatives has been performed.

### Caravan-Qual v1.1 — variable catalogue extraction

The official v1.1 Zenodo record exposes `Caravan-Qual_zarr_variables.csv`, which was retrieved as text and inspected. It confirms exact names, categories, units and descriptions for 100 water-quality variables alongside catchment, stream, metadata, weather and streamflow variables. The chemistry-relevant list includes:
- Dissolved ions: `Ca-Dis`, `Mg-Dis`, `K-Dis`, `Cl-Dis`, `F-Dis`; total-form counterparts are separately named for some ions.
- Carbon: `DIC`, `DOC`, `DC`, `TIC`, `TOC`, `TC`, plus particulate carbon forms.
- Carbonate: `HCO3`.
- Nitrogen: `NH4N`, `NH3N`, `NO2N`, `NO3N`, `NOxN`, `DIN`, `DON`, `TDN`, `TN`, `TIN`, `TKN`, `DKN`, `TON`, `PN`, `PON`.
- Phosphorus: `DIP`, `DOP`, `TDP`, `TP`, `TIP`, `POP`, `TOP`, `TPP`, `TRP`.
- Other: `DO`, `DOSAT`, `pH`, `EC`, `TDS`, `TEMP`, hardness, turbidity and suspended solids.
- Important gap: sodium and sulfate are not present in the published 100-constituent water-quality variable catalogue. These need other source datasets, e.g. SWatCh, GLORICH and GEMStat.
- Units are not uniform across variables: most major ions/carbon/nutrients are mg/L, trace metals/pharmaceuticals µg/L, conductivity µS/cm, DO mg/L, saturation %, temperature °C. Nitrogen species are expressed as mg/L nitrogen in their names/descriptions; confirm exact reporting basis in the source metadata before converting to molar species concentrations.
- The dataset includes daily stream observations and separate station identifiers; it is a river/stream product, not a lake dataset. The official record reports ~96 million observations and 150,000+ stations; its v1.1 lite release adds Hong Kong water-quality data and additional streamflow collections. Do not confuse the 641.3 MB CSV archive, 1.5 GB Zarr, or their dimensions.
- Source variable catalogue and archive: [Zenodo v1.1 record](https://zenodo.org/records/21337532); [variable catalogue download](https://zenodo.org/records/21337532/files/Caravan-Qual_zarr_variables.csv?download=1).

### Additional lake and time-series sources confirmed

- **SWatCh v2:** source paper defines 24 chemistry variables across streams, rivers, canals, ponds, lakes and reservoirs, including Ca, Mg, K, Na, Cl, F, sulfate, nitrate, nitrite, ammonium, P, phosphate, ANC, alkalinity, carbonate, bicarbonate, CO2, TIC, DIC, TOC, DOC, pH and temperature. Dataset record reports 33,722 sites and over 5 million samples; a later AquaFetch implementation reports 3,901,296 rows, 22 parameters and 26,322 locations, so version/row semantics differ and must be resolved before quoting an exact count. [Dataset v2](https://zenodo.org/records/6484939); [paper](https://essd.copernicus.org/articles/14/4667/2022/essd-14-4667-2022.html).
- **OLIGOTREND:** 4.3 million quality-assessed observations and 13,992 time series at 1,894 stations across five continents, including 687 lake/reservoir, 969 river and 238 estuary/coastal stations. It provides raw L0a measurements, harmonized L0b, analysis-ready L1 and derived L2 products. Variables include chlorophyll-a, temperature, conductivity, pH, DO, oxygen saturation, DIN, nitrate, nitrite+nitrate, ammonium, Kjeldahl N, TN, orthophosphate/soluble reactive P, TP, DOC and TSS. L1 selection requires at least 15 years of chlorophyll-a observations, so it is a selected long-term monitoring subset rather than a representative random sample. EDI DOI [10.6073/pasta/a7ad060a4dbc4e7dfcb763a794506524](https://doi.org/10.6073/pasta/a7ad060a4dbc4e7dfcb763a794506524); [paper](https://doi.org/10.5194/essd-17-3411-2025); [processing pipeline](https://gitlab.com/OLIGOTREND/wp1-unify).

### Updated immediate work plan

1. Continue with the global lake database: inspect the zipped lake metadata table and measurement-method documentation; extract numeric TP, TN, DOC, DO, ions and other chemistry fields where available; calculate per-constituent valid counts, lake counts, lake-balanced and sample-level distributions, year/depth coverage, and source-method mix.
2. Retrieve/inspect OLIGOTREND EDI entities and data dictionary; compare lake and river time series separately, retaining L0a/L0b/L1/L2 distinctions.
3. Inspect SWatCh v2 data dictionary and selected raw variables; compare waterbody types and source lineage.
4. Retrieve PHALK field descriptions and measured-site CSVs where accessible; treat site medians as site summaries, not individual raw samples.
5. Continue GEMStat/GLORICH/LAGOS and regional API retrievals. Raw extraction and statistical comparisons remain pending for these sources.
6. Build source-lineage links and duplicate diagnostics before pooling any records.

**Only the global-lake pH CSV has been numerically summarized in this pass. No pH value is approved as the initial profile value; no other constituent has been numerically summarized here; no dataset or estimator is finally selected.**


### Global lake pH method linkage — successful extraction

The companion `Measurement_Method.csv` was also retrieved and joined to pH observations by `Unique ID`:
- 264,061 method rows and 17 columns, including `method pH`.
- Of 38,880 numeric pH observations, 9,557 (24.6%) have a non-NA pH method description; 29,323 (75.4%) do not.
- The largest documented method group is `pH-POT`, electrometric method, APHA 2012 / SM 4500-H+ B (5,503 observations); in-situ electrometric APHA 2012 / SM 4500-H+ B accounts for 557; EPA AERP 05 (electrometric) accounts for 411; MZWQL-WI-7_8_2 accounts for 249; SFS321_1979 accounts for 32 and SFS3NA21_1979 for 14. Numerous single-record ISO-labelled method strings also occur.
- This is strong evidence that method provenance exists for a subset but is missing for most numeric pH rows. A method-stratified comparison should therefore report both known-method and unknown-method strata; it must not assume all pH values were measured by the dominant method.
- Method file blob SHA: `478d9a0d29529edc6bda1640acb483ed327e1488`. The pH file blob SHA is recorded above.


### Additional raw physical-condition extracts from the same global lake repository

Three more public CSVs were retrieved and summarized. These are physical/optical context variables, not dissolved-species chemistry; they are useful for later environment-profile context and checking temperature/depth effects.

| Variable | Valid observations | Lakes | Sample-level median (5th–95th percentile) | Median of per-lake medians (5th–95th percentile) |
|---|---:|---:|---:|---:|
| Lake surface water temperature | 11,966 | 1,240 | 25.8 °C (15.0–34.3) | 24.0 °C (15.2–32.0) |
| Turbidity | 14,614 | 1,011 | 6.21 NTU (0.70–99.7) | 4.90 NTU (0.47–87.3) |
| Secchi depth | 199,944 | 9,954 | 2.30 m (0.42–6.7056) | 2.00 m (0.33528–6.30) |

- `LSWT.csv` (blob SHA `c5601147cb75afb15c779fbc8dc64196b3bf97d1`): 11,966 observations; range 0.1–48.7 °C; dates from 1973–2022.
- `Turb.csv` (blob SHA `ab0d6d42dc59545137d7421a3688f65965e39335`): 14,614 observations; range 0–3,100 NTU; dates from 1980–2022. The strongly right-skewed tail should be investigated, not automatically removed.
- `SDD.csv` (blob SHA `420326de2748a9f0c61e318ebb2bc1b29507e902`): 199,944 observations; range 0–61.7 m; dates from 1937–2022.
- These summaries are descriptive only. The dataset is geographically and methodologically heterogeneous; the lake-balanced summaries differ from sample-weighted summaries. No temperature, turbidity or Secchi nominal value is approved for the simulation.


### EDI retrieval route retested

The documented PASTA+ REST API provides public GET endpoints for EML metadata, entity names, entity sizes and individual entity bytes. The exact documented routes for LAGOS-US package `edi.1439.5` were tested through the web retrieval interface:
- `/package/metadata/eml/edi/1439/5`
- `/package/name/eml/edi/1439/5`
- `/package/data/size/eml/edi/1439/5`

All three endpoint opens failed in the current retrieval interface. This does not imply the EDI package is unavailable; it means that this interface/runtime did not retrieve those PASTA endpoints. The public EDI documentation confirms the routes and that individual entities can be downloaded independently. [PASTA+ API docs](https://pastaplus-core.readthedocs.io/en/latest/doc_tree/pasta_api/data_package_manager_api.html); [EDI access guidance](https://edirepository.org/resources/accessing-data).

### Retrieval status after this phase

Successful raw/metadata work:
- Global lake pH sample data and measurement-method companion file: parsed and summarized.
- Global lake surface-water temperature, turbidity and Secchi depth files: parsed and summarized.
- Caravan-Qual v1.1 variable catalogue: retrieved and parsed, including canonical parameter names and units.
- Global lake morphology metadata: retrieved and inspected.
- Source metadata and documentation for GLORICH, GEMStat, SWatCh, PHALK, OLIGOTREND, GRQA, WQP, LAGOS and regional datasets: compared.

Still not retrieved as raw observation rows:
- GEMStat v3 parameter CSV archive.
- GLORICH sample tables.
- SWatCh v2 full chemistry CSV.
- Caravan-Qual observation CSV/Zarr payload.
- PHALK measured site CSVs (site medians and source references only documented; no rows parsed).
- LAGOS-US/NE LIMNO entity data.
- OLIGOTREND EDI entities.
- Other regional agency raw observations.

The current execution environment's DNS/network limitation still blocks most direct archive/API payloads, but public GitHub-hosted source CSVs are accessible through the connected GitHub retrieval route. Continue using any source-specific accessible route rather than treating the earlier limitation as a universal block.


## Source-license and lineage audit of Caravan-Qual (2026-12-02)

The official Caravan-Qual GitHub license inventory was retrieved file-by-file. It is important to distinguish the overall Caravan-Qual release license from the source-specific rights attached to component observations.

| Contributing source | License/rights stated in Caravan-Qual inventory | Implication |
|---|---|---|
| GEMStat | Only GEMStat OPEN-policy observations, equivalent to CC BY 4.0, included; LIMITED CC BY-NC 4.0 data excluded | Broad use for included records; extra limited records require separate request and noncommercial restriction |
| GLORICH | CC BY-NC-SA 4.0 | Noncommercial and share-alike conditions apply to source records |
| GRQA | CC BY 4.0 | Open reuse with attribution |
| WQP | CC BY 4.0 | Open reuse with attribution |
| Waterbase | CC BY 4.0 | Open reuse with attribution |
| CNEMC | CC BY 4.0 | Open reuse with attribution |
| Iran IWRMC | CC BY 4.0 | Open reuse with attribution |
| Switzerland NAWA | CC BY 4.0 | Open reuse with attribution |
| UK Environment Agency | Open Government Licence v3 | Open government reuse with attribution/terms |
| Hong Kong EPD | Open licence stated | Check the linked data.gov.hk resource's exact licence and attribution |
| Canada CESI / ECCC | ECCC Data Server End-use Licence | Must retain and follow provider-specific terms |
| NORMAN EMPODAT | Aggregated database with heterogeneous licensing | Treat records individually; do not presume a uniform licence |
| Wilkinson pharmaceutical dataset | Redistribution permission obtained from lead author on behalf of University of York copyright holder | Preserve the permission/attribution chain; do not assume independent redistribution permission beyond stated scope |

The Caravan-Qual repository README states that the integrated dataset is released under CC BY 4.0 and code under BSD 3-Clause. That blanket statement must not be interpreted as erasing component-source restrictions: for provenance and any redistribution, retain source-level license metadata and follow the stricter applicable source terms. This is especially important for GLORICH (NC-SA), ECCC, EMPODAT and Wilkinson records.

Sources: [Caravan-Qual license inventory](https://github.com/SustainableWaterSystems/Caravan-Qual/tree/main/licenses); [overall license README](https://github.com/SustainableWaterSystems/Caravan-Qual/blob/main/licenses/README.md); individual source files under `licenses/water_quality/`.

### OLIGOTREND entity identifiers now recovered

AquaFetch's published OLIGOTREND adapter exposes the current PASTA package as `edi.1778.3` and lists these public entity URLs:
- `data_sources_oligotrend.csv`: entity `c828f5056b9c46b8e120bc2c9406de05`
- `oligotrend_L1.csv`: entity `cc48f89ff50a51a6e9dbf9e35fc16c20`
- `oligotrend_L1_xy_gis.csv`: entity `4fb9081418e2f8112f094bb284197dde`
- `oligotrend_L2_trends.csv`: entity `00446b372fabf8e97bb23c2d47482a0d`

The published AquaFetch adapter notes 1,846 stations versus 1,894 in the paper; it reports 685 lakes, 924 rivers and 237 estuaries, compared with 687/969/238 in the paper. This version/count discrepancy must be resolved against the exact EDI package revision and entity contents before quoting counts from a download. The PASTA entity URLs are known, but the current web/runtime retrieval path could not fetch the payload bytes. [Adapter source](https://aquafetch.readthedocs.io/en/stable/_modules/aqua_fetch/wq/_oligotrend.html); [paper](https://doi.org/10.5194/essd-17-3411-2025).


---

## Research continuation — cross-source evidence and model implications (2026-12-02)

**Research status:** literature and dataset-documentation synthesis expanded. This is not raw archive extraction, sample-level harmonization, or approval of dataset selections or reference concentrations. The original research scope and unresolved items above remain governing.

### 1. Additional cross-source evidence located

#### 1.1 Global calcium synthesis: lakes and running waters

Weyhenmeyer et al. (2019), *Widespread diminishing anthropogenic effects on calcium in freshwaters*, analysed 440,599 water samples from 43,184 inland-water sites in 57 countries. The dataset combined GLORICH river records with GLEON lake data. Of the samples, 279,940 were from rivers/streams and 160,659 from lakes (including 37,106 from large lakes/reservoirs). Reported dissolved-calcium medians were 4.0 mg/L overall, 3.76 mg/L in running waters and 5.50 mg/L in lakes; the 2.5th–97.5th percentile range was 0.4–74.4 mg/L. The distribution was strongly right-skewed: the mean was 12.5 mg/L, substantially above the median due to a small number of high-calcium waters.

**Research implications for EvoSim:**
- Lake and river chemistry should remain separate strata during the first statistical pass; their calcium distributions are measurably different.
- A mean is not a safe default summary for skewed concentration distributions. Compare median, quantiles, and site-level summaries before selecting any nominal-value estimator.
- This is an independent published synthesis, not an independent raw-data source: it explicitly reuses GLORICH and GLEON. Do not add its records to GLORICH/GLEON counts without lineage and duplicate reconciliation.
- The paper's 1.5 mg/L biological threshold concerns calcium-demanding aquatic organisms; it is not a universal EvoSim viability threshold and must not be imported as one.
- The study's carbonate alkalinity data are not all direct bicarbonate/carbonate measurements. Some values were derived from DIC, pH and temperature. It excluded non-positive alkalinity because of large uncertainties in calculated CO2 in highly acidic, DOC-rich waters. These caveats matter for our species-level carbon representation.

Source: Weyhenmeyer et al. (2019), Scientific Reports 9:10450, https://doi.org/10.1038/s41598-019-46838-w.

#### 1.2 Global lake/reservoir major-ion synthesis

Dordoni, Zappalà & Barth (2023), *A preliminary global hydrochemical comparison of lakes and reservoirs*, synthesized chemistry from 1,508 water bodies, 485 peer-reviewed publications (1868–2020), and five online databases. It focused on major ions and compared lakes with reservoirs. For the statistical analysis it selected samples with ion-balance error below 10%, yielding 247 lakes and 66 reservoirs. It reports non-Gaussian ion distributions and differences between lake and reservoir chemistry; the dataset is strongly weighted toward continental/temperate climates (~75%). Most surface samples were collected in the warm season, during daytime, and near waterbody outflows, so the study cannot characterize seasonal/diel variability or vertical stratification.

**Research implications:**
- It is useful as an external major-ion cross-check, not as a complete global freshwater reference dataset.
- Its lake and reservoir strata must not be merged without explicit reason. Reservoirs are not automatically interchangeable with natural lakes.
- The 10% ion-balance criterion is a published study's selection rule, not yet an approved EvoSim admissibility threshold. We should evaluate charge-balance diagnostics but not silently adopt this cutoff.
- Its seasonal and sampling-location biases make it unsuitable for claiming annual or whole-waterbody representativeness.

Source: Dordoni et al. (2023), Frontiers in Water 5, 1084050, https://doi.org/10.3389/frwa.2023.1084050.

#### 1.3 Global nutrient datasets added to the candidate inventory

Two newer resources materially expand the nutrient-source comparison:

- **HydroNUTS v1.0** (Zenodo DOI 10.5281/zenodo.18626619; record published 2026-02-13) describes more than 2.7 million total-nitrogen and total-phosphorus observations from over 50,000 monitoring stations across 79 countries and six continents. It preserves original measurements, units, source metadata and licensing at record level, and describes standardization and quality control. Its record says the associated manuscript is under review and the record page indicates a newer version exists; verify the latest version and manuscript status before extraction or citation in a final dataset selection. The archive contains separate lake and river nutrient-concentration files. The data are TN/TP aggregates, not a direct catalogue of dissolved nitrate, nitrite, ammonium, orthophosphate or other individual species. Its CC BY-NC-SA 4.0 license and record-level source licenses must be respected.
- **Peters et al. (2026), A comprehensive global dataset of river nutrient concentrations, loads and streamflow**, Scientific Data 13:1374, https://doi.org/10.1038/s41597-026-07625-1, assembles measured TN, TP and streamflow data from 17 river databases. It reports over ~20,000 unique TN sites, ~40,000 TP sites and ~32,000 streamflow sites. It also provides model-estimated daily concentration series and extrapolated global estimates. For EvoSim reference chemistry, use original measured observations as evidence; keep model-estimated daily series and extrapolated values explicitly separate and do not count them as measured samples. This is river-focused and does not replace lake chemistry sources. Its input sources overlap with GEMStat, GRQA and regional archives, so lineage deduplication is essential.

These resources improve coverage for total nutrient burden, but they do not by themselves answer the approved question of which dissolved nutrient species should be represented as environmental materials. TN/TP must not be treated as equivalent to dissolved inorganic nutrient pools.

Sources:
- HydroNUTS record: https://zenodo.org/records/18626619
- Peters et al. (2026): https://doi.org/10.1038/s41597-026-07625-1
- Related LAGOS-NE paper: https://doi.org/10.1093/gigascience/gix101

### 2. Carbonate chemistry: direct measurements, derived species, and conserved pools

Recent freshwater carbonate-system guidance reinforces the existing project distinction between identified carbonate species and DIC as an aggregate.

The carbonate system is an equilibrium among dissolved CO2 (often reported via pCO2), bicarbonate, and carbonate. DIC is their sum and is conserved by protonation/deprotonation alone. The species proportions depend on pH and equilibrium constants, which vary with temperature and ionic strength. At least two of the four measurable system parameters—DIC, pCO2, pH, and total alkalinity—are needed to quantify inorganic-carbon speciation. The cited guidance cautions against using pH plus pCO2 alone to estimate DIC and alkalinity because small pH errors can produce large propagated uncertainty.

**EvoSim implications:**
- Preserve direct measurement versus derived/speciated value for CO2, HCO3-, CO3-- and DIC.
- Do not infer a missing species from pH alone.
- Do not count DIC and its constituent species as independent material inventories. DIC is an aggregate/accounting view of the carbon represented in its component species, not an extra carbon pool.
- If species are derived, retain the measured inputs, temperature, applicable equilibrium/chemical assumptions, ionic-strength treatment, method and uncertainty. If those inputs are absent, the species remains unresolved rather than being filled with a default.
- This supports aggregate material inventories and composition-level conservation; it does not require individual H+ or OH- particles to be simulated.

Sources:
- *Freshwater carbonate buffering revisited*, Limnology and Oceanography Letters, https://doi.org/10.1002/lol2.70047.
- USGS TWRI Book 9, Chapter A6, carbonate-speciation equations: https://pubs.usgs.gov/twri/twri9a6/twri9a66/twri9a_6.6.pdf.

### 3. Nutrient forms and analytical fraction are not interchangeable

EPA nutrient guidance distinguishes total nitrogen/total phosphorus from dissolved inorganic forms and from particulate/organic fractions. Orthophosphate is generally the most readily bioavailable phosphorus form, but soluble-reactive-phosphorus analytical measurements can include some labile organic phosphorus. Total phosphorus requires digestion and represents a broader pool. Nitrogen observations likewise distinguish nitrate, nitrite, ammonia/ammonium, dissolved/total Kjeldahl nitrogen, dissolved/total nitrogen and particulate forms.

A separate harmonization study of the Mississippi/Atchafalaya basin warns that monitoring organizations use the word “total” in more than one way: it can mean an unfiltered sample fraction for one nutrient species, or it can mean the sum of several chemical forms of the element. Sample fraction is therefore essential metadata.

**EvoSim implications:**
- Keep chemical identity, dissolved/particulate fraction, and analytical aggregate as separate dimensions.
- Do not map TN directly to nitrate or map TP directly to phosphate.
- Keep total and dissolved measurements as observations/aggregates unless a defensible composition breakdown is available; do not allocate their values among species without evidence.
- Treat nutrient speciation and biological accessibility as separate questions. Environmental abundance does not establish organism uptake capability.
- When harmonizing nutrient records, preserve the basis (as N, as P, as PO4, etc.), filtration status, digestion method, and direct/derived status.

Sources:
- US EPA, CADDIS Nutrients: https://www.epa.gov/caddis/nutrients
- US EPA, Nutrient Parameter Factsheet: https://www.epa.gov/system/files/documents/2021-07/parameter-factsheet_nutrients.pdf
- *Harmonized nitrogen and phosphorus concentrations in the Mississippi/Atchafalaya River Basin from 1980 to 2018*: https://doi.org/10.1038/s41597-022-01658-4

### 4. Salinity metric evidence relevant to the already-approved derivation rule

McCleskey et al. (2023), *Salinity and total dissolved solids measurements for natural waters*, compared salinity/TDS methods using 6,391 surface-water samples. The authors distinguish salinity (mass of dissolved salts per mass of solution) from TDS (the residue remaining after evaporation and drying); they are not equivalent for most natural waters. They identify salinity computed by summing speciated dissolved-ion concentrations (SΣspec) as the most comprehensive measure of dissolved constituents. In their dataset, TDS was lower than SΣspec by a median of roughly 19–24%, depending on the TDS method. A proxy using specific conductance plus major-ion water type had a median difference of -2.4% from SΣspec in the studied samples.

**EvoSim implications:**
- This evidence is directly relevant to EVO-ENV-001: salinity remains derived from dissolved material composition, as already established.
- SΣspec is a strong candidate metric for further evaluation because it derives from identified dissolved species rather than an independent salinity pool.
- Do not silently declare SΣspec approved: the profile metric and basis remain UNDECIDED in the decision register.
- Do not substitute TDS for salinity without an explicit method/basis declaration. Conductivity is an observation/proxy and requires temperature correction and water-type context; it is not itself a material inventory.
- A sum over only a subset of represented ions must be labelled as a partial/speciated-ion sum, not presented as complete salinity unless the profile's definition explicitly says so.
- Ionic composition can matter biologically even when bulk salinity/conductivity is similar; preserve the individual ion pools rather than relying on one aggregate condition alone.

Source: McCleskey et al. (2023), Applied Geochemistry 154, 105684, https://doi.org/10.1016/j.apgeochem.2023.105684; USGS publication record https://www.usgs.gov/publications/salinity-and-total-dissolved-solids-measurements-natural-waters-overview-and-a-new.

### 5. Current source-role matrix after this pass

| Source | Waterbody / scope | What it adds | Main limitation for EvoSim |
|---|---|---|---|
| GLORICH | Rivers | Per-sample major ions, carbonate, nutrients, carbon, oxygen, pH, station and citation linkage | River-only; source mixture; some averages and derived/censored values |
| LAGOS-US LIMNO | US lake surface/epilimnion | Lake chemistry with methods, sampling dates and programme metadata | US subset; epilimnetic/surface only; underlying programmes overlap WQP/NEON/NLA |
| GEMStat v3 | Global freshwater monitoring | Large measured archive and station/parameter/method metadata | Open subset, heterogeneous country/provider/method coverage |
| GRQA v1.4 | Rivers | Harmonized cross-source river comparison | Derivative of GLORICH/GEMStat/Waterbase/WQP and others; not independent |
| WQP | US surface waters | Detailed sample, project, method, fraction and detection-limit metadata | Provider-specific and versioned; duplication across derivatives |
| EEA Waterbase | European rivers/lakes | Regional corroboration | Parameter-specific coverage/methods still need inspection |
| LAGOS-NE LIMNO | NE/Midwest US lakes | Additional lake nutrient/carbon history | Regional and older; overlaps some LAGOS-US scope |
| HydroNUTS | Global lakes and rivers | Large harmonized TN/TP observation collection and source/licensing lineage | Total nutrient aggregates, not individual dissolved species; manuscript under review in v1 record |
| Peters et al. 2026 river nutrient dataset | Rivers | Broad TN/TP and flow measured observations across 17 databases | River-only; modelled daily estimates must be separated; source overlap |
| Weyhenmeyer et al. 2019 | Lakes and running waters | Large Ca/pH/carbonate-alkalinity synthesis with lake/river strata | Reuses GLORICH/GLEON; Ca-focused; mixed direct/derived alkalinity |
| Dordoni et al. 2023 | Lakes and reservoirs | Major-ion cross-check from literature and databases | Climate/sampling bias; selected subset; reservoirs distinct |
| McCleskey et al. 2023 | Surface waters | Empirical comparison of salinity, TDS and conductance methods | Method comparison, not a complete species-by-species reference dataset |

### 6. Data extraction status — no false completion

The public documentation and published analyses above were inspected. The large source archives themselves were not downloaded into the analysis runtime in this session: the runtime could not resolve external hosts for binary downloads. Therefore this continuation has **not** calculated raw-record counts, joint coverage, sample-level distributions, regional/seasonal strata, duplicates, or nominal concentrations from GLORICH, GEMStat v3, or LAGOS-US LIMNO. The HydroNUTS record was inspected, but its CSV files were not extracted or analysed.

The following tasks remain open and are the next work items:
1. Obtain the actual GLORICH CSV archive and retain its four tables, documentation, and source references together.
2. Obtain the LAGOS-US LIMNO v5 EDI package and its EML/data dictionary; inspect the 47-parameter observation structure and method/fraction metadata. Do not assume the LAGOSUS R package's public-module limitation means the EDI package itself is inaccessible.
3. Obtain GEMStat v3 and inspect its 80 parameter-group CSVs, station, parameter and method metadata, and entry-class README. Filter station classes to lakes/rivers and exclude groundwater for this reference population.
4. Inspect HydroNUTS' latest record/version and data-source workbook; use it as a TN/TP cross-check, retaining record-level licenses and lineage.
5. Inspect the 2026 river nutrient dataset's supplementary access instructions and original measurement files; do not substitute modeled daily estimates for measured observations.
6. Build per-constituent counts, joint co-occurrence, station and sample counts, waterbody-class strata, geographic/seasonal/depth coverage, censoring and method breakdowns, and cross-dataset lineage/duplicate checks.
7. Compare distributions and candidate estimators only after harmonization. Preserve the existing undecided status of nominal values, admissibility thresholds, and the salinity metric pending evidence and user approval.

### 7. Status and architectural boundaries preserved

This research continuation does not change any scientific status or approve any new material, concentration, recipe parameter, salinity formula, organism capability, reaction, or numerical default. It remains subordinate to the existing board, decision register, reference chemistry scope, and Step 7.8 configuration contract.

All findings are to be translated into EvoSim's existing architecture:
- environmental compounds/materials remain distinct from internal R1–R10 resource types;
- use aggregate patch inventories and chemically meaningful composition, not per-particle simulation;
- keep direct species inventories distinct from analytical totals and derived aggregates;
- preserve additive layering and the five established material-distribution recipe families;
- preserve material identity/quantity accounting and adjacent-hex-only redistribution;
- do not create a separate salinity inventory or duplicate DIC as a second carbon pool;
- do not infer accessibility from concentration or composition;
- keep initial values and provenance in the static reference profile, not as invented runtime stochasticity.


---

## Research continuation — source-version and retrieval-path correction (2026-12-02)

**Status:** documentation and retrieval-method update only. No raw observations have been extracted, no dataset has been selected, and no scientific decision or concentration has been approved.

### 1. HydroNUTS latest version corrected

The current record located during this pass is **HydroNUTS v1.1**, DOI [10.5281/zenodo.23584078](https://doi.org/10.5281/zenodo.23584078), published 2026-10-23. It retains the stated compilation of more than 2.7 million TN/TP observations from more than 50,000 stations in 79 countries. Version 1.1 specifically adds 858 lake monitoring stations and restores four lake station IDs omitted from v1.0.

The v1.1 record lists approximately 434.2 MB of files, including:
- lake and river station tables;
- separate lake and river TN/TP concentration tables;
- a source-provenance workbook;
- a metadata workbook; and
- a station-allocation script.

**Correction to the earlier register:** v1.0 (DOI 10.5281/zenodo.18626619) is no longer the latest version and must not be treated as the extraction target. Use v1.1 unless a later version is identified at extraction time. The v1.1 record still describes its associated manuscript as under review. Retain record-level source licenses and original measurement provenance. This dataset remains a TN/TP aggregate cross-check, not evidence of individual dissolved nutrient species.

Sources: [HydroNUTS v1.1](https://zenodo.org/records/23584078); [HydroNUTS v1.0](https://zenodo.org/records/18626619).

### 2. GLORICH/PANGAEA retrieval procedure clarified

PANGAEA's current data-access documentation confirms that a DOI landing page exposes machine-readable metadata and data representations through standard HTTP content negotiation. The documented tabular download route requests `text/tab-separated-values` or uses the dataset landing page's `?format=textfile` representation. PANGAEA also documents the `pangaeapy` Python client, whose dataset object exposes both tabular data and parameter metadata.

For GLORICH (DOI 10.1594/PANGAEA.902360), the next retrieval attempt should therefore:
1. resolve the DOI landing page and inspect its available representations;
2. retrieve the four linked archive tables and associated documentation together, rather than downloading only the hydrochemistry table;
3. retain the station, sampling-location, catchment and reference-table joins;
4. verify checksums/file sizes and preserve the source archive unchanged;
5. inspect the original units, qualifiers, methods, and derived-value flags before harmonization.

The PANGAEA documentation establishes the supported access mechanism, but the analysis runtime's earlier DNS/network failure remains unresolved. This is a retrieval procedure, not a claim that the GLORICH payload has now been downloaded.

Sources: [PANGAEA Data Access and Reuse](https://wiki.pangaea.de/wiki/Data_Access_and_Reuse); [PANGAEA tools and retrieval clients](https://www.pangaea.de/tools/); [GLORICH dataset DOI](https://doi.org/10.1594/PANGAEA.902360).

### 3. LAGOS-US package retrieval target retained

The LAGOS-US LIMNO v5 EDI package remains the target for lake-surface chemistry inspection (package identifier EDI 1439.5; DOI 10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c). The package is described as containing 47 lake physics, chemistry and biology parameters from surface/epilimnetic observations. The general LAGOSUS R package's public-module access limitation must not be interpreted as proof that the EDI package itself is unavailable.

At retrieval, inspect the EML metadata and the observation table together. Establish the actual parameter definitions, units, sample identifiers, depth/layer, analytical method, source programme, and parameter-specific completeness. Do not extrapolate from the 47-parameter count to assume that all 47 are chemical constituents relevant to the EvoSim reference profile.

Sources: [LAGOS-US LIMNO EDI package](https://doi.org/10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c); [LAGOS research platform module index](https://lagoslakes.org/lagos-research-platforms/).

### 4. Revised immediate extraction order

1. Attempt GLORICH retrieval through the documented PANGAEA content-negotiation route; preserve all linked tables and documentation.
2. Retrieve the LAGOS-US LIMNO v5 EDI package and EML metadata; verify the package revision and files.
3. Retrieve GEMStat v3 with its station, parameter, method and README metadata.
4. Retrieve HydroNUTS v1.1, not v1.0, and inspect its source workbook before using its measurements.
5. Keep measured observations separate from modeled daily estimates and extrapolations in the Peters et al. river nutrient product.
6. Only after raw access succeeds, compute constituent-level counts, sample co-occurrence, lake/river strata, region/season/depth coverage, qualifier/method breakdowns, and source-lineage duplicate checks.

### 5. Status boundary

This update changes only research-source versioning and the documented retrieval procedure. Dataset admissibility, reference concentrations, nominal-value estimators, salinity metric/basis, and comparability thresholds remain **UNDECIDED**. No new chemical species, environmental material, organism capability, reaction, or runtime default is introduced or approved.


## Research continuation — EDI API and nutrient-product lineage (2026-12-02)

**Status:** retrieval and provenance methodology clarified from official documentation and the published Peters et al. data descriptor. This is not raw-data extraction or a scientific approval.

### 1. EDI provides a documented programmatic route for LAGOS-US LIMNO

The Environmental Data Initiative (EDI) documents three supported ways to retrieve data packages: its Data Portal, generated download scripts, and a REST API. The EDIutils R client can retrieve package metadata, individual data entities, or a complete package archive. This establishes a supported programmatic route for the LAGOS-US LIMNO v5 package; the earlier runtime access failure should not be treated as evidence that the package is unavailable.

**Retrieval sequence for EDI 1439.5:**
1. Read the package EML metadata and confirm the exact package revision and entity identifiers.
2. Retrieve the full package archive or the necessary observation entities together with metadata.
3. Preserve the original package files and metadata unchanged.
4. Inspect the EML attribute definitions and entity-level structure before mapping parameters to EvoSim constituent groups.
5. Verify the 47-parameter description against actual entity columns; do not assume every parameter is a chemical constituent or relevant to the reference profile.

Sources: [EDI access documentation](https://edirepository.org/resources/accessing-data); [EDI REST API](https://edirepository.org/resources/rest-api); [LAGOS-US LIMNO package](https://doi.org/10.6073/pasta/2c58f5a50ab813919f99cc1f265f271c).

### 2. Peters et al. 2026 data product: measured layer and lineage

The published data descriptor identifies the data repository as [Figshare DOI 10.25400/lincolnuninz.30546371](https://doi.org/10.25400/lincolnuninz.30546371). It organizes outputs into four stages:
- source observations before duplicate-site removal;
- source observations after duplicate-site removal;
- paired nutrient/streamflow sites prepared for WRTDS;
- WRTDS estimates and global extrapolations.

The first two stages are observational source data. The later stages are modelled or extrapolated products and must remain separate from measurements in any EvoSim reference-data analysis.

The article reports that duplicate-site processing combined approximately 4,000 duplicate or closely located sites from different source databases. It required more than one year of measurements for included source time series, at least ten months per year with observations, and a minimum of ten measurements per year. Its matching process paired nutrient sites with streamflow sites within 50 km, on a connected river of the same Strahler order. These filters make the product useful for load and time-series work but mean it is not a neutral census of all available freshwater nutrient observations.

For EvoSim:
- Prefer the source-observation stage only for measured TN/TP corroboration.
- Keep pre-deduplication and post-deduplication layers distinguishable so the product's own site-combination decisions can be audited.
- Retain source IDs and metadata to identify overlap with GEMStat, GRQA, Waterbase, WQP/USGS and regional datasets.
- Do not import its temporal-coverage filters as EvoSim's admissibility rules; they were designed for time-series and nutrient-load modelling.
- Do not use TN/TP aggregates as substitutes for individual dissolved nutrient species.

Sources: [Peters et al. (2026), Scientific Data](https://doi.org/10.1038/s41597-026-07625-1); [associated Figshare data and code](https://doi.org/10.25400/lincolnuninz.30546371).

### 3. GEMStat v3 archive confirmed as the current open-data target

The official Zenodo record confirms Version 3 is the current archive version identified in this research. It contains a 201.3 MB ZIP, with 80 parameter-group CSV files, station metadata, parameter metadata, analytical-method metadata, and a README explaining entry classes. It represents records available under the open-data policy; additional CC BY-NC records may be accessed separately through the GEMStat portal or data centre.

The archive's own entry-class documentation must be inspected before analysis. Station class must be used to retain inland lakes and rivers and exclude groundwater or other non-target categories. Parameter and method metadata must remain joined to the observation records.

Source: [GEMStat v3 official Zenodo record](https://zenodo.org/records/18459694).

### 4. Updated extraction priorities

The retrieval paths are now documented for the three major archives:
- GLORICH: PANGAEA DOI/content-negotiation route and pangaeapy.
- LAGOS-US LIMNO: EDI package metadata/entities/archive through the EDI REST API or EDIutils.
- GEMStat v3: official Zenodo archive with its complete metadata companions.

HydroNUTS v1.1 remains the current nutrient-aggregate cross-check, and Peters et al. remains a measured TN/TP river supplement with strict separation of observational and model-derived stages.

These documented routes improve reproducibility, but they do not remove the current runtime's unresolved external-host/network limitation. No raw archive has been downloaded or analysed in this pass. All scientific statuses and model architecture boundaries remain unchanged.


---

## Research continuation — published synthesis in lieu of raw archive extraction (2026-12-02)

**Status:** literature-based evidence synthesis using accessible published studies and dataset documentation. This pass intentionally proceeds without the inaccessible GLORICH, GEMStat, LAGOS-US, HydroNUTS, and Peters et al. raw archive payloads. It does not claim sample-level extraction, harmonization, or statistical analysis by EvoSim. No concentration, nominal value, source admissibility decision, or scientific default is approved.

### 1. PHALK — new global pH and alkalinity synthesis

Batalla, Martínez-Artero & Catalan (2026), *Global basin-scale mapping of pH and alkalinity in inland waters*, Scientific Data 13:686, DOI [10.1038/s41597-026-07028-2](https://doi.org/10.1038/s41597-026-07028-2), is a major new synthesis candidate.

The authors compiled inland surface-water data from 18 source databases and 55 scientific publications, covering rivers, lakes/reservoirs and wetlands. Following quality control, the measured-site datasets contain:
- 50,916 sites with alkalinity data;
- 107,896 sites with pH data.

The authors also modeled pH and alkalinity for 1,034,083 HydroBASINS level-12 drainage basins using 23 environmental and geological predictors. Their basin-level estimates include bootstrap variation and environmental-differentiation indicators.

The Zenodo package (DOI [10.5281/zenodo.15591825](https://doi.org/10.5281/zenodo.15591825), CC BY 4.0) distinguishes:
- measured-site alkalinity data after quality assurance;
- measured-site pH data;
- source references linking the observation records;
- modeled basin-scale estimates; and
- a field-description document.

**Use for EvoSim:**
- Add PHALK as a high-priority published synthesis for pH and alkalinity evidence.
- Prefer the measured-site files when evaluating observed reference chemistry; retain the source-reference join and site context.
- Keep the modeled basin estimates separate. They are useful for understanding geographic gradients and data-sparse regions, not as measured samples or a direct source of a universal nominal value.
- The dataset includes wetlands and reservoirs as well as rivers and lakes. Filter and report the relevant waterbody classes rather than treating every inland-water record as interchangeable.
- The alkalinity subset underwent ionic-balance quality assurance. This is a useful diagnostic precedent, not an automatic EvoSim admissibility threshold.
- The authors explicitly report uneven global data distribution. Large site counts do not remove geographic sampling bias.
- PHALK reuses major sources already in our register, including GLORICH, GEMStat, Waterbase and WQP. It is a harmonized synthesis and valuable cross-check, but not an independent set of observations to add to those source counts without record-level lineage reconciliation.

Sources: [PHALK article](https://doi.org/10.1038/s41597-026-07028-2); [PHALK data package](https://doi.org/10.5281/zenodo.15591825); [PHALK preparation/model code](https://github.com/geca-lab/global_mapping_pH_and_alkalinity).

### 2. Global freshwater physicochemistry review — range and variability evidence

Pinheiro et al. (2021), *Global variation in freshwater physico-chemistry and its influence on chemical toxicity in aquatic wildlife*, Biological Reviews 96:1528–1546, DOI [10.1111/brv.12711](https://doi.org/10.1111/brv.12711), synthesizes global freshwater chemistry and explains why chemistry affects solubility, speciation, bioavailability and organismal uptake.

The review reports that:
- more than 95% of surface freshwaters in the GLORICH-derived pH distribution fall between pH 6 and 9;
- 99.8% fall between pH 4 and 9.5;
- many physicochemical variables span more than three orders of magnitude globally.

It discusses pH, temperature, oxygen, CO2, divalent cations, anions, carbonate alkalinity, salinity and dissolved organic matter as interacting environmental factors. For example, pH, carbonate species, calcium and dissolved organic matter can alter metal speciation and biological uptake; similar total concentrations do not necessarily imply similar bioavailability.

**Use for EvoSim:**
- This supports treating environmental conditions and material accessibility/effectiveness as distinct concepts. An environmental inventory alone does not determine biological uptake.
- It supports retaining pH as a condition variable rather than representing it as an explicit hydrogen-ion particle inventory.
- The reported pH proportions are descriptive of the GLORICH-derived global distribution, not an approved operating range or a universal freshwater specification.
- The review reinforces that a single global “typical” value cannot represent all natural freshwaters and that interactions among conditions and material composition matter.
- Do not import toxicity thresholds for aquatic animals as microbial viability thresholds for EvoSim.

Source: [Pinheiro et al. (2021), Biological Reviews](https://doi.org/10.1111/brv.12711).

### 3. Freshwater C:N:P stoichiometry — reject automatic Redfield allocation

Maranger, Jones & Cotner (2018), *Stoichiometry of carbon, nitrogen, and phosphorus through the freshwater pipe*, Limnology and Oceanography Letters 3:89–101, DOI [10.1002/lol2.10080](https://doi.org/10.1002/lol2.10080), synthesizes C, N and P processing through inland waters.

The paper explains that freshwater stoichiometry is shaped by terrestrial inputs, residence time, metabolism, transport, atmospheric evasion and sediment burial. It reports U.S. survey medians for bulk total-element C:N:P ratios of approximately:
- streams/rivers: 167:25:1;
- reservoirs: 417:38:1;
- lakes: 963:62:1.

These are system-level ratios based on total organic carbon, total nitrogen and total phosphorus across U.S. systems, not dissolved nutrient-species ratios and not global reference values. The authors also explain that increasing residence time from streams toward lakes can increase C:N, C:P and N:P ratios.

**Use for EvoSim:**
- Do not use Redfield 106:16:1 as a universal freshwater material recipe or as a rule for allocating total N/P among dissolved species.
- Do not use these U.S. bulk ratios as initial patch composition values.
- Keep elemental composition, chemical species, analytical totals, and dissolved/particulate fractions distinct.
- The differences among rivers, reservoirs and lakes reinforce the existing decision to retain waterbody-class context when evaluating reference chemistry.
- The residence-time result is a reminder that lakes and rivers differ through physical and biogeochemical processing, not merely through different samples of the same static mixture.

Sources: [Maranger et al. (2018)](https://doi.org/10.1002/lol2.10080); [associated analysis data and scripts](https://github.com/joneslabND/CNPfreshwaterpipes).

### 4. Evidence comparison and interpretation

| Question | Strongest accessible evidence | What it supports | What it does not establish |
|---|---|---|---|
| pH and alkalinity coverage | PHALK 2026 | Broad measured-site synthesis, provenance, quality-control precedent, spatial context | A universal pH/alkalinity default or final admissibility threshold |
| Broad freshwater pH distribution | Pinheiro et al. 2021 | Global variability and descriptive pH distribution | EvoSim organism tolerance or operating limits |
| Major-ion lake/reservoir patterns | Dordoni et al. 2023 | Major-ion distributions differ across lakes and reservoirs; calcium-bicarbonate water type common in its synthesis | A global representative profile for rivers and lakes together |
| Calcium across lakes/running waters | Weyhenmeyer et al. 2019 | Different lake and river calcium medians; strongly skewed distribution | Independent raw records beyond GLORICH/GLEON |
| Nutrient stoichiometry | Maranger et al. 2018 | Freshwater C:N:P varies with ecosystem type and processing | Dissolved inorganic species ratios or a universal recipe |
| Nutrient aggregate coverage | HydroNUTS v1.1; Peters et al. 2026 | Large TN/TP observation compilations | Direct dissolved nitrate/ammonium/phosphate concentrations |

### 5. Research conclusions that are now well-supported

These are evidence conclusions, not new model decisions:

1. **Do not collapse lakes and rivers prematurely.** Multiple syntheses report differences in major-ion or calcium distributions, and freshwater nutrient stoichiometry changes with ecosystem type and residence time.
2. **Do not treat “freshwater” as one narrow chemistry point.** Published global evidence shows broad variation in pH and other physicochemical variables.
3. **Do not assume normal distributions or use means by default.** Calcium and alkalinity distributions are reported as skewed; compare medians, quantiles and distribution shape before considering an estimator.
4. **Do not derive species inventories from aggregate totals without evidence.** TN, TP, DIC, alkalinity and other analytical totals are not interchangeable with individual dissolved species.
5. **Do not treat modeled spatial estimates as measured chemistry.** Keep measured sites, harmonized observations, modeled time series and spatial extrapolations as distinct evidence classes.
6. **Do not count derivative syntheses as independent source observations.** PHALK, GRQA and published global syntheses reuse primary archives; preserve source lineage to prevent double counting.
7. **Do not infer biological accessibility from environmental concentration.** Chemistry affects speciation and uptake, but organism capability remains a separate model concern.

### 6. What remains unresolved

The following remain explicitly UNDECIDED:
- final admissible source set and source weighting;
- exact parameter/species mapping and cross-source equivalence rules;
- lake subtype, trophic context, geographic/climatic class, depth/layer and seasonal window;
- reservoir weighting and constituent-specific comparability rules for combining the contributing reservoir stratum with lake observations;
- numeric initial concentrations and uncertainty ranges;
- statistical estimator for any nominal reference value;
- salinity metric and basis;
- data-quality/comparability thresholds;
- how the deliberately selected scientifically plausible baseline should be operationalized for each constituent (including any sensitivity cases), without treating it as a global mean/median.

No evidence in this pass resolves those choices by itself. No decision is silently promoted to established.

### 7. Next research pass without raw archives

Continue literature and documentation synthesis in these areas:
1. Global freshwater major-ion distributions and hydrochemical facies, with explicit lake/river strata and sampling-bias limitations.
2. Dissolved inorganic nutrient species distributions (nitrate, nitrite, ammonium, orthophosphate) rather than only TN/TP.
3. Freshwater dissolved oxygen and temperature distributions, including seasonal and depth dependence.
4. Carbonate system measurement/derivation quality, especially alkalinity versus DIC and pCO2.
5. Representative-reference strategies used in ecological and biogeochemical models, including whether a central tendency or a defined reference scenario is defensible.

Continue to record literature values only with their original population, waterbody class, units, analytical basis, sample counts, uncertainty and provenance. Do not turn published ranges into EvoSim defaults without a later explicit decision.

### 8. Architectural boundary preserved

All conclusions remain contextualized within the established EvoSim design: finite freshwater world; patch-level aggregate inventories; chemically meaningful environmental materials; elemental/nested composition; direct species separate from aggregate measurements; pH as a condition variable; DIC as a non-duplicative aggregate; salinity derived from dissolved composition; and biological accessibility distinct from environmental abundance. No per-ion/per-molecule simulation, new material catalogue, new reaction, or runtime stochasticity is introduced by this research.


## Research continuation — nutrient species, major-ion weighting, and oxygen dynamics (2026-12-02)

**Status:** further literature synthesis only. No raw archive extraction or new scientific approval.

### 1. Dissolved nitrogen forms: a large multi-biome stream synthesis

Wymore et al. (2021), *Gradients of Anthropogenic Nutrient Enrichment Alter N Composition and DOM Stoichiometry in Freshwater Ecosystems*, Global Biogeochemical Cycles, DOI [10.1029/2021GB006953](https://doi.org/10.1029/2021GB006953), presents a geographically extensive synthesis of stream-water nitrogen chemistry.

The study reports more than 73,000 water samples from 2,035 sites across temperate, tropical, boreal, desert and arctic biomes. It examines total dissolved nitrogen (TDN), dissolved organic nitrogen (DON), ammonium (NH4+) and nitrate (NO3−), and how the composition of dissolved nitrogen changes along gradients of nitrogen enrichment.

Its reported broad result is that under low total dissolved nitrogen the dominant form is highly variable, while with increasing nitrogen enrichment the dissolved nitrogen pool shifts toward primarily inorganic forms.

**EvoSim implications:**
- This is a much closer match to the approved dissolved-nutrient scope than TN/TP-only global compilations.
- It supports keeping DON, ammonium and nitrate as distinct measured forms when data are available, rather than representing all dissolved nitrogen as a single interchangeable nutrient.
- The relationship between nutrient abundance and nutrient form is context-dependent; do not impose a fixed dissolved-N partition or recipe.
- This is stream-focused and does not supply an equivalent global lake distribution. Keep its population and biome coverage explicit.
- It does not establish organism uptake capability or a universal nitrogen limitation rule.

Source: [Wymore et al. (2021), Global Biogeochemical Cycles](https://doi.org/10.1029/2021GB006953).

### 2. Major-ion summaries depend on weighting and waterbody population

Dordoni et al. (2023) report both volume-weighted compositions and medians for lakes and reservoirs. Their volume-weighted average composition differs from the waterbody-level median composition: volume-weighted lakes trend toward sodium-chloride-type chemistry, while the weighted medians for both lakes and reservoirs are described as calcium-bicarbonate type. The selected ion-balanced subset includes 247 lakes and 66 reservoirs, not a census of all inland surface waters.

This difference is methodologically important. A volume-weighted global composition answers a different question from the median waterbody composition:
- volume weighting gives greater influence to large waterbodies;
- a waterbody-level median gives each included waterbody one contribution to the distribution;
- a sample-level median may additionally overweight heavily sampled locations unless sampling is normalized.

**EvoSim implication:** the choice of statistical unit and weighting scheme must be explicit before a nominal reference chemistry is chosen. Do not cite a “global average lake” without stating whether it is sample-, site-, waterbody-, or volume-weighted. The existing decision about reference-population construction remains open.

Source: [Dordoni et al. (2023)](https://doi.org/10.3389/frwa.2023.1084050).

### 3. Dissolved oxygen is strongly dynamic and scale-dependent

Three accessible studies reinforce that oxygen is not a fixed background constant:

- A global river study using 118 million paired dissolved-oxygen and water-temperature observations from more than 125,000 locations in 93 countries found hypoxia (DO below 2 mg/L) at 12.6% of river sites across 53 countries. High-frequency records showed a median hypoxic-event duration of about three hours, with events most likely to begin at night. This demonstrates that sparse daytime sampling can miss short-lived low-oxygen events. Source: [Extent, patterns, and drivers of hypoxia in the world's streams and rivers](https://doi.org/10.1002/lol2.10297).
- A northern-lake analysis of 2.6 million observations from 8,288 lakes (1960–2022) found widespread bottom-water oxygen declines associated with climate-driven changes in summer stratification. Small lakes and large lakes showed different responses. This is a northern-lake population, not a global freshwater reference. Source: [Climate-driven deoxygenation of northern lakes](https://doi.org/10.1038/s41558-024-02058-3).
- A 2026 global river analysis estimates DO for 21,439 rivers over 1985–2023 using Landsat and climate data, reporting broad deoxygenation trends. These are remotely sensed/model-estimated values, not direct in-situ measurements, and must remain a separate evidence class. Source: [Sustained deoxygenation in global flowing waters under climate warming](https://doi.org/10.1126/sciadv.aef3132).

A 2026 review also synthesizes declines in surface-water DO across lakes and rivers, while documenting substantial regional differences and increases in a subset of rivers. Source: [Deoxygenation in inland freshwater systems](https://doi.org/10.1038/s43017-026-00795-x).

**EvoSim implications:**
- This evidence supports retaining oxygen as an optional dissolved constituent, consistent with the existing decision; it does not justify making oxygen mandatory or selecting a default concentration.
- If oxygen is present in a static reference profile, its value must be interpreted with temperature and waterbody/depth context. Saturation percentage, concentration and partial pressure are not interchangeable.
- Lake surface/epilimnetic oxygen cannot stand in for bottom-water oxygen; river spot samples cannot capture diel minima reliably.
- If future simulation dynamics represent oxygen consumption or production, that is a separate model-design decision and must not be smuggled into the current static reference chemistry.
- A global trend estimate or modeled oxygen field must not be substituted for direct measured concentrations without explicit labeling.

### 4. Major-ion and oxygen evidence status

| Topic | New evidence contribution | Limitation retained |
|---|---|---|
| Dissolved nitrogen composition | >73,000 stream samples, >2,000 sites, multiple biomes; TDN, DON, NH4+, NO3− | Stream-focused; not a global lake distribution |
| Lake/reservoir major ions | Weighting changes apparent global composition; waterbody-level medians and volume-weighted means answer different questions | Selected literature/database subset; reservoirs are not natural lakes |
| River hypoxia | Very large paired DO-temperature dataset; short nighttime events are important | River-focused; observed event prevalence is not a static reference value |
| Lake oxygen | Multi-decade northern-lake records show stratification and depth effects | Northern-lake focus; bottom-water trends not a universal lake profile |
| Global river oxygen trend | Broad modeled estimates across 21,439 rivers | Remote-sensing/model estimates, not direct in-situ samples |

### 5. Consolidated research implications

The accessible evidence now supports a more precise research approach:
1. Preserve distinct lake, river and reservoir strata while evaluating evidence.
2. Preserve sample/site/waterbody/volume weighting as separate analytical choices.
3. Treat major-ion water types as compositional patterns, not as a fixed recipe.
4. Preserve dissolved nutrient species and dissolved organic fractions separately from TN/TP.
5. Treat oxygen as a context-sensitive optional constituent, not a fixed universal background level.
6. Keep surface, epilimnetic, bottom-water and river spot-sample observations distinct.
7. Keep direct observations, harmonized derivatives, remote-sensing estimates and model extrapolations in separate evidence classes.

No nominal concentration, oxygen inclusion requirement, nutrient partition, waterbody weighting scheme, salinity formula, or new dynamic reaction has been approved. Existing architecture and decision statuses remain unchanged.


## 2026-12-02 — lake-like reference profile: new source assessment

The source assessment is recorded in [LAKE-REFERENCE-DATA-COVERAGE-ASSESSMENT.md](research/LAKE-REFERENCE-DATA-COVERAGE-ASSESSMENT.md). It adds SWatCh, the global lake water-quality database of Naderian et al. (2024), and explicit reservoir classification/coverage considerations. The assessment is based on published dataset documentation and coverage tables; it is not a substitute for extracting and analyzing the raw sample records.

### Additional candidate datasets

#### 8. SWatCh — Surface Water Chemistry database
- **Waterbody class:** lakes/ponds and reservoirs are explicitly separated from riverine sites.
- **Scale:** 33,722 sites and 5,062,980 samples across seven continents, 24 chemistry variables, 1960–2022.
- **Coverage:** Ca, Mg, K, Na, alkalinity, ANC, carbonate, bicarbonate, sulfate, nitrate, nitrite, chloride, fluoride, phosphorus, phosphate, ammonium, pH, temperature, CO2, TIC, DIC, TOC and DOC, with multiple sample fractions.
- **Strengths:** standardized names/units, sample fractions/speciation, censoring and detection-limit fields, method and sample metadata; duplicate sites/samples and flagged low-quality data addressed.
- **Limitations:** built for acidification research; global spatial coverage is uneven and concentrated in North/South America and Europe. Lake/pond and reservoir site counts are much smaller than river counts; coverage falls sharply for multi-parameter combinations and long time series. Not every record has analytical method metadata. Its source datasets overlap GEMStat, GLORICH and Waterbase; avoid double counting.
- **Source:** Rotteveel et al. (2022), https://doi.org/10.5194/essd-14-4667-2022; data DOI https://doi.org/10.5281/zenodo.6484939.

#### 9. A Water Quality Database for Global Lakes (AWQDFGL)
- **Waterbody class:** global lakes; source paper describes lakes and lake datasets, with some lake/reservoir classification ambiguity to verify at record level.
- **Scale:** 866,390 water-quality records from 13,876 lakes in 77 countries, 1933–2022, plus 55,629 morphometric records.
- **Coverage:** strong nutrient/trophic and lake context coverage, including chlorophyll-a, total phosphorus, total nitrogen, ammonium, nitrate/nitrite, dissolved oxygen/saturation, DOC, TOC, TON, TSS, total iron, turbidity, lake surface-water temperature and morphology.
- **Strengths:** broad lake-specific geographic and temporal reach; lake-level identifiers and morphology enable contextual stratification.
- **Limitations:** chlorophyll-a and nutrient/ecological status are prominent; it is not a complete major-ion/carbonate chemistry source. Many constituent values are sparse or uneven. It compiles multiple published/governmental sources; source lineage and duplication must be audited before combining with those component sources. Licensing/access conditions need confirmation before redistribution.
- **Sources:** Naderian et al. (2024), https://doi.org/10.1016/j.resconrec.2023.107401; repository https://github.com/roohollahnoori/AWQDFGL.

#### 10. LAGOS-US RESERVOIR extension
- **Waterbody class:** classifies a subset of conterminous-US lakes >=4 ha as natural lakes or reservoirs.
- **Scale:** 137,465 classified lake polygons; classification accuracy approximately 80%, improved by comparison to hydrography codes and other methods.
- **Role:** contextual classifier for reservoir status in the LAGOS-US framework; not itself a chemistry dataset. Link its lake IDs to LAGOS-US LIMNO chemistry when compatible.
- **Source:** LAGOS-US platform and RESERVOIR module, https://lagoslakes.org/lagos-research-platforms/lagos-us/; DOI https://doi.org/10.6073/pasta/f9aa935329a95dfd69bf895015bc5161.

No numerical reference chemistry or source weighting is approved by this assessment.

## 2026-12-02 — PHALK, SWatCH and NLA source-level verification

This pass expands the source comparison using the published source papers, Zenodo records, EPA data catalogue and laboratory documentation. It is documentation-level verification, not yet a new raw-row extraction. No candidate concentration or dataset weighting is approved.

### 1. PHALK — publication, site-summary structure and licensing discrepancy

The PHALK article is now confirmed as published: Batalla, Martínez-Artero & Catalan, *Global basin-scale mapping of pH and alkalinity in inland waters*, Scientific Data 13:686 (published 14 March 2026; version of record 1 May 2026), DOI 10.1038/s41597-026-07028-2. It compiles 18 source databases and 55 publications. Its measured-site files contain 107,896 pH sites and 50,916 alkalinity sites; repeated observations were summarized by the median within each site. The compilation covers 1883–2022, with underlying source periods varying by site. It separately provides random-forest estimates for 1,034,083 HydroBASINS level-12 basins, with bootstrap and environmental-differentiation uncertainty indicators.

**EvoSim interpretation:**
- The measured-site files are site-level summaries, not the original repeated sample rows. They can support site-balanced pH/alkalinity cross-checks, not raw sample-level distribution reconstruction.
- The evidence population mixes rivers, lakes/reservoirs and wetlands. A lake-like reference analysis must identify and retain waterbody class before use; the paper's basin-level map is not a lake-only sample distribution.
- PHALK performs source deduplication and an alkalinity ionic-balance quality process. For observations with incomplete quality metadata, the authors use a Gaussian Naive Bayes classifier; reported test accuracy is 78%. Treat its quality labels as a harmonized research product, not ground truth or an EvoSim threshold.
- PHALK reuses source archives already in our evidence graph (including GLORICH, GEMStat, Waterbase and WQP). It is a lineage-linked synthesis, not an independent pool of additional observations.
- The article and Zenodo record metadata state CC BY 4.0, but the bundled Zenodo README states CC BY-NC-SA 4.0. **Dataset-file reuse terms are unresolved.** Do not redistribute or assume unrestricted reuse until the authors/data repository clarify which license governs the data files.

The Zenodo record identifies measured-site files of 15.2 MB (pH) and 8.1 MB (alkalinity), a source-reference crosswalk, and a 160.1 MB modeled basin file. The CSV files have not yet been downloaded or parsed in this pass; class counts and source-reference lineage therefore remain to be extracted.

Sources:
- [Published PHALK article](https://doi.org/10.1038/s41597-026-07028-2)
- [PHALK Zenodo record and file inventory](https://zenodo.org/records/15591825)
- [PHALK bundled README / data description](https://zenodo.org/records/15591825/preview/readme.txt)

### 2. SWatCh v2 — published sample-level coverage and extraction constraints

The published SWatCh paper and current Zenodo v2 record confirm 5,062,980 samples from 33,722 sites across 24 variables and four fractions, collected 1960–2022. It includes untreated streams, rivers, canals, ponds, lakes and reservoirs. Variables include Ca, Mg, K, Na; alkalinity, ANC, carbonate and bicarbonate; sulfate, nitrate, nitrite, chloride and fluoride; P, phosphate and ammonium; pH and temperature; CO2, TIC, DIC, TOC and DOC; and Al and Fe. Fractions include filtered, unfiltered and extracted, with unspecified fraction retained where source metadata do not define it.

Important quality/coverage details:
- The paper reports 79,910 suspect/rejected records (1.48%) and flags 13,309 potential outliers (0.27%) using a 4× median-absolute-deviation screen. The latter are potential outlier flags, not a license to discard natural extremes automatically; neither this screen nor its thresholds are adopted as EvoSim rules.
- Duplicate samples were identified using site ID, date, variable, fraction, speciation and value. This is useful lineage practice, but upstream sources and independent archives still need crosswalks.
- Coverage is concentrated in North America, South America and Europe, with substantial gaps in Africa and Asia. Reservoir sites are concentrated in equatorial and arid regions in this release.
- The published lake/pond and reservoir site counts decline sharply as more parameter groups and longer time series are required. For at least one year, the paper reports 6,490 lake/pond sites with pH and 2,474 with the “basicity” group, compared with 210 reservoir pH sites and 33 reservoir basicity sites. For at least five years, these counts fall to 1,635 and 408 lake/pond sites, and 137 and 27 reservoir sites, respectively. These are site counts and cumulative parameter-group requirements, not sample counts or proof that every parameter was measured on the same sample.
- “Basicity” combines alkalinity, hardness, ANC, carbonate, bicarbonate, Ca and Mg; it must not be mistaken for one analyte or a fully co-measured set at every site.
- The CSV is approximately 1.5 GB. The dataset license is CC BY-NC-SA 4.0; the article's separate publication license must not be confused with the dataset license.

**EvoSim interpretation:** SWatCh remains the strongest broad standardized chemistry backbone for lake/reservoir comparison, but its lake-only joint coverage is much smaller than the headline global totals. Its variable/fraction/method/lineage fields must be retained. Raw v2 CSV extraction and lake/reservoir-specific co-measured coverage analysis remain outstanding.

Sources:
- [SWatCh published paper](https://doi.org/10.5194/essd-14-4667-2022)
- [SWatCh v2 Zenodo record](https://zenodo.org/records/6484939)

### 3. EPA National Lakes Assessment 2022 — highest-priority coherent US lake/reservoir sample source

EPA's NLA 2022 is a probabilistic national survey of lakes, ponds and reservoirs in the conterminous United States. It selected 904 unique lakes across nine aggregated ecoregions and targeted 1,000 visits: 96 sites were revisited within 2022 for QA (808 single visits plus 96 double visits). Of the 904 unique sites, 451 were previously sampled in NLA 2017 and 453 were new to the 2022 survey. The index period ran June through September 2022. The survey uses a probability-based GRTS design and its national estimates describe the target population, not the condition of any one individual lake. The sample frame covers freshwater waters larger than 1 ha, at least 1 m deep, and with at least 0.1 ha open water; Great Lakes, mine ponds, retention basins, cooling ponds and tidally influenced lakes are excluded. EPA publishes a dedicated water-chemistry CSV and metadata file, plus separate site-information, sample-grid and hydrographic-profile files. These are linkable through UID/Unique ID, site and visit fields.

The NLA 2022 laboratory manual states that 20 water-chemistry parameters are determined from each bulk chemistry sample. The set includes conductivity, pH, turbidity, ANC, DOC, ammonia-N, nitrate-nitrite, TN, TP, supplemental TDN and TDP, sulfate, chloride, nitrate, Ca, Mg, Na, K, silica and true color. Dissolved oxygen and temperature are supplied through the separate hydrographic-profile data, not the 20-analyte bulk-chemistry panel. The manual documents separate filtered and unfiltered aliquots; major cations are filtered through 0.4 μm filters, while TN/TP are unfiltered and dissolved nutrient measures are filtered. The survey's QA includes sample-condition checks, laboratory performance objectives, ion-balance checks and conductivity checks. The water-chemistry metadata dictionary additionally records MDL/RL, NARS and laboratory QA flags, holding times, analysis dates, laboratory sample IDs, and regular/duplicate/split sample codes.

**EvoSim interpretation:**
- This is a strong first sample-level source for internally coherent lake/reservoir chemistry and a well-defined June–September surface-water snapshot. Its probability design supports population coverage estimates, but the survey is not intended to describe any individual lake. Use its survey weights for national population inference and keep site-level sample distributions distinct when selecting a plausible simulated profile.
- The NLA Technical Support Document provides a derived LAKE_ORIGIN field (NATURAL or MAN-MADE); field metadata also record hydrologic type (seepage, drainage or reservoir). The origin classification is a weight-of-evidence assignment using field observations, maps, imagery and waterbody history, not perfect ground truth. Preserve the source class and classification uncertainty. Ponds should remain separately identified rather than automatically folded into the lake-like profile.
- NLA 2012 and 2017 chemistry/site files are useful temporal and subtype comparisons. The 451 sites shared with NLA 2017 are repeated waterbodies, not independent confirmation; the 96 within-2022 QA revisits are also repeated observations. Matched sites must be analyzed longitudinally or as repeated measures, not counted as independent lakes. Keep survey wave, season, method, fraction and reporting limits explicit.
- It is US-only and one-season, so it cannot alone establish a global or year-round lake profile. Retain regional and seasonal scope.
- NLA reports ANC, not a generic interchangeable “alkalinity” field. Preserve the measured quantity and basis; do not silently equate ANC with total alkalinity.
- TN/TP and dissolved totals remain aggregates, not direct allocations to nitrate, ammonium or phosphate species. The ammonia-N method measures ammonia/ammonium together; their relative proportions depend on pH. Nitrate-nitrite may require method-aware separation.
- Its QA rules (including ion-balance acceptance ranges) are survey-specific quality controls, not universal EvoSim data-admissibility thresholds.
- NLA's co-measured sample structure is particularly valuable for checking chemical coherence without synthesizing a profile from unrelated marginal distributions.

The public EPA data catalogue was verified and the exact NLA 2022 water-chemistry CSV and metadata links were identified. EPA states that its data are public domain unless otherwise specified; the companion metadata still needs review for dataset-specific limitations. The water-chemistry metadata dictionary was reviewed, but the CSV bytes have not yet been retrieved or parsed in this pass.

Sources:
- [NLA 2022 Technical Support Document](https://nepis.epa.gov/Exe/ZyPURL.cgi?Dockey=P101BEJB.txt)
- [NLA 2022 Quality Assurance Project Plan](https://nepis.epa.gov/Exe/ZyPURL.cgi?Dockey=P1015CPN.txt)
- [NLA 2022 Field Operations Manual](https://nepis.epa.gov/Exe/ZyPURL.cgi?Dockey=P1015CVC.TXT)
- [NLA 2022 Water Chemistry metadata dictionary](https://www.epa.gov/system/files/other-files/2024-08/nla22_waterchem_wide.txt)
- [EPA NLA 2022 reports and data](https://www.epa.gov/national-aquatic-resource-surveys/reports-and-data-national-lakes-assessment-2022)
- [EPA NARS downloadable data catalogue](https://www.epa.gov/national-aquatic-resource-surveys/data-national-aquatic-resource-surveys)
- [NLA 2022 Laboratory Operations Manual](https://www.epa.gov/system/files/documents/2022-07/LOM%20NLA%202022%20Version1.1_220519_0.pdf)
- [NLA 2022 dataset catalogue record](https://catalog.data.gov/dataset/national-lakes-assessment-2022-datafiles-for-report-national-lakes-assessment-the-fourth-c)

### 4. Current cross-source comparison

| Evidence source | Unit represented | Waterbody scope | Strongest contribution | Main limitation for the lake-like reference |
|---|---|---|---|---|
| AWQDFGL pH extraction | Individual observations, plus derived lake summaries | Global lakes | Broad lake-only pH observations; physical/ecological context | pH sparse relative to all rows; date/depth/method incomplete; source lineage/licence unresolved |
| PHALK | Median per site | Rivers, lakes/reservoirs, wetlands | Broad pH and alkalinity site-summary cross-check | Mixed classes; not raw repeats; source overlap; dataset license conflict |
| SWatCh v2 | Individual sample records | Rivers, lakes/ponds, reservoirs | Broad multi-constituent chemistry with fractions/speciation and source metadata | 1.5 GB; class-specific joint coverage small; geographic and method gaps; NC-SA license |
| NLA 2022 | Survey sample / site | US lakes, ponds, reservoirs | Co-measured sample chemistry, probabilistic survey, documented methods and QA | US-only, summer 2022 snapshot; some species represented only as aggregates |
| GEMStat v3 | Monitoring measurements | Mixed freshwater; station type required | Large primary monitoring archive and 2025 submissions | 201.3 MB; open subset only; lake coverage must be queried; overlaps derivatives |
| LAGOS-US LIMNO | Harmonized lake sample records | US lakes, epilimnetic/surface | Detailed lake-specific chemistry and context | Access to LIMNO raw module still unresolved; overlaps NLA/WQP/NEON |

The next quantitative gate is to obtain and parse the NLA 2022 water-chemistry CSV first, then compare its co-measured lake/reservoir observations with SWatCh and AWQDFGL while preserving source lineage. PHALK should enter as a site-summary cross-check after its class and license issues are resolved. No numeric reference profile is selected here.


### 5. NLA 2022 metadata schema review — additional extraction value

The companion NLA 2022 water-chemistry metadata file was opened and its field dictionary reviewed. It documents, by analyte, result, units, method detection limit (MDL), reporting limit (RL), NARS flag, laboratory QA flag, holding time, analysis date and laboratory sample ID. The NARS flags distinguish non-detects, estimated values, quality issues, shipping/holding-time exceedances and no laboratory result. This is a strong basis for censoring- and quality-aware extraction rather than treating all blank or flagged values as zero.

The metadata also identifies sample codes for regular samples, laboratory duplicates and laboratory splits, plus SITE_ID, VISIT_NO, UID (site/visit identifier) and UNIQUE_ID (location-based site identifier). These distinctions must be retained: duplicate/split samples are QA evidence and must not automatically count as independent lake observations. UID/UNIQUE_ID support linking chemistry to site and survey-context tables.

The schema exposes separate result fields for nitrate-N, nitrite-N and nitrate-nitrite-N, as well as ammonia-N. The laboratory manual's method notes still apply: the form of the result and its analytical derivation must be checked before treating the fields as independently measured species. The metadata is a field dictionary, not a substitute for inspecting the raw CSV values and method-specific result flags.

Source: [NLA 2022 Water Chemistry metadata file](https://www.epa.gov/system/files/other-files/2024-08/nla22_waterchem_wide.txt).
