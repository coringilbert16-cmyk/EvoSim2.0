# Step 0.1 — Versioned Configuration and Provenance Contracts

**Status:** Initial typed parameter, environment-configuration and run-configuration contracts implemented. CI passed for the implementation commit.
**Authority:** Approved developmental board, especially Step 7.11B initial-world parameter-status rules and Step 14 canonical configuration/version contracts.

## Implemented

### Typed parameter records

- ParameterStatus distinguishes Approved, Derived, Provisional and Unresolved.
- ConfigurationParameter<T> preserves a typed value when resolved and explicitly stores None when unresolved.
- Unresolved parameters cannot carry a value. Approved, derived and provisional parameters cannot omit a value.
- ParameterProvenance retains unit symbol, source, rationale and typed profile scope.
- Configuration values implement the `UnitTagged` contract. The declared unit must exactly match the value type's canonical unit symbol at construction; raw untyped floating-point values cannot be used as configuration values.
- Canonical unit tags are available for the foundation SI quantity types, including concentration in canonical `mol/m^3`; explicit conversion helpers accept/display `mol/L` at input/output boundaries. Temperature is stored in kelvin, with explicit Celsius conversion at boundaries. pH has a distinct finite dimensionless type. The explicit dimensionless marker type `()` uses unit `1`.
- Parameter and profile identities are distinct opaque IDs.
- Each immutable environment configuration pins its selected `ProfileId`.
- A parameter set must be non-empty, and every parameter's provenance profile must match the selected configuration profile. Mixed-profile and mismatched-profile sets fail validation before run creation.
- Empty `()` parameter sets are not accepted as run-ready profiles; even foundation/test profiles must declare an explicit parameter record.

### Environment configuration

- EnvironmentConfiguration<P> is versioned by configuration ID/version and pins model, catalog and schema versions through a separate immutable EnvironmentConfigurationMetadata record.
- P is a profile-specific typed parameter set, so different approved profiles can define their own typed fields without flattening everything into untyped strings.
- The configuration owns a validated initial World.
- Fields are private and exposed through read-only accessors. Editing is represented by creating a new version, not mutating the version already referenced by a run.
- Schema version zero is rejected.

### Run configuration

- RunConfiguration pins run ID, seed, configuration ID/version, model version, catalog version and schema version from the selected environment configuration.
- SimulationConfig now requires an environment configuration, validates its schema version, and creates the pinned RunConfiguration.
- SimulationState owns the run pins, the exact immutable EnvironmentConfiguration (including every typed parameter/status/provenance record), the current World and clock; its fields are private and exposed read-only.
- SimulationSnapshot captures the exact EnvironmentConfiguration as well as run pins, current World, engine/schema versions and tick. Restore rejects unsupported engine/schema versions, mismatched run-configuration schema and any disagreement between the retained environment's identity/version/model/catalog/schema/profile pins and the run record.
- The run record captures exact provenance rather than relying on display names or a mutable current configuration.

## Initial-world profile schema coverage

The current `EnvironmentConfiguration` pins a validated `World` containing finite geometry, neighborhood topology, boundary semantics, patch-local material inventories and explicit typed patch-local temperature, pH and optional pressure. Temperature is stored in kelvin (Celsius conversion is boundary-only); pH is a distinct finite logarithmic dimensionless type. Salinity and water availability are not duplicated as independent fields.

This is not yet the complete approved initial-world profile. The following configuration domains remain to be represented by their own typed contracts before a production MVS profile can be declared complete:

- Environmental energy-source definitions, local availability and gradients.
- Per-patch condition status/provenance records, validated pH/temperature operating ranges, and the physical derivation/consistency checks for environmental conditions. Salinity and water availability must be derived from dissolved material, solvent quantity and physical state rather than stored as independent quantities.
- Initial organism profile, placement and spatial footprint.
- Scheduler/runtime settings and explicitly supported intervention rules.

These are required categories in the executable foundation contract, not permission to invent values or mechanics. Until each is represented and validated, the generic parameter-set extension point must not be treated as proof that the MVS schema is complete.

## Concentration unit correction\n\nThe approved Step 7.2 requires canonical internal concentration storage in `mol/m^3`, referenced to an explicitly defined local volume. `ConcentrationMolPerCubicMetre` now stores that canonical unit. `mol/L` is supported only through explicit boundary conversion (1 mol/L = 1,000 mol/m^3); it is not used as the internal configuration unit. This does not resolve the glucose concentration value or its reference-volume calibration.\n\n## Explicit unresolved values preserved

The test profile contains an unresolved initial glucose concentration with its unit, source, rationale and profile scope. It has no numerical value. This is deliberate: Step 7.11B.3P leaves the concentration and related initial quantities for coupled calibration. No default is substituted to make configuration construction appear complete.

## Verification

Tests cover:
- all four parameter statuses and required value/absence semantics;
- required unit/source/rationale/profile provenance;
- immutable environment version pins and retained initial world;
- exact run-to-environment/model/catalog/schema version pinning;
- rejection of schema version zero;
- preservation of an explicitly unresolved glucose parameter.

CI for the canonical concentration and typed patch-condition implementation passed formatting, Clippy, all 43 Rust tests, and GUI build: https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46683157251

## Remaining work — do not overstate completion

- Unit compatibility is enforced at the typed parameter constructor using exact canonical unit symbols. Compound dimensions not yet represented by a dedicated quantity type must not be approximated with raw scalars; they require an explicit typed quantity before being admitted to a profile schema.
- Snapshot is currently an in-memory Rust value, not a durable serialized checkpoint. Save/load, schema migration and recovery from persisted bytes are not implemented. Exact configuration retention is now covered for in-memory state/snapshot round-trips.
- Full continuation state is not yet present: scheduler/phase state, active process instances, RNG internal state, event history and material/energy ledgers remain future checkpoint fields. The seed is retained, but no authoritative RNG stream is implemented.
- The generic parameter set is a typed extension point; the complete board-approved initial-world parameter schema is not yet encoded. Profile identity, cross-parameter provenance scope and value/unit compatibility are enforced, but completeness of the scientific field list remains a separate gate.
- The GUI does not yet expose environment authoring, validation, save/duplicate/load or run setup. Those user-facing controls require the approved parameter schema and your review before implementation.

## Next Step 0.1 gate

Complete the checkpoint contract by adding the scheduler/phase boundary, active process state, RNG state, event/ledger positions and integrity metadata when those domains are implemented. Then define the complete initial-world parameter schema from the board, including parameter status, unit/value compatibility, provenance, profile scope and explicit unresolved entries. Only after those contracts exist should durable persistence and GUI configuration workflows be wired.
