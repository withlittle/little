---
title: Writing plugins
description: Write your first plugin, which opens links to other sites in a new tab, in Rust or Python, step by step.
---

# Writing plugins

This page writes a plugin, in Rust, that opens each link to another site
in a new tab. It turns

```html
<a href="https://google.com">Google</a>
```

into

```html
<a href="https://google.com" target="_blank" rel="noopener noreferrer">Google</a>
```

A [plugin](using-plugins.md) is a
[WebAssembly component](https://component-model.bytecodealliance.org/),
built for WASI 0.2, that exports the [hooks](../reference/plugin-hooks.md)
it needs from little's
[`wit/plugin.wit`](https://github.com/withlittle/little/blob/main/wit/plugin.wit).
This one needs only `content`, which little calls for each page once its
Markdown is written as HTML.

## Make a crate

You'll need [Rust](https://rustup.rs), with its `wasm32-wasip2` target,
which builds WebAssembly components:

```sh
rustup target add wasm32-wasip2
cargo new --lib links
```

Make the crate a `cdylib`, and add
[wit-bindgen](https://crates.io/crates/wit-bindgen), which writes the Rust
for the hooks, and [lol_html](https://crates.io/crates/lol_html), which
rewrites HTML:

```toml
# links/Cargo.toml
[package]
name = "links"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
lol_html = "3.0.1"
wit-bindgen = "0.62"
```

Copy little's
[`wit/plugin.wit`](https://github.com/withlittle/little/blob/main/wit/plugin.wit)
into the crate, as `links/wit/plugin.wit`.

## Write the hook

```rust
// links/src/lib.rs
wit_bindgen::generate!({
    path: "wit/plugin.wit",
    inline: "
        package my:links;

        world links {
            export little:plugin/content@0.2.1;
        }
    ",
});

use exports::little::plugin::content::Guest;
use lol_html::{RewriteStrSettings, element, rewrite_str};

struct Links;

impl Guest for Links {
    fn content(_page: String, html: String) -> Result<String, String> {
        let settings = RewriteStrSettings::new().append_element_content_handler(element!(
            "a[href^='http']",
            |link| {
                link.set_attribute("target", "_blank")?;
                link.set_attribute("rel", "noopener noreferrer")?;
                Ok(())
            }
        ));
        rewrite_str(&html, settings).map_err(|error| error.to_string())
    }
}

export!(Links);
```

- The plugin's world, `links`, names the hooks it exports from
  `little:plugin`, at version 0.2.1: here, only `content`.
- `generate!` writes a trait, `Guest`, for each hook, and `export!` exports
  the struct that implements them.
- [`content`](../reference/plugin-hooks.md#content) is given each page's
  file, like `docs/README.md`, and its HTML, and gives back the HTML the
  build goes on with: here, with a `target` and a `rel` on each link whose
  `href` starts with `http`, so a link within the site, like `/guide`, is
  left as it is.

## Build it

```sh
cd links
cargo build --release --target wasm32-wasip2
```

That builds the plugin, `target/wasm32-wasip2/release/links.wasm`: one
file, which runs wherever little does.

## Use it

Name it in a site's [`plugins`](using-plugins.md#naming-a-plugin), by its
path from the site's `little.yml`:

```yaml
# little.yml
plugins:
  links:
    wasm: ../links/target/wasm32-wasip2/release/links.wasm
```

Build the site, or [serve](../reference/commands.md#little-serve) it to
build it again each time you build the plugin. A page with

```markdown
Search with [Google](https://google.com), or read the [guide](guide.md).
```

now has

```html
<p>Search with <a href="https://google.com" target="_blank" rel="noopener noreferrer">Google</a>, or read the <a href="/guide">guide</a>.</p>
```

## The theme's links, too

`content` changes only a page's own content, which the theme gets as
`page.content`, not the links the theme writes around it, like the one to
the site's repository in the built-in theme's header. For those too,
export the [`html`](../reference/plugin-hooks.md#html) hook instead, which
is given each page's URL, like `/guide`, and its HTML, theme and all. In
`src/lib.rs`:

- export `little:plugin/html@0.2.1`
- `use exports::little::plugin::html::Guest`
- name the function `html`

## Settings, warnings, and files

- A plugin's [settings](using-plugins.md#naming-a-plugin) are given to
  its [`setup`](../reference/plugin-hooks.md#setup) hook, as JSON, before
  any other.
- To warn of something, like a link it can't rewrite, a plugin imports
  `warnings`, and calls [`warn`](../reference/plugin-hooks.md#every-hook).
  In Rust, a world that imports needs `generate_all`:

  ```rust
  wit_bindgen::generate!({
      path: "wit/plugin.wit",
      inline: "
          package my:links;

          world links {
              import little:plugin/warnings@0.2.1;
              export little:plugin/content@0.2.1;
          }
      ",
      generate_all,
  });

  use little::plugin::warnings::warn;
  ```

- A plugin can read the folders its `read` setting names, at their paths
  from the site's folder, like `std::fs::read_to_string("src/app.py")`,
  and nothing else in its [sandbox](using-plugins.md#the-sandbox).

## In Python

[componentize-py](https://github.com/bytecodealliance/componentize-py)
builds the same plugin from Python. Copy `plugin.wit` into a folder, beside
two files: `links.wit`, which names the plugin's world, and `app.py`, which
exports its hook:

```wit
// links.wit
package my:links;

world links {
    export little:plugin/content@0.2.1;
}
```

```python
# app.py
import re

from wit_world import exports

LINK = re.compile(r'<a ([^>]*href="https?://[^>]*)>')


class Content(exports.Content):
    def content(self, page: str, html: str) -> str:
        return LINK.sub(r'<a \1 target="_blank" rel="noopener noreferrer">', html)
```

Build it:

```sh
pip install componentize-py
componentize-py -d plugin.wit -d links.wit -w my:links/links componentize app -o links.wasm
```

- A hook raises `componentize_py_types.Err` for an error, and a plugin
  that imports `warnings` calls `wit_world.imports.warnings.warn`.
- Its regular expression finds links as Markdown writes them, where
  lol_html finds every `<a>`.
- It carries Python with it, so it's about 18 MB, rather than Rust's
  770 KB, and adds about a second to `little build`, rather than 60 ms.

## What's next

- [Plugin hooks](../reference/plugin-hooks.md) lists every hook, in the
  order little calls them, with what each is given and gives back.
- little's own plugins, in its
  [`plugins/`](https://github.com/withlittle/little/tree/main/plugins), are
  examples: `pydoc`, `rustdoc`, `jsdoc`, `godoc`, and `openapi` add an API
  reference with the [`files`](../reference/plugin-hooks.md#files) hook,
  and `jupyter`, `asciidoc`, `orgmode`, and `restructuredtext` read other
  formats with the [`formats`](../reference/plugin-hooks.md#formats) hook.
  `sitemap` and `llmstxt` note each page with the
  [`page`](../reference/plugin-hooks.md#page) hook, for the file each adds
  with [`destination`](../reference/plugin-hooks.md#destination).
  [`attributes`](attributes.md) does what this page's plugin does, for any
  element and attribute, with the
  [`html`](../reference/plugin-hooks.md#html) hook.
- A hook little adds raises the last number of `little:plugin`'s version,
  as `formats` made it 0.2.1, so a plugin built for 0.2.0 keeps working. A
  change that breaks plugins would make it 0.3.0, and each plugin would
  need building again, for 0.3.0, to load.
