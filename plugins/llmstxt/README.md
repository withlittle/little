# llmstxt

A [plugin](../../docs/plugins/using-plugins.md) for little that writes a
site's [`llms.txt`](https://llmstxt.org/), for AI agents: the site's name,
what it's about, and a link to each of its pages, as Markdown, under the
part of the nav it's in. It reads the site's name, address, and nav with
little's [`site` hook](../../docs/reference/plugin-hooks.md#site), notes
each page with its
[`page` hook](../../docs/reference/plugin-hooks.md#page), and writes the
file with its
[`destination` hook](../../docs/reference/plugin-hooks.md#destination).
Why it's a plugin, and why its file is as it is, is in
[ADR 0100](../../decisions/0100-a-plugin-for-llms-txt.md).

## Building it

In a clone of little's repository:

```sh
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2 --manifest-path plugins/llmstxt/Cargo.toml
```

That builds
`plugins/llmstxt/target/wasm32-wasip2/release/little_llmstxt.wasm`,
about 345 KB, which a site can name where it is, or copy.

## Using it

[llms.txt](../../docs/plugins/llms-txt.md), in little's manual, says how a
site names it in its `plugins`, and what its file lists.

## Developing it

Its tests run without WebAssembly, as only its glue to little's
[`wit/plugin.wit`](../../wit/plugin.wit), at the end of `src/lib.rs`, needs
it:

```sh
cargo test --manifest-path plugins/llmstxt/Cargo.toml
cargo clippy --manifest-path plugins/llmstxt/Cargo.toml --all-targets --target wasm32-wasip2
```

- `src/lib.rs` — the file a build gathers, from the site's name, `url`,
  and nav, and each page's title, description, and Markdown, and the text
  it's written as; and its glue to little.
- `src/tests.rs` — its tests, of which pages the file lists, where, and how
  each is written.
