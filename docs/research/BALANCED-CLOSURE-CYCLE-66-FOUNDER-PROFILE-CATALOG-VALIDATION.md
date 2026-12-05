# BCC66 — Founder Validation Against the Pinned Profile Catalog

**Status:** Source implementation authored; compilation and tests not verified.  
**Branch:** `implementation/step-0-foundation`

## Implementation

Added `crates/evosim-core/src/founder_profile.rs` and exported it from `lib.rs`.

`validate_founder_profile(envelope, catalog, profile_version)` is a read-only, pre-publication gate. It:

1. Resolves the founder envelope's profile ID at the exact requested profile version.
2. Requires an explicit organism genome/profile binding and verifies it matches the resolved profile.
3. Checks every typed capability instance is scoped to that profile.
4. Resolves every typed capability instance by exact capability ID and definition version within the selected profile.

It returns explicit errors for missing profile versions, profile mismatch, missing genome/profile binding, instance/profile mismatch and missing capability definitions. It does not mutate or publish founder/runtime state and has no latest-version fallback.

## Boundary and next integration

This closes the source-level founder-to-profile-definition compatibility check, but does not yet prove that the run's selected profile catalog is the same immutable catalog version pinned by EnvironmentConfiguration. The next integration must pass the exact pinned catalog into founder initialization and retain it (or a stable immutable reference plus content identity) in run/snapshot provenance. Profile version must also become an explicit run pin rather than an untracked argument at the call site.

The validator checks only typed capability instances present on the organism. It does not establish that all required M1 capabilities are present, expressed, functional, or sufficient for sustained viability; those remain the responsibility of the profile's requiredness contract and M1 readiness evaluation.

## Verification

No compile or test pass is claimed. GitHub Actions usage limits currently prevent CI execution. Source-level readback is the available verification method until Actions capacity is restored.
