# BCC62 — Revision-Pinned D1 Feasibility Evaluation Foundation

**Date:** 2026-12-05  
**Status:** Read-only evaluator source added; end-to-end eligibility and CI verification open  
**Scope:** Add conservative D1 feasibility classification without calculating transport rate or inventing a biological law.

## 1. Exact substrate versioning

Capability substrate acceptance now references a typed material identity **and version**, not an unversioned material ID. D1 compares the accepted material version against both external and internal free-substrate evidence. This prevents a similarly named but incompatible catalog revision from silently satisfying the capability definition.

## 2. Chemical-activity evidence

Added a profile-pinned external/internal chemical-activity gradient state. Activities are dimensionless and require separate provenance/status for both compartments. The D1 evaluator does not substitute concentration difference for chemical-activity difference.

Only Approved or Derived evidence is execution-ready. Provisional values remain present as evidence but cannot authorize D1 eligibility.

## 3. Read-only D1 evaluator

Added `D1EvaluationContext`, `D1EvaluationResult`, `D1EvaluationStatus`, `D1EvaluationReason` and `evaluate_d1`.

The context is pinned to a nonzero runtime state revision and carries the definition, instance, separate free-substrate states, chemical-activity evidence, membrane effective-area evidence and realizer condition. The evaluator classifies:
- **Blocked** for wrong machinery class, nonfunctional realizer, absent expression, unaccepted exact material/version, or non-inward chemical-activity gradient.
- **Unresolved** for missing/unapproved evidence, unresolved expression/substrate/activity/area/response-law inputs, or invalid revision.
- **Eligible** only when the full current prerequisite set is present and Approved/Derived.

Eligible means *eligible for a subsequent rate-evaluation step*, not that a transport rate has been calculated, material transferred, or D1 transaction committed. The evaluator is read-only and returns the source state revision so a later candidate/commit path can reject stale results.

## 4. Scientific and implementation limits

No response equation, turnover rate, membrane permeability, activity coefficient, transporter abundance, membrane area or glucose concentration is selected here. The response-law field remains a versioned reference; an executable sourced response-law implementation and supported-domain validation are still required before any transport amount can be calculated. No inventory is duplicated: free-substrate state remains an evidence/state view, not an additional stock ledger.

## 5. Tests and verification

Focused tests cover revision-pinned unresolved results, wrong-class blocking, free-substrate compartment separation and exact material-version mismatch. Tests are authored but unverified. GitHub Actions continues to terminate both jobs before runner allocation (zero steps, runner ID 0, no artifacts). No compile, clippy or test pass is claimed.

## 6. Next boundary

1. Establish profile/genome ownership and bind capability definition versions to the configured founder profile.
2. Resolve external free glucose from patch inventory plus material-property and aqueous-phase evidence without double counting.
3. Resolve internal free glucose from organism compartment and volume evidence.
4. Source and implement the supported D1 activity/response law and membrane-area model.
5. Verify evaluator behavior, then connect Eligible results to BCC53 candidate accounting and BCC51/BCC52 atomic publication with stale-revision rejection.

D1 remains non-executing; M1 viability remains unproven.
