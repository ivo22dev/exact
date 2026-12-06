# Maintaining the Exact fork

`origin` points to `ivo22dev/exact`. `upstream` points to `expo/exact`. Fork `main` mirrors upstream with fast-forwards. Each topic has its own PR against fork `main`:

- `pr/windows` publishes as `origin/feat/windows-dev-support`.
- `pr/sqlite-powersync` publishes as `origin/pr/sqlite-powersync`.

Local apps use the `ivo/main` checkout. It merges the two topic branches with merge commits so either topic can be rebased and reviewed on its own.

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
```

Rebuild the local integration branch from the new `main`. Replay the integration-only guide after the merges:

```sh
guide=$(git log -1 --format=%H ivo/main -- FORK.md)
git switch -c ivo/rebuild main
git merge --no-ff pr/windows
git merge --no-ff pr/sqlite-powersync
git cherry-pick "$guide"
git branch -f ivo/main HEAD
git switch ivo/main
git branch -d ivo/rebuild
```

Restart the app suites from `ivo/main`.
