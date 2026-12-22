# crates.io API Reference

Non-derivable external facts about the crates.io REST API as used by
cargo-brief's remote (`-C`) mode. Implementation: `fetch_crates_io_api`,
`fetch_resolved_version`, and `parse_crate_spec` in `src/remote.rs`.

## Endpoint

- `GET https://crates.io/api/v1/crates/{name}` — the only index queried.
  Private registries are unsupported: the endpoint is hardcoded to
  crates.io and a crate spec carries no registry/index selector.
- A `User-Agent` header is sent (`cargo-brief (https://github.com/kang-sw/cargo-brief)`),
  as crates.io requires one.

## Version selection

- **Yanked versions are never selected.** `find_matching_version` skips
  entries whose `yanked` flag is true and picks the newest remaining
  version matching the requirement.
- Crate spec syntax (`parse_crate_spec`):
  - Bare name (`serde`) → version requirement `*` → latest non-yanked.
  - One or two numeric components (`tokio@1`, `tokio@1.0`) → passed
    through verbatim as a SemVer range (`^1`, `^1.0`).
  - Three numeric components (`serde@1.0.200`) → exact pin `=1.0.200`.
    Exact specs skip the network entirely.

## Feature graph

- The feature map for a version is built by **merging `features` and
  `features2`** from the API response (`extract_features_from_api_response`).
  `features2` carries weak-dependency (`dep:`) aliases that do not appear
  in `features`; without the merge those aliases would be silently absent.

## Cache TTLs

- **Version cache — 24h TTL.** API responses are cached at
  `versions/{name}.json` under the cache dir and reused while younger
  than 24 hours (by file mtime, `read_version_cache`).
- **rustdoc JSON — no TTL.** `target/doc/{lib_target}.json` is reused
  indefinitely; it is invalidated only by `cargo brief clean`.
- **Bincode parse cache — mtime-based.** The `.bin` sidecar next to a
  `.json` is reused only while it is newer than the `.json`; otherwise
  the JSON is re-parsed and the sidecar regenerated.

Cache root priority: `$CARGO_BRIEF_CACHE_DIR` >
`$XDG_CACHE_HOME/cargo-brief/crates` > `$HOME/.cache/cargo-brief/crates`.

## Offline fallback

- API failure with a stale (≥24h) version cache: the stale cache is used
  with a stderr warning (`Warning: using stale version cache for ...`).
- API failure with no cache: version resolution fails with a message
  suggesting an exact version pin or checking the connection. Exact pins
  (`=x.y.z`) never need the network.
- Feature-graph fetch failure degrades gracefully: feature-gate
  annotations are omitted and `-F` pre-validation is skipped (raw feature
  names are forwarded to cargo). The remote `features` subcommand is the
  exception — the graph is its only output, so it errors.
