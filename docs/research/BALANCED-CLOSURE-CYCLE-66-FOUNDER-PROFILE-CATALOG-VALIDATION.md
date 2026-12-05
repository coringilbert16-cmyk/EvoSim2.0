# BCC66 — Founder Validation Against the Pinned Profile Catalog

**Status:** Source implementation authored; compilation and tests not verified.  
**Branch:** `implementation/step-0-foundation`

## Implementation

Added `crates/evosim-core/src/founder_profile.rs` and exported it from `lib.rs`.

`validate_founder_profile(envelope, catalog, expected_catalog_version, profile_version)` is a read-only, pre-publication gate. It first requires the supplied catalog's version ID to equal the run's expected catalog-version pin, then:

1. Resolves the founder envelope's profile ID at the exact requested profile version.
2. Requires an explicit organism genome/profile binding and verifies it matches the resolved profile.
3. Checks every typed capability instance is scoped to that profile.
4. Resolves every typed capability instance by exact capability ID and definition version within the selected profile.

It returns explicit errors for catalog-version mismatch, missing profile versions, profile mismatch, missing genome/profile binding, instance/profile mismatch and missing capability definitions. It does not mutate or publish founder/runtime state and has no latest-version fallback.

## Boundary and next integration

The validator now rejects a supplied catalog whose CatalogVersionId differs from the caller's expected run pin. However, it is not yet wired into founder initialization, and EnvironmentConfiguration/RunConfiguration do not yet retain an explicit profile version. The next integration must source the expected catalog version from the immutable run configuration, call this validator as part of founder initialization, and retain the resolved profile/catalog pins in snapshot provenance.

The validator checks only typed capability instances present on the organism. It does not establish that all required M1 capabilities are present, expressed, functional, or sufficient for sustained viability; those remain the responsibility of the profile's requiredness contract and M1 readiness evaluation.

## Verification

No compile or test pass is claimed. GitHub Actions usage limits currently prevent CI execution. Source-level readback is the available verification method until Actions capacity is restored.
