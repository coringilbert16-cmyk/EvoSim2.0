# BCC140 — D3 atomic export evidence gate

**Status:** Runtime D3 transaction evidence gate implemented; CI verified. This closes a transaction-readiness guard, not the full M1 D3 scientific calibration.

## Change

The D3 commit path now fails closed unless the proton-coupled export contract is execution-ready: transporter identity, proton:lactate ratio, outward-favourable gradient direction and response-law evidence must all be Approved or Derived. The contract profile must match the transformation profile. The transformation must also declare the exact capability ID and version carried by the D3 contract.

A rejected attempt is tested to leave the authoritative state and request outcome unchanged. The existing successful public runtime regression continues to verify that lactate and protons are debited from organism-owned product/cytosolic inventories, credited to one local aqueous patch, and accompanied by a snapshot-bound finite gradient-energy debit under one atomic transaction and revision.

## Verification

CI run **47955340305**, commit `121a364759a64022c73d0d62be47c481ca7c5134`:
- `cargo fmt --all`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace`: **359 passed, 0 failed**
- GUI typecheck and build: passed

## Remaining D3 limits

This does not supply approved M1 transporter identity, proton:lactate ratio, response law, local electrochemical potential, T0 gradient-energy reserve quantity, calibrated flux/kinetics, or evidence that the chosen reserve can sustain the founder. Those remain profile-specific inputs and blockers, not defaults. The current runtime transaction fixture uses synthetic test evidence and quantities only. D3 must not be treated as scientifically calibrated or M1-viability-complete.

