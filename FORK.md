# Maintaining the Exact fork

`origin` points to `ivo22dev/exact`. `upstream` points to `expo/exact`. Fork `main` mirrors upstream with fast-forwards. Each topic has its own PR against fork `main`:

- `pr/windows` publishes as `origin/feat/windows-dev-support`.
- `pr/sqlite-powersync` publishes as `origin/pr/sqlite-powersync`.
- `pr/sqlite-shared-connection` publishes as `origin/pr/sqlite-shared-connection`.
- `pr/web-take-logs` publishes as `origin/pr/web-take-logs`.
- `pr/test-report` publishes as `origin/pr/test-report`. It is checked out in the `../exact-sdk-take-logs` worktree, so rebase it there.

Local apps use the `ivo/main` checkout. It merges the topic branches with merge commits so each topic can be rebased and reviewed on its own.

## Refresh from upstream

Stop builds that use this checkout. Fetch both remotes, switch to `main`, and fast-forward it:

```sh
git fetch origin
git fetch upstream
git switch main
git merge --ff-only upstream/main
git push origin main
```

Rebase each topic onto `main`, resolve conflicts, and rerun its tests. Publish the rebases to the existing PR heads:

```sh
git switch pr/windows
git rebase main
git push --force-with-lease origin HEAD:feat/windows-dev-support

git switch pr/sqlite-powersync
git rebase main
git push --force-with-lease origin HEAD:pr/sqlite-powersync

git switch pr/sqlite-shared-connection
git rebase main
git push --force-with-lease origin HEAD:pr/sqlite-shared-connection

git switch pr/web-take-logs
git rebase main
git push --force-with-lease origin HEAD:pr/web-take-logs

# In ../exact-sdk-take-logs:
git rebase main
git push --force-with-lease origin HEAD:pr/test-report
```

Rebuild the local integration branch from the new `main`. Replay the integration-only guide after the merges:

```sh
guide=$(git log -1 --format=%H ivo/main -- FORK.md)
git switch -c ivo/rebuild main
git merge --no-ff pr/windows
git merge --no-ff pr/sqlite-powersync
git merge --no-ff pr/sqlite-shared-connection
git merge --no-ff pr/web-take-logs
git merge --no-ff pr/test-report
git cherry-pick "$guide"
git branch -f ivo/main HEAD
git switch ivo/main
git branch -d ivo/rebuild
```

Merging `pr/sqlite-shared-connection` after `pr/sqlite-powersync` conflicts in the authorizer in `host/web/storage-worker.js`. Keep both rules: the PowerSync virtual-table check, the portable `SAVEPOINT` refusal, and `!powersyncEnabled` on the transaction refusal.

The PowerSync tests (`cargo test --features powersync` in `vendor/ibex/crates/ibex2-sqlite`) need libclang. Set `LIBCLANG_PATH` to `E:\exact-cache\libclang`.

Restart the app suites from `ivo/main`.
