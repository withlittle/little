---
title: little's own plugins
description: The plugins little is released with, for API references, pages in other formats, and files like a sitemap, and where to get each.
---

# little's own plugins

little is released with plugins of its own. Each one's page gives the URL
of its `.wasm` file, to [name in your site's `plugins`](using-plugins.md#naming-a-plugin).

## API references

| Plugin | Adds |
| --- | --- |
| [`pydoc`](pydoc.md) | a Python package's reference, from its docstrings |
| [`rustdoc`](rustdoc.md) | a Rust crate's, from its doc comments |
| [`godoc`](godoc.md) | a Go module's, from its doc comments |
| [`jsdoc`](jsdoc.md) | a JavaScript or TypeScript package's, from its doc comments |
| [`openapi`](openapi.md) | an HTTP API's, from its OpenAPI document |

## Pages in other formats

| Plugin | Reads |
| --- | --- |
| [`jupyter`](jupyter.ipynb) | Jupyter notebooks, `.ipynb` |
| [`asciidoc`](asciidoc.adoc) | AsciiDoc, `.adoc` or `.asciidoc` |
| [`orgmode`](org-mode.org) | Org mode, `.org` |
| [`restructuredtext`](restructuredtext.rst) | reStructuredText, `.rst` |

## Your site

| Plugin | Adds |
| --- | --- |
| [`sitemap`](sitemap.md) | a `sitemap.xml` of your site's pages, for search engines |
| [`llmstxt`](llms-txt.md) | an `llms.txt` of them, for AI agents |
| [`attributes`](attributes.md) | attributes to the elements a CSS selector matches, like `target="_blank"` to each link to another site |

## Releases

Each plugin's releases, among
[little's](https://github.com/withlittle/little/releases), list what
changed in each version, and the version of little's
[hooks](../reference/plugin-hooks.md) it's built for. Each carries a
`THIRD-PARTY-NOTICES.md`, with the licences of the crates it's built from.
To build one yourself, see its README, in
[`plugins/`](https://github.com/withlittle/little/tree/main/plugins).
