# BCC207 — E. coli K-12 MreB filament organization and metric-geometry evidence

**Date:** 2026-12-11  
**Status:** Evidence reviewed; no numeric founder filament geometry selected.  
**Depends on:** BCC206 slow-growth total-pool reference and unresolved scaffold-incorporated fraction.

## Decision boundary

The approved coarse architecture remains a **discontinuous, membrane-proximal cortical filament/patch network**. The evidence does not justify a fixed filament count, universal length, pitch, spacing, cross-section, coverage fraction or mechanical continuity for the slow-growth founder. Keep metric organization unresolved and block derived scaffold resistance until the required inputs are evidenced.

The network must not be rendered as a continuous ring, a single long helix, or a cell-length-spanning uniform lattice. A coarse renderer may depict discontinuous membrane-proximal segments only when the authoritative profile provides an explicit organization state; it must not invent segment locations or dimensions.

## Relevant E. coli observations

### Wild-type filament length and mutation dependence

A 2020 study used super-resolution structured illumination microscopy and a sandwich fluorescent fusion as the sole MreB copy. It reports wild-type E. coli MreB structures around **200–300 nm** in length. Several interface mutants produced much longer or shorter structures. The result supports short filaments as a useful wild-type comparator, but it is not a slow-growth K-12 measurement and should not be copied as an exact founder length.

Source: [Chiral twisting in a bacterial cytoskeletal polymer affects filament size and orientation](https://pmc.ncbi.nlm.nih.gov/articles/PMC7075873/).

### Polymer number and length distribution

An E. coli MreB-msfGFP study reports an average of **7.3 detected polymers per cell** across 459 cells, with a mean measured polymer length of **500 ± 10 nm** and a mean polymer orientation of **91 ± 1°** relative to the cell long axis (approximately circumferential). The reported confidence interval is 80%, and the strain's average cell diameter was 934 ± 6 nm. These data are fusion- and strain-specific; they do not establish the number or geometry in the approved 0.8 µm diameter slow-growth founder.

Source: [MreB Orientation Correlates with Cell Diameter in Escherichia coli](https://pmc.ncbi.nlm.nih.gov/articles/PMC5018124/).

### Long-filament observations and condition dependence

A 2013 super-resolution study reports E. coli MreB filaments at least 1.4 µm long in growing cells, using a functional sandwich fluorescent fusion. Its imaging also found many diffraction-limited filaments below 125 nm, and between one and five filaments at least 1.5 µm long in the observed cells. The authors note the limitations of 2D imaging and potential masking by membrane proteins.

Source: [Motion of variable-length MreB filaments at the bacterial cell membrane influences cell morphology](https://pmc.ncbi.nlm.nih.gov/articles/PMC3727927/).

An earlier study inferred helical structures and estimated a pitch of 0.46 ± 0.08 µm from 95 structures. It also reports the slow-growth total pool (~17,000 molecules/cell), but its long helical interpretation predates later super-resolution work and must not be taken as proof of a continuous load-bearing helix.

Source: [Dysfunctional MreB inhibits chromosome segregation in Escherichia coli](https://pmc.ncbi.nlm.nih.gov/articles/PMC204487/).

### Interpretation

These studies are not directly interchangeable. They differ in fluorescent fusion design, strain, growth condition, imaging method, resolution and operational definition of a filament/patch. They show that MreB organization is condition- and construct-sensitive, not that the founder should combine the minimum and maximum observations into one synthetic distribution.

For the selected slow-growth founder, the evidence supports only:
- membrane-proximal placement on the inner side of the cytoplasmic membrane;
- a discontinuous filament/patch network;
- predominantly circumferential or oblique local orientations rather than a single continuous cell-length helix;
- organization that can change with growth and physiological conditions.

It does not support:
- an exact filament count;
- a selected mean or maximum filament length;
- a filament diameter or cross-section;
- a uniform spacing, pitch, coverage or areal density;
- a polymerized/scaffold-incorporated fraction;
- a direct conversion from MreB molecule count to filament geometry or mechanical strength.

## Mechanical-model implications

1. Total cellular MreB (~17,000 molecules/cell) remains distinct from scaffold-incorporated MreB. The latter remains unresolved under BCC206.
2. Scaffold-incorporated amount and filament organization are independent inputs. A count of molecules does not determine filament number, length or spatial arrangement without an assembly model and condition-matched evidence.
3. Membrane association is not itself proof of polymerization or mechanical load-bearing.
4. No scaffold section modulus, cross-sectional area, load share, tensile/bending resistance or failure strength can be derived from these data alone.
5. The scaffold must remain mechanically unresolved until both its load-bearing material amount and its metric organization/geometry are available with provenance and uncertainty.
6. The PG sacculus remains a separate load-bearing system with its own geometry, composition and resistance. Do not use MreB evidence as a proxy for PG strength.

## Implementation disposition

Keep the profile-level state explicit:
- coarse architecture: approved discontinuous membrane-proximal cortical filament network;
- total MreB reference: slow-growth ~17,000 molecules/cell, ~1.04 fg total protein;
- scaffold-incorporated fraction: unresolved;
- metric filament organization: unresolved;
- derived scaffold mechanical resistance: unavailable / fail closed.

A future evidence-backed profile may populate filament geometry with a sourced estimate, bounds, physical context, measurement method and assumptions. The renderer must consume that profile/engine-owned organization state; it must not synthesize missing filament geometry.

**M1 remains NOT DEMONSTRATED.**
