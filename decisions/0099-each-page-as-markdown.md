# 0099 — Each page, as Markdown

- Status: accepted
- Date: 2026-12-03
- Amends: [0060](./0060-other-formats-in-plugins.md),
  [0087](./0087-each-pages-file-copied-beside-it.md)

## Context
[0087](./0087-each-pages-file-copied-beside-it.md) copies each page's file
beside it, as it's written, so a site can be read as Markdown: by an AI
agent, mostly, which reads Markdown better than HTML. That holds only for
a page written in Markdown. A notebook's file is JSON, an Org file's is
Org, and a page a plugin adds, like each of an API reference, has no file,
"and no Markdown to read".

An [`llms.txt`](https://llmstxt.org/) lists a site's pages for an agent,
each by a link to it as Markdown. A plugin can write one from its `page`
hook, as 0087 foresaw, but only if every page has such a link.

little has each page as Markdown already. A plugin's `formats` hook gives
a file's parts, of Markdown, code, and HTML
([0060](./0060-other-formats-in-plugins.md)), and its `files` hook adds a
page as Markdown ([0046](./0046-plugin-hooks.md)). No plugin is given
either: `page` gets the page's HTML.

## Options considered
- **What a page's source is:** still its file, as it's written, as 0087
  has it; or its Markdown, for a page in another format, which isn't what
  its author wrote.
- **Where a page's Markdown comes from:** its HTML, turned back, by the
  plugin that wants it, which loses what HTML doesn't keep, and is the
  script 0087's agents wrote; or what little builds the page from, which
  only little has.
- **Which Markdown, for a page a plugin adds:** as the plugin gave it; or
  as a `source` hook leaves it, though a page's own file is copied as it's
  written.
- **Where it's written:** at the file's path with `.md`, beside the page,
  which is a Markdown file's own path, so a page's Markdown is at one
  address whatever it's written in; or in a folder of its own.
- **Its name, for a theme:** `page.markdown.url`, beside `site.markdown`,
  the extensions Markdown is read with; or `page.source.markdown.url`,
  though a page a plugin adds has no source.
- **Turning it off:** a switch of its own, though a Markdown file is both
  its page's source and its Markdown, so two switches would each have to
  be off to keep it private; or `page.source.enabled`, as a site turns
  either off for the same reason, to keep what's written out of the site.

## Decision
- A page's source is still the one file it's built from, copied as it's
  written.
- Each page can be read as Markdown, too, at its file's path with `.md`:
  - a Markdown file is its own, so nothing more is written;
  - a file a plugin's `formats` hook reads has its parts written beside
    it, like `analysis.md` beside `analysis.ipynb`: its Markdown as it is,
    with the frontmatter at the top of the first part, its HTML raw, and
    its code in fences, with a blank line between parts;
  - a page a plugin's `files` hook adds has the Markdown the plugin gave
    written at its path, like `mypackage/README.md`, whatever a `source`
    hook makes of it. It's not the page's source: the page still has no
    `page.source.url`, unless it names one.
- `page.markdown.url` is where, with the site's path, like
  `/my-project/guide/install.md`. The 404 page and a redirect have none.
  A page's settings have the last word on it, as on any group.
- `page.source.enabled: false` leaves a page's Markdown out, and its
  `url`, as it leaves out its file. `page.markdown` has no `enabled` of
  its own.
- The built-in theme's `<link rel="alternate" type="text/markdown">` is to
  `page.markdown.url`, so each page has one, not only those written in
  Markdown.
- `wit/plugin.wit` doesn't change, so `little:plugin` stays 0.2.1. No new
  crates.

## Consequences
- Every page of a site can be read as Markdown, an API reference's too,
  and a plugin's `page` hook is given where, for an `llms.txt`.
- A destination has a file more for each page that isn't a Markdown file,
  and a plugin's `destination` hook is given each.
- A theme gets a new group, `page.markdown`, so little's minor version
  rises. A page whose frontmatter has a `markdown` of its own gives the
  theme that, in its place.
- A notebook's outputs are HTML, and are written raw, so its Markdown is
  as long as they are.
- A Markdown part that leaves a code block open, which ends with its part
  in the page, runs on into the next part in the page's Markdown.
