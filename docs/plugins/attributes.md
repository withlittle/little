---
title: Attributes
description: Add attributes to the elements a CSS selector matches, like target="_blank" to each link to another site, with the attributes plugin.
---

# Attributes

`attributes`, one of [little's own plugins](using-plugins.md#littles-own-plugins),
adds attributes to the elements of each page that a CSS selector matches.
Name it in your site's [`plugins`](using-plugins.md#naming-a-plugin), with
its `rules`. This one opens each link to another site in a new tab:

```yaml
# little.yml
plugins:
  attributes:
    wasm: https://github.com/withlittle/little/releases/download/attributes-v0.1.0/little_attributes.wasm
    rules:
      - selector: a[href^="http"]
        attributes:
          target: _blank
          rel: noopener noreferrer
```

It turns

```html
<a href="https://google.com">Google</a>
```

into

```html
<a href="https://google.com" target="_blank" rel="noopener noreferrer">Google</a>
```

## Rules

Each rule has a `selector`, and the `attributes` to add to every element
it matches, by name:

```yaml
# little.yml
plugins:
  attributes:
    wasm: ./plugins/little_attributes.wasm
    rules:
      - selector: a[href^="http"]:not([href*="example.com"])
        attributes:
          target: _blank
          rel: noopener noreferrer
          class: external
      - selector: article img
        attributes:
          loading: lazy
```

A rule reads each page whole, as your theme writes it, so its selector can
name the theme's elements, like `article`, as well as those your Markdown
becomes. The first rule here leaves out the links that give your own
site's address.

An element's `class` and `rel` gain the words a rule has that they don't,
so `<a class="button">` becomes `<a class="button external">`. Any other
attribute the element has already is replaced. An element that more than
one rule matches gets each one's attributes, in the order you write the
rules.

## Selectors

A selector is made of these:

| Selector | Matches |
| -------- | ------- |
| `*` | any element |
| `a` | each `<a>` |
| `.note`, `#intro` | by class, or `id` |
| `[href]` | with an attribute |
| `[href="/"]` | whose attribute is a value |
| `[href^="http"]`, `[href$=".pdf"]`, `[href*="example"]` | whose attribute starts with, ends with, or has a value |
| `[rel~="nofollow"]`, `[lang\|="en"]` | whose attribute has a word, or starts with one before a `-` |
| `article a` | inside another |
| `ul > li` | directly inside another |
| `:first-child`, `:nth-child(2)` | by its place among its siblings |
| `:first-of-type`, `:nth-of-type(2)` | by its place among those like it |
| `:not(.plain)` | but those another selector matches |
| `h2, h3` | by either selector |
