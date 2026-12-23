# rustdoc-types Format Quirks

Non-derivable external facts about the nightly rustdoc JSON format
(`rustdoc-types` 0.61, format version 61) that cargo-brief's rendering depends on.

## Restricted visibility

Rustdoc JSON encodes the two restricted visibility forms differently
(spec `ai-docs/.old/spec/visibility.md`):

- `pub(super)` → `Restricted { parent: <module_id>, path: "super" }`
- `pub(in path)` → `Restricted { parent: <module_id>, path: "<full_path>" }`

`is_visible_from` in `src/model.rs` resolves visibility from the
`parent` module id and checks whether the observer path is
descendant-or-equal of that module; the `path` string is not used for
the check. Note the rendering consequence: `format_visibility` in
`src/render.rs` forwards the `path` verbatim, so `pub(super)` is printed
as `pub(in super)` rather than the canonical `pub(super)` spelling.

## Synthetic generics for `impl Trait`

The compiler desugars `impl Trait` in argument position into a synthetic
generic type parameter (`GenericParamDefKind::Type { is_synthetic: true }`)
plus a `Type::Generic(name)` use at each argument. Rendering reverses
this (`src/render.rs`):

- Synthetic parameters are skipped in the `<...>` generic parameter list.
- A registry maps synthetic parameter names to their bound strings, and
  arguments referencing them are re-sugared inline as
  `name: impl Bound1 + Bound2`.

## `$crate::` macro-hygiene prefixes

Types produced by macro expansion can carry a `$crate::` hygiene prefix
in their path string. `format_path` in `src/render.rs` strips a leading
`$crate::` before rendering, since the prefix is not valid in output
pseudo-Rust.

## Nightly `CfgTrace` raw attributes

Nightly rustdoc does not emit a structured `#[cfg(...)]` attribute for
feature gates; instead the raw attribute list contains a string of the
form `#[attr = CfgTrace([<pred>])]` (`Attribute::Other`). Parsing lives
in `src/cfg_parse.rs` (`parse_cfg_attribute` → `CfgPredicate` tree →
`reconstruct_cfg_attr`):

- Only `feature = "..."` predicates and their `all`/`any`/`not`
  compositions (plus non-feature predicates appearing in the same
  expression) round-trip into a reconstructed `#[cfg(...)]` line.
- **Fallback:** if the raw string cannot be parsed, rendering emits a
  `// cfg: #[attr = CfgTrace([...])]` comment instead of dropping the
  attribute or crashing.
- Annotations are informational only: `--no-feature-gates` suppresses
  them, and they never affect visibility filtering.
