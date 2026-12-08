# BCC126 — Multi-material identity-preserving transfer

**Status:** Implemented; CI verified  
**Date:** 2026-12-07

## Why this was needed

The generic transformation contract supported a single identity-preserving material transfer per definition. D3's approved proton-coupled export candidate moves two distinct material identities together: lactate and protons. Modeling this as a chemical conversion would misstate the operation; creating two independent transactions would break the required all-or-none co-transport boundary.

## Implementation

Added `TransformationAccountingRule::MultiMaterialIdentityPreservingTransfer`. Its definition contract requires at least two inputs and matching outputs, with each material ID/version paired exactly once, matching quantity basis, transferred input disposition, transferred-material output kind, and distinct source/destination accounting locations.

The proposal validator requires independently declared input/output effects, complete required-port coverage, unchanged material identities and equal per-species quantities, no constituent conversion ledger, and a neutral ATP delta under this transfer rule. Each species quantity is independently bound to the shared proposal extent through its port's rational stoichiometric coefficient. This supports configurable ratios without inventing a universal value.

Regression tests cover a two-material co-transport proposal with a synthetic test-only ratio and reject an output species quantity that does not match its input.

## D3 boundary

This generic transfer contract enables lactate and proton to move together in one transformation proposal and one atomic transaction. It does not itself execute D3 or establish that a profile is ready. In particular, proton electrochemical driving force is an intensive value; a complete D3 commit still needs an authoritative, quantity-bearing electrochemical-gradient energy state and a supported rule for how the exported proton amount changes that state. The current snapshot-bound `J/mol` evidence alone does not provide that total-energy accounting. No ATP cost, proton ratio, transporter, gradient depletion, pH effect or kinetic law is inferred here.

## Verification

CI run **47917745035** passed formatting, Clippy with warnings denied, **336 workspace tests**, and GUI typecheck/build. A follow-up correction aligned the negative regression with the earlier stoichiometric-extent validation result; CI run **47918247695** then passed formatting, Clippy, **337 workspace tests**, and GUI typecheck/build.
