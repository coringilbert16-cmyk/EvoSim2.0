# Reference Freshwater Chemistry — Dataset Research Register

**Research status:** candidate-source reconnaissance; not an approved source selection or concentration dataset  
**Research date:** 2026-12-02  
**Governing decisions:** reference chemistry constituent scope and reference-data admissibility decisions recorded in `docs/DECISION-STATUS-REGISTER.md`.

## Purpose and scope

Identify documented evidence sources that may support a static representative inland-surface-water reference profile. The approved target population is lakes and rivers. Preserve waterbody class, geographic/climate context, sampling date/season, measurement-versus-derivation status, method, inputs, uncertainty, source type, and reasons for pooling or exclusion.

This register records dataset-level metadata and observed parameter coverage stated by source documentation. It does **not** record or endorse any sample concentration, species list, nominal value, estimator, season window, comparability threshold, or exclusion threshold. No raw sample rows have yet been extracted or statistically analysed.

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

1. Use GLORICH as the first river-chemistry candidate and LAGOS-US LIMNO as the first lake-chemistry candidate.
2. Inspect GEMStat's station, parameter and analytical-method metadata to identify suitable lake and river records from multiple regions and determine whether it adds coverage not already represented.
3. Use WQP for targeted US sample-level retrievals and method/detection-limit review; explicitly select the correct WQX/NWIS profile version.
4. Use GRQA v1.4 as a derived river-data cross-check, while tracing its source lineage to avoid treating reused records as independent observations.
5. Use EEA Waterbase and LAGOS-NE as regional and historical corroboration where their parameter coverage is suitable.
6. Build a constituent-by-source inventory before selecting any values. For each candidate observation preserve source identifier, station, waterbody class, location/region, date/season, sample depth or layer, parameter name and fraction, value, unit, analytical method, direct/derived status, derivation inputs, detection/quantitation limits, qualifier/censor flag, uncertainty if reported, and source lineage.
7. Resolve duplicate records and incompatible units/fractions/methods before statistical summaries. Keep lake and river summaries distinct unless constituent-specific evidence justifies pooling. Preserve conflicting observations and unusual natural values; do not silently remove them.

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
