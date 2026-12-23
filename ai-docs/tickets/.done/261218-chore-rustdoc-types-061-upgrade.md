---
title: "Upgrade rustdoc-types 0.57.3 -> 0.61 (rustdoc format version 61 alignment)"
completed: 2026-12-19
---

# Upgrade rustdoc-types 0.57.3 -> 0.61 (rustdoc format version 61 alignment)

## Background

cargo-brief pins `rustdoc-types = "0.57"` (locked 0.57.3), but the current
nightly toolchain emits rustdoc JSON at `format_version: 61` — including the
`rust-docs-json` component's sysroot files. Today this works only by accident:
serde ignores unknown fields, so the older parser silently drops the new
`stability`/`const_stability`/`default_unstable` data. Verified
2026-12-18: 0.57.3 parses sysroot `std.json` (fmt 61) without error.

Aligning the parser removes the silent data loss and unlocks the structured
stability fields.

## Breaking changes 0.57.3 -> 0.61.0 (per upstream CHANGELOG)

All additive — no enum variant changes, no renames:

- **0.58**: `Item::stability: Option<Box<Stability>>` (fmt 58)
- **0.59**: `Item::const_stability: Option<Box<Stability>>` (fmt 59)
- **0.60**: `default_unstable: Option<Box<ProvidedDefaultUnstable>>` on
  `Function`, `ItemEnum::AssocConst`, `ItemEnum::AssocType` (fmt 60)
- **0.61**: non-self-describing `Stability` support (fmt 61, no schema change)

New types: `Stability`, `StabilityLevel`, `ProvidedDefaultUnstable`.
MSRV: Rust 1.85.0 (unchanged from 0.57.4).

## Verified upgrade recipe (empirically tested 2026-12-18, changes reverted)

1. `Cargo.toml`: `rustdoc-types = "0.61"`; `cargo update -p rustdoc-types`.
2. Fix 6 exhaustive-pattern compile errors (E0027, missing
   `default_unstable`) by adding `..`:
   - `src/render.rs` ~1652: `ItemEnum::AssocType { generics, bounds, type_ }`
     (trait-item render)
   - `src/render.rs` ~1673: `ItemEnum::AssocConst { type_, value }` (trait assoc const)
   - `src/render.rs` ~1845: `ItemEnum::AssocType { generics, bounds, type_ }`
   - `src/render.rs` ~1863: `ItemEnum::AssocConst { type_, value }`
   - `src/search.rs` ~1257: `ItemEnum::AssocConst` in `(LeafKind::AssocConst, _)` arm
   - `src/search.rs` ~1498: `ItemEnum::AssocConst` in `render_assoc_const_leaf`
3. Full test suite: **488 passed, 0 failed** with the bump applied.

## Compatibility findings (verified)

- **Old JSON + new crate is safe**: std.json with all 47,826 stability-related
  keys stripped and `format_version` set to 57 parses cleanly under 0.61 —
  serde tolerates the missing `Option` fields. No cache invalidation needed.
- **Bincode cache**: struct layout changed, so pre-bump `.bin` sidecars will
  fail to deserialize; the existing code already falls through to JSON reparse
  and regenerates. Graceful.
- **Version skew guard (optional, consider in same PR)**: warn or bail when
  `krate.format_version != rustdoc_types::FORMAT_VERSION`, to replace the
  current silent tolerance with an actionable message.

## Out of scope (follow-ups)

- Surfacing `Item::stability` / `const_stability` in output (structured
  feature gates; largely std-specific).
- Rendering `default_unstable` for trait default items.

## Success criteria

- `cargo test` green with `rustdoc-types` 0.61 in the lockfile.
- No silent field drops: fmt-61 JSON fields deserialize into the model
  (spot-check a std item's `stability` value after parsing).

## Phases

### Phase 1: Upgrade rustdoc-types to 0.61

Implemented per the verified recipe and compatibility findings above.

### Result (f27fd27) - 2026-12-19

Implemented per the verified recipe with no deviations:

- `Cargo.toml` bumped to `rustdoc-types = "0.61"`; lockfile resolved to
  0.61.0 via `cargo update -p rustdoc-types --offline`.
- Added `..` to the 6 exhaustive `AssocType`/`AssocConst` patterns
  (4 in `src/render.rs`, 2 in `src/search.rs`) made non-exhaustive by the
  new `default_unstable` field.
- Optional skew guard included as **warn-only** (user choice): stderr
  warning in `parse_rustdoc_json()` when `format_version` differs from
  `rustdoc_types::FORMAT_VERSION`; parsing continues. Hard bail rejected
  because old cached JSON is safe under the new parser.

Verification:

- `cargo test`: 523 passed, 0 failed across 8 suites (ticket estimated
  ~488; suite has since grown). Clippy clean on touched code.
- Spot-check: nightly sysroot `std.json` (fmt 61) parses under 0.61;
  7,559 items carry `stability` (sample: `feature="partialeq_path"`,
  `level=Stable { since: Some("1.6.0") }`) that 0.57.3 silently dropped.

Key findings confirmed: old-format JSON parses cleanly under 0.61
(missing `Option` fields tolerated, no cache invalidation needed);
pre-bump bincode sidecars fail deserialization and fall through to JSON
reparse as expected.

Normalized to v0053 ticket conventions during PR #6 integration (removed
duplicate `status:` frontmatter, added `## Phases` / `### Phase 1`, and
replaced literal `HEAD` with PR #6 commit `f27fd27`).
