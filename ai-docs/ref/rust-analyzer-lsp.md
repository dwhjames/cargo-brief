# rust-analyzer LSP Reference

Non-derivable external facts about driving rust-analyzer over LSP from
the cargo-brief daemon (`src/lsp/daemon.rs`, `src/lsp/query.rs`).

## Progress reporting and readiness

- The daemon declares `"window": { "workDoneProgress": true }` in the
  LSP `initialize` capabilities; without it rust-analyzer does not send
  `$/progress` notifications and readiness cannot be tracked this way.
- Readiness is a state machine over `$/progress` notifications
  (`RaStatus` in `src/lsp/protocol.rs`):
  `Initializing` → `Indexing` (first progress `begin` seen) → `Ready`
  (all progress tokens cleared).
- **5s settle period:** rust-analyzer startup is multi-phase — progress
  can clear and then restart. After a transition to `Ready` the daemon
  keeps draining notifications for `SETTLE_MS` (5000ms); new progress
  activity flips the status back to `Indexing` and resets the settle
  timer. Only a `Ready` that persists for the full settle period counts.
- **10s no-progress fallback:** if no `$/progress` notification ever
  arrives and uptime exceeds `NO_PROGRESS_FALLBACK_SECS` (10s), the
  status advances to `Ready` automatically (covers rust-analyzer
  versions/configurations that emit no progress).

## Call hierarchy opaque data

- `CallHierarchyItem.data` is an **opaque JSON blob owned by
  rust-analyzer**: it must be round-tripped verbatim into subsequent
  `callHierarchy/incomingCalls` / `outgoingCalls` requests. The daemon
  therefore passes call hierarchy items through as `serde_json::Value`
  (`prepare_call_hierarchy` in `src/lsp/query.rs`) and never deserializes
  them into a typed struct — dropping or reshaping `data` breaks the
  follow-up calls.

## Windows status

- The Windows IPC (`src/lsp/ipc/windows.rs`, atomic-rename files) and
  process (`src/lsp/process/windows.rs`) modules are fully implemented
  in source but have **not been tested on an actual Windows system**;
  runtime behavior on Windows is unverified. Unix is the only platform
  with confirmed end-to-end functionality.
