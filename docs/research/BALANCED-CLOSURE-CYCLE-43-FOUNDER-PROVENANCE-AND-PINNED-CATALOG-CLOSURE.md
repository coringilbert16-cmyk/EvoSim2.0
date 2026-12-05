# BCC43 — Founder provenance and pinned-catalog closure

**Date:** 2026-12-05  
**Status:** Ownership/origin manifest and exact catalog-reference validation implemented; scientific source provenance, profile compatibility and quantitative bootstrap feasibility remain open; tests unverified.  
**Branch:** `implementation/step-0-foundation`  
**Authority:** BCC32–BCC42; AUD-089, AUD-112, AUD-117–121, AUD-129, AUD-131; approved M1 baseline and T0 composite-stock boundary.

## 1. Purpose

Continue founder closure without inventing material identities, source recipes, quantities, or compatibility rules. Make the already-declared T0 owner/origin manifest referentially safe against the exact immutable material catalog selected by the run.

## 2. What is now implemented

### 2.1 T0 material ownership and origin manifest

`FounderSeedProvenance` classifies every founder-owned material reference as one of:
- `BiologicalFounderSeed`: part of the preassembled organism at T0.
- `AbioticCompositeStock`: part of the separately owned abiotic composite stock initialized at T0.

The manifest is checked against the organism's authoritative owners:
- All ten R1–R10 resource pools.
- The acquired-material inventory.
- Material entries owned by represented structures.
- The peptidoglycan carrier's available/engaged/recovery-recycling quantity state.

It rejects duplicate material references, missing manifest records, unknown extra records, origin/owner mismatches, and unresolved owner state. It does not duplicate or move material quantities.

### 2.2 Exact pinned-catalog resolution

The founder assessment now receives the immutable `MaterialCatalog` and checks:
1. Its `CatalogVersionId` exactly matches the active `RunConfiguration` pin.
2. Every material ID/version in a present provenance manifest resolves in that catalog.
3. No latest-version fallback is used.

A missing catalog definition is a typed founder-provenance failure. A catalog-version mismatch is a typed assessment failure. An unresolved manifest remains an unresolved readiness domain; it is not silently converted to an empty manifest or a successful provenance claim.

### 2.3 Deliberate boundary

Catalog membership is referential integrity, not proof that a material is scientifically suitable. The validator does **not** claim:
- That an `AbioticCompositeStock` entry has a sourced/approved abiotic origin.
- That a material's composition or constituent proportions are approved for the initial M1 profile.
- That a resource category assignment is biologically compatible with every route.
- That material quantities are sufficient, that the first operation is feasible, or that bootstrap is sustainable.

The remaining scientific source and profile gate is now named `FounderMaterialSourceProvenanceAndProfileCompatibility`; catalog resolution is no longer incorrectly bundled into that unresolved gate.

## 3. Tests authored

- A complete owner/origin manifest resolves every entry against a pinned catalog.
- A missing material ID/version is rejected with `UnknownCatalogDefinition`.
- Existing tests distinguish biological founder stock from abiotic composite stock and reject origin/owner mismatches.
- Existing partial-founder tests retain explicit blocked requirements.

Tests are authored, not verified. CI run [#47471221224](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47471221224) for the owner/catalog validation and unresolved-state test revision reports both Rust and GUI jobs failed, but both jobs have null step lists/log URLs and log retrieval returns `BlobNotFound`. The workflow includes diagnostic capture and artifact upload, but the jobs expose no executed steps or artifacts, so the failure appears to occur before command execution; its precise cause remains unknown. A rerun of the failed jobs was attempted; both jobs again failed with empty step lists and no artifacts. The final test-only import cleanup and documentation sync commits have not yet been verified.

## 4. Remaining founder closure

1. Attach source evidence/lineage to abiotic inputs using the already-approved environmental source and configuration contract; do not invent a new scientific source taxonomy.
2. Reconcile material composition and resource-category compatibility against D4/D5/D6/D7 route contracts.
3. Derive profile-specific T0 amounts and ATP reserve from enabled route demand and first-action feasibility.
4. Keep unknown or unsupported route requirements unresolved rather than selecting arbitrary amounts.
5. Integrate the complete validated founder seed with the future all-or-none initialization/publication boundary.

## 5. Verification limitation

GitHub Actions run #47470247574 reports both Rust and GUI jobs as failed, but both job step lists and log URLs are absent; log retrieval returns `BlobNotFound`. No command-level diagnosis is available. The current execution environment has neither `cargo` nor `rustc`, and outbound GitHub access from the local container is unavailable. Therefore no local build/test pass or CI pass is claimed.

## 6. Non-claims

No source identity/recipe, material quantity, energy cost, ATP threshold, category compatibility, route closure, bootstrap success, founder publication, finite-horizon viability, Step 0.1 completion or M1 viability is claimed.
