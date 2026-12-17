# Exact 3 extensions

Keep main at Expo's revision. Develop on ivo/main. The legacy/exact2 branches
are historical references; no part of the build needs a second checkout.

## Development

Build exact-cli, contract and exact-windows into the same binary directory.
Run exact dev windows in an app directory. --once compiles a plan without
opening it. W starts a Windows preview in an interactive dev session; w
still opens the browser. A successful rebuild replaces the child process,
so in-memory state is reset. The last preview survives compiler errors.
The a key starts the Bun Android selector, builds an app-drop APK, installs
it and launches it. ANDROID_SERIAL bypasses selection. Requires the Android
build prerequisites, sh, adb and a source checkout.

## Reporting

Set EXACT_TEST_REPORT to an appendable JSONL path before exact test.
Each case records timings, assertions that failed, input journal lines,
session close messages and checkpoint. This is the engine's journal, not a
browser console capture. The Rust web bake emits DataSource::take_logs on
stderr for fresh queries only (64 KiB per call); snapshots do not execute
the provider in the browser.

## Application SQLite

The engine store owns its file format. Do not open its files directly.
The web SDK publishes the optional worker with the app's owned sources.
Example app.json fields:

    "app": { "id": "dev.example.notes", "name": "Notes" },
    "modules": ["app-sources"],
    "web_source_worker": "exact-powersync.mjs",
    "grants": ["sqlite.open app:/data/notes.db"]

In modules/web/index.mjs import { sqlite } from './exact-storage.mjs'.
Pass { sqlite } to the driver. Keep one owner for each open database.
A second source can await sqlite.reuseOpen(path, commands, transaction):
commands carry kind ('query' or 'execute'), sql and params. An undefined
return means there is no live owner. Borrowers wait during a transaction.
Close the handle, then call sqlite.dispose() when the session ends.
The SDK reserves exact-storage.mjs, exact-powersync.mjs and exact-sqlite/.
Regenerate the pinned web artifacts with web/powersync/build.sh.

Native Rust data providers can depend on store/powersync by path. Open
exact_powersync::Database::open(private_data_directory, &grants, path)
once for the provider session and borrow connection() for SQL operations.
Pass grants from the trusted manifest, not from an incoming query.
Use a simple filename below app:/data/ on both platforms. No extension
is registered on the engine's other connections. On Windows set
LIBCLANG_PATH for the PowerSync build.

The app still supplies its source handlers and sync credentials. Neither
the browser worker nor the Rust helper exposes a global TS storage API.
