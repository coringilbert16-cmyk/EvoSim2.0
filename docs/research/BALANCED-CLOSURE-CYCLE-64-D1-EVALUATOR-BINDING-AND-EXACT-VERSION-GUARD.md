# BCC64 — D1 Evaluator Binding and Exact-Version Guard

**Date:** 2026-12-05  
**Status:** Source guard strengthened; tests authored; CI verification unavailable

## Source correction

The revision-pinned D1 context now receives the actual `FunctionalRealizerState`, rather than a caller-supplied condition alone. Evaluation verifies capability identity, definition version, profile, machinery class and host structure against the organism-owned realizer instance, and derives the functional/nonfunctional condition from that state.

The evaluator also verifies that external and internal free-substrate evidence is pinned to the same profile as the capability definition. Accepted substrates are exact material identity/version references, and D1 blocks a source material version that does not match the configured capability version.

## Test coverage added

A focused test now supplies a resolved, approved glucose substrate observation at version 2 while the capability accepts version 1; the evaluator must return Blocked / SubstrateNotAccepted before any activity or rate calculation. Existing tests cover unresolved revision-pinned outcomes and wrong machinery class.

## Limits

This remains a read-only feasibility evaluator. It does not derive free glucose from authoritative inventories, calculate transport rates, or publish transactions. A sourced executable response law, membrane-area model and full evidence derivation remain open. CI jobs still fail before runner allocation, so tests are authored but unverified.
