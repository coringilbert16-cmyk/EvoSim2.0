# M1 membrane and peptidoglycan material-budget evidence audit

**Date:** 2026-12-11  
**Profile geometry:** exact M1 capsule, 2.0 µm total length × 0.8 µm diameter  
**Status:** quantitative candidate estimates established; production T0 quantities remain unapproved.

## 1. Geometry-derived starting point

The existing `OrganismBodyGeometry` computes analytic capsule surface area. For the approved M1 dimensions:

- external surface area: approximately **5.02655 µm²** (`5.02655 × 10^6 nm²`);
- capsule volume: approximately **0.871268 µm³**.

These are derived directly from the profile geometry. They do not establish membrane lipid composition, membrane protein coverage, wall thickness, or material mass.

## 2. Cytoplasmic membrane

### Evidence

- E. coli inner membrane phospholipids are principally phosphatidylethanolamine (PE), phosphatidylglycerol (PG) and cardiolipin (CL). Reported composition varies with strain, growth phase and conditions. The reviewed literature places PE broadly around 60–80 mol%, PG around 15–30 mol%, with CL and minor lipids making up the remainder. See:
  - https://pmc.ncbi.nlm.nih.gov/articles/PMC3037664/
  - https://journals.asm.org/doi/10.1128/ecosalplus.3.6.4
  - https://pmc.ncbi.nlm.nih.gov/articles/PMC12100707/
- A phospholipid headgroup footprint around 0.5 nm² is used in a quantitative E. coli cell-size/lipid-metabolism model; estimates across phospholipid systems commonly span approximately 0.5–0.7 nm². See:
  - https://pmc.ncbi.nlm.nih.gov/articles/PMC7072380/
  - https://myweb.ecu.edu/liy/Hompage/Press%20reports/2009_ac_Chen.pdf
- One E. coli phospholipid mixture estimate uses PE/PG/CL = 71.39:23.36:5.25 mol% and average molecular mass 766.39 Da. This is a reference mixture, not a condition-matched M1 measurement. See:
  - https://pmc.ncbi.nlm.nih.gov/articles/PMC4008799/

### Geometry-scaled estimate

For a single cytoplasmic-membrane bilayer, both leaflets must cover the cell surface. Using the external surface area above and an approximate molecular footprint interval of 0.5–0.7 nm²:

`N_lipid ≈ 2 × surface_area / area_per_lipid`

- candidate interval: approximately **14.4–20.1 million lipid molecules**;
- midpoint using 0.6 nm²: approximately **16.8 million molecules**;
- using 766.39 Da as a provisional average mass gives approximately **18.3–25.6 fg** of phospholipid (midpoint approximately 21.4 fg).

These are geometry-scaled estimates, not an approved T0 allocation. The literature footprint and average mass are not measured for the exact M1 20 °C, pH 7.2 founder condition. Membrane proteins, transporters, associated lipoproteins and non-phospholipid components are not included in this estimate.

### What can be concluded

The code can derive a plausible first-order lipid molecule count from the already-approved surface geometry, with explicit uncertainty. It cannot yet materialize that estimate as three exact material inventories because the current M1 catalog does not define the required PE, PG and CL species and their acyl-chain identities. The membrane structure currently uses a generic fixture identity; that is not a chemically resolved production composition.

**Recommendation:** add versioned chemical identities for the chosen membrane lipid species to the existing material catalog, then represent a profile-owned bounded composition using the existing material/composition machinery. Do not create a separate membrane inventory. Retain the total lipid count as an estimated interval until the profile's 20 °C composition and area-per-lipid assumptions are explicitly selected.

## 3. Peptidoglycan sacculus

### Evidence

Wientjes, Woldringh & Nanninga (1991) measured approximately **3.5 × 10⁶ DAP molecules per E. coli sacculus** using two independent methods. Combined with electron-microscopic surface measurements, they reported approximately **2.5 nm² per disaccharide unit**, consistent with a basically monolayered sacculus.

Source: https://pmc.ncbi.nlm.nih.gov/articles/PMC212537/  
DOI: https://doi.org/10.1128/jb.173.23.7684-7691.1991

### Geometry-scaled estimate

Applying the reported areal density to the M1 geometry:

`N_repeat ≈ 5.02655 × 10^6 nm² / 2.5 nm² ≈ 2.01 × 10^6 disaccharide units`

This corresponds to approximately **2.01 million DAP-bearing stem units**, or **3.34 × 10⁻¹⁸ mol** of repeat units, under the simplifying one-DAP-per-repeat interpretation.

This scaling is a candidate estimate. The source's measured cells and growth context are not identical to the selected M1 founder. The result does not establish the complete muropeptide distribution, glycan chain lengths, cross-link fraction, stem-peptide composition, hydrated thickness, or mass per sacculus.

### What can be concluded

The study gives a useful areal-density anchor for a first-order PG amount, much stronger than inventing an arbitrary mass. It does not justify assigning a single total PG mass or mechanical strength. The existing regional accounting can partition one parent PG inventory across profile-defined surface regions, but its own contract correctly refuses to infer thickness, density or geometry from regional material allocations.

**Recommendation:** use the areal-density-scaled repeat count as a provenance-bearing candidate range in the M1 profile evidence. Resolve the exact DAP-containing muropeptide/chemotype and cross-link assumptions before converting to mass or deriving wall thickness and resistance. Then partition the finite parent PG amount across the existing surface regions. Keep all region sums equal to the parent inventory.

## 4. Renderer implications

The renderer can already draw the exact capsule outline and can map the existing normalized surface regions onto it. It must not display an arbitrary wall thickness as if measured. Until a selected wall thickness is established, show the PG as a labelled structural layer with an explicit “thickness unresolved” state. When a thickness estimate is approved, derive its visible band from the same profile parameter used by mechanical section geometry.

Membrane and PG quantities should appear in the inspector with:
- value or interval and units;
- status (approved, estimated, derived, unresolved);
- evidence/provenance reference;
- exact profile/catalog versions;
- material owner and current amount;
- the transaction IDs that change the amount.

## 5. Decisions intentionally not made by this audit

- No final membrane lipid ratios for M1 at 20 °C.
- No exact PE/PG/CL acyl-chain species.
- No final membrane mass or protein fraction.
- No PG thickness, cross-link percentage, full muropeptide distribution or total sacculus mass.
- No production mechanical strength or failure resistance.
- No conversion of these candidate estimates into production T0 inventory before the profile manifest is explicitly approved.

The evidence now supports bounded candidate inputs. It does not support pretending the remaining uncertainties are resolved.
