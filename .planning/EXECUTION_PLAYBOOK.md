# Agent execution playbook

## Concurrency and resource budget

The baseline host has 6 CPUs and 5.8 GiB RAM, with only about 3 GiB available at initial inspection. Hard local policy: one Cargo compilation at a time, `-j 2`; no simultaneous full-workspace builds or duplicate target trees. Keep no more than 3 implementation agents editing/building concurrently (recommend 2 until memory is measured). 4–6 active roles may include independent research/review with zero builds. Re-evaluate only after a measured build's peak RSS and disk use.

## Worktrees and ownership

1. Agent 00 owns `main`, root `Cargo.toml`, `Cargo.lock`, shared contracts, CI, integrations and release metadata.
2. Create one named worktree per active implementation task after its dependencies/contracts are committed (`tools.opencode.worktree_create`); create task branch. Never let two agents own one path.
3. Agent task must list concrete `owned_paths`; no path outside it may be changed without an explicit handoff.
4. Do not use shared worktree working directories for concurrent Cargo builds; lockfile/manifest edits flow through Agent 00 in sequence.
5. Require small commits and a report: changes, commands/results, limitations, known issues, contract proposals.
6. Integration owner reviews diff, runs targeted test serially, integrates, then runs affected crate tests and after a milestone full workspace tests.
7. Reviewer receives task diff and contracts, not authorship assumptions. Do not mark verified until reviewer and evidence exist.

## Ready queue policy

- Start `DISC-01`, `DISC-02` (manifest/build), `FOUND-01` first. Numerical code depends on common types contract; UI may prepare visual spec independently but should not build a second scaffold.
- After `FOUND-01` commit, parallelize `FOUND-02` integrator, `FOUND-04` runtime, `FOUND-05` persistence, and independent `VERIFY-01` mathematical review only if source paths/contracts don't overlap. Limit code agents as above.
- UI starts when snapshots/runtime schema committed. Analysis adapter starts with observation contract; it must not invent alternate series formats.
- Do not allow physics expansion while pendulum vertical slice is unfinished, except research/reference tests.

## Integration sequence

1. Read current state, task status, git diff and worktree list.
2. Verify dependency task IDs completed/reviewed.
3. Check named path ownership and contract/API diffs.
4. Run fmt and one targeted build/test (`-j 2`); review numerical tests independently.
5. Integrate one task via commit/cherry-pick/merge only; no bulk unreviewed merge.
6. Update task status/report/STATE/NIGHTLY_REPORT in integration commit.
7. Immediately dispatch next ready task and keep working on nonoverlapping integration/documentation/review.

## Error and blocker policy

After 2 attempts at the same failure, change strategy. Missing OS packages cannot be installed without elevated privileges; capture the exact error and continue headless tests or other work. A failed dependency/network operation is not permission to weaken correctness gates.

## Nightly report format

Append timestamp, task IDs, commits, actual commands and outcomes, physics/reviewer findings, unresolved blockers, and the next 3 ready tasks. Mark every unsupported claim NOT TESTED.
