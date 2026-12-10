# BCC184 — first-profile DapE catalytic metal identity decision

Date: 2026-12-10  
Status: Zn2+ identity selected for the first profile; occupancy and pool remain unresolved  
Scope: first-profile mDAP succinylase route

## Decision

The first M1 profile selects **zinc(2+)** as the retained catalytic metal identity for the DapE N-succinyl-LL-DAP desuccinylase function:

- ChEBI:29105 — zinc(2+)
- Formula: Zn
- Formal charge: +2
- Material ID: `material:chebi-29105-zinc-2-plus`

This is a profile-specific reference choice, not a claim that Zn2+ is universally optimal for all DapE homologues. Co2+ remains a valid alternative-profile metal and may produce higher measured activity in some characterized enzymes.

## Evidence and rationale

- Reviewed E. coli DapE (UniProt P0AED7) annotates both Zn2+ and Co2+ as cofactors and reports two metal ions per subunit: https://www.uniprot.org/uniprotkb/P0AED7/entry
- M. tuberculosis DapE was found to contain approximately 0.8 tightly bound Zn2+ per monomer; chelation removed detectable zinc and abolished activity: https://pmc.ncbi.nlm.nih.gov/articles/PMC4791643/
- E. coli DapE activity can be restored by either Co2+ or Zn2+, with similar apparent affinities; the cobalt-loaded enzyme was 2.2-fold more active in that assay: https://pubmed.ncbi.nlm.nih.gov/3276674/
- H. influenzae DapE is metal-dependent; Co2+ substitution yielded 25% greater activity than Zn2+ in one characterized preparation, and its metal-site stoichiometry/affinity is not simply equivalent across both sites: https://pubmed.ncbi.nlm.nih.gov/12962500/

**Why Zn2+ for the first profile:** it is a documented native/tightly bound catalytic metal across multiple DapE homologues and is the reviewed E. coli DapE annotation's canonical first-listed metal. Co2+ is retained as an alternative rather than mixed into the first profile. The choice does not claim superior catalytic rate in every organism.

## Implementation

- `pg_chemistry.rs` registers exact ChEBI:29105 zinc(2+) and a versioned catalog extension with duplicate rejection.
- `target_demand.rs` adds the profile-owned `PeptidoglycanDapEMetalCofactor` slot.
- The profile target-demand regression selects `cofactor:zn2+`, binds exact material version 1, and validates it against the run-pinned catalog.

## Explicitly unresolved

1. Number of metal ions/occupancy per DapE active site or subunit. Literature reports mono- and dinuclear states; do not infer two Zn2+ from one species annotation.
2. Quantitative Zn2+ reserve, intracellular pool, T0 seeding, environmental source, transport and replenishment.
3. Whether the first profile's selected DapE realizer has the same metal-site architecture as any one characterized species.
4. DapE abundance, turnover, operating conditions and catalytic capacity.
5. Finite L-aspartate, pyruvate, succinyl-CoA, ATP and NADPH source/energy budgets and executable D6 transactions.

No metal amount, enzyme occupancy, reaction execution or M1 viability is claimed.
