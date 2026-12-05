# BCC43 — T0 founder material provenance manifest

**Date:** 2026-12-04  
**Status:** Coarse origin classification and ownership coverage implemented; exact source identity/catalog compatibility remains unresolved.  
**Branch:** `implementation/step-0-foundation`  
**Authority:** EVO-MAT-002, AUD-105, BCC32, BCC34, BCC38–BCC42 and the approved T0 composite-stock decision.

## 1. Purpose

Close the minimum provenance distinction required by the founder manifest without inventing exact abiotic sources, material recipes or modeled prehistory. The preassembled biological founder state must remain distinct from the separately owned abiotic composite stock.

## 2. Source additions

Added to `founder.rs`:

- `FounderMaterialOrigin`: `BiologicalFounderSeed` or `AbioticCompositeStock`.
- `FounderMaterialProvenance`: exact material ID/version reference plus origin class.
- `FounderSeedProvenanceContents`: Present records or Unresolved.
- `FounderSeedProvenance`: validates record uniqueness and complete owner coverage.
- `FounderProvenanceError`: explicit empty, duplicate, missing, extra, unresolved-owner and origin-mismatch failures.

## 3. Ownership-to-origin rules

The manifest must cover every material ID/version owned by the T0 organism:

| Authoritative owner | Required T0 origin class |
|---|---|
| R1–R10 resource pools | BiologicalFounderSeed |
| Structure-owned composition | BiologicalFounderSeed |
| PG carrier pool | BiologicalFounderSeed |
| Acquired-material inventory | AbioticCompositeStock |

The manifest must contain each material ID/version exactly once, with no missing or extra records. A Present provenance manifest is accepted only when all relevant material owners and compositions are resolved sufficiently to prove full coverage. Otherwise provenance remains Unresolved.

The R10 information record is a reference to the R10-owned carrier; it does not create a second provenance or quantity owner. The PG carrier is a separate biological founder-state material owner, not R10.

## 4. Founder integration

`FounderSeedEnvelope` now requires a `FounderSeedProvenance` object and validates it against the same `OrganismStateAggregate` before accepting the candidate. An Unresolved manifest remains representable and is reported as an unresolved founder domain. The assessment still does not publish the founder.

## 5. Deliberate limits

This closes only the coarse origin class and ownership coverage. It does not establish:
- Exact material catalog definitions or constituent composition.
- Exact abiotic source identities or source references.
- Processable/non-usable fractions of the composite stock.
- D4/D5/D6/D7 compatibility or product mapping.
- Material quantities or source sufficiency.
- An initialization event/transaction ID or history record.

The profile's RunId/ProfileId/OrganismId pins identify the seed candidate; initialization event linkage remains open until an actual initializer/history contract exists. No environmental biomass, detritus or biological waste is reclassified as a T0 source.

## 6. Focused tests authored

1. Correctly classify acquired composite stock as AbioticCompositeStock and structure composition as BiologicalFounderSeed.
2. Reject acquired composite stock mislabeled as BiologicalFounderSeed.

Tests are authored only and have not been executed successfully.

## 7. Verification

CI run [#47470624606](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47470624606) reports both Rust and GUI jobs failed. Both job-step lists are null, both job log URLs are null, direct log retrieval is unavailable, and no diagnostic artifacts exist despite the workflow capture steps. This indicates failure before actionable step evidence is exposed; the cause is unknown. No source defect or successful test run is claimed.

## 8. Non-claims

No exact source identity, source chemistry, constituent vector, recipe, quantity, ATP reserve, energy cost, transaction history, M1 viability or checklist completion is claimed.
