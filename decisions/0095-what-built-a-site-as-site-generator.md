# 0095 — What built a site, as `site.generator`

- Status: accepted; amended by
  [0096](./0096-the-built-in-themes-footer.md), which leaves a site that
  turns `generator` off its footer, if it has a copyright notice or links,
  and has the footer's line read "Built with little.", after a heart
- Date: 2026-11-29

## Context
Nothing in a page little builds tells whatever reads its source that
little built it, or which little. The built-in theme's footer says "Built
with little", as text, for a reader, and a site can't leave it out without
a theme of its own.

HTML has a tag for it. `generator` is one of the names its Standard
defines for a `<meta>`: a free-form string that identifies one of the
software packages used to generate the page, as in its own example,
`Frontweaver 8.2`, a name, a space, and a version. Three readers want it:

- whoever is sent a link to a site that looks wrong, and asks which little
  built it;
- whoever releases little, and checks which one built the manual that's
  published;
- the surveys that count the sites a generator builds, which find them by
  this tag, so little needs no telemetry to be counted.

A template gets `site` and `page`, and neither names little or its
version: `site.version` is the title of a site's own version
([0041](./0041-version-titles-and-urls.md)). The theme owns the markup, so
little can't write the tag into a page itself.

Other generators, each read at its latest release, on 2026-11-29:

- **The tag, from the core:** Docusaurus 3.10.2 and VitePress 1.6.4 write
  it on every page, as `Docusaurus v3.10.2` and `VitePress v1.6.4`, with no
  setting to leave it out. Hugo 0.170.1 injects `Hugo 0.170.1` into the
  home page alone, unless the page has the tag already, or
  `disableHugoGeneratorInject` is set.
- **The tag, from a theme:** Material for MkDocs 9.8.2 writes
  `mkdocs-1.6.1, mkdocs-material-9.8.2` on every page, and Starlight 0.43.2
  two tags, `Astro v7.4.13` and `Starlight v0.43.2`, with no setting for
  either. jekyll-seo-tag 2.9.1 writes `Jekyll v4.4.1`.
- **The text, for a template to write:** Hugo has `hugo.Generator`, the
  whole tag; Astro has `Astro.generator`, and Eleventy
  `eleventy.generator`, each the tag's content, like `Eleventy v3.1.8`; and
  Zola has `zola_version`, the version alone.
- **No tag:** Sphinx 9.2.0, MkDocs 1.6.1's own themes, and mdBook 0.5.4,
  though MkDocs' themes and mdBook say it in a comment.
- **A credit in the footer:** MkDocs' own theme says "Documentation built
  with MkDocs", with no setting. Material's "Made with Material for
  MkDocs" goes with `extra.generator: false`, and Sphinx's "Created using
  Sphinx 9.2.0" with `html_show_sphinx`. Starlight's "Built with
  Starlight" is off unless `credits` turns it on. Docusaurus's and
  VitePress's themes credit nothing.
- None has one setting for the tag and the credit: Hugo's is for the tag
  alone, and Material's, Sphinx's, and Starlight's for the credit alone.

A feed says the same of itself, in its `<generator>`, to which Atom gives
three parts: a name, a `uri`, and a `version`
([RFC 4287](https://www.rfc-editor.org/rfc/rfc4287#section-4.2.4)).

## Options considered
- **Who writes the tag:** little, into each page's `<head>`, as Hugo,
  Docusaurus, and VitePress do, which is markup the theme doesn't own; or
  the theme, from what little gives it, as with Astro and Eleventy.
- **What little gives it:**
  - the tag's content, as one line of text, `little 0.4.0`: least to
    write, but a theme that wants the name alone, or a link, has to take it
    apart, and a setting to turn it off would later make the text a group;
  - a name of its own beside `site` and `page`, like `little.version`: a
    third thing for every template to know of, for one value;
  - or a group under `site`, of a `name`, a `url`, and a `version`, the
    parts a tag, a link, and a feed each take, with room for `enabled`
    ([0080](./0080-settings-in-groups-under-site-and-page.md)).
- **Where it's set:** worked out as a site is built, beneath the config,
  as `site.built` is ([0082](./0082-the-dates-of-a-site-and-its-pages.md)),
  where `little config` prints none of it; or in little's own
  `little.yml`, as its `language` and `territory` are
  ([0093](./0093-a-sites-language-and-territory-from-little.md)): they're
  what little is, not what it finds in a site.
- **The version:** written in `src/little.yml`, a second place to raise at
  each release, beside `Cargo.toml`, with a test to catch one that's
  missed; or set beside what's written there, from `Cargo.toml`'s.
- **Turning it off:**
  - no setting, as in Docusaurus and VitePress, so a site whose security
    scan flags a version in a page, or that wants no credit, needs a theme
    of its own;
  - a setting a theme tests, which a theme that doesn't test leaves on;
  - or one little acts on, as it does on a page's (0080), so a site turns
    it off whatever its theme.
- **The footer, turned off:** "Built with little" still, as text; or no
  footer, so the site says nothing of what built it.
- **The footer's link and the link check**
  ([0016](./0016-checking-links.md)), which checks links to other sites at
  each `little build`: left out of it, as links into a site's repository
  are, which is code for one link; or checked, as any link a theme writes.
- **Which pages:** the home page alone, as Hugo has it, for speed; every
  page; or every page and each redirect, so each HTML file a theme writes
  says what made it.
- **Plugins,** which make pages too: named in the tag, as Material names
  MkDocs beside itself, and Starlight Astro; or not, as a tag holds one
  package.

## Decision
- little's `little.yml` has a group, `generator`, and little sets its own
  `version` beside what's written there, from its `Cargo.toml`, as
  `little --version` prints it:

  ```yaml
  site:
    generator:
      enabled: true
      name: little
      url: https://withlittle.github.io/little/
      version: 0.4.0
  ```

  They're little's settings, in the manual's list of them, and in what
  `little config` prints. A theme or a site can set any of them.
- A theme gets them as `site.generator`, and writes them:

  ```html
  {% if site.generator.enabled %}
  <meta name="generator" content="{{ site.generator.name }} {{ site.generator.version }}">
  {% endif %}
  ```

- little reads `enabled` alone, which must be `true` or `false`, and acts
  on it: on a site that turns it off, `site.generator` has no `name`,
  `url`, or `version`, whatever the site sets them to, so a theme that
  tests nothing has nothing to write.
- The built-in theme writes the tag in the `<head>` of each page, of the
  404 page, and of each redirect, as `little 0.4.0`. Its footer says
  "Built with little", as before, with `name` as a link to `url`, in the
  footer's grey, underlined. Turned off, a page has neither, and no
  `<footer>`.
- The link check treats the footer's link as any other.
- Plugins aren't named in it. A plugin gets the group in its `config`
  hook, with the rest of the config, and in its `site` hook, as the theme
  gets it.
- It's a feature, so it raises little's minor version
  ([0058](./0058-features-raise-the-minor-version.md)).
- No new crates.

## Consequences
- A page's source says which little built it, and a site built with the
  built-in theme links to little's manual from each page.
- A site says nothing of what built it with three lines of `little.yml`,
  whatever its theme: one that writes the tag without a test writes an
  empty one.
- A release raises the version in `Cargo.toml` alone, as before.
- Every page differs from one release of little to the next, by its tag,
  even where nothing else does.
- Every version of a site
  ([0042](./0042-versions-share-the-sites-config-and-theme-files.md)) says
  the little that built it, not the one its ref was written for.
- `little build` checks the link to little's manual, once, at each build
  of a site with the built-in theme, and warns of it without a network, as
  of any link to another site. A site with no other such link could be
  built with `--strict` without a network, and now can't, unless it turns
  `generator` off, which leaves the link out.
- A site with a key of its own named `generator`, under `site`, that isn't
  a group, like `generator: Hugo`, stops the build, which says what
  `generator` holds. So does `generator: false`, Material's way to turn
  its credit off.
- A build from `main`, between releases, says the version of the last
  release, as `little --version` does.
- Limits, for now:
  - a theme that isn't the built-in one says what built its sites only if
    it writes the tag;
  - a site can't turn off the tag alone, or the footer's line alone;
  - nothing checks that `name`, `url`, or `version` is text.
