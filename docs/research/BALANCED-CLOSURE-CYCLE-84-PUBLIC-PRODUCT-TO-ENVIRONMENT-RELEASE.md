# BCC84 — Public product-to-environmental phase release path regression — 2026-12-07

**Status: generic public execution path verified for a D3-shaped owner transfer; D3 itself remains open.**

A new integration fixture supplies an organism with an explicitly accounted lactate-equivalent product inventory. A test-only transformation definition then transfers that material to an environmental patch using `EnvironmentalMaterialInPhase(PatchMaterialPhase::Aqueous)`.

The test runs through `SimulationState::commit_transformation`, not just the low-level candidate applier. It verifies:

- the run-pinned transformation definition and material catalog are resolved;
- the product inventory is debited from the correct organism owner;
- the environmental patch aggregate inventory is credited;
- the explicitly declared phase allocation is credited by the same quantity;
- the product inventory's exact-version capacity metadata survives the debit;
- the transaction covers both organism and environment owners;
- the state revision and request outcome publish together through AUD-089.

The aqueous phase and identity-preserving test definition are synthetic regression inputs only. This does not choose D3's environmental phase, define D3's real material/evaluator contract, or establish D3 completion.

## Verification

CI [run #2142](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47825825189), commit `0dc093f60c61963cd3b2a3b48fdb03de17a032e8`, passed formatting, Clippy with warnings denied, all **272 workspace tests**, and GUI typecheck/build.

## Remaining D3 work

D3 still requires its approved route-specific proposal/evaluator, exact source material and destination phase decisions, spatial/transport feasibility evidence where required, complete constituent/energy accounting and causal ledger integration. This regression demonstrates that the shared public commit path can carry a fully declared product-to-environment phase transfer once those contracts are supplied.

No D3–D8 completion, M1 milestone exit or new scientific pathway decision follows from this test.
