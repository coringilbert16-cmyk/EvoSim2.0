# BCC145 — Approved first-profile mDAP peptidoglycan decision

Date: 2026-12-08
Status: user-approved profile decision; implementation gate is now active
Scope: first M1 prokaryotic organism configuration only

## Decision

The first M1 prokaryotic profile selects **meso-diaminopimelate (mDAP)-based peptidoglycan stem chemistry** at the MurE position.

This is a profile-owned biological configuration, not a core-engine invariant. The general simulation engine must continue to support organisms with alternative peptidoglycan stem chemotypes, envelope architectures, or no peptidoglycan target at all.

## Why this is the initial reference configuration

mDAP is a well-supported diamino-acid choice across many bacterial peptidoglycan configurations and provides a useful first reference for connecting amino-acid supply, precursor assembly, membrane-linked transport, and structural incorporation. This selection gives M1 a concrete test case without imposing a universal Gram-negative/Gram-positive shortcut.

The choice does not identify a particular bacterial species or authorize assumptions about every other feature of its envelope. The profile must separately declare any cross-bridge residues, stem modifications, membrane topology, carrier and flippase machinery from evidence.

## Exact chemical identity boundary

The selected MurE substrate is **meso-2,6-diaminopimelate**, not D-aspartate and not a generic “diamino acid” pool.

The identity register records:
- PubChem CID 1549101 for meso-2,6-diaminopimelate (parent record C7H14N2O4).
- PubChem CID 5460329 for the dianionic species (C7H12N2O4, formal charge −2).

These are identity cross-checks, not permission to choose a runtime species by guesswork. Before production catalog insertion, the profile must pin one consistent ionic/speciation convention, exact stereochemistry, material ID/version, elemental composition, source evidence and compatible reaction participants. The mDAP source/synthesis route must also be finite and explicit.

## Required implementation gates

1. **Profile declaration:** encode the MurE diamino-acid choice as profile-owned configuration; do not place mDAP in universal engine defaults.
2. **Species closure:** pin exact mDAP species and all other MurE reaction participants under one consistent ionic convention.
3. **Supply closure:** provide an evidence-backed finite environmental acquisition or biosynthetic route to mDAP. D-aspartate cannot substitute.
4. **Reaction closure:** implement MurE only after the complete UDP-MurNAc-tripeptide context, ATP→ADP+Pi accounting, divalent-cation dependency, exact products and atom/charge balance are resolved.
5. **Downstream compatibility:** define MurF and the matching stem/cross-link architecture against the selected mDAP profile.
6. **Adaptive-resolution integration:** require molecular identity only at the MurE reaction boundary; preserve aggregate pools elsewhere when the transformation contracts permit it.
7. **Atomic pathway proof:** test finite source debit, intermediate/product credits, cofactor/energy effects, constituent conservation, stale revision rejection and rollback.

## Explicitly not authorized

- No particular named bacterial species is selected by this decision.
- No mDAP synthesis route, transporter, kinetic coefficient, source concentration or energetic cost is inferred.
- No D-aspartate-to-mDAP conversion is implied.
- No MurC–MurF reaction is executable merely because the chemotype is selected.
- No hidden UDP-MurNAc or other precursor seed may be introduced.
- No universal peptidoglycan requirement is imposed on other organism configurations.

## Next implementation increment

Close the profile-owned mDAP material identity and source/synthesis dependency manifest. Then implement the earliest fully balanced, evidence-backed D6 transaction that can be connected to finite inputs. Do not jump directly to MurE if its upstream precursor and mDAP supply contracts remain unresolved.

## Related records

- [M1 PG chemical identity register](M1-PG-CHEMICAL-IDENTITY-REGISTER.md)
- [D6 precursor implementation boundary](M1-D6-PEPTIDOGLYCAN-PRECURSOR-IMPLEMENTATION-BOUNDARY.md)
- [BCC141 D6 dependency/material closure audit](BALANCED-CLOSURE-CYCLE-141-D6-PRECURSOR-MATERIAL-AND-DEPENDENCY-CLOSURE-AUDIT.md)
- [Adaptive-resolution foundation plan](../ADAPTIVE-RESOLUTION-FOUNDATION-PLAN.md)


## BCC182 follow-through — identity closure, supply still open

The implementation now exposes the first profile's candidate mDAP species as ChEBI:57791 (meso-2,6-diaminopimelate dizwitterion; C7H14N2O4; charge 0) in `pg_chemistry.rs`. This is an exact catalog identity candidate, not a declaration of intracellular pH, abundance, finite stock or transport.

BCC182 adds exact ChEBI participant identities and balance regressions for DapD, DapC, DapE and DapF in the selected succinylase route. A profile target-demand regression now binds the mDAP material/version and route while keeping the quantitative amount unresolved. The route's finite source and catalytic dependencies remain open. In particular, no aspartate/pyruvate/succinyl-CoA source, quantitative ATP/NADPH budget, PLP state, DapE metal selection, enzyme capacity or executable transformation is inferred.
