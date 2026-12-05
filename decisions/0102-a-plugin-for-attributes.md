# 0102 — A plugin for attributes

- Status: accepted
- Date: 2026-12-05
- Amends: [0051](./0051-semantic-versioning-and-conventional-commits.md),
  [0071](./0071-ordering-and-naming-the-manuals-plugin-pages.md)

## Context
A site often wants its links to other sites to open in a new tab. Jekyll
has a plugin for that alone,
[jekyll-target-blank](https://github.com/keithmifsud/jekyll-target-blank),
which turns `<a href="https://google.com">` into
`<a href="https://google.com" target="_blank" rel="noopener noreferrer">`.
The manual's "Writing plugins" page writes the same plugin, as its
example.

The same need comes up for other elements: `loading="lazy"` on an image,
or an attribute a script the site adds looks for. A plugin's `html` hook
is given each page as the theme writes it
([0046](./0046-plugin-hooks.md)), and
[lol_html](https://crates.io/crates/lol_html), which little is built with
already, adds attributes to the elements a CSS selector matches.

## Options considered
- **In little, or in a plugin,** by the tests
  [0083](./0083-redirects-from-old-urls.md) lists: only some sites want
  it; a plugin can do it with the `html` hook; and nothing else in a build
  reads what it changes.
- **What it does:** open links to other sites in a new tab, as Jekyll's
  plugin does, which leaves each other attribute to a plugin of its own;
  or add any attributes to the elements a selector matches, which does
  that with a rule, and the rest with others.
- **Which hook:** `content`, which is given a page's own HTML, before the
  theme; or `html`, which is given the whole page, so a selector can name
  the theme's elements, like `article table`, and reach its links too.
- **A rule's attributes:** a list of `name` and `value`, or a mapping,
  which is shorter to write, and can't name one twice.
- **An attribute an element has already:** replaced, which loses a class
  the theme gave it; kept, which makes a rule do nothing there; or added
  to if its value is a list of words, as `class` and `rel` are, and
  replaced if it isn't.
- **Links to the site's own address,** which `a[href^="http"]` matches
  too: left out by the plugin, from `site.url`; or left to the selector,
  as `:not([href*="example.com"])` leaves them out, so the plugin has no
  view of which links a rule is for.
- **A selector lol_html can't read,** like one with `+`, `~`, or `:has()`:
  a warning, and a rule that's skipped; or a build that stops, and names
  it.
- **Its name:** for what it's first used for, like `links`; or
  `attributes`, for what it adds.

## Decision
- `plugins/attributes/` is the plugin, a crate, `little-attributes`, in
  its own Cargo workspace, which builds `little_attributes.wasm`:

  ```sh
  cargo build --release --target wasm32-wasip2 --manifest-path plugins/attributes/Cargo.toml
  ```

  It exports `setup` and `html`.
- Its one setting is `rules`, a list. Each rule has a `selector`, and
  `attributes`, a mapping of each attribute's name to its value:

  ```yaml
  plugins:
    attributes:
      wasm: ./plugins/little_attributes.wasm
      rules:
        - selector: a[href^="http"]
          attributes:
            target: _blank
            rel: noopener noreferrer
  ```

- In `setup`, it reads each selector. One lol_html can't read stops the
  build:
  ``plugin `attributes`'s `setup` hook failed: it can't read the selector `h2 + p`: Unsupported combinator `+` in selector.``
- In `html`, it adds each rule's attributes to every element of the page
  its selector matches, the 404 page's and a redirect's too, and gives
  back the page, otherwise as it was.
  - A `class` or a `rel` the element has gains each word of the rule's
    that it doesn't have. Any other attribute it has is replaced.
  - The rules apply in the order they're written, each to what the one
    before it left, so an element two rules match gets both's attributes.
- It doesn't read `site.url`: a selector says which links a rule is for.
- The manual names the plugin, with one rule, which opens its links to
  other sites in a new tab, and `.github/workflows/docs.yml` builds it.
  Its page, "Attributes", is `docs/plugins/attributes.md`, listed after
  "llms.txt" ([0071](./0071-ordering-and-naming-the-manuals-plugin-pages.md)).
- `attributes` is a scope for commits
  ([0051](./0051-semantic-versioning-and-conventional-commits.md)), and
  it's released from tags like `attributes-v0.1.0`
  ([0052](./0052-releasing-plugins-from-tags.md)).
- Its `about.toml` accepts BSD-3-Clause, lol_html's licence, and MPL-2.0,
  that of cssparser and selectors, which lol_html reads selectors with.
  little accepts both already
  ([0054](./0054-third-party-notices.md)).

## Consequences
- A site adds any attribute to any element from a few lines of
  `little.yml`, without a plugin for each. little, its theme, and
  `wit/plugin.wit` don't change.
- A rule can change the theme's elements, as well as a page's own. A
  theme that needs a class on an element writes it in its template, or
  styles the element as it is, rather than naming the plugin.
- Search indexes each page before `html`, and doesn't see what the plugin
  adds, which is only attributes.
- "Writing plugins" keeps its example, which shows how such a plugin is
  made, and points to this one.
- The plugin is about 570 KB.
