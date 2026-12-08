# BCC136 — D5 RacD aspartate racemization vertical slice

**Date:** 2026-12-07  
**Status:** Public runtime vertical-slice regression implemented and CI verified; source/profile integration remains open.  
**Authority:** BCC25 approved PG bridge demand; BCC130 demand-derived source policy; biochemical evidence for RacD and AslA.

## Route represented

The selected PG bridge requires D-aspartate. Bacterial RacD catalyzes reversible L-aspartate ⇌ D-aspartate racemization without PLP. A recent review reports this route across lactic-acid bacteria including *Lactococcus lactis* and *Enterococcus faecium* (PMCID PMC13631041). The next operation is distinct: AslA is an ATP-dependent D-aspartate ligase that attaches D-Asp to the epsilon-amino group of L-Lys in the UDP-MurNAc pentapeptide precursor (PMID 16510449; PMID 17083466). That ligation is D6 precursor synthesis, not D5 racemization.

## Implemented vertical slice

Added a profile-scoped Fm06 RacD-like capability and D5 transformation consuming acquired L-aspartate and crediting D-aspartate to the organism product inventory. The public SimulationState regression verifies exact material ownership transfer, C/H/N/O constituent balance, preserved remaining L-glutamate stock, request history and one atomic state revision. The same synthetic founder fixture also carries the separate MurI route.

CI #47951985054 passed formatting, Clippy, all 352 workspace tests and GUI typecheck/build.

## Explicit boundaries

Test material formulas/quantities, capability expression, host-structure mass and response-law identity are synthetic profile fixtures. Actual M1 L-aspartate source membership/availability, exact aqueous protonation form, RacD expression/capacity/renewal, and ATP/ADP/phosphate accounting for AslA remain open. No D-Asp bridge incorporation is claimed complete until the D6 AslA precursor-ligation transaction is implemented and tested.
