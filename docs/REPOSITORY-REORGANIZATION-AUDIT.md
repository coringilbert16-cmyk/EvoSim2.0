# Repository Reorganization — Baseline Audit

**Audit date:** 2026-12-12  
**Audit branch:** `chore/repository-reorganization`  
**Audit base:** `implementation/step-0-foundation` at `5398159f11e2c198c0e0fb16c0b447ce9e997282`  
**Scope:** Repository organization, documentation navigation, Git branch/PR hygiene, and development workflow only.

## Scope boundary

This audit and its follow-up work are limited to repository organization. No M1 or founder implementation, scientific decisions, biological requirements, renderer behavior, or milestone acceptance work is authorized by this branch. Existing M1/founder code, research, branches, and PR #119 are preserved and left untouched.

## 1. Baseline snapshot

| Item | Observed state |
|---|---|
| Default branch | `main` |
| Active implementation branch | `implementation/step-0-foundation` |
| Active implementation head | `5398159f11e2c198c0e0fb16c0b447ce9e997282` |
| Active branch CI | Latest observed run completed successfully |
| Tracked paths on active branch | 327 |
| Paths under `docs/` | 225 |
| Branches before this audit branch was created | 104 |
| Open pull requests | 1 (PR #119, draft) |
| Existing cleanup documentation | `docs/REPOSITORY-CLEANUP.md` |
| Existing cleanup branch | `cleanup/repository-simplification` |

The active branch's latest observed CI run is [48969663606](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48969663606), which completed successfully. This is a baseline observation, not a new test run performed by this reorganization branch.

## 2. Git branch inventory

The 104 pre-audit branches are heavily accumulated around completed or historical work. Prefix counts:

| Prefix | Count |
|---|---:|
| `m1/` | 51 |
| `implementation/` | 27 |
| `feature/` | 13 |
| `audit/` | 2 |
| `cleanup/` | 2 |
| `research/` | 2 |
| Other named prefixes | 6 |
| Unprefixed (`main`) | 1 |
| **Total** | **104** |

This inventory is classification evidence only. A branch name, age, or apparent similarity does not prove that its unique commits are merged or disposable. No branch is deleted, rewritten, or merged by this audit.

The existing `cleanup/repository-simplification` branch and `docs/REPOSITORY-CLEANUP.md` record are important prior work. Any new cleanup must build on that history rather than repeat or overwrite it.

## 3. Default branch and active branch relationship

The repository's default branch is `main`. The active implementation branch is substantially divergent from it:

- Compare status: `diverged`.
- Active implementation branch: 3,369 commits ahead of `main`.
- Active implementation branch: 44 commits behind `main`.
- The active branch tree contains 327 paths; the `main` tree contains 26 paths.

**Disposition:** Do not merge the active implementation branch into `main`, retarget large pull requests, or change the default branch as part of structural cleanup. First establish an explicit integration/release strategy and understand the 44 commits on `main` that are not in the active branch. No branch topology changes are included in this audit.

## 4. Open pull request inventory

Only PR #119 is currently open:

- Title: Add founder T0 structural baseline and authoritative renderer projection.
- State: open draft.
- Head: `implementation/step-0-foundation` at the audit base commit.
- Base: `main`.
- Changed files: 308.
- Additions/deletions: 97,142 / 54.
- GitHub reports the PR as not currently mergeable.

PR #119 is outside this reorganization's scope. It is not modified, reviewed, retargeted, merged, closed, or otherwise acted on here. Its size and base-branch divergence are recorded only as repository integration risks that need a separately authorized decision.

## 5. Current repository structure

The active branch already has the principal software areas:

- `crates/` — Rust simulation engine.
- `web/` — interactive GUI.
- `analysis/` — scientific analysis tools.
- `control-center/` — desktop/local workflow application.
- `docs/` — project specifications, records, research and guides.
- `.github/`, `.githooks/`, and `scripts/` — automation and developer workflow.

The repository therefore does not need a wholesale directory redesign. The clearest current imbalance is documentation density and navigation: 225 of 327 tracked paths are under `docs/`, while the code and application areas already have recognizable boundaries.

## 6. Existing documentation and cleanup assets

The repository already contains:
- `docs/README.md` — documentation authority map and navigation.
- `docs/DEVELOPMENT-ROADMAP.md` — implementation roadmap and checklist.
- `docs/DECISION-STATUS-REGISTER.md` — decision status index.
- `docs/TRACEABILITY-AND-SYNCHRONIZATION.md` — cross-artifact protocol.
- `docs/research/README.md` — research archive index.
- `docs/REPOSITORY-CLEANUP.md` — earlier cleanup record.

These should be reused. Do not create competing status registers, roadmaps, or duplicate research indexes.

## 7. Initial reorganization findings

1. **Do not rebuild the directory structure.** Preserve the existing Rust, web, analysis, and desktop application boundaries.
2. **Treat documentation navigation as the first structural target.** Review existing indexes and cleanup history before moving files.
3. **Treat Git branch retirement as a separate evidence-based pass.** Each candidate needs ancestry/merge and unique-commit checks.
4. **Keep `main` and the active implementation branch distinct until their divergence is understood.**
5. **Do not use PR #119 as a repository-cleanup vehicle.** Its scope is separate and explicitly excluded.
6. **Keep this reorganization on its own branch.** Do not commit cleanup changes onto the active implementation branch.

## 8. Work not performed

- No M1/founder code or documentation was edited.
- No scientific or implementation decision was changed.
- No existing branch was merged, deleted, or force-updated.
- No pull request was modified.
- No application or renderer files were moved.
- No production code was changed.

## 9. Next repository-only audit tasks

1. Inspect the existing cleanup branch and compare it with its recorded cleanup commits.
2. Inventory documentation by purpose and identify duplicate navigation/status surfaces without changing scientific content.
3. Complete branch ancestry and unique-commit classification, preserving all unique work.
4. Inspect CI, pull-request templates, hooks, and repository settings for workflow consistency.
5. Propose a minimal, staged cleanup plan before moving or deleting anything.

## 10. Prior cleanup branch relationship

The existing `cleanup/repository-simplification` branch is not a simple unmerged copy of the active branch. Comparing it to `implementation/step-0-foundation` reports a divergent history: 556 commits ahead and 9 behind, with 117 differing paths. Its recorded work includes test-module extraction, small duplication removal, documentation navigation consolidation, and runtime module decomposition.

**Disposition:** Preserve this branch and its record. Do not merge it wholesale into the active branch or delete it based on its name. Its completed work is already represented in later development history to some degree, but the divergent ancestry means each useful change must be verified against the current tree before any branch-retirement decision. This is a later repository-only task; no code from this branch is being cherry-picked or merged now.

## 11. Workflow configuration observations

The current CI workflow covers Rust formatting, Clippy, workspace tests, GUI build and browser tests. The PR template already enforces scientific traceability and cross-artifact reconciliation. These are useful existing controls and should be retained rather than replaced.

A future workflow-only review should check whether formatting is invoked in check-only mode, whether dependency installation is reproducible, and whether the PR template offers an appropriate explicit not-applicable path for purely administrative changes. No workflow or template changes are made in this baseline pass.

## 12. Exact duplicate branch tips

The full branch list contains 105 branches after creating this audit branch (104 pre-existing plus this branch), with 102 distinct head commit SHAs. Two groups of pre-existing branches point to exactly identical commits:

- `audit/dec04-balanced-closure-sync` and `audit/m1-integrated-closure-2026-12-04` share one head SHA.
- `m1/issue-88-compose-source-catalog`, `m1/issue-88-multi-material-fields`, and `m1/issue-88-source-class-metadata` share another head SHA.

Identical tips prove the branch contents/history are identical at their current heads; they do not by themselves prove that deleting a branch is operationally safe. These names are recorded for later PR/reference checks. No branches were deleted.


## 13. Documentation responsibility and overlap audit

The current documentation set already has distinct primary responsibilities:

| Document | Primary responsibility | Reorganization disposition |
|---|---|---|
| Root `README.md` | Public project overview, repository layout, quick start and brief status orientation | Keep concise; link to detailed authorities rather than reproducing their checklists. |
| `docs/README.md` | Documentation navigation and authority map | Retain as the single documentation landing page. |
| `docs/DECISION-STATUS-REGISTER.md` | Stable decision IDs and scientific/architectural status | Sole repository decision-status authority; do not create a parallel register. |
| `docs/DEVELOPMENT-ROADMAP.md` | Task-level progress, milestone gates and verification evidence | Sole project-level implementation checklist. |
| `docs/ADAPTIVE-RESOLUTION-FOUNDATION-PLAN.md` | Detailed plan and acceptance gates for adaptive-resolution work | Keep as a focused domain plan linked from the roadmap and guide. |
| `docs/TRACEABILITY-AND-SYNCHRONIZATION.md` | Required update/reconciliation procedure across board, register, roadmap, contracts, code and tests | Keep as the process authority. |
| `docs/ARCHITECTURE.md` | Software ownership boundaries and system-level architecture | Keep as the architecture overview; detailed contracts remain in their dedicated specifications. |
| `docs/research/README.md` | Index of chronological research and audit records | Keep as the sole research archive index. |
| `docs/REPOSITORY-CLEANUP.md` | Historical record of a previous structural cleanup | Preserve as history; do not repurpose as the current reorganization plan. |
| `docs/REPOSITORY-REORGANIZATION-AUDIT.md` | Evidence and decisions for this repository-only reorganization | Keep as the current audit record. |

### Findings

1. The root README and `docs/README.md` necessarily overlap in explaining where to start and where the main authorities live. This is acceptable if the root README remains a short orientation and the documentation guide remains the detailed navigation map.
2. The roadmap, decision register, traceability protocol and architecture document repeat some explanatory language about status and authority. The repetition is protective: each document explains how its own responsibility relates to the others. They are not competing authorities because their scopes are explicitly differentiated.
3. The research archive index correctly identifies BCC records as historical evidence, not a second roadmap or decision register. Its size is a consequence of preserving the research record; do not delete or bulk-move these files to make the directory appear smaller.
4. The prior cleanup record already documents a successful compact documentation landing page and research index. Repeating that consolidation would add churn without solving a demonstrated problem.
5. The root README contains a brief implementation-status summary. Because that summary can become stale, it should remain deliberately short and point readers to the roadmap and adaptive-resolution plan for authoritative detail.

### Minimal disposition

- No scientific specification, decision register, roadmap, architecture contract, or research record needs to be moved or rewritten for repository organization.
- Retain `docs/README.md` and `docs/research/README.md` as the only two navigation indexes for their respective scopes.
- Keep the root README as a lightweight entry point; do not expand it into a second documentation guide.
- Future documentation additions should be placed by responsibility and linked from the appropriate existing index. Do not create another general-purpose index.
- Treat any proposed removal or relocation of a scientific document as a separate content/traceability review, not routine cleanup.

**Stage 2 conclusion:** The documentation structure is already substantially consolidated. The safe action is to preserve its authority boundaries and improve only clearly stale or broken navigation when specifically verified. No scientific or M1/founder document was edited in this stage.


## 14. Duplicate-tip branch reference audit

The identical-tip groups identified above were checked against pull-request history:

| Branch group | Pull-request evidence | Finding |
|---|---|---|
| `audit/dec04-balanced-closure-sync` / `audit/m1-integrated-closure-2026-12-04` | PR #3 references the first branch. It is **closed but not merged** and its title explicitly says to preserve documentation content before deletion. No PR was found with the second branch as its head. | **Do not delete either branch.** PR #3 is a preservation warning, not a retirement approval. The two branches share a tip, but the unmerged PR's documentation disposition must be resolved independently. |
| `m1/issue-88-compose-source-catalog` / `m1/issue-88-multi-material-fields` / `m1/issue-88-source-class-metadata` | PR #90 references the first branch and is merged; PR #89 references the second and is merged; PR #91 references the third and is merged. | Their associated work has merged through the recorded PRs and all three branch tips are identical. They are **strong retirement candidates**, but deletion remains deferred until a final check for open issue references, protection rules and any non-PR operational use. |

The PR search is a reference check, not proof that every commit unique to a branch is present in the active implementation branch. Before deleting any candidate, compare its tip against the active implementation branch and confirm that all required changes are present there. Preserve GitHub's merged/closed PR records; deleting a branch must not delete or rewrite those records.

**Stage 3 interim conclusion:** One duplicate-tip group is explicitly marked for preservation by its closed, unmerged PR and must remain untouched. The three Issue #88 branch aliases have merged PR references and are plausible retirement candidates, but this audit does not delete them. No branch was deleted, merged or force-updated.


## 15. CI and contribution-workflow audit

### Existing controls

- CI runs on pushes to `main` and `implementation/**`, on pull requests, and by manual dispatch.
- Rust checks include formatting, Clippy with warnings denied, and the full workspace test suite.
- GUI checks include dependency installation, Playwright browser installation, TypeScript/Vite build, and browser smoke tests.
- Both jobs preserve diagnostic logs as short-retention workflow artifacts.
- The pre-commit hook formats Rust files and stages only Rust paths that were already staged before formatting.
- The pull-request template requires decision IDs, board references, cross-artifact review and exact verification evidence.

### Findings and recommended disposition

1. **CI formatting is currently a mutating check.** The workflow runs `cargo fmt --all`, which can rewrite files in the runner and then pass. Prefer `cargo fmt --all -- --check` so CI reports formatting drift without repairing it invisibly. The pre-commit hook can remain the local auto-format mechanism.
2. **The GUI has no npm lockfile.** `web/package-lock.json` is absent, so switching from `npm install` to `npm ci` is not currently valid. Reproducible dependency installation requires a deliberate lockfile decision and a committed lockfile; do not change the command alone.
3. **The shell scripts intentionally collect all diagnostics.** Their current pattern records each command's exit status and uploads logs even on failure. Preserve this behavior if the workflow is edited; a blanket `set -e` would stop early and reduce diagnostic coverage.
4. **The PR template is scientifically oriented.** For repository-only, documentation-only or administrative changes, add explicit `Not applicable — reason` entries rather than inventing scientific decision IDs or checking scientific artifacts as changed. A future template edit should make this path explicit while preserving the existing traceability gates for scientific/implementation changes.
5. **The pre-commit hook is a formatter, not a verifier.** This is consistent with the CI recommendation above: local commits may auto-format, while CI should check the committed result without mutation.
6. **No `.githooks/pre-push` hook was found at the audited path.** Do not infer that a pre-push hook is required; inspect repository configuration before adding one.

### Stage 4 disposition

The workflow is functional and already captures useful diagnostics. The safest immediate improvement is the non-mutating Rust formatting check. The missing npm lockfile means dependency reproducibility is a separate decision, not a one-line CI substitution. The PR-template N/A path is a small maintainability improvement, but should be implemented separately from scientific contract changes.

No workflow, hook, package manifest, lockfile, or PR-template file was changed during this audit.


## 16. PR #121 verification result

Workflow run [48971993208](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48971993208) completed with mixed results:

| Check | Result | Detail |
|---|---|---|
| GUI typecheck/build/browser tests | Passed | Job completed successfully. |
| Rust Clippy | Passed | Exit status 0. |
| Rust workspace tests | Passed | Exit status 0; 630 tests were run. |
| Rust formatting check | Failed | `cargo fmt --all -- --check` found existing formatting differences in `crates/evosim-core/src/aggregate_chemistry.rs`. |

The formatting failure is not caused by a source change in this PR: the reorganization branch changes no Rust files. Correcting the formatting would modify production Rust code and is outside the approved repository-organization scope. The check-only CI change is retained because it correctly exposes formatting drift instead of silently rewriting files in CI.

**Disposition:** PR #121 is not ready to merge while its required Rust job is failing. Keep it open and draft. The appropriate resolution is to handle the pre-existing Rust formatting drift in a separately scoped code-maintenance change, or explicitly decide how CI should treat pre-existing formatting debt. Do not broaden this reorganization PR into production code edits.

## 17. Issue #88 branch ancestry and protection check

All three Issue #88 branches were compared directly with `implementation/step-0-foundation`:

- `m1/issue-88-compose-source-catalog`
- `m1/issue-88-multi-material-fields`
- `m1/issue-88-source-class-metadata`

Each comparison reports the candidate branch is fully behind the active implementation branch, with no commits ahead. Their current tips are therefore already ancestors of the active branch, in addition to the corresponding PRs #89, #90 and #91 being merged.

The repository integration did not grant access to read branch-protection settings (GitHub returned 403 for the protection endpoint). Therefore branch protection cannot be confirmed from this audit connection. No branch deletion was attempted.

**Disposition:** The three branches are content/history-retired candidates: their tips are merged into the active implementation history and have no unique commits. They can be removed only after an authorized repository administrator confirms there is no branch protection or external automation/reference dependency. The December 4 audit branches remain preserved because PR #3 is closed unmerged and explicitly carries a preserve-before-delete warning.


## 18. Refreshed branch inventory and additional duplicate-tip warning

A refreshed GitHub branch-list snapshot returned 96 branches (the count differs from the earlier 105-branch baseline snapshot; treat these as time-specific inventories rather than assuming the list is static). No branch in the returned list had GitHub's legacy `protected` flag set. This does not rule out repository rulesets, which this connection cannot inspect.

The refreshed inventory identifies another identical-tip pair:

- `fix/m1-mreb-unresolved-t0`
- `fix/m1-structural-inventories-unresolved`

Both point to the same commit. However, the first branch is the head of open draft PR #120, “Keep M1 MReB scaffold composition unresolved.” This PR is active M1/founder work and is explicitly outside this repository reorganization. **Preserve both branches and do not modify PR #120.** Identical tips do not justify retiring a branch while an open PR references it.

The current branch snapshot also confirms that the Issue #88 aliases are unprotected according to the legacy branch flag, but repository ruleset access remains unavailable and no branch-deletion operation is available through the connected GitHub actions. No deletion was attempted.

**Branch hygiene rule reaffirmed:** do not retire branches referenced by open PRs, closed-unmerged preservation work, or unresolved external dependencies. For merged aliases, require ancestry confirmation and an administrator-level ruleset check before retirement.


## 19. Expanded branch inventory and PR-linked classification

A later branch-list snapshot returned **91 branches** (the earlier snapshot returned 96). Prefix counts in this snapshot:

| Prefix | Count |
|---|---:|
| `m1/` | 49 |
| `implementation/` | 24 |
| `feature/` | 7 |
| `cleanup/` | 2 |
| `fix/` | 2 |
| `bcc145/`, `chore/`, `design/`, `integration/`, `optimization/`, `research/` | 1 each |
| Unprefixed (`main`) | 1 |

There are **three open pull requests** in the repository snapshot:

- PR #119 — founder T0 baseline / renderer projection; head `implementation/step-0-foundation`. Out of scope; untouched.
- PR #120 — unresolved MReB scaffold composition; head `fix/m1-mreb-unresolved-t0`. Out of scope; untouched.
- PR #121 — repository organization; head `chore/repository-reorganization`.

The only duplicate-tip groups in this refreshed snapshot are the three Issue #88 aliases and the two MReB unresolved-fix branches. Both groups have already been dispositioned above.

### Additional PR-linked branch checks

| Branch | PR | PR state | Comparison with active implementation branch | Disposition |
|---|---:|---|---|---|
| `cleanup/pr3-documentation-salvage` | #75 | Merged | 3 commits ahead, 433 behind (diverged) | Preserve pending content-level verification; merge likely did not make the original head an ancestor. |
| `cleanup/repository-simplification` | #39 | Merged | 9 ahead, 556 behind (diverged) | Preserve pending content-level verification; historical cleanup work was merged to a different base and later work may not include all content. |
| `feature/adaptive-resolution-foundation` | #15 | Merged | 6 ahead, 879 behind (diverged) | Preserve pending content-level verification. |
| `implementation/bcc162-aggregate-chemical-effects` | #38 | Merged | 0 ahead, 501 behind | Historical branch tip is already an ancestor of the active implementation branch; candidate for retirement after ruleset/external-reference check. |
| `integration/bcc183-bcc187-foundation` | #77 | Merged | 28 ahead, 430 behind (diverged) | Preserve pending content-level verification. |
| `implementation/bcc161-aggregate-native-effects-ledgers` | No matching PR found by head search | 7 ahead, 792 behind (diverged) | Preserve; no PR evidence and unique commits remain. |

A merged PR does **not** automatically mean its source branch is redundant. Squash merges and changes merged through later branches can leave the original branch tip outside the active branch's ancestry. The diverged branches above must not be deleted until their unique commits and changed files are reconciled against the current tree and historical documentation.

### Current safe-retirement candidate set

- Issue #88 aliases: merged PRs #89–#91, identical tips, and their shared tip is an ancestor of the active implementation branch.
- `implementation/bcc162-aggregate-chemical-effects`: merged PR #38 and its tip is an ancestor of the active implementation branch.

These are candidates only. The connection cannot inspect repository rulesets and provides no branch-delete action, so no branch has been deleted. All other branches remain preserved pending a positive evidence-based disposition.


## 20. Content-level verification of PR #75 documentation salvage

PR #75 changed exactly three paths: `docs/README.md` and the two BCC21/BCC22 research records. Each of those three paths exists on the active implementation branch, and its current Git blob SHA exactly matches the corresponding PR #75 file blob. Thus the content introduced by PR #75 is present byte-for-byte in the active branch despite the original salvage branch's divergent commit ancestry.

**Disposition:** `cleanup/pr3-documentation-salvage` is now a verified content-redundant branch candidate. Keep the PR record and the active-branch files; the source branch itself can be retired after an administrator confirms ruleset/external-reference safety. No deletion was attempted.

PR #39's earlier cleanup branch is not yet content-verified. Its PR changed 15 paths, including substantial Rust module/test extraction as well as documentation. Because its head diverges from the active branch, ancestry alone cannot establish that all changes are present. Preserve `cleanup/repository-simplification` until a path-by-path blob/content reconciliation is complete. The same preserve-until-reconciled rule applies to the other merged-but-divergent branches listed in section 19.


## 21. Final scope correction: keep PR #121 repository-only

### Root README

Removed repeated Windows Control Center setup instructions. The root README now gives the launcher instructions once and delegates the detailed developer workflow to `docs/LOCAL-DEVELOPMENT-WINDOWS.md`. This is documentation-only; no startup behavior or application code changed.

### CI workflow

The initial PR changed `cargo fmt --all` to `cargo fmt --all -- --check`. That exposed pre-existing formatting differences in 47 Rust files, although Clippy and workspace tests passed and the GUI checks passed. Those files are outside this repository-only cleanup.

Rather than pull a broad Rust formatting change into this PR, the workflow file has been restored byte-for-byte to the base branch version. PR #121 therefore no longer changes CI behavior. This preserves the currently working workflow and leaves the formatting-policy question for a separately authorized task.

### Final boundary

PR #121 is limited to:
- the repository organization audit document;
- the documentation index link to that audit;
- the concise root README correction;
- the pull-request template's explicit N/A path for administrative/documentation-only changes.

No Rust source, GUI source, simulation behavior, scientific decision, renderer behavior, dependency manifests, or CI workflow changes are included. No additional cleanup work is proposed by this PR.


## 22. Final reorganization follow-up — 2026-12-12

### PR #121 disposition

PR #121, **Repository organization: documentation audit**, was merged into `implementation/step-0-foundation` after the latest CI run on its exact head completed successfully:

- GUI typecheck and build: passed.
- Rust engine checks: passed.
- Merged commit: `8f0a5e8f4e893c61fd33bd02a4c4d26b83d00300`.

This supersedes the earlier interim status in section 16, which records a failed run from an earlier PR revision. The later failed formatting experiment was reverted before the final successful run; the merged PR does not change the CI workflow. PR #119 and PR #120 were not modified.

### Refreshed branch disposition

The current branch listing contains 96 branches. The active implementation branch now includes the PR #121 merge commit. Fresh comparisons show:

| Branch | Commits ahead of active branch | Disposition |
|---|---:|---|
| `m1/issue-88-compose-source-catalog` | 0 | Merged PR #90; identical tip shared with #89/#91 aliases and already an ancestor of active branch. Retirement candidate. |
| `m1/issue-88-multi-material-fields` | 0 | Merged PR #89; same shared tip and ancestry. Retirement candidate. |
| `m1/issue-88-source-class-metadata` | 0 | Merged PR #91; same shared tip and ancestry. Retirement candidate. |
| `chore/repository-reorganization` | 17 | PR #121 merged; its four-file change is now in active branch. Retirement candidate after confirming no remaining external use. |
| `cleanup/repository-simplification` | 9 | Preserve: unique Rust module/test extraction and documentation commits remain to be reconciled. |
| `feature/adaptive-resolution-foundation` | 6 | Preserve: unique resolution implementation/documentation commits remain. |
| `integration/bcc183-bcc187-foundation` | 28 | Preserve: unique implementation and research commits remain. |
| `implementation/bcc161-aggregate-native-effects-ledgers` | 7 | Preserve: unique changes to Rust library/runtime/transaction files remain. |
| `implementation/bcc161-aggregate-partition-v1` | 75 | Preserve: substantial unique implementation history remains. |

The previously identified `cleanup/pr3-documentation-salvage` and `implementation/bcc162-aggregate-chemical-effects` branches are no longer present in the refreshed branch listing. Their merged PR records (#75 and #38) remain.

PR #3's December 4 preservation branches remain protected by the unmerged preservation warning. The two MReB fix branches remain because one is the head of open PR #120. PR #119 and #120 remain outside this cleanup.

The repository currently reports no legacy branch protection flags and no repository rulesets in the accessible ruleset listing. However, external automation/reference dependencies cannot be exhaustively ruled out. More importantly, the available GitHub actions do not expose a branch deletion operation. No branch deletion or force update was performed.

### Scripts, workflows, and generated-file audit

The active tree has one workflow: `.github/workflows/ci.yml`. It is actively used for Rust and GUI checks. No stale or duplicate workflow was identified.

The tracked scripts have identifiable callers or explicit standalone roles:

- Root `evosim.ps1` delegates to `scripts/evosim.ps1`.
- `START-CONTROL-CENTER.bat` invokes `scripts/start-control-center.ps1`.
- `web/package.json` invokes `web/scripts/build-wasm.mjs`, `smoke-wasm.mjs`, and `browser-smoke.mjs` through its build and browser-test scripts.
- `scripts/install-git-hooks.sh` is a standalone opt-in installer for the tracked `.githooks/pre-commit` hook.

No tracked build output, WASM binary, dependency directory, or generated test artifact was found in the active tree. The ignore rules keep `target/`, `web/node_modules/`, `web/dist/`, `web/public/evosim_core.wasm`, local artifacts, and Python caches out of version control.

Two existing workflow limitations were confirmed and intentionally left unchanged:
- `web/package-lock.json` is absent, so CI's `npm install` cannot be replaced with `npm ci` without a separate lockfile decision.
- CI's Rust formatting command remains the existing `cargo fmt --all`; changing its behavior would be a separate CI policy change. The earlier attempted change was fully reverted before PR #121 merged.

No scripts, workflows, build configuration, dependency manifests, or generated files were deleted or modified in this audit.

### Documentation consistency correction

The Windows development guide previously claimed that sync refuses to run on a dirty working tree. That no longer matched either implementation: both the PowerShell workflow and the Electron Control Center preserve tracked and untracked edits in a Git stash, perform a fast-forward-only update, and restore the edits. The guide now describes the actual behavior and updates its acceptance checklist accordingly.

### Final cleanup boundary

PR #121 is merged. The scripts/workflows/generated-file audit found no safe deletion to make. Unique historical branches remain preserved. The only identified branch-retirement candidates are the three Issue #88 aliases and the merged repository-reorganization branch, but branch deletion is unavailable through the connected GitHub actions. The remaining divergent branches require further content reconciliation before any retirement decision.

No M1/founder code, scientific decision, renderer behavior, or biological requirement was changed.
