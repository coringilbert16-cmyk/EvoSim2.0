# BCC65 — Exact-Version Organism Profile Catalog

**Status:** Source implementation authored; compilation and tests not verified.  
**Scope:** Close the missing profile-resolution layer identified after BCC63–64.  
**Branch:** `implementation/step-0-foundation`

## Decision and implementation

The project already had an immutable `MaterialCatalog` with exact material ID/version resolution, and environment configuration already retained a profile ID and catalog-version pin. It did not have a corresponding profile definition/catalog that resolved an exact organism profile version and its capability definitions.

Added `crates/evosim-core/src/profile.rs` and exported it from `lib.rs`.

The new types are:

- `ProfileDefinition`: immutable profile ID, nonzero profile version, and profile-scoped capability definitions.
- `ProfileCatalog`: immutable catalog-version pin and a set of profile definitions.
- `ProfileCatalogError`: explicit rejection of zero profile versions, duplicate profile versions, capability/profile scope mismatch, and duplicate capability-definition versions within a profile.

Resolution is exact:
- `resolve_profile(profile_id, profile_version)` returns only the requested version.
- `resolve_capability(capability_id, definition_version)` returns only the requested definition version within that profile.
- There is no latest-version fallback, implicit profile creation, or inferred capability.

The catalog reuses `CapabilityRealizerDefinition` and the existing `CatalogVersionId` rather than duplicating material or capability definition schemas. It does not yet change the founder constructor or runtime configuration path to require a `ProfileCatalog`; that integration remains a separate step.

## Tests authored

- Exact profile version resolves and a missing version does not fall forward.
- Duplicate profile ID/version pairs are rejected.
- Zero profile version is rejected.

These tests are source-authored only. GitHub Actions execution is currently unavailable because the repository has reached its Actions usage limit. No compile or test pass is claimed.

## Remaining integration work

1. Pin the selected profile ID **and profile version** in founder/run configuration, alongside the already-retained catalog version.
2. **Completed in BCC66:** provide a read-only founder validator that resolves the exact profile version, checks the genome/profile binding, and verifies every typed capability instance against the exact capability definition version.
3. Pin the selected profile ID/version and catalog version in immutable run configuration and snapshot provenance; ensure founder initialization receives that exact catalog rather than an unpinned caller-supplied catalog.
4. Add an integration test proving a founder cannot initialize with a profile or capability version absent from the run-pinned catalog.
5. Continue D1 substrate derivation only from explicit phase-resolved environmental stock and authoritative internal compartment state. Aggregate patch inventory plus aqueous volume remains insufficient to infer dissolved glucose.

## Verification boundary

The profile catalog is a resolution and validation layer, not a biological profile selection. No species, capability set, glucose concentration, transporter law, kinetic parameter, membrane area, or founder stock is selected here. M1 remains unproven; M2 remains gated on reproduction; evolution remains gated on M2.
