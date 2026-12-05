# BCC67 — Run-Pinned Profile Catalog and Founder Validation Integration

**Status:** Source implementation authored; compilation/tests unverified due GitHub Actions usage limits.  
**Branch:** `implementation/step-0-foundation`

## What changed

### Explicit profile version pin

`EnvironmentConfigurationMetadata` now carries an optional exact profile version. The existing constructor remains source-compatible and leaves the pin explicitly absent; `with_profile_version(version)` sets a nonzero version. The value is copied into `RunConfiguration`, exposed by accessor, and included in `matches_environment`, so snapshot restore detects a changed profile-version pin.

The pin is optional for compatibility with existing incomplete configurations. A run that wants a ProfileCatalog must provide the explicit pin; there is no implicit version 1 or latest-version selection.

### Run-owned catalog

`SimulationConfig::with_profile_catalog` accepts an immutable `ProfileCatalog` only when:
- its CatalogVersionId equals the run's catalog-version pin;
- the run has an explicit profile-version pin; and
- the exact run profile ID/version resolves in that catalog.

`SimulationState` and `SimulationSnapshot` retain the catalog. Snapshot restore rechecks the catalog version and exact profile resolution against the retained RunConfiguration. Both state and snapshot expose read-only catalog access.

### Founder gate bound to run pins

`SimulationState::validate_founder_profile` now validates a founder using the catalog retained by that state, the expected CatalogVersionId from RunConfiguration, and the exact profile version from RunConfiguration. Callers cannot choose an alternate catalog/version through this convenience path.

## Compatibility and boundary

Legacy configurations without a profile-version pin can still initialize as before, but cannot attach a ProfileCatalog or use the run-bound founder validation gate. This preserves existing incomplete test/config fixtures without pretending their profile version is known.

The founder validator still checks compatibility of the founder's declared profile and typed capability instances; it does not yet enforce the profile's complete required-capability set or create/publish the founder into runtime state. The next source increment is to add requiredness to profile definitions and use it to reject incomplete typed capability sets before founder publication.

## Verification

Source changes have been read back from the active branch. No Rust compile/test pass is claimed. GitHub Actions usage limits prevent CI execution at present.
