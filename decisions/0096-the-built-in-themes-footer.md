# 0096 — The built-in theme's footer

- Status: accepted; amended by
  [0097](./0097-theme-and-plugins-beside-site-and-page.md), which has the
  footer's links at `theme.footer.links`, as `theme` is a group of its
  own, beside `site`, and by
  [0104](./0104-what-the-built-in-theme-says-in-theme-text.md), which has
  the name of the footer's links, and its line on what built the site, in
  `theme.text`, for a site to change
- Date: 2026-11-30
- Amends: [0080](./0080-settings-in-groups-under-site-and-page.md),
  [0082](./0082-the-dates-of-a-site-and-its-pages.md),
  [0086](./0086-the-built-in-themes-design-system.md),
  [0095](./0095-what-built-a-site-as-site-generator.md)

## Context
The built-in theme's footer says one thing, "Built with little"
([0095](./0095-what-built-a-site-as-site-generator.md)), and a site can't
add to it without a theme of its own:
[0086](./0086-the-built-in-themes-design-system.md) left a footer of a
site's own as a limit. What sites put in one:

- links, to their privacy policy, their terms, how to reach them, and
  their accounts elsewhere. A site that uses the sitemap plugin
  ([0090](./0090-a-plugin-for-sitemaps.md)) has a `sitemap.xml`, and
  nowhere to link to it from;
- a copyright notice, like "© 2026 My Project. All rights reserved."
  [0082](./0082-the-dates-of-a-site-and-its-pages.md) gave a theme the
  dates to write one with, and left the notice to each theme: the built-in
  one shows none.

`site.theme` holds how a site looks
([0080](./0080-settings-in-groups-under-site-and-page.md), 0086), and a
site's logo and icon are under `site`, as they're the site's, whatever its
theme ([0094](./0094-a-sites-logo-and-icon.md)).

Other generators, each read in its documentation on 2026-11-30, which is
for Docusaurus 3.10.2 and VitePress 2.0.0-alpha.21, and names no version
for the rest:

- **A notice, as text:** Docusaurus has `footer.copyright`, text or HTML,
  whose example works the year out in the config's JavaScript. VitePress
  has `footer.copyright`, inline HTML, whose example says "2019-present",
  and shows its footer only on a page without a sidebar. Material for
  MkDocs has `copyright`, whose year is typed: for one that's worked out,
  a site overrides the theme's partial. Sphinx's `copyright` is like
  `2026, Author Name`, and since 8.1 a `%Y` in it is the current year.
  Starlight and Mintlify have no setting for one.
- **Links, as text:** Docusaurus's `footer.links` is a row of links, each
  a `label` and a `to` or an `href`, or columns of them, each with a
  `title`. Mintlify's is up to four columns, each a `header` and its
  `items`. Material, VitePress, and Starlight have none.
- **Links, as icons:** Material's `extra.social` lists each with the path
  of an icon the theme bundles, like `fontawesome/brands/mastodon`.
  Mintlify's `footer.socials` takes a platform's name, from a list of
  nineteen. VitePress's `socialLinks`, in its nav, take any of Simple
  Icons' names, or an SVG, and Starlight's `social`, in its header, an
  icon's name. Furo's `footer_icons` take each icon as HTML.

## Options considered
- **In little, in a plugin, or in the theme,** by the tests
  [0083](./0083-redirects-from-old-urls.md) lists: a footer is markup,
  which the theme writes, from settings. The rest of the build needs to
  know of none of it, but for the link check, which reads a footer's links
  as any others ([0016](./0016-checking-links.md)).
- **Where the links are set:** under `site`, as `site.footer.links`,
  beside `site.navigation`; or under `site.theme`. The nav is the site's
  structure, which little reads, for breadcrumbs and for previous and next
  pages. A site has no footer: its theme draws one, and another theme may
  draw none.
- **Where the notice is set:** in the footer's group, with the links; or
  under `site`, as a logo is (0094). A site has a copyright whatever its
  theme, which another theme can show elsewhere, and a plugin can read, as
  one that writes a feed would.
- **A notice as text, or in parts:** the whole notice in one setting, as
  in each generator above, where its year is typed, and goes stale, or
  takes a placeholder to learn, like Sphinx's `%Y`; or its parts, who
  holds the copyright and what's said of the rights, with the © and the
  year from the theme.
- **Its year:** the build's, `site.built`, so a site built again in
  January, with nothing changed, claims the new year; or the year the site
  last changed, `site.modified`, with the build's where git can't say, as
  0082 has it.
- **Which sites have one:** every site, with its `name` as the holder, so
  a site that sets no name says "© 2026 Documentation", and an open source
  project says all its rights are reserved without having written so; or
  a site that names who holds its copyright.
- **What follows the holder:** "All rights reserved.", always; or a
  setting, which the theme defaults, for a site under another licence, or
  in another language.
- **Turning the notice off,** on a site whose theme names a holder: by
  blanking `holder`, a value in place of a switch; or with `enabled`, as
  what can be turned off has (0080).
- **Who acts on `enabled`:** little, as it does on `generator.enabled`
  (0095), which makes `copyright` a setting of little's own, read in its
  code, for a notice only a theme writes; or the theme, which tests it, as
  it tests for a holder.
- **The footer's links:** a row of them, each a `title` and a `url`, as
  the nav's items are ([0007](./0007-page-nav-shaped-like-site-nav.md));
  columns, each with a heading, as in Docusaurus and Mintlify, which suit
  a company's site more than a manual; or icons, for a site's accounts
  elsewhere, which are brands' marks: a set of them in the theme, to
  choose, license, and keep current, or each site's own files.
- **Who puts the site's path before a link:** little, as for the nav,
  which it would then have to read; or the theme, with `url`, as for
  `logo.url` (0094).
- **The heart before "Built with":** the character ♡, which each font
  draws its own way, and a screen reader reads out; or one of the theme's
  icons, drawn as the rest are
  ([0033](./0033-the-built-in-themes-design.md)).
- **Where there's no room for both sides:** a breakpoint, below which the
  links go under the notice, which is right for one length of notice and
  one count of links; or a row that wraps where its two sides don't fit.
- **Print,** which hid the footer: hide it still; or keep the notice,
  which is there to mark a copy.

## Decision
- The built-in theme reads a group under `site`, and a list under
  `site.theme`:

  ```yaml
  site:
    copyright:
      enabled: true
      holder: My Project
      rights: All rights reserved.
    theme:
      footer:
        links:
          - { title: Privacy, url: /privacy }
          - { title: Sitemap, url: /sitemap.xml }
          - { title: Contact, url: mailto:hello@example.com }
  ```

  little reads none of them, and none of its code changes: they reach any
  theme as `site.copyright` and `site.theme.footer.links`, as they're
  written.
- `site.theme` holds the theme's own settings: how a site looks, and what
  a part the theme draws holds, like its footer's links. This amends 0080
  and 0086, where it held the look alone.
- `copyright.holder` is who holds the site's copyright, and has no
  default: only the site knows. The theme's `little.yml` sets `rights`,
  what a notice says after its holder, to `All rights reserved.`, and
  `enabled` to `true`.
- A site with a `holder`, and `enabled` on, has a notice, in the footer of
  each page, and of the 404 page:

  ```html
  <p class="footer-copyright">&copy; 2026 My Project. All rights reserved.</p>
  ```

  - Its year is `site.modified`'s, when the site last changed, or
    `site.built`'s, where git can't say (0082).
  - The theme writes a full stop after the holder, unless the holder ends
    in one, like "Example Inc.".
  - A site that leaves `rights` blank has a notice that ends at its
    holder.
  - The theme tests `enabled`, which is for a site whose theme names a
    holder, as one that builds on the built-in theme can
    ([0003](./0003-choosing-and-layering-themes.md)).

  This amends 0082, where the theme showed no notice.
- `theme.footer.links` lists the footer's links, each with a `title` and a
  `url`: from the root of the site, which the theme puts through `url`
  ([0014](./0014-site-url-and-its-path.md)), or a whole address, like one
  that starts with `https://` or `mailto:`. The footer shows them as text,
  in the order they're listed, in a `<nav>` named "Footer", and marks the
  link to the page it's on with `aria-current="page"`. An entry without
  both is passed over, as is a `footer`, or a `copyright`, that isn't a
  group (0094).
- The footer has two sides. On one, the notice, then what built the site
  (0095), which now reads "Built with little.", with a full stop, after a
  heart: one of the theme's icons, which a screen reader passes over. On
  the other, the links. Where the two don't fit side by side, the links go
  under, and where the links don't fit a row, they wrap.
- A page has a footer if it has any of the three. This amends 0095, where
  a site that turned `generator` off had none: it still has none, unless
  it has a notice or links.
- On a site of one page, which is centred (0086), each row of the footer
  is too.
- The link to the page a reader is on is in the heading's colour, as a
  link under the pointer is, and has an outline in forced colours, as the
  nav's has (0033).
- Print keeps the notice, and hides the rest of the footer, as it hid all
  of it.
- The manual has a notice, "© 2026 withlittle. Released under the MIT
  licence.", and links to its sitemap and to little's releases. "Adding a
  copyright notice" and "Adding links to the footer", in "Configuring",
  document the settings, and "Making a theme" how another theme writes a
  notice.
- It isn't a breaking change: how the built-in theme's pages are written
  isn't public
  ([0051](./0051-semantic-versioning-and-conventional-commits.md)). It's a
  feature, so it raises little's minor version
  ([0058](./0058-features-raise-the-minor-version.md)).
- No new crates.

## Consequences
- A site adds a notice with two lines of `little.yml`, and each link with
  one, without a theme of its own.
- A site that sets neither looks as it did, but for the heart and the full
  stop.
- A notice's year needs no editing each January, and every build of a
  commit says the same one.
- A site that uses the sitemap plugin links to its sitemap with
  `{ title: Sitemap, url: /sitemap.xml }`. The plugin writes the file
  before links are checked, so the link isn't broken.
- The link check reads the footer's links as any others. One to a page
  that isn't there is a single warning, which names a few of the pages
  it's on and counts the rest, and one to another site is checked at each
  `little build`.
- A theme that builds on the built-in one can name the holder, and list
  the links, for each site it's used by. A site's own `links` replace its
  theme's, as any list does (0080).
- The footer was checked in Chrome 158 and in Safari 27.2's WebKit, at
  1280px and 390px wide, in light and dark: with a notice and five links,
  with nine links, with what built the site alone, on a site of one page,
  and under a short page in a window 900px tall. With the toggle set, a
  page is the same to the byte whether the system is light or dark, in
  each. In Chrome alone, it was checked at 768px and 600px wide, with
  forced colours, and in print.
- Limits, for now:
  - the footer's links are text, in one list: they have no icons, and no
    columns;
  - a notice has one year, not a range from the year a site began;
  - a link has no `rel`, which Mastodon reads, as `rel="me"`, to verify
    an account;
  - on a site with versions
    ([0040](./0040-versions-from-git-refs.md)), a link from the root of
    the site leads into each version, as a logo's `url` does (0094), so a
    page a version hasn't got is a broken link there. A whole address is
    the same in each;
  - another theme shows a notice, and turns one off, only if it reads the
    group, and it has its own settings for its own footer.
