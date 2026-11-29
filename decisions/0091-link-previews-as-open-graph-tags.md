# 0091 — Link previews, as Open Graph tags

- Status: accepted; amended by
  [0092](./0092-a-slash-in-a-template-as-its-written.md), which writes the
  `/` of a `type`, and of any other text, as it is, and by
  [0093](./0093-a-sites-language-and-territory-from-little.md), which has
  little default `territory`, as `US`, writes it in `<html lang>` too, and
  gives the 404 page the tags, and by [0094](./0094-a-sites-logo-and-icon.md),
  which gives the manual little's logo for its image, as
  `docs/images/card.jpg`
- Date: 2026-11-29

## Context
Where a link to a page is shared, in a chat app like Slack, or on a social
network like LinkedIn, Facebook, or X, the app shows a preview of the page:
its title, a description, and an image. Each reads them from the page's
[Open Graph](https://ogp.me/) tags, `<meta property="og:…">`, in its
`<head>`. A page without them gets what the app can guess, and no image.

The built-in theme writes none. It writes a `<title>`, the page's title
and the site's name, and a meta description, the page's own or the site's
([0068](./0068-the-sites-description-as-a-meta-description.md)).
[0014](./0014-site-url-and-its-path.md) gave themes `absolute_url`, with a
preview's `og:image` as its example, and
[0046](./0046-plugin-hooks.md) gave "add Open Graph tags to the theme's
`<head>`" as a use of a plugin's hooks, but no theme or plugin of little's
writes them.

What the protocol asks, and the apps that read it:

- A page has four tags at least: `og:title`, `og:type`, `og:url`, and
  `og:image`. Each URL is whole, with its scheme and host.
- An image can say its `og:image:type`, `width`, `height`, and `alt`. A
  page with an image should describe it, the protocol says, and Facebook
  draws an image the first time a link is shared only if it's told its
  size.
- `og:locale` is a language and a territory, like `en_US`, which is what a
  page without one is taken to be.
- Facebook asks for an image of 1200 × 630 pixels or more, and LinkedIn
  of 1200 × 627, each 1.91 times as wide as it's tall, and they take one
  of up to 8 MB and 5 MB.
- Slack reads as little of a page as it can, so the tags go near the top.
- X is said to read a page's Open Graph tags, and to draw its image large
  only where `<meta name="twitter:card">` asks it to. Its own docs on
  cards couldn't be read when this was written: Starlight, Hugo, and
  Material for MkDocs each write that tag beside their Open Graph tags.

Other generators: Starlight writes a title, type, URL, locale,
description, and site name, with no image. Docusaurus has one image for
the site, in its theme's config, and a page's own in its front matter,
where jekyll-seo-tag and Hugo read one too. Material for MkDocs, in a
plugin a site turns on, and sphinxext-opengraph each draw a card for every
page, with its title on it, which takes image libraries and fonts.
VitePress and mdBook write none.

## Options considered
- **In little, in a plugin, or in the theme,** by the tests
  [0083](./0083-redirects-from-old-urls.md) lists:
  - who needs it: any site whose links are shared, which is most;
  - whether a plugin can do it well: one could rewrite the theme's
    template, in `theme`, or every page, in `html`, which has
    `little serve` render every page on every save
    ([0076](./0076-rebuilding-only-what-differs.md));
  - whether the rest of the build needs to know of it: only the link
    check, for the image;
  - what it costs every site's binary: nothing;
  - who writes its markup: these are tags in a `<head>` the theme writes,
    from what it's given already. Written by a plugin, or by little, no
    theme could change them.
- **The title:** the page's title alone, with the site's name only in
  `og:site_name`, as the protocol's own example has a film's page, and the
  site's name for a home page titled "Home", as this manual's is; or the
  page's `<title>`, whatever it is, so a page has one title, in a
  browser's tab, a search result, and a preview.
- **The type:** `website`, which the protocol gives any page that says
  nothing else; or `article`, as Starlight writes, which is for a page
  with a date and an author.
- **The locale:** none, as `site.language` is a language, like `en`,
  without a territory; the region of a `language` that has one, like
  `en-GB`, which a template would have to take apart; or a setting of its
  own, `territory`, beside `language`.
- **The image:** its URL alone; or a group, with each thing the protocol
  lets a page say of its image.
- **Where a site sets it:** under `site`, as its `description` is, for the
  theme to give a page without its own; or under `page`, in `little.yml`,
  as a default for every page's frontmatter
  ([0080](./0080-settings-in-groups-under-site-and-page.md)), which reads
  as each page's image, not the site's.
- **A page's own image:** none, so the image is the site's alone; the
  page's group in place of the site's; or each key the page sets over the
  site's, as frontmatter goes over what's under `page`. An image is a
  page's own, as its `description` is, and says nothing of how little
  builds it, so it's no setting of little's in a page's content
  ([0083](./0083-redirects-from-old-urls.md)).
- **A site without a `url`:** tags whose addresses aren't whole, which the
  protocol doesn't allow; a build that stops, as the sitemap plugin's does
  ([0090](./0090-a-plugin-for-sitemaps.md)), though every site has the
  theme, and a site that's just started has no address yet; or the tags
  that need a whole address left out.
- **An image that isn't there:** lychee reads the links in a page's
  `href`s and `src`s, not in a `<meta>`'s `content`, so a mistyped
  `image.url` builds without a warning, and shows as a preview with no
  image, somewhere its author isn't looking. little reads the tag itself,
  for the link check; or the image goes unchecked.
- **A card drawn for each page,** with its title on it: in the theme,
  which can't draw; in little, with fonts and a rasteriser in every
  site's binary; or in a plugin, later.

## Decision
- The built-in theme writes each page's preview in its `<head>`, after its
  meta description:

  ```html
  <meta property="og:title" content="Install · My Project">
  <meta property="og:description" content="Install little with Cargo.">
  <meta property="og:site_name" content="My Project">
  <meta property="og:type" content="website">
  <meta property="og:locale" content="en_US">
  <meta property="og:url" content="https://example.com/docs/install">
  <meta property="og:image" content="https://example.com/docs/images/card.jpg">
  <meta property="og:image:type" content="image/jpeg">
  <meta property="og:image:width" content="1200">
  <meta property="og:image:height" content="630">
  <meta property="og:image:alt" content="My Project's display image">
  <meta name="twitter:card" content="summary_large_image">
  ```

  - `og:title` is the page's `<title>`: the template writes its `title`
    block twice, so a theme that builds on it, and changes the block,
    changes both.
  - `og:description` is the meta description, the page's `description` or
    the site's, on a page that has one.
  - `og:site_name` is the site's `name`, and `og:type` is `website`.
  - `og:locale` is the site's `language`, up to its first `-`, then the
    territory, on a page that has a territory.
  - `og:url` is `page.url`, through `absolute_url`, on a site with a
    `url`.
  - `og:image` is the image's `url`, through `url` and `absolute_url`, if
    that makes a whole address: one from the root of the site, on a site
    with a `url`, or one that's whole as it's written. Each of the four
    tags after it is written if its key is set.
  - `twitter:card` is `summary_large_image` on a page that has an
    `og:image`, and `summary` on one that hasn't.
- The built-in theme has two more settings, under `site`:

  ```yaml
  site:
    territory: US
    image:
      url: /images/card.jpg
      type: image/jpeg
      width: 1200
      height: 630
      alt: My Project's display image
  ```

  `territory` is a country's two letters, as `og:locale` writes it, and
  `image` a group ([0080](./0080-settings-in-groups-under-site-and-page.md)),
  of the image's `url` and what the tags say of it. Neither has a default,
  and little reads neither: they reach any theme as `site.territory` and
  `site.image`.
- A page's frontmatter sets its own `territory` and `image`, and each key
  it sets goes over the site's, so a page with an image as large as the
  site's sets its `url` and `alt` alone.
- The 404 page has none of the tags, and nor has a redirect, whose
  template is its own.
- The theme writes no `og:image:url` or `og:image:secure_url`, which say
  what `og:image` says; no `twitter:title`, `twitter:description`, or
  `twitter:image`, which X reads from the Open Graph tags; and no
  `article` type.
- The link check reads each page's `og:image`, as it reads a link, so an
  image that isn't in the built site is warned of, by the pages that name
  it. One at the site's own `url` is looked for in the destination, as a
  link to the site's own `url` is.
- The manual has an image of its own, `docs/images/card.png`: its name and
  description, drawn in the built-in theme's colours. "Link previews", in
  "Publishing", documents the settings, and "Making a theme" the tags.
- It isn't a breaking change: how the built-in theme's pages are written
  isn't public
  ([0051](./0051-semantic-versioning-and-conventional-commits.md)). It's a
  feature, so it raises little's minor version
  ([0058](./0058-features-raise-the-minor-version.md)).
- No new crates.

## Consequences
- A link to any page of a site built with the built-in theme shows its
  title and description where it's shared, with nothing to set, and its
  image, once the site sets one, and its `url`.
- A site at the root of its domain, which needed no `url`
  ([0014](./0014-site-url-and-its-path.md)), sets one for its previews to
  have an address and an image.
- An app that shows `og:site_name` beside the title shows the site's name
  twice, as the title ends with it.
- A plugin can draw a card for each page with the hooks there are: it sets
  `page.image` in `page`, and adds each file in `destination`.
- Another theme reads the same keys, or its own. A site that changes
  theme keeps its previews only if the new one reads them.
- MiniJinja writes the `/` of a `type` as `&#x2f;`, as it does any `/` in
  text, which whatever parses the page reads as a `/`.
- A build is no slower for it, though the link check opens each page once
  more, to read its `<head>`. On the site `scripts/bench.sh` makes, of
  2,041 pages, two builds took 7.5 and 7.8 s before, and 7.6 and 8.1 s
  after, and their links were checked in 3.5 and 3.9 s before, and 3.7 and
  3.8 s after, on an Apple silicon Mac: no more than one run differs from
  the next.
- Limits, for now:
  - nothing checks an image's `type`, `width`, or `height` against its
    file, or that an app can draw it: none draws an SVG;
  - a page that sets only its image's `url` keeps what the site says of
    its own, its `alt` too;
  - an `image` that isn't a group, like `image: /card.png`, is passed
    over, as the theme can't stop a build;
  - `<html lang>` is the site's `language`, as it was, without the
    territory;
  - on a site with versions
    ([0040](./0040-versions-from-git-refs.md)), an image from the root of
    the site is each version's own file, so a version from a ref that
    hasn't the file names one that isn't there, which the link check
    warns of. An image at a whole address is the same in each.
