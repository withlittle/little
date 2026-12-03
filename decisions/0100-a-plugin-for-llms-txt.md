# 0100 — A plugin for `llms.txt`

- Status: accepted
- Date: 2026-12-03
- Amends: [0051](./0051-semantic-versioning-and-conventional-commits.md),
  [0071](./0071-ordering-and-naming-the-manuals-plugin-pages.md)

## Context
An AI agent that's given a site's address reads its pages as HTML, unless
something tells it where they are as Markdown.
[`llms.txt`](https://llmstxt.org/) is a proposal for that: a Markdown
file at a site's root, with the site's name as its `#` heading, a
blockquote that sums it up, and then lists of links, each
`[title](url): notes`, under `##` headings. A section headed "Optional"
is one an agent can skip.

Each page of a site little builds can be read as Markdown
([0099](./0099-each-page-as-markdown.md)), and a plugin's `page` hook is
given where. [0087](./0087-each-pages-file-copied-beside-it.md) foresaw a
plugin that lists them, and `sitemap`
([0090](./0090-a-plugin-for-sitemaps.md)) writes a file of a site's pages
already, from `site`, `page`, and `destination`.

## Options considered
- **In little, or in a plugin,** by the tests
  [0083](./0083-redirects-from-old-urls.md) lists: only a public site that
  wants agents to read it needs one; a plugin can write it from the hooks
  there are; nothing else in a build reads it; and built in, little would
  write its Markdown itself.
- **What each link leads to:** the page, as HTML; or the page as Markdown,
  as the proposal intends.
- **Its sections:**
  - one list, of every page, which loses how the site is arranged;
  - a heading for each folder, which is the nav of a site that lists none,
    but not of one that does;
  - or a heading for each entry at the top of the nav that has others
    under it, over every page under it, at any depth, as the format has
    one level of heading.
- **A page at the top of the nav,** which is under no entry: under a
  heading the plugin makes up, in English, or a setting for it; or in a
  list before the first heading, which the format allows there.
- **A page the nav leaves out:** left out; or under "Optional", as a site
  leaves out of its nav what a reader needs least.
- **Each address:** from the root of the site, like `/docs/guide.md`,
  which needs no `site.url`, but which an agent given the file alone can't
  follow; or whole, as the proposal's examples are, and a sitemap's.
- **A site without a `url`, or a `name`:** a file without addresses, or a
  title, which the format requires; a warning, and no file; or a build
  that stops, and says what to set.
- **`llms-full.txt`,** every page's Markdown in one file: some sites
  publish one, but the proposal doesn't set it, and each page's Markdown
  is a link away.
- **Its name:** `llms`, the file's name without its extension; or
  `llmstxt`, one word, as `orgmode` is, for what the format is called.

## Decision
- `plugins/llmstxt/` is the plugin, a crate, `little-llmstxt`, in its own
  Cargo workspace, which builds `little_llmstxt.wasm`:

  ```sh
  cargo build --release --target wasm32-wasip2 --manifest-path plugins/llmstxt/Cargo.toml
  ```

  It exports `setup`, `site`, `page`, and `destination`, and has no
  settings: one it's given stops the build.
- In `site`, it reads the site's `name`, `description`, and
  `navigation.items`, and the scheme and host of its `url`, as `sitemap`
  does. A site without a `url` stops the build, as does one without a
  `name`:
  ``plugin `llmstxt`'s `site` hook failed: an llms.txt opens with the site's name, so set `site.name`, like My Project``.
- In `page`, it notes each page's `url`, `title`, `description`, and
  `markdown.url`, but those of the 404 page and of redirects, and gives
  `page` back as it was. A page without a `markdown.url` from the root of
  the site, as with its `source` off, isn't listed.
- In `destination`, it adds `llms.txt`:

  ```markdown
  # My Project

  > Docs that just work.

  - [My Project](https://example.com/docs/README.md)

  ## Guide

  - [Install](https://example.com/docs/guide/install.md): Install it.

  ## Optional

  - [Changes](https://example.com/docs/changes.md)
  ```

  - The heading is the site's `name`, and the blockquote its
    `description`, if it has one, each on one line.
  - Each entry at the top of the nav with others under it is a `##`
    heading, by its title, over every page under it, and its own, in the
    nav's order. One with no pages under it has no heading.
  - A page at the top of the nav is in a list before the first heading.
  - A page is listed once, where the nav first has it. Those it doesn't
    have are under "Optional", in order of URL.
  - Each link is the page's title, and the scheme and host, then its
    `markdown.url`, encoded as a browser encodes a link. Its
    `description`, if it has one, follows, on one line.
  - A link in the nav to another site isn't listed.
- On a site with versions, each version has its own, in its folder, like
  `/1.4/llms.txt`, and a version's entry turns it off.
- It writes no `llms-full.txt`.
- The manual names the plugin, so it has an `llms.txt`, and
  `.github/workflows/docs.yml` builds it. Its page, "llms.txt", is
  `docs/plugins/llms-txt.md`, listed after "Sitemap"
  ([0071](./0071-ordering-and-naming-the-manuals-plugin-pages.md)).
- `llmstxt` is a scope for commits
  ([0051](./0051-semantic-versioning-and-conventional-commits.md)), and
  it's released from tags like `llmstxt-v0.1.0`
  ([0052](./0052-releasing-plugins-from-tags.md)).
- Its crates are ones `sitemap` builds with already: serde, serde_json,
  and `url`.

## Consequences
- A public site gets an `llms.txt` from three lines of `little.yml`, of
  every page as Markdown, whatever each is written in. little, its theme,
  and `wit/plugin.wit` don't change.
- It needs a little that gives each page a `markdown.url`
  ([0099](./0099-each-page-as-markdown.md)): with an older one, its file
  has the site's name and no pages.
- A theme that names the plugin needs each of its sites to set `url`, or
  to turn the plugin off.
- A site whose source has an `llms.txt` of its own doesn't build with the
  plugin, as no `destination` hook adds a file where there's one
  ([0046](./0046-plugin-hooks.md)).
- On a site with versions, only the one at `/` is where the proposal has
  an agent look.
- The plugin is about 345 KB.
