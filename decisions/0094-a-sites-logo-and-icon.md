# 0094 — A site's logo and icon

- Status: accepted
- Date: 2026-11-29
- Amends: [0039](./0039-a-long-site-name-in-the-built-in-themes-header.md),
  [0080](./0080-settings-in-groups-under-site-and-page.md),
  [0086](./0086-the-built-in-themes-design-system.md),
  [0091](./0091-link-previews-as-open-graph-tags.md)

## Context
The built-in theme's header shows a site's `name`, alone
([0039](./0039-a-long-site-name-in-the-built-in-themes-header.md)), and its
pages name no icon, so a browser's tab shows none: a browser looks for
`/favicon.ico` at the root of the domain, which isn't a site's own when
it's published under a path ([0014](./0014-site-url-and-its-path.md)).

[0080](./0080-settings-in-groups-under-site-and-page.md) named the look
`site.theme` is to hold, with a `logo` in it, as a `light` and a `dark`.
[0086](./0086-the-built-in-themes-design-system.md) gave the theme its
colours, one each, not a pair, and left a logo and a favicon as limits.
[0091](./0091-link-previews-as-open-graph-tags.md) then set what a link's
preview shows under `site`, as `image`, a group of its `url` and what a
page says of it.

little has a logo of its own now, an elephant, as nothing is less little:
one SVG, which chooses its ink itself, `#0c0c0e`, or `#fafafb` where
`prefers-color-scheme` is dark. It has an image for its previews too, the
elephant on a gradient, of 1200 × 630 pixels.

The theme is light or dark as the reader's system is, unless they choose
one with its toggle, which sets `data-theme` on the root, and with it the
root's `color-scheme` ([0034](./0034-the-built-in-themes-script.md)). What
an image that asks `prefers-color-scheme` is told, with that SVG in an
`<img>`, tested on 2026-11-29:

- Chrome 158 answers by the `color-scheme` of the element the image is in,
  so the image follows the toggle;
- Safari 27.2's WebKit answers by the system's, whatever the page's. With
  the toggle against the system, the elephant is drawn in the colour of
  the header behind it, and can't be seen;
- Firefox wasn't tested.

A tab's icon is drawn by the browser, on its own ground, which follows the
system, so there the SVG's own choice is the right one. Safari has drawn
an SVG as an icon since 26.0, in September 2025, as WebKit's notes on that
release say, and Chrome and Firefox for longer.

Other generators: Docusaurus has a `logo` under `navbar`, with `src` and
`srcDark`, and `favicon`, a path. Starlight has `logo`, as `src`, or as
`light` and `dark`, with `replacesTitle`, for a logo that has the title in
it, and `favicon`. VitePress has `logo`, as a path, or as `light` and
`dark`, and no setting for an icon, which a site writes as a `<link>`.

## Options considered
- **In little, in a plugin, or in the theme,** by the tests
  [0083](./0083-redirects-from-old-urls.md) lists: an icon is a tag in a
  `<head>`, and a logo an image in a header, each of which the theme
  writes, from settings it's given already. The rest of the build needs to
  know of neither, but for the link check, which reads both as they are:
  lychee reads each `<img>`'s `src`, and each `<link>`'s `href`.
- **Where a site sets them:** under `site.theme`, as 0080 had the logo,
  with the look a theme defaults and a site changes; or under `site`,
  beside its `name` and its `image`. A logo is the site's, as its name is:
  no theme has one to default, and a site that changes theme keeps its
  own.
- **A URL, or a group:** `logo: /logo.svg`, which is least to write; or a
  group with a `url`, as `image` is, since no value stands in for a group
  (0080), and a logo has more to say than where it is.
- **`favicon` or `icon`:** the name of the file browsers look for; or
  `icon`, as `rel="icon"` has it, and as `image` is named for `og:image`.
- **A logo on a dark page:**
  - one image, for a logo that reads on light and dark, as one in colour
    often does, and one in a single dark ink doesn't;
  - one SVG that chooses by `prefers-color-scheme`, which Safari tells
    what the system is, not what the page is;
  - the logo's shape, as a CSS mask, filled with the text's colour: one
    file, which follows the toggle, and forced colours, in every browser,
    but only for a logo of one colour, which a site would have to say it
    is;
  - the SVG written into each page, by little, where its own `<style>`
    would style the page's other drawings, and little would write markup;
  - or a second image, for a dark page: any image, in any colours, in
    every browser, at the cost of a file.
- **How a site names the two:** `light` and `dark`, as 0080 had them, and
  as Starlight and VitePress do, where a logo for both is written twice,
  or has a second form; or the logo's `url`, and under `dark`, the `url`
  of another, for a site that needs one.
- **Which of the two a page shows:** a `<picture>`, by a `media` query,
  which asks the system; or both `<img>`s, of which the stylesheet shows
  one, by the root's `data-theme`, then the system, as it shows the
  toggle's sun or its moon.
- **A site with a logo and no icon:** the logo as its icon, though it may
  be wide, and has no `type`; or no icon, so each setting does one thing.
- **More icons than one:** a list, each with its `sizes`, an
  `apple-touch-icon`, and a web app's manifest; or one, as one SVG is all
  a current browser needs for its tab.
- **The logo's text:** the site's name, which a screen reader would read
  twice, with the name beside it; a setting; or none, as the name beside
  it says whose logo it is.
- **The manual's logo:** in the built-in theme's `_static/`, where every
  site built with the theme would wear little's elephant; or in the
  manual's `docs/images/`, as its preview's image is.

## Decision
- The built-in theme reads two more settings, under `site`:

  ```yaml
  site:
    logo:
      url: /images/logo.svg
      dark:
        url: /images/logo-dark.svg
    icon:
      url: /images/icon.svg
      type: image/svg+xml
  ```

  Each is a group (0080). `logo.url` is the site's logo, and
  `logo.dark.url` another, for a dark page, which a logo that reads on
  both leaves out. `icon.url` is its icon, and `icon.type` the type of
  image it is, which is optional. Neither group has a default, and little
  reads neither: they reach any theme as `site.logo` and `site.icon`.
- Each `url` is from the root of the site, or a whole address, as
  `image.url` is, and the theme puts it through `url`
  ([0014](./0014-site-url-and-its-path.md)). Unlike a preview's image,
  neither needs the site's `url`.
- The theme names the icon in the `<head>` of each page, and of the 404
  page:

  ```html
  <link rel="icon" href="/docs/images/icon.svg" type="image/svg+xml">
  ```

- It shows the logo before the site's name, in the header, and in the
  drawer the nav is on a phone:

  ```html
  <a class="brand" href="/docs/">
    <img class="brand-logo brand-logo-light" src="/docs/images/logo.svg" alt="">
    <img class="brand-logo brand-logo-dark" src="/docs/images/logo-dark.svg" alt="">
    <span class="brand-name">My Project</span>
  </a>
  ```

  - A site with one logo has the first `<img>` alone, without
    `brand-logo-light`.
  - The stylesheet shows the dark one where the root's `data-theme` is
    `dark`, or where the system is dark and `data-theme` isn't `light`,
    and the light one otherwise, by the rules that show the toggle's sun
    or its moon.
  - Each `alt` is empty.
  - A logo is 1.5rem tall, and as wide as its shape makes it, up to 10rem,
    or 30% of the window's width, where that's less: a wider one is drawn
    smaller, within that. On a phone, above the menu of versions
    ([0040](./0040-versions-from-git-refs.md)), it's 1.25rem tall, so the
    two rows fit the header as they did.
  - The link is a row, of the logo and the name. The name, in
    `.brand-name`, wraps onto a second line, and is cut short past that,
    as 0039 has it.
- A `logo` or an `icon` that isn't a group, like `logo: /logo.svg`, is
  passed over, as an `image` is (0091), and so is a `dark` without the
  logo's own `url`.
- The link check is as it was, and reads both.
- The manual has little's logo, in `docs/images/`: `logo.svg`, the
  elephant in `#0c0c0e`, `logo-dark.svg`, in `#fafafb`, and `icon.svg`,
  which chooses between the two itself. Its preview's image is the
  elephant too, `card.jpg`, in place of `card.png`. "Choosing a logo and
  an icon", in "Configuring", documents the settings, and "Making a theme"
  how another theme reads them.
- It isn't a breaking change: how the built-in theme's pages are written
  isn't public
  ([0051](./0051-semantic-versioning-and-conventional-commits.md)). It's a
  feature, so it raises little's minor version
  ([0058](./0058-features-raise-the-minor-version.md)).
- No new crates.

## Consequences
- A site shows its logo in its header, and its icon in a browser's tab,
  with a few lines of `little.yml`, at the root of a domain or under a
  path.
- A logo in one ink takes two files in the header, and an icon that
  follows the system a third, as the manual's do.
- The logo follows the toggle: with the system light and the toggle dark,
  and the other way round, the header shows the elephant in the ink for
  the page, in Chrome 158 and Safari 27.2's WebKit.
- A site without a logo looks as it did. Its header, at 320px, 360px,
  390px, 430px, and 1280px wide, and its drawer, at 320px and 390px, with
  a short name and with "Quantum Computing Applications", with and without
  a menu of versions, are the same to the pixel in WebKit, before and
  after, and so is its drawer in Chrome. Chrome's screenshots of its
  header differ in five pixels at most, in the places where two
  screenshots of one build differ.
- Beside a logo, a name has less room, by the logo's width and a gap: at
  320px wide, beside the elephant, that long name keeps its first word,
  and is cut short in its second.
- A site with two logos loads both on every page, so the toggle shows the
  other at once.
- A logo or an icon that isn't in the built site is warned of as a broken
  link, by each page that names it, the 404 page among them.
- Search doesn't take the logo for a page's image: Pagefind's index has
  each page's title, as before.
- A theme that builds on the built-in one, and styles `.brand` as the
  name's box, styles `.brand-name`.
- Another theme reads the same keys, or its own, as with `image` (0091).
- Limits, for now:
  - the name is always beside the logo, so a logo with the name in it
    shows the name twice;
  - beside a wide logo, a phone has little room for a name;
  - a logo is as wide as its image, which a page learns as the image
    loads, so the name moves over as it does, the first time;
  - a site has one icon, with no `sizes`, no `apple-touch-icon`, and no
    manifest;
  - nothing checks an icon's `type` against its file, or that a browser
    can draw either image;
  - a logo is an image, so forced colours leave it as it is, whatever they
    put behind it;
  - a redirect's page names no icon;
  - on a site with versions
    ([0040](./0040-versions-from-git-refs.md)), each version shows its own
    file at each `url`, as with a preview's image (0091), so a version
    from a ref that hasn't the files names ones that aren't there, which
    the link check warns of. A whole address is the same in each.
