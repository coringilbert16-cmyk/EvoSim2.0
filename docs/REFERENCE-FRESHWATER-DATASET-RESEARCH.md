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
- **Scale and time:** as of January 2026, more than 61 million entries, over 31,000 stations (source page's reported figure), and more than 90 participating countries. The documented temporal span is 1906–2023; recent 2024–2025 sampling is available for a named subset of countries.
- **Parameter coverage:** more than 600 parameters, classified using the CUAHSI Hydrosphere Ontology; chemical parameters dominate, with inorganics and nutrients among the major groups.
- **Context/quality features:** data are supplied by national hydrological services and other providers; the archive provides station, parameter and analytical-method metadata. Open data are available through the GEMStat Zenodo archive; provider data policies and attribution requirements apply.
- **Assessment:** high-priority global monitoring source and likely useful for both waterbody classes, but parameter-level and station-level coverage must be measured before inclusion. Strong regional imbalance and source/provider heterogeneity require explicit treatment.
- **Sources:** [GEMStat data availability and coverage](https://gemstat.org/about/data-availability/); [GEMStat data policy and access](https://gemstat.org/data-gemstat/); [GEMStat v3 open archive, DOI 10.5281/zenodo.14230628](https://doi.org/10.5281/zenodo.14230628).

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
