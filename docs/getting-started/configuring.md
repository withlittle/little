---
title: Configuring
description: Name your site, and choose its language, wording, logo, colours, fonts, folders, repository, and footer, in little.yml.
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

Each goes under `site`, but for those that start with `theme`, the theme's
own, which go under `theme`, beside it:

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
| `theme.footer.links` | none | the [links in the footer](#adding-links-to-the-footer) |
| `theme.text` | English | [what the theme itself says](#changing-what-the-theme-says), like "On this page" |
| `search.enabled` | `true` | the [search](../writing/search.md) box in the header, and its index |
| `repository.url` | none | links to the [repository](#choosing-the-sites-repository), and to each page's file in it |
| `copyright.holder` | none | who the [copyright notice](#adding-a-copyright-notice) in the footer names |
| `copyright.rights` | `All rights reserved.` | what the notice says after the holder |
| `copyright.enabled` | `true` | whether a site with a `holder` shows the notice |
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

The theme's own words, like "On this page", are yours to translate, in
[`theme.text`](#changing-what-the-theme-says).

## Changing what the theme says

The built-in theme's own words are in English, like "On this page", above
each page's table of contents. To say one in your site's language, or in
other words, set it under `theme`, in `text`:

```yaml
# little.yml
theme:
  text:
    outline:
      title: Nesta página
    pager:
      previous: Anterior
      next: Próximo
```

Each phrase is in a group, named for the part of the page it's in:

| Key | Default | What it is |
| --- | ------- | ---------- |
| `content.skip` | Skip to content | the link that skips the header and the nav |
| `navigation.title` | Main | the nav's name |
| `navigation.open`, `close` | Menu, Close menu | the buttons that open and close the nav, where it's a menu |
| `version.title` | Version {version} | the name of the button that opens the [menu of versions](../writing/versions.md#the-menu-of-versions) |
| `version.note` | These docs are for version {version}. | the note on each version but the one at `/` |
| `version.root` | Go to version {version} | the note's link to the version at `/` |
| `colors.dark` | Dark mode | the button that switches between light and dark |
| `repository.title` | Repository | the link to your [repository](#choosing-the-sites-repository) |
| `repository.edit`, `view` | Edit this page, View source of this page | the links to a page's file there |
| `breadcrumb.title` | Breadcrumbs | the breadcrumbs' name |
| `outline.title` | On this page | the heading of the table of contents |
| `pager.title` | Previous and next pages | the name of the two links under a page |
| `pager.previous`, `next` | Previous, Next | the links to the pages before and after |
| `code.copy`, `copied` | Copy code, Copied | the button on each [code block](../writing/code.md#copying-code), and what it says once the code is copied |
| `footer.title` | Footer | the name of the [footer's links](#adding-links-to-the-footer) |
| `footer.generator` | Built with {name}. | the line that [says what built the site](#saying-what-built-the-site) |
| `error.home` | Go to the home page | the link on the [404 page](publishing.md#a-404-page) |
| `redirect.title` | Redirecting | the title of a [redirect](../writing/pages-and-files.md#redirects)'s page, where the page it leads to has none |
| `redirect.moved` | This page has moved to {page}. | what a redirect's page says |

Where the page shows an icon, like the button that opens the nav, or
nothing, like the nav's name, the phrase is what a screen reader reads.

A name in braces is where the theme writes what the phrase is about: a
version's title, a link to little, or a link to the page. Keep it in your
phrase, wherever your language puts it, and put a phrase that starts with
one in quotes, like `"{name} built this."`.

The search box's words are Pagefind's, which says them in your site's
[language](#choosing-the-sites-language), if it has it.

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
`source.directory` and `destination.directory`, relative to the folder
with `little.yml`, or absolute:

```yaml
# little.yml
site:
  source:
    directory: ./content
  destination:
    directory: ./public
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

## Adding a copyright notice

To show a copyright notice in each page's footer, name who holds your
site's copyright:

```yaml
# little.yml
site:
  copyright:
    holder: My Project
```

The built-in theme writes `© 2026 My Project. All rights reserved.`, with
the year your site [last changed](../reference/template-data.md#dates), as
git has it, or the year it's built, for a site that isn't in git.

To say something else after the holder, set `rights` beside it, like
`rights: Released under the MIT licence.`, or leave it blank to say
nothing. To show no notice on a site whose theme names a holder, set
`enabled: false`.

## Adding links to the footer

To link to pages like your privacy policy from each page's footer, list
them under `theme`, as `footer.links`:

```yaml
# little.yml
theme:
  footer:
    links:
      - { title: Privacy, url: /privacy }
      - { title: Contact, url: mailto:hello@example.com }
      - { title: Mastodon, url: https://mastodon.example/@my-project }
```

Each `url` is a page's or a file's URL from the root of your site, so the
first of these leads to `docs/privacy.md`, or a whole address, for anything
that's elsewhere. The footer shows the links in the order you list them.

On a site with [versions](../writing/versions.md), a URL from the root of
the site leads to each version's own page. To link to one page from them
all, give its whole address.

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

A page with no copyright notice or links then has no footer.
