# 0103 — A page's templates, in `theme.templates`

- Status: accepted
- Date: 2026-12-12
- Amends: [0002](./0002-theme-structure.md),
  [0003](./0003-choosing-and-layering-themes.md),
  [0046](./0046-plugin-hooks.md),
  [0083](./0083-redirects-from-old-urls.md),
  [0097](./0097-theme-and-plugins-beside-site-and-page.md)

## Context
A page's template is chosen by its type
([0002](./0002-theme-structure.md)): `home.html`, `section.html`, or
`page.html`, else `default.html`, which every theme must have; and
`404.html`, or `redirect.html`
([0083](./0083-redirects-from-old-urls.md)), else none. The names are
written in `src/theme.rs`, so neither a theme nor a site can say which
template a page gets.

A site may want some of its pages laid out another way: its API's
reference, which a plugin adds at `/api`, as an API explorer shows one;
its notebooks; its changelog. A theme can test `page.url` in one template,
where a site can't change it, or `{% extends %}` a template that a page's
frontmatter names, which puts how little builds a page in the page.

## Options considered
- **Where it's set:** in each page's frontmatter, as Jekyll's `layout` is;
  or in `little.yml`, as a site's redirects are (0083), so its pages don't
  say how they're built.
- **Under which group:** `site`, as its URLs are the site's; or `theme`,
  as the templates are the theme's, and a theme can set them, beside
  `mermaid`, which is little's too
  ([0097](./0097-theme-and-plugins-beside-site-and-page.md)).
- **What chooses a page's templates:**
  - its type, by names a theme can change: but a `home.html` that extends
    another template does that already;
  - its file, by a path, or a glob, like `api/**`: little has no globs
    ([0061](./0061-leaving-pages-out-of-search.md),
    [0088](./0088-leaving-files-out-of-the-source.md)), `*.ipynb` isn't
    YAML unless it's quoted, and globs in a map need an order;
  - its URL, as `site.navigation.items`, `site.redirects`, and
    `site.search.exclude` name a page, which every page has, whatever made
    it (0061). A file and a URL choose the same pages, so both would be
    two ways to write one thing, with a rule for which wins;
  - the plugin that made it, as a plugin's pages are wherever its settings
    put them, and a format's, like a notebook's, are anywhere.
- **Which pages a URL lists them for:**
  - its own, and every page under it, as a URL in `site.search.exclude`
    leaves them out (0061);
  - with a `/` at its end, for those under it: but `/news` and `/news/`
    are the same URL (0083);
  - with `/*`, as a redirect from a folder is written
    ([0084](./0084-redirects-from-a-folder.md)): but its `*` says what's
    kept from `from` to `to`, and a list of templates keeps nothing.
- **A page under two URLs:** the last listed, though a theme's and a
  site's merge into one map; or the deepest, as each URL a page is under
  starts with the one above it.
- **The types' templates:** left in `src/theme.rs`; or in
  `src/little.yml`, each type's a list, so "else `default.html`" and "else
  none" are written, and a theme can change them.
- **A template the theme hasn't:** an error; or the next in its list, as
  little's own lists name a `home.html` most themes haven't.
- **A page with none of its templates:** left out, as the 404 page is,
  so a theme with no `page.html` or `default.html` builds a site of no
  pages, without a word; or, for a page from the source, an error, as its
  content would be lost.
- **`default.html`:** needed by name, as before; or only where a list
  names it.
- **The 404 page and a redirect:** a URL's templates, too, so `/` would
  take both, and a redirect wouldn't send its reader on; or their type's
  alone.

## Decision
- `theme.templates` lists the templates each page is rendered with, each a
  list, even of one, of names in the theme's `_templates/`. little sets
  each type's, in `src/little.yml`, and neither of the others:

  ```yaml
  theme:
    templates:
      types:
        home: [home.html, default.html]
        section: [section.html, default.html]
        page: [page.html, default.html]
        404: [404.html]
        redirect: [redirect.html]
      urls:
        /api: [reference.html]
      plugins:
        jupyter: [notebook.html]
  ```

- `types` is by the type of page, as `page.type` names it. `404` names the
  404 page with quotes or without, though YAML reads it as a number.
- `urls` is by a URL from the root of the site, as `site.search.exclude`
  writes one: `/api` and `/api/` are the same, and list the templates of
  the page there and of every page under it, in every version. A page
  under more than one has the deepest's.
- `plugins` is by a plugin's name in `plugins`, for each page it makes:
  one whose file its `files` hook adds, or else one its `formats` hook
  reads.
- A page from the source is rendered with the first its theme has of its
  URL's templates, then its plugin's, then its type's. If the theme has
  none of them, the build stops, naming the page and the templates, before
  it touches the destination.
- The 404 page and a redirect, which little adds, have their type's
  templates alone, and aren't written if the theme has none of them, as
  before.
- A theme needs only the templates its pages are rendered with:
  `default.html` isn't needed by name, in a theme, in one it builds on, or
  in what a plugin's `theme` hook gives back. Each template a list names,
  if the theme has it, is loaded as the theme is, so a broken one still
  stops the build before a page needs it.
- It cascades as any setting does: an entry goes over the one beneath it,
  and a list replaces a list. A setting it hasn't, a type of page little
  hasn't, or a template that isn't in a list stops the build. One of the
  three left blank lists none.
- `page.type` is what little works out, whichever template renders the
  page, and neither frontmatter's `type` nor a plugin's `page` hook
  chooses a template, as before.
- No new crates, and nothing changes in `wit/plugin.wit`.

## Consequences
- A site gives its API's reference, or its notebooks, a layout of their
  own with a line of `little.yml`, and a template in its theme, or in one
  that builds on it.
- Every theme that built before builds the same, as little's own lists
  are what 0002 and 0083 chose.
- A plugin can bring a layout with it, with the hooks there are
  ([0046](./0046-plugin-hooks.md)): its `theme` hook adds a template, and
  its `config` hook lists it, as it can change `theme.templates`.
- `templates` is no longer a theme's own to name under `theme` (0097), so
  a theme with a setting of that name renames it.
- A theme with no template for a page stops the build at the first such
  page, where it once stopped as the theme was read, naming the theme.
- A folder's own page can't have a template that the pages under it
  haven't: its template can test `page.type`, or `page.url`.
