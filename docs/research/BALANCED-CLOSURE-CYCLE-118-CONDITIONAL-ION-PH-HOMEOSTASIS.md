# BCC118 — Conditional ion and pH homeostasis requirement

**Date:** 2026-12-07  
**Status:** Implementation correction aligned to user-approved M1 decision K; CI verification pending.

## Finding

The M1 founder baseline machinery manifest unconditionally required `Fm12IonPhOsmoticHomeostasis`. That contradicted approved decision K: passive water exchange is the baseline, and ion/pH regulation is added only when required by the selected phenotype and supported by a complete physical/chemical mechanism and accounting contract.

## Change

Removed Fm12 from the unconditional `M1BaselineRequirements` machinery list. The M1 default machinery manifest now contains 12 classes. The regression asserts Fm12 is not an unconditional M1 requirement.

A phenotype/profile that actually requires ion or pH regulation can still declare the appropriate capability and machinery in its own profile-required capability/machinery manifest. The existing exact profile validation then enforces that declaration. This does not prohibit active ion/pH regulation; it prevents imposing it on every M1 founder without evidence.

## Boundary

No transport mechanism, ion species, proton coupling, pH buffer, osmotic law, ATP cost or environmental parameter is selected here. The change only corrects baseline requiredness. Any enabled active route still needs complete evidence and accounting; unknown energetic effects remain unresolved rather than zero.
