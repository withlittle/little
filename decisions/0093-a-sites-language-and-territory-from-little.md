# 0093 — A site's language and territory, from little

- Status: accepted
- Date: 2026-11-29
- Amends: [0091](./0091-link-previews-as-open-graph-tags.md)

## Context
A site's `language` was its theme's to default: the built-in theme's
`little.yml` set `en`, and little's set none, as only the settings little
owns have a default there.
[0091](./0091-link-previews-as-open-graph-tags.md) added `territory`,
beside it, with no default, for `og:locale`. So:

- a page had an `og:locale` only on a site that set a territory, which
  most don't;
- a template couldn't count on either: the built-in theme's wrote
  `site.language | default('en')`, took the language up to its first `-`,
  in case it had a region, like `en-GB`, and tested for a territory;
- a region had two places to be written, `language` and `territory`.

A site's language is the site's. Its theme knows it no better than little
does, so a default is a guess in either `little.yml`, and each theme that
makes one makes the same. What differs is who can count on it: a theme's
default is there for that theme's sites, and little's for every theme's.

Each page says its language twice: in `<html lang>`, as a language and
its region, like `en-US`, and in `og:locale`, as the same two with a `_`.
Search indexes each page by its `<html lang>`
([0019](./0019-site-search.md)): Pagefind keeps an index for each tag,
stems by the tag's language, up to its first `-`, and searches, from a
page, the index for that page's tag.

0091 also left the tags off the 404 page, as a page at no address to
share. A link to a page that's gone is shared like any other.

## Options considered
- **Who defaults them:** each theme, as before; or little, for every
  theme.
- **What a site that sets neither says:** no territory, so no
  `og:locale`; or `en` and `US`, which is what Open Graph takes a page
  without an `og:locale` to be.
- **A region in `language`,** like `en-GB`, which a template takes apart;
  or `language` as the language alone, with its region in `territory`.
- **`<html lang>`:** the language alone, as before, and as the W3C
  advises, which is to keep a tag as short as tells it from another in
  its context: it names no harm in a region, and gives spell-checking as
  a use for one. Or the language and territory, the same two the preview
  gives, so a site says one thing in both.
- **A page's own `territory`** (0091): in its `<html lang>` too, which
  would index it apart from the site's other pages, where their search
  can't find it; in its preview alone; or dropped.
- **A `territory` left blank,** which a template prints as `None`: a test
  for it in the built-in theme, as it had; or a build that stops.
- **A region written in `language`,** as it could be before: read, and
  taken apart; or not, as no name or form from before is
  ([0080](./0080-settings-in-groups-under-site-and-page.md)).
- **The 404 page:** without the tags; or with them, as any page.

## Decision
- little's `little.yml` sets both, and the built-in theme's sets neither:

  ```yaml
  site:
    language: en
    territory: US
  ```

  They're little's settings now, in the manual's list of them, though
  little reads neither: they're for every theme to write.
- `language` is the language alone, by its code, like `pt`, and
  `territory` its country's, like `BR`. A region goes in `territory`, and
  nothing reads one in `language`.
- A theme writes them as they are:

  ```html
  <html lang="{{ site.language }}-{{ site.territory }}">
  <meta property="og:locale" content="{{ site.language }}_{{ site.territory }}">
  ```

- The built-in theme writes `<html lang>` so, on each page and each
  redirect, and `og:locale` on each page. A page's own `territory`
  (0091) goes over the site's in its `og:locale` alone, so every page is
  in the site's one search index.
- On a site that leaves `territory` blank, the built-in theme writes the
  language alone in `<html lang>`, and an `og:locale` only on a page with
  a territory of its own.
- The 404 page has each tag a page has: the title and description the
  site gives it, in `site.error`, the address of its file, like
  `https://example.com/docs/404.html`, and the site's image. A redirect
  still has none.
- `AGENTS.md`'s second principle leaves a site's name and look to its
  theme, not its language.
- It's a breaking change for a site that wrote a region in `language`,
  like `pt-BR`, which now reads as `pt-BR-US`: it writes `language: pt`
  and `territory: BR`. A theme that reads `site.language` reads what it
  did, and `territory` hasn't been released.
- No new crates.

## Consequences
- Every page of every site has an `og:locale`, with nothing to set, and a
  theme writes a page's language without a default or a test.
- A site in another language, or for another country, sets both. One
  that sets only `language: fr` says `fr-US`, and `fr_US`, until it sets
  its territory: `little config` prints both.
- A page says `en-US` where it said `en`, on a site that sets neither, as
  its preview always has. Search stems as it did: for `en-us`, Pagefind
  writes the stemmer it writes for `en`, byte for byte, under the tag's
  name.
- An app that previews an address that answers 404 shows the site's name
  and image for it. Whether any does wasn't tested: one that doesn't
  reads no tags.
- The link check reads the 404 page's `og:image` too, so an image that
  isn't there is warned of by the 404 page as well.
- Limits, for now:
  - a locale that isn't a language and a country, like Facebook's
    `es_LA`, or a language with a script, like `zh-Hant`, is written only
    as the two settings write it;
  - a theme that writes the two as above prints `None` for a territory
    left blank, as MiniJinja does for any setting left blank;
  - nothing checks that either is a code.
