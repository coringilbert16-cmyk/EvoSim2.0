# Balanced Closure Cycle 12 — Environmental Source Provisioning Principle

**Date:** 2026-12-04  
**Status:** User-approved configuration principle recorded. No new chemical species, source route, quantity, concentration, or coefficient is approved by this pass.

## Governing decision

If the configured environment does not contain the finite, accessible materials required to sustain the active M1 organism, correct the environmental inventory by introducing the required materials in scientifically and functionally appropriate environmental forms and locations.

Do not treat the current provisional environmental recipe as an immutable constraint that forces unnecessary organism-side pathway complexity. The environment is a configurable part of the simulation. Its source inventory should be made sufficient for the selected M1 capability profile while preserving finite availability, local accessibility, physical plausibility, and complete accounting.

This follows the existing Step 7.11B.3I requirement that the environment provide finite, accessible sources for every constituent required by active initial capabilities, and Step 7.11B.3H's configurable local inventory and accessibility contract.

## Source placement is not limited to dissolved material

A required source may be represented in whichever supported environmental phase/form is appropriate to its chemistry and intended acquisition interface. Depending on the selected source and existing environment representation, this may include:
- dissolved material in the aqueous inventory;
- suspended or freely dispersed material in local patches;
- particulate or composite material with explicit represented composition;
- an existing aggregate mineral/solid inventory where scientifically appropriate;
- another explicitly supported local environmental pool.

These are permitted placement classes, not a mandate to instantiate every class. Do not force a poorly soluble or particulate source into the dissolved recipe merely for convenience. Equally, do not use a particle or composite as a shortcut around acquisition, processing, or constituent accounting.

## Selection rule

For each already-approved required source, choose the simplest valid environmental representation by checking:

1. **Chemical plausibility:** the selected form is stable/credible under the configured environment and has a defensible composition summary.
2. **Existing world support:** the environment already represents the relevant phase/pool and its volume, mass, spatial distribution, and local availability. Extend the environment representation only if the required form cannot be represented otherwise.
3. **Acquisition compatibility:** the active organism's existing D1/D4 capability can access the selected source form. Environmental placement alone does not create a transporter, uptake route, or capability.
4. **Processing compatibility:** if the acquired form is not directly accepted by an existing consumer, a valid D5 route must process it. D5 is conditional, not universal.
5. **Locality and finite supply:** the source is placed in accessible local patches in a finite amount. Do not assume global access, infinite reservoirs, hidden replenishment, or guaranteed uptake.
6. **Conservation and provenance:** represent the complete source and all co-constituents once. Preserve source provenance, material ownership, usable/non-usable fractions and residuals. No environmental-to-R-pool or environmental-to-structure shortcut.
7. **Cross-system sufficiency:** the selected inventory must be assessed against the combined M1 demands of energy metabolism, R2/R3 machinery, membrane R4/R5, PG/support R8, information R9/R10, repair and turnover. Growth and reproduction remain separate conditional workloads; reproduction remains M2 for acceptance.

## Apply only approved source directions

This principle does not itself add or chemically specify sources. Existing directions remain:
- finite glucose-based fermentable substrate for the initial D1/D2 route and a separately balanced share of carbon for biosynthesis;
- a finite abiotic amino-acid source set for R2;
- glutamine/glutamate as the approved candidate nitrogen source direction, with ammonium uptake/GS-GOGAT retained as an evolvable alternative rather than silently assumed;
- inorganic orthophosphate as the primary phosphorus source direction;
- cysteine as the primary reduced-sulfur source direction;
- water and other constituents required by the selected aggregate material compositions.

The amino-acid set, exact source forms, compositions, quantities, concentrations, patch placement, and route mappings remain to be established. No new source species are selected in this pass.

## T0 composite distinction

The T0 composite remains a separate founder-initialization stock with abiotic provenance, finite composition and processable/non-usable fractions. It is initialized directly into the founder's authoritative acquired-material inventory; it is not an environmental pool and does not undergo D4. Environmental source additions are separate finite world inventories acquired post-T0 through ordinary compatible acquisition operations.

## Consequences for D4–D7

- **D4:** source form and local accessibility must match an existing expressed acquisition/transport capability. D4 transfers the whole source and all represented co-constituents into the single acquired-material inventory.
- **D5:** process only when required by source/consumer compatibility. It must produce declared compatible intermediates and account for every constituent, coproduct and residual.
- **D6:** synthesize target functional materials only from declared compatible precursors and co-inputs, with complete material and ATP/redox effects.
- **D7:** incorporate free materials into owned structures through the existing assembly contract. No double counting with free pools.

Environmental provisioning cannot substitute for missing organism machinery, a missing transformation, an incompatible membrane, or a missing energy route. Conversely, do not invent such organism complexity when the only deficiency is that the environment has not been provisioned with a suitable source.

## Next balanced closure work

For each approved source direction, make a compact source-placement record: selected supported environmental form; composition/constituent summary; local patch pool; finite quantity basis (left open until evidence/calibration); compatible existing D4 route or explicit gap; D5 required/not required and its existing route or gap; receiving D6 target(s); coproduct/residual disposition; shared material/ATP competition; and validation requirement.

Advance all nine checklist workstreams together. First use existing environment phase support and transaction contracts. Add environmental schema only where a required source form cannot otherwise be represented. Do not introduce quantities, new chemistry, new transport capabilities, or new pathways by assumption.

## Evidence status

| Item | Status |
|---|---|
| Environmental sufficiency as a requirement | Already specified in Step 7.11B.3I |
| Environmental phase flexibility | Clarified and approved by this pass |
| Existing source directions | Retained; no additions |
| Per-source phase/form and placement | Open |
| D4 compatibility and D5 route mappings | Open |
| D6/D7 balances and energy effects | Open |
| Quantitative sufficiency / shared ledger | Open |
| Implementation, tests, M1 viability | Not established |

**Non-claim:** This decision does not establish that the current environment is sufficient, that any new source has been instantiated, that source routes work, or that M1 viability has been demonstrated.
