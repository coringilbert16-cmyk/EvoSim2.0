# BCC71 — Finite derived free-substrate concentration guards

## Implementation

The D1 free-substrate evidence layer now refuses to expose a non-finite derived molar concentration. The amount and volume inputs can each be finite and valid while their quotient overflows floating-point range; in that case `concentration_mol_per_m3()` returns `None` rather than exposing infinity to downstream evaluation.

The concentration-difference accessor also checks the derived result for finiteness. This is defensive numerical validation only; it does not change the physical meaning of the evidence or supply missing quantities.

## Tests added

- A finite, positive amount and finite, positive volume whose quotient overflows must produce no concentration value.
- An extreme but finite concentration remains representable through the paired-gradient accessor.

Tests are authored; they must be run through the local command center before this increment is considered verified.

## Explicit boundary

This increment does **not** derive external free substrate from BCC70's aqueous phase allocation. Total aqueous allocation is not assumed to be free or unbound. It also does not derive internal cytosol substrate from R6 or acquired-material inventory: those ownership records do not yet provide an approved, dedicated free-cytosol amount and compartment-volume mapping.

The next source increment must establish those authoritative mappings without inventing a free fraction, compartment volume, or transport law. Until then, the existing D1 evidence inputs remain explicitly supplied evidence, not automatically derived authoritative state.

## Verification

No compile or test result is claimed in this record. Run the full local verification after syncing this commit.
