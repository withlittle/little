# 0097 — `theme` and `plugins`, beside `site` and `page`

- Status: accepted; amended by
  [0103](./0103-a-pages-templates-in-theme-templates.md), which adds
  `templates` to the settings under `theme` that are little's
- Date: 2026-12-02
- Amends: [0080](./0080-settings-in-groups-under-site-and-page.md),
  [0096](./0096-the-built-in-themes-footer.md)

## Context
A `little.yml` holds two groups, `site` and `page`
([0080](./0080-settings-in-groups-under-site-and-page.md)), and `site`
holds four kinds of setting:

- what the site is, like its `name`, `url`, and `repository`;
- how little builds it, like `source`, `markdown`, and `redirects`;
- the theme's own settings, under `site.theme`, like its colours, and its
  footer's links ([0096](./0096-the-built-in-themes-footer.md));
- each plugin's settings, under `site.plugins`.

little names the first two. A theme names the third, and each plugin the
fourth, so their authors' settings are two levels down, in a group named
for something else. A `little.yml` is most of what a theme's author works
with, and it doesn't show them which part is theirs.

0096 put the footer's links under `site.theme`, as a site has no footer:
its theme draws one. The same is true of the theme's colours and fonts,
and of the theme itself.

## Options considered
- **Where the theme's settings go:** under `site.theme`, as now; or in a
  group of their own, `theme`, beside `site`, as MkDocs has `theme`, with
  its `name` and its options.
- **Where plugins' settings go:** under `site.plugins`; or in `plugins`,
  beside `site`, as MkDocs and Docusaurus have theirs.
- **What else moves:** `source`, `destination`, `serve`, and `markdown`
  aren't what the site is either, so they could have a group, like
  `build`. But little names them, as it does the rest of `site`, and a
  rule that sorts settings by what they're about has no end to its groups.
- **What templates get:** `site` and `page`, with the two groups still
  under `site`, so no theme changes; or each group by its name, so a
  `little.yml` still reads as a template does, as 0080 chose.
- **What `plugins` is in a template:** the settings as they're written,
  with each plugin's `wasm`, and those turned off; or the plugins that
  run, each with what the plugin itself gets, so a theme tests one thing,
  as it does for a page's `enabled`.
- **The old places:** read, beside the new; or not read, as 0080 chose for
  the names before it.

## Decision
- A `little.yml` holds four groups, and nothing else, each named for
  whose settings it holds. A key beside them stops the build.

  | Group | Holds | Named by |
  | ----- | ----- | -------- |
  | `site` | the site's settings | little |
  | `page` | every page's | little, and each page's frontmatter |
  | `theme` | the theme's | the theme |
  | `plugins` | each plugin's | the plugin |

  ```yaml
  site:
    name: My Project
  page:
    outline:
      depth:
        max: 3
  theme:
    source: ./theme
    colors:
      primary: "#7c3aed"
  plugins:
    sitemap:
      wasm: ./little_sitemap.wasm
  ```
- `theme` and `plugins` each hold the few settings little reads, to find
  the thing, then the thing's own:
  - `theme`: `enabled` and `source`, which choose the theme, and
    `mermaid`, how diagrams look, as before. The rest are the theme's,
    like the built-in theme's `colors`, `fonts`, `radius`, and
    `footer.links`.
  - `plugins.<name>`: `wasm`, `read`, and `enabled`, as before. The rest
    are the plugin's.
- Both cascade as they did under `site`: little → theme → site, setting by
  setting. A theme's `theme.enabled` and `theme.source` still choose the
  theme it builds on, and only the site's `little.yml` sets a plugin's
  `read`.
- `site` and `page` are as 0080 left them, less `site.theme` and
  `site.plugins`. A key little doesn't know under `site` still reaches the
  theme.
- A template gets each group by its name:
  - `theme`, the theme's settings, merged, which every template gets, with
    nothing in it if nothing sets any;
  - `plugins`, the plugins the site uses, each by its name, with its
    settings as its `setup` gets them: without `wasm` and `enabled`. A
    plugin that's turned off isn't there, and a site with none has an
    empty `plugins`.
- A plugin's `config` hook gets the four groups, and can't change
  `theme.enabled`, `theme.source`, `plugins`, `site.source`,
  `site.destination`, or `site.serve`. Its `site` hook gets `site`, so it
  changes a theme's settings only in `config`. In `wit/plugin.wit`, only
  comments change, so `little:plugin` stays 0.2.1.
- An entry in `site.versions` still sets its own `plugins`, and still
  can't set `theme`. Of the `little.yml` at its ref, still only
  `site.source` and `site.navigation.items` count.
- `little config` prints the four groups.
- little reads neither group from under `site`. `site.theme` and
  `site.plugins` are keys it doesn't know, which reach the theme and do
  nothing.
- No new crates.

## Consequences
- Every `little.yml` that chooses a theme, sets one's look, or names a
  plugin changes, and so does every theme that reads `site.theme`, so
  little's minor version rises. little's plugins needn't be released
  again: none reads the config.
- A theme's author has a group of their own, and reads it as
  `theme.<key>`. A new setting for something a theme draws goes there.
- A theme can test for a plugin, like `{% if plugins.sitemap %}`, to link
  to what it writes.
- `site` still holds two kinds of setting, what the site is and how
  little builds it, which little tells apart only in its manual.
- `source` still names three things: `site.source`, a group;
  `theme.source`, a path or a URL, which a plugin calls `wasm`; and
  `page.source`, a page's file. `site.destination` is still a path, beside
  `site.source`'s `directory`.
- A theme can still set `site.source`, `site.destination`, and
  `site.versions`, as 0080 left it.
