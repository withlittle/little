# attributes

A [plugin](../../docs/plugins/using-plugins.md) for little that adds
attributes to the elements of each page that a CSS selector matches, like
`target="_blank"` to each link to another site. It reads a site's rules
with little's [`setup` hook](../../docs/reference/plugin-hooks.md#setup),
and rewrites each page the theme writes with its
[`html` hook](../../docs/reference/plugin-hooks.md#html), with
[lol_html](https://crates.io/crates/lol_html). Why it's a plugin, and why
its rules are as they are, is in
[ADR 0102](../../decisions/0102-a-plugin-for-attributes.md).

## Building it

In a clone of little's repository:

```sh
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2 --manifest-path plugins/attributes/Cargo.toml
```

That builds
`plugins/attributes/target/wasm32-wasip2/release/little_attributes.wasm`,
about 570 KB, which a site can name where it is, or copy.

## Using it

[Attributes](../../docs/plugins/attributes.md), in little's manual, says
how a site names it in its `plugins`, and how to write its rules.

## Developing it

Its tests run without WebAssembly, as only its glue to little's
[`wit/plugin.wit`](../../wit/plugin.wit), at the end of `src/lib.rs`, needs
it:

```sh
cargo test --manifest-path plugins/attributes/Cargo.toml
cargo clippy --manifest-path plugins/attributes/Cargo.toml --all-targets --target wasm32-wasip2
```

- `src/lib.rs` — the rules it reads from its settings, how it adds each
  one's attributes to a page, and its glue to little.
- `src/tests.rs` — its tests, of which elements a rule changes, and what
  each attribute becomes.
