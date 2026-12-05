# BCC63 — Founder Genome/Profile Binding

**Date:** 2026-12-05  
**Status:** Source binding implemented; integration tests authored; CI verification unavailable  
**Scope:** Close the BCC58/BCC62 ownership gap by linking typed capability instances to the founder's opaque heritable genome identity and selected generalized M1 profile.

## 1. Explicit profile binding

Added `GenomeProfileBinding`, which associates:
- the opaque `GenomeId`;
- the opaque `GenomeVersionId`;
- the selected generalized `ProfileId`.

The binding is held by `OrganismInformationState` as configuration metadata. It does not expand genome sequence or create gene/protein inventories. Its constructor path requires a present heritable information identity and verifies exact genome ID/version agreement.

## 2. Capability-profile validation

Added profile-aware machinery revalidation. If typed capability instances are present, the authoritative organism aggregate now requires an explicit genome-profile binding and verifies every capability instance uses that same profile. Existing organisms with no typed capability instances retain compatibility and do not acquire an invented profile.

Aggregate reconstruction preserves the profile binding and revalidates it alongside structure, machinery and R10 information-carrier ownership.

## 3. Tests authored

Tests cover correct genome/profile association, rejection of a mismatched genome identity, and rejection of capability instances when the organism has no genome-profile binding. The prior machinery/structure binding tests remain in place.

## 4. Limits and next work

The profile ID is a configuration identity; this increment does not yet load a versioned profile catalog or verify that every capability-definition version is present in that catalog. It also does not implement expression from genome, actual transport response laws, free-glucose derivation, D1 execution or M1 viability.

CI still reports both jobs failing before runner allocation, with no steps or artifacts. Tests are authored but not verified. No compilation or milestone pass is claimed.

Next: establish profile-catalog resolution and version compatibility, derive external/internal free glucose from authoritative inventories and compartment volumes, implement sourced response-law/membrane evidence, then connect Eligible D1 proposals to the existing candidate accounting and atomic commit path.
