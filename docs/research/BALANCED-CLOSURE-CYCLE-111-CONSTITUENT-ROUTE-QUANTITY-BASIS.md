# BCC111 — Constituent target-to-producer quantity-basis compatibility

**Date:** 2026-12-07  
**Status:** IMPLEMENTED; CI verification pending.  
**Authority:** BCC107 exact target-to-output route bindings and BCC110 independently required constituent quantities.

## Change

Extended profile validation of `TargetDemandRouteBinding` so a transformation-supplied constituent target must also have:
- an independently required `ConstituentRequiredAmount` slot for the exact same target domain and subject;
- an execution-ready typed `MaterialQuantity` value; and
- a quantity basis matching the exact producer output port's declared quantity basis.

This check runs whenever route bindings or their dependent profile contracts are attached/changed, preserving the existing exact material ID/version, producer ID/version, required output-port and endpoint uniqueness checks.

## Why this matters

BCC110 established the amount required by each constituent target. BCC111 now ensures a transformation route is at least dimensionally capable of supplying that target. The generic Transformation Engine already validates each evaluated output effect against the output port's quantity basis and stoichiometric coefficient applied to the proposal extent.

## Regression

Extended the profile target-route fixture with a synthetic mass-basis constituent requirement and verified that it binds to a mass-basis output. A second synthetic fixture uses a molar target requirement against the mass-basis output and is rejected with `QuantityBasisMismatch`.

No biological quantities, conversion factors or route coefficients are inferred.

## Remaining limitation

Matching quantity basis is not quantity sufficiency. The route binding still does not prove that the producer can generate the required total amount, that repeated executions accumulate toward the target, or that runtime output effects fulfill a target-demand balance. Producer capacity, route extent feasibility and cumulative target fulfillment remain open. Evidence quality, chemistry, kinetics, energy coupling and D4–D7 closure also remain open.

**Verification:** CI run #2441 / run ID 47882475407 passed formatting, Clippy with warnings denied, all **309 workspace tests**, and GUI typecheck/build.
