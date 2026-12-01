# Step 0.1 — Versioned Configuration and Provenance Contracts

**Status:** Initial typed parameter, environment-configuration and run-configuration contracts implemented. CI passed for the implementation commit.
**Authority:** Approved developmental board, especially Step 7.11B initial-world parameter-status rules and Step 14 canonical configuration/version contracts.

## Implemented

### Typed parameter records

- ParameterStatus distinguishes Approved, Derived, Provisional and Unresolved.
- ConfigurationParameter<T> preserves a typed value when resolved and explicitly stores None when unresolved.
- Unresolved parameters cannot carry a value. Approved, derived and provisional parameters cannot omit a value.
- ParameterProvenance retains unit symbol, source, rationale and typed profile scope.
- Parameter and profile identities are distinct opaque IDs.

### Environment configuration

- EnvironmentConfiguration<P> is versioned by configuration ID/version and pins model, catalog and schema versions.
- P is a profile-specific typed parameter set, so different approved profiles can define their own typed fields without flattening everything into untyped strings.
- The configuration owns a validated initial World.
- Fields are private and exposed through read-only accessors. Editing is represented by creating a new version, not mutating the version already referenced by a run.
- Schema version zero is rejected.

### Run configuration

- RunConfiguration pins run ID, seed, configuration ID/version, model version, catalog version and schema version from the selected environment configuration.
- The run record captures exact provenance rather than relying on display names or a mutable current configuration.

## Explicit unresolved values preserved

The test profile contains an unresolved initial glucose concentration with its unit, source, rationale and profile scope. It has no numerical value. This is deliberate: Step 7.11B.3P leaves the concentration and related initial quantities for coupled calibration. No default is substituted to make configuration construction appear complete.

## Verification

Tests cover:
- all four parameter statuses and required value/absence semantics;
- required unit/source/rationale/profile provenance;
- immutable environment version pins and retained initial world;
- exact run-to-environment/model/catalog/schema version pinning;
- rejection of schema version zero;
- preservation of an explicitly unresolved glucose parameter.

CI for the configuration-contract implementation passed formatting, Clippy, Rust tests, and GUI build: https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46673866060

## Remaining work — do not overstate completion

- The parameter unit symbol is retained as provenance metadata; profile-specific schemas still need dimensional/unit compatibility validation between each field's value type and declared unit.
- The current SimulationConfig/SimulationState lifecycle has not yet been migrated to require and retain RunConfiguration pins.
- Environment configuration serialization, durable save/load, version migration and fail-closed recovery are not implemented.
- The generic parameter set is a typed extension point; the complete board-approved initial-world parameter schema is not yet encoded.
- The GUI does not yet expose environment authoring, validation, save/duplicate/load or run setup. Those user-facing controls require the approved parameter schema and your review before implementation.

## Next Step 0.1 gate

Integrate RunConfiguration into the authoritative simulation lifecycle and snapshots without weakening compatibility checks. Then define the complete initial-world parameter schema from the board, including parameter status, units, provenance, profile scope and explicit unresolved entries. Only after those contracts exist should persistence and GUI configuration workflows be wired.
