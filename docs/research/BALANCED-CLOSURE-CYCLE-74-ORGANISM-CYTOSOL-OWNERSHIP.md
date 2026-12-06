# BCC74 — Organism-owned cytosol evidence and D1 source identity

## Purpose

Close the internal-compartment ownership gap for D1 without turning the cytosol into a second independently counted material inventory. D1 must compare an environmental source to the correct organism's current internal free-substrate state, not to an arbitrary concentration object.

## Implementation

The organism aggregate optionally owns an OrganismCytosolState. That state contains:

- one explicit profile-scoped cytosol volume;
- a three-way free-substrate knowledge state (Present, ExplicitlyAbsent, or Unresolved); and
- exact material-definition ID/version entries with independently sourced molar amounts.

A free-substrate concentration is derived only when the volume and amount are execution-ready. No cell geometry, membrane area, or R6 quantity is used to invent a volume or free amount.

Attachment to an organism requires the cytosol profile to match the organism's retained genome/profile binding. Present free-substrate entries must be backed by the same exact material version in R6, use an amount-of-substance basis, and not exceed the R6 amount. An unresolved R6 cannot support a resolved cytosol entry. The cytosol amount therefore describes an explicit free subset of the R6 material inventory; it is not an additional inventory to add during conservation.

SnapshotBoundInternalFreeSubstrate pins the organism identity, snapshot revision, exact material identity/version, and derived internal compartment state. D1 checks that the internal binding belongs to the organism under evaluation, shares the external source's revision, and exactly matches the internal side of the supplied gradient. Cross-organism evidence is blocked even if profile, material, amount, and revision otherwise match.

## Tests added

- explicit cytosol concentration from mol and m^3 evidence;
- provisional amount does not become execution-ready;
- duplicate exact-version entries are rejected;
- D1 blocks a gradient that differs from the organism-owned cytosol state; and
- D1 blocks internal substrate evidence belonging to another organism.

## Verification

The prior commit 2b16e8d passed Clippy and 212 tests. The organism-identity binding and its additional regression test were committed after that run and have not yet been independently verified. The local Control Center remains the preferred full-suite verification path; the GitHub workflow was aligned to run automatic Rust formatting before Clippy and tests.

## Remaining boundary

This increment establishes ownership and evidence identity. It does not yet define a transport response law, calculate an uptake rate, debit environmental stock, credit cytosol/R6, consume ATP, or publish an atomic D1 transaction. Those are separate execution dependencies.

## Abstraction boundary

The model uses one organism-owned compartment volume and aggregate exact-version material amounts. It does not model individual molecules, membrane channels atom by atom, or continuous intracellular spatial fields.
