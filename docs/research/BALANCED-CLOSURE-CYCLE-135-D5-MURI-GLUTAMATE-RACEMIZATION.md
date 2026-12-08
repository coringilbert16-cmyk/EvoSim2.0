# BCC135 — D5 MurI glutamate racemization vertical slice

**Date:** 2026-12-07  
**Status:** Public runtime vertical-slice regression implemented and CI verified; profile/source chemistry integration remains open.  
**Authority:** BCC25 PG precursor demand; BCC130 approved L-glutamate source direction; primary biochemical evidence for MurI.

## Route represented

The selected PG stem requires D-glutamate. Bacterial glutamate racemase (MurI/RacE; EC 5.1.1.3) catalyzes the reversible L-glutamate ⇌ D-glutamate interconversion without a cofactor. This makes L-glutamate a valid candidate precursor for the D-glutamate PG requirement, subject to the configured profile actually expressing a functional MurI-like realizer.

Evidence:
- Taal et al., *Acta Crystallographica D* (2004), PMID 15502318: Bacillus subtilis glutamate racemase catalyzes cofactor-independent L- to D-glutamate conversion.
- *Streptococcus mutans* MurI characterization (2019), PMCID PMC6927343: confirms cofactor-independent L/D glutamate interconversion and PG relevance.
- MurD uses D-glutamate in the next PG precursor-ligation step and consumes ATP for peptide-bond formation; that is a separate downstream operation, not part of this D5 racemization.

## Implemented vertical slice

The test profile defines:
- exact L-glutamate and D-glutamate material references with identical test-fixture elemental composition;
- profile-scoped D5 capability definition and approved response-law reference;
- a functional Fm06 realizer hosted by a resolved internal-assembly structure;
- one D5 transformation consuming L-glutamate from acquired-material inventory and crediting D-glutamate to product inventory;
- explicit C/H/N/O constituent balance and neutral ATP effect.

The public `SimulationState::commit_transformation` regression verifies the source inventory is debited, the D-form product is credited, the constituent ledger balances, and request/transaction/revision publish together. CI #47951534629 passed formatting, Clippy, all 351 workspace tests and GUI typecheck/build.

## Explicit boundaries

This is a D5 mechanism-level vertical slice, not closure of the complete M1 PG route. The test material formula/quantity, host-structure mass and expression abundance are synthetic fixtures. The actual aqueous glutamate protonation/speciation form, exact M1 material catalog version, selected organism profile, MurI realizer expression/renewal, response capacity and source acquisition cost remain to be configured from evidence. D-Glu incorporation into UDP-MurNAc precursor (MurD, ATP-dependent) remains a separate D6 precursor-synthesis operation. D-Ala and D-Asp racemization routes remain open.


## BCC136 companion route

The selected PG chemistry also requires D-aspartate for its L-Lys bridge. BCC136 implements the cofactor-independent RacD L-Asp→D-Asp processing step; the downstream ATP-dependent AslA ligation is separate D6 work. See [BCC136](BALANCED-CLOSURE-CYCLE-136-D5-RACD-ASPARTATE-RACEMIZATION.md).


## BCC137 connected-source regression

BCC137 connects this D5 MurI processing operation to a preceding D4 environmental L-glutamate acquisition in one public SimulationState run. The exact L-form credited by D4 is consumed by D5 in the next state revision; D-glutamate product and elemental balance are verified. See [BCC137](BALANCED-CLOSURE-CYCLE-137-SEQUENTIAL-D4-D5-GLUTAMATE-PATHWAY.md).
