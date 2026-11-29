---
title: Configuring
description: Name your site, and choose its language, logo, colours, fonts, folders, and repository, in little.yml.
---

# Configuring

A site's settings go under `site` in `little.yml`, next to its `docs/`
folder:

```yaml
# little.yml
site:
  name: My Project
  description: Docs that just work
```

Set only what you want to change. Everything else has a default, from
little or the theme, so the file can be empty, or missing. `little config`
prints every setting your site ends up with, and
[Settings](../reference/settings.md) lists them all, with how they combine.

## The built-in theme's settings

Each goes under `site`:

| Key | Default | Used for |
| --- | ------- | -------- |
| `name` | `Documentation` | the site's title, in the header and the browser's tab |
| `description` | none | the meta description of each page without [its own](../writing/frontmatter.md) |
| `language` | `en` | the [language](#choosing-the-sites-language) the site's written in |
| `territory` | `US` | the country it's written for |
| `logo.url` | none | the [logo](#choosing-a-logo-and-an-icon) before the site's name, in the header |
| `logo.dark.url` | none | the logo a dark page shows in its place |
| `icon.url`, `icon.type` | none | the icon in a browser's tab, and what type of image it is |
| `image.url` | none | the image a link preview shows |
| `image.type`, `width`, `height`, `alt` | none | what a link preview says of the image |
| `theme.colors.primary` | `"#7c3aed"` | links, markers, the tint of the greys, and the Important [callout](../writing/markdown.md#callouts) |
| `theme.colors.info`, `success`, `warning`, `danger` | a blue, a green, an amber, and a red | the Note, Tip, Warning, and Caution callouts |
| `theme.fonts.body` | the system's | the text's `font-family` |
| `theme.fonts.heading` | the body's | the headings', and the site's name's |
| `theme.fonts.code` | the system's monospace | code's |
| `theme.radius` | `0.5rem` | how round corners are |
| `search.enabled` | `true` | the [search](../writing/search.md) box in the header, and its index |
| `repository.url` | none | links to the [repository](#choosing-the-sites-repository), and to each page's file in it |
| `generator.enabled` | `true` | the line in the footer, and the tag in each page, that [say what built the site](#saying-what-built-the-site) |

## Choosing the site's language

little takes a site to be in English, as it's written in the United States.
For another language, or another country, set `language` to the language's
code, and `territory` to the country's:

```yaml
# little.yml
site:
  language: pt
  territory: BR
```

The built-in theme writes them together, as `pt-BR`, for each page's
language, which [search](../writing/search.md#whats-indexed) matches words
by, and for its [link preview](publishing.md#link-previews). A language's
region is its `territory`, so write `en` and `GB`, not `en-GB`.

## Choosing a logo and an icon

To show your logo before the site's name, and your icon in a browser's tab,
set `logo` and `icon`:

```yaml
# little.yml
site:
  logo:
    url: /images/logo.svg
    dark:
      url: /images/logo-dark.svg
  icon:
    url: /images/icon.svg
    type: image/svg+xml
```

Each `url` is an image's URL from the root of your site, so this logo is
`docs/images/logo.svg`, or its whole address, for an image that's
elsewhere. The header draws a logo 24 pixels tall, and as wide as its shape
makes it.

The built-in theme shows `logo.url` on a light page, and `logo.dark.url`
on a dark one. A logo that reads on both needs no `dark`. Your reader can
choose light or dark in the header, whatever their system is, and an SVG
that changes its own colours with `prefers-color-scheme` follows only the
system, so give the header a file for each. That SVG suits `icon`, as a
browser's tabs follow the system too.

`icon.type` is optional: it tells a browser what the icon is before it
loads it.

On a site with [versions](../writing/versions.md), each version shows its
own file at each `url`. To show one logo and icon in them all, give their
whole addresses.

## Choosing colours and fonts

The built-in theme takes its colours, its fonts, and how round its corners
are from `theme`:

```yaml
# little.yml
site:
  theme:
    colors:
      primary: "#0d9488"
    fonts:
      heading: Georgia, serif
    radius: 0.25rem
```

Put a colour in quotes, as YAML reads what follows a `#` as a comment. The
theme takes each colour's hue and strength, and chooses how light it is
itself, so your `primary` reads as a link, and tints the greys, in light
and dark alike, whatever colour it is.

Each font is a CSS `font-family`, and `radius` a CSS length, or `0` for
square corners.

## Choosing folders

little builds a site from `docs/` into `dist/`. To use other folders, set
`source.directory` and `destination`, relative to the folder with
`little.yml`, or absolute:

```yaml
# little.yml
site:
  source:
    directory: ./content
  destination: ./public
```

Each build replaces everything in the destination, so keep only builds
there. To keep some of the source's files out of your site, see
[Leaving files out](../writing/pages-and-files.md#leaving-files-out).

## Choosing the site's repository

Set `repository.url` to your repository's address, as your browser shows
it:

```yaml
# little.yml
site:
  repository:
    url: https://github.com/withlittle/little
```

The built-in theme links to it in its header. On github.com or gitlab.com,
it also links to view and edit each page's file, on the `main` branch,
unless you set another beside the `url`, like `branch: trunk`.

Each link has a switch of its own, `repository.view` and
`repository.edit`, under `page`. To link only to where a page's file is
viewed, turn `edit` off:

```yaml
# little.yml
page:
  repository:
    edit:
      enabled: false
```

A page's [frontmatter](../writing/frontmatter.md#frontmatter-wins) can turn
its own links off, or change a link's `url`, on a page that's generated
from something else.

## Saying what built the site

The built-in theme says your site is built with little, twice on each
page: in its footer, with a link to this manual, and in a
[`generator`](https://html.spec.whatwg.org/multipage/semantics.html#meta-generator)
tag in its `<head>`, with little's version. To say neither, turn
`generator` off:

```yaml
# little.yml
site:
  generator:
    enabled: false
```

The page then has no footer.
