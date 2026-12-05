# BCC68 — Profile-Declared Required Capabilities and Founder Completeness Gate

**Status:** Source implementation authored; compilation/tests unverified.  
**Branch:** `implementation/step-0-foundation`

## Implementation

`ProfileDefinition` now carries an explicit list of exact required capability definitions. The list is opt-in and is declared with `with_required_capabilities` using `CapabilityRequirement(capability_id, definition_version)`.

Construction rejects:
- zero required capability versions;
- duplicate required capability entries; and
- requirements whose exact capability ID/version is not defined by that profile.

The founder validator now checks every declared requirement against the founder's typed organism-owned capability instances. A founder missing any exact required capability is rejected with `RequiredCapabilityMissing`. Existing profiles default to an empty required-capability list until their requirements are explicitly populated; no capability is inferred or silently made mandatory.

## Scope and biological boundary

This creates a reusable profile-level completeness contract, but it does not yet populate the generalized M1 profile's actual required set. That set must be reconciled against the approved M1 baseline and D1–D8 transaction/process matrix; the existing M1 baseline machinery-class requirements are a separate broad gate and must not be conflated with typed capability-definition IDs.

Presence is not proof of expression, functional condition, substrate availability, physical feasibility, or sustained operation. D1 still requires its evidence-backed evaluator and atomic material-transfer path. The completeness gate is a structural pre-publication check only.

## Verification

Source readback only. GitHub Actions usage limits currently prevent CI execution; no compile or test pass is claimed.
