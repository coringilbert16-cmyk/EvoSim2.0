# BCC75 — Phase-aware D1 acquisition accounting

## Purpose

Advance the D1 acquisition path from a generic patch-to-R6 transfer primitive to a spatially local, phase-aware accounting operation. A transfer must not debit aggregate environmental stock unless the exact material version is explicitly available in the aqueous phase at a patch occupied by the organism.

## Implementation

The runtime candidate transfer now requires:

- an existing organism and source patch;
- the source patch to be included in the organism's explicit occupied footprint;
- a complete, reconciled phase-material partition for the source patch;
- an exact material ID and version in that partition;
- an explicitly aqueous allocation for that exact material version;
- a positive transfer quantity expressed as amount of substance (mol);
- sufficient aggregate patch inventory and sufficient aqueous allocation; and
- an R6 destination state that is resolved enough to accept the exact-version credit.

The candidate operation debits both the aggregate patch inventory and the aqueous phase allocation by the same amount. It leaves non-aqueous allocations untouched. It credits the matching exact-version amount into R6. All replacement patch, world, and organism values are built and validated before the candidate runtime is assigned, so an error leaves the candidate unchanged.

The existing AUD-089 VersionedState::commit remains the authoritative publication boundary. The candidate runtime can be committed together with request outcome, execution history, and transaction record; stale basis, duplicate request, or failed metadata staging prevents publication.

## Tests added or strengthened

- Existing transfer test now verifies the aqueous phase allocation is debited alongside aggregate patch inventory and R6 is credited.
- Transfer is rejected if the patch phase partition is unresolved.
- Transfer is rejected if the material exists only in a non-aqueous phase.
- A mixed aqueous/mineral allocation debits only the aqueous share and preserves the mineral allocation.
- A non-molar quantity basis is rejected; no mass-to-mole conversion is inferred.
- Transfer is rejected if the organism does not occupy the source patch.
- Existing insufficient-stock, unresolved-R6, version-mismatch, basis-mismatch, nonpositive-quantity, and atomic-publication tests remain in place.

## Important boundary

This increment does NOT complete D1 execution. The caller still supplies the transfer amount; the engine does not derive a transport rate from the response-law reference, membrane area, expression, or chemical activity. The read-only D1 evaluator is not yet wired directly to this candidate staging function. The operation does not update the cytosolic free-substrate observation, infer what fraction of R6 remains free, or debit ATP. Passive uptake is represented as an ATP-neutral accounting transfer only at this primitive boundary; that is not a substitute for a complete process-level energy contract.

The next increment must connect an Eligible, revision-pinned D1 proposal to an explicitly justified uptake quantity, update the internal compartment evidence without double counting R6, and publish all effects through one transaction. A separate integrated conservation test must demonstrate equality across environmental aggregate/phase debit and organism R6 credit.

## Abstraction boundary

The implementation uses aggregate exact-version molar quantities, explicit patch phases, and an organism footprint. It does not model individual glucose molecules, transporter conformational cycles, membrane microdomains, or continuous fluid dynamics. No kinetic coefficient, uptake capacity, or free fraction is invented.
