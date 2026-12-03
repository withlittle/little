---
title: llms.txt
description: Write an llms.txt of your site's pages, each as Markdown, for AI agents, with the llmstxt plugin.
---

# llms.txt

`llmstxt`, one of [little's own plugins](using-plugins.md#littles-own-plugins),
writes an [`llms.txt`](https://llmstxt.org/) at the root of your site, for
AI agents: a link to each page,
[as Markdown](../writing/pages-and-files.md#a-pages-file). Name it in your
site's [`plugins`](using-plugins.md#naming-a-plugin), and set the site's
`name`, which the file opens with, and its
[`url`](../getting-started/publishing.md#choosing-the-sites-url), which
every address starts with:

```yaml
# little.yml
site:
  name: My Project
  description: Docs that just work.
  url: https://example.com/docs
plugins:
  llmstxt:
    wasm: https://github.com/withlittle/little/releases/download/llmstxt-v0.1.0/little_llmstxt.wasm
```

It has no settings.

## What it lists

```markdown
# My Project

> Docs that just work.

- [My Project](https://example.com/docs/README.md)

## Guide

- [Install](https://example.com/docs/guide/install.md): Install it on macOS, Linux, or Windows.
- [Analysis](https://example.com/docs/guide/analysis.md)

## Optional

- [Changes](https://example.com/docs/changes.md)
```

The file opens with the site's `name`, and its `description`, if it has
one. Each page is then a link to it as Markdown, by its title, with its
[`description`](../writing/frontmatter.md), if it has one. That's every
page, whatever it's built from, like a notebook, or a page
[a plugin adds](using-plugins.md#pages-and-files), but the
[404 page](../getting-started/publishing.md#a-404-page),
[redirects](../writing/pages-and-files.md#redirects), and a page whose
[`source`](../writing/pages-and-files.md#a-pages-file) is off.

The pages follow your [nav](../writing/navigation.md). Each entry at its
top with others under it is a heading, over every page under it, and a
page at its top is in the list before the first heading. A page is listed
once, where the nav first has it. The pages the nav leaves out are last,
under "Optional", which tells an agent it can skip them.

## Versions

On a site with [versions](../writing/versions.md), each version has an
`llms.txt` of its own pages, in its folder, like `/1.4/llms.txt`. To leave
an old version without one, turn the plugin off in
[its entry](../writing/versions.md#a-versions-own-nav-and-plugins):

```yaml
# little.yml
site:
  versions:
    - title: "2.0"
      url: /
    - title: "1.4"
      url: /1.4
      ref: v1.4
      plugins:
        llmstxt:
          enabled: false
```
