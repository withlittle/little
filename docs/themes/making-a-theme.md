---
title: Making a theme
description: A theme's templates, static files, and config, the filters for its URLs, its search box, and its redirects.
---

# Making a theme

A theme is a folder that writes all of a site's HTML:

```text
my-theme/
├── _sass/        # optional: Sass for the stylesheets in _static/ to load
├── _static/      # optional: copied to the site's root, Sass compiled to CSS
├── _templates/   # the templates: default.html alone is enough
└── little.yml    # optional: the theme's config
```

Use it in a site by setting [`theme.source`](choosing-a-theme.md) to
`./my-theme`, or
[build it on another theme](choosing-a-theme.md#building-on-another-theme)
to change only part of that one. The built-in theme's
[`default.html`](https://github.com/withlittle/little/blob/main/theme/_templates/default.html),
[`404.html`](https://github.com/withlittle/little/blob/main/theme/_templates/404.html),
and [`redirect.html`](https://github.com/withlittle/little/blob/main/theme/_templates/redirect.html)
are complete examples.

## Templates

Templates are [MiniJinja](https://docs.rs/minijinja), which is like Jinja2.
Each gets the site's settings as `site`, with its nav as
`site.navigation.items`, and the page as `page`, with its HTML as
`page.content`.
[Template data](../reference/template-data.md) lists everything they get. A
`default.html` can be as small as this:

```html
<!doctype html>
<html lang="{{ site.language }}-{{ site.territory }}">
<head>
  <meta charset="utf-8">
  <title>{{ page.title }} · {{ site.name }}</title>
  <link rel="stylesheet" href="{{ '/assets/style.css' | url }}">
</head>
<body>
  <nav>
    <ul>
      {% for item in site.navigation.items recursive %}
      <li>
        {% if item.url %}<a href="{{ item.url }}">{{ item.title }}</a>{% else %}{{ item.title }}{% endif %}
        {% if item.children %}<ul>{{ loop(item.children) }}</ul>{% endif %}
      </li>
      {% endfor %}
    </ul>
  </nav>
  <main>{{ page.content | safe }}</main>
</body>
</html>
```

`site.language` and `site.territory` are the site's
[language and territory](../getting-started/configuring.md#choosing-the-sites-language),
like `en` and `US`. Every site has both, so they need no default.

little renders each page with the template for its type:

| Page type | Pages | Template |
| --------- | ----- | -------- |
| `home` | `docs/README.md` | `home.html`, else `default.html` |
| `section` | a folder's `README.md`, like `docs/guide/README.md` | `section.html`, else `default.html` |
| `page` | every other `.md` file | `page.html`, else `default.html` |
| `404` | the page a host shows for a URL with no page | `404.html`, else none |
| `redirect` | the page at each URL a [redirect](#redirects) is from | `redirect.html`, else none |

A file a [plugin](../plugins/using-plugins.md#pages-in-other-formats) reads
as a page, like a notebook, has the type a `.md` file in its place would,
so `docs/README.ipynb` is the home page. A theme without a `404.html` has
no 404 page, so the host shows its own. In one, show `page.title` and
`page.description`, which are
[the site's to set](../getting-started/publishing.md#a-404-page).

Templates can `{% extends %}` and `{% include %}` each other, in subfolders
of `_templates/` too, so `default.html` can be a layout that the others
extend. Write the page's HTML as `{{ page.content | safe }}`, or it's
escaped, as everything else a template prints is: its `&`, `<`, `>`, and
quotes, but not its `/`, so a URL needs no `safe`.

## Choosing a page's template

To render some pages with a template of their own, list it under
`theme.templates`, by their URL, or by the plugin that makes them:

```yaml
# little.yml
theme:
  templates:
    urls:
      /api: [reference.html]
      /changelog: [changelog.html]
    plugins:
      jupyter: [notebook.html]
```

- `urls` lists the templates of the page at a URL, from the root of the
  site, and of every page under it: `/api`, or `/api/`, is for `/api/users`
  too, but not `/apis`. A page under more than one has the deepest's. On a
  site with [versions](../writing/versions.md), each is from the root of
  every version.
- `plugins` lists those of every page a plugin
  [adds](../plugins/using-plugins.md#pages-and-files), or
  [reads from a file](../plugins/using-plugins.md#pages-in-other-formats)
  in its format, by the plugin's name in `plugins`.
- `types` lists those of each [type of page](#templates), which little
  sets as the table above has them, like `home: [home.html, default.html]`.

Each is a list, even of one, of templates in `_templates/`. little renders
a page with the first the theme has of its URL's, then its plugin's, then
its type's, so a page under `/api`, in a theme without a `reference.html`,
is rendered with `page.html`, or `default.html`. If the theme has none of
them, the build stops. The 404 page and redirects have their type's alone.

Set them in a theme's `little.yml`, for every site that uses it, or in a
site's own. To add a template to a theme that isn't yours,
[build on it](choosing-a-theme.md#building-on-another-theme).

## Static files

Everything in `_static/` is copied to the site's root as it is, except
[Sass](sass.md), which is compiled to CSS, so `_static/assets/style.css`
becomes `/assets/style.css`. A site can
[replace any of them](../writing/pages-and-files.md#images-and-other-files).
[Styling Markdown](styling-markdown.md) shows the HTML your stylesheets
style.

## A theme's config

A theme's `little.yml` sets defaults beneath the site's own: for the
theme's own settings, under `theme`, for what its templates use of the
site's, like `name`, and for those of little's
[settings](../reference/settings.md) that suit it:

```yaml
# my-theme/little.yml
theme:
  accent: "#0d9488"
  footer:
    links: []
site:
  name: Documentation
  search:
    enabled: true
page:
  outline:
    depth:
      max: 3
```

The built-in theme's
[`little.yml`](https://github.com/withlittle/little/blob/main/theme/little.yml)
is like this.

`theme` is yours: name its settings as you like, for whatever your theme
draws, like its colours, or its footer's links, and for what it says, as
the built-in theme's
[`text`](../getting-started/configuring.md#changing-what-the-theme-says)
is, so a site in another language can translate it. Your templates get
them as
[`theme`](../reference/template-data.md#theme), like `{{ theme.accent }}`,
and a site changes one under `theme` in its own `little.yml`. little reads
only four of them:

- `theme.source` and `theme.enabled`, to
  [build on another theme](choosing-a-theme.md#building-on-another-theme).
- `theme.mermaid`, for [its diagrams' look](../writing/diagrams.md#choosing-how-diagrams-look).
- `theme.templates`, to [choose each page's template](#choosing-a-pages-template).

Under `site`, a theme might set:

- `search.enabled`, for a theme with a [search box](#a-search-box).
- `markdown.highlight`, for the
  [classes its CSS colours](../writing/code.md#choosing-how-code-is-highlighted).
- `markdown.math: tex` and `markdown.mermaid: false`, for a theme that
  [renders math, or draws diagrams, with a script](styling-markdown.md#loading-a-script-a-site-needs).

Under `plugins`, it names the [plugins](../plugins/using-plugins.md) its
sites use, and its templates get those a site uses as
[`plugins`](../reference/template-data.md#plugins).

Under `page`, it might set `outline.depth.max`, for the headings its
[tables of contents](../writing/navigation.md#tables-of-contents) list, or
anything else [every page](../writing/frontmatter.md#for-every-page) has.

## URLs in a theme

Every URL little gives a theme, like `page.url` and those in
`site.navigation.items`, already has the path of the site's
[`url`](../getting-started/publishing.md#choosing-the-sites-url) before it.
For the URLs a theme writes itself, little adds two filters, `url` and
`absolute_url`:

```html
<link rel="stylesheet" href="{{ '/assets/style.css' | url }}">
<link rel="canonical" href="{{ page.url | absolute_url }}">
<meta property="og:image" content="{{ '/og.png' | url | absolute_url }}">
```

`url` puts the path before a URL from the root of the site, so
`{{ '/assets/style.css' | url }}` is `/little/assets/style.css` for a site
at `https://withlittle.github.io/little`. Don't put little's own URLs
through it, or they get the path twice.

`absolute_url` puts the site's scheme and host before a URL that has the
path, for a link preview, a canonical link, or a feed, so
`{{ page.url | absolute_url }}` is
`https://withlittle.github.io/little/guide/install`. On a site without a
`url`, it gives the URL back as it is. For one of the theme's own URLs,
like `/og.png`, use both filters. Both leave a URL that isn't from the root
of the site, like `https://…` or `#…`, as it is.

On a site with [versions](../writing/versions.md), each version is built as
if it were published at its `url`, so `{{ '/' | url }}` is the version's
home page, and `{{ '/pagefind/pagefind.js' | url }}` its search. The
theme's static files are at the root of the site, for every version, so
`{{ '/assets/style.css' | url }}` is the same stylesheet in each, unless a
version has a file of its own at that path.

A theme's CSS can't use the filters, so link to fonts and images from a
stylesheet relative to it, like `url(fonts/inter.woff2)`.

## Link previews

Where a link to a page is shared, it shows what the page's
[Open Graph](https://ogp.me/) tags say, so write them in your template's
`<head>`:

```html
<meta property="og:title" content="{{ page.title }} · {{ site.name }}">
<meta property="og:type" content="website">
<meta property="og:locale" content="{{ site.language }}_{{ site.territory }}">
{% if site.url %}
<meta property="og:url" content="{{ page.url | absolute_url }}">
{% if site.image and site.image.url %}
<meta property="og:image" content="{{ site.image.url | url | absolute_url }}">
{% endif %}
{% endif %}
```

A preview takes only whole addresses, which a site without a `url` hasn't.
`site.image` is a
[key of the site's own](../reference/settings.md#your-own-settings), not
one of little's. It's what the built-in theme
[reads](../getting-started/publishing.md#link-previews), with each
page's own `image` and `territory`, so a theme that reads them too suits a
site as it is. The built-in theme's
[`default.html`](https://github.com/withlittle/little/blob/main/theme/_templates/default.html)
writes them all.

## A logo and an icon

A site's `logo` and `icon` are
[keys of its own](../reference/settings.md#your-own-settings) too, which
the built-in theme
[reads](../getting-started/configuring.md#choosing-a-logo-and-an-icon), so
a theme that reads them suits a site as it is:

```html
{% if site.icon and site.icon.url %}
<link rel="icon" href="{{ site.icon.url | url }}">
{% endif %}
{% if site.logo and site.logo.url %}
<img src="{{ site.logo.url | url }}" alt="{{ site.name }}">
{% endif %}
```

`site.icon.type` is the icon's type, where a site gives one, and
`site.logo.dark.url` its logo for a dark page, where it has another for
one.

## A search box

To give your theme a search box, set `search.enabled` to `true` in its
`little.yml`, so little [indexes](../writing/search.md) each site built
with it. The
quickest box is [Pagefind](https://pagefind.app/)'s own, which the built-in
theme uses:

```html
<!-- In <head>, before the theme's stylesheet -->
{% if site.search.enabled %}
<link rel="stylesheet" href="{{ '/pagefind/pagefind-component-ui.css' | url }}">
<script src="{{ '/pagefind/pagefind-component-ui.js' | url }}" defer></script>
{% endif %}

<!-- Where its button goes -->
{% if site.search.enabled %}
<pagefind-modal-trigger></pagefind-modal-trigger>
<pagefind-modal></pagefind-modal>
{% endif %}
```

Wrap the box in `{% if site.search.enabled %}`, as above, since a site can
turn search off. Load Pagefind's script with `defer`, not as the module its
docs show, so it finds the index beside it, under the path of the site's
[`url`](../getting-started/publishing.md#choosing-the-sites-url).

Pagefind's own selectors are as specific as an ID, so restyle its box with
its `--pf-*` CSS variables, like those at the end of the built-in theme's
[`style.css`](https://github.com/withlittle/little/blob/main/theme/_static/assets/style.css).
For a box of your own, use Pagefind's
[JavaScript API](https://pagefind.app/docs/api/), from
`{{ '/pagefind/pagefind.js' | url }}`. little indexes each page in the
language of its `<html lang>`, so give it one.

## Redirects

little renders `redirect.html` for each of a site's
[redirects](../writing/pages-and-files.md#redirects), at the URL it's
from, to send the reader on to `page.redirect.url`:

```html
<!doctype html>
<html lang="{{ site.language }}-{{ site.territory }}">
<head>
  <meta charset="utf-8">
  <title>{{ site.name }}</title>
  <meta name="robots" content="noindex">
  <link rel="canonical" href="{{ page.redirect.url | absolute_url }}">
  <meta http-equiv="refresh" content="0; url={{ page.redirect.url }}">
</head>
<body>
  <a href="{{ page.redirect.url }}">{{ page.redirect.title or "This page has moved" }}</a>
</body>
</html>
```

The `<meta http-equiv="refresh">` sends the reader on at once, with no
script, and the link is for a browser that doesn't follow it.
`page.redirect.url` already has the path of the site's `url`, unless it's
another site's address. `page.redirect.title` is the title of the page it
leads to, if it's one of the site's.

A theme without a `redirect.html` writes no redirects, and `little build`
warns of a site that lists some.

## A menu of versions

On a site with [versions](../writing/versions.md), `page.versions` lists
them in the order of `versions`, each with the `url` of this page in that
version, if it has one, else of its home page, so a menu can keep the
reader on the page they're reading. `site.version` is the `title` of the
one being built:

```html
{% if site.versions and site.versions | length > 1 %}
<nav aria-label="Versions">
  <ul>
    {% for version in page.versions %}
    <li><a href="{{ version.url }}"{% if version.title == site.version %} aria-current="true"{% endif %}>{{ version.title }}</a></li>
    {% endfor %}
  </ul>
</nav>
{% endif %}
```

A site without `versions` has no `site.versions`, `site.version`, or
`page.versions`, and one with a single version needs no menu. Each `url`
already has the path of the site's `url`, so don't put it through the `url`
filter.

Each entry has the keys it's written with in `versions`, like `ref`, and
any of your own, like `released`, for the theme to show. little sets its
`url`, and its `root`, which is true only for the version at `/`, so
`page.versions | selectattr("root") | first` is that one.

## A page's file

`page.source.url` is where little copies
[the page's file](../writing/pages-and-files.md#a-pages-file), for a theme
to link to. A page in another format has its own file, like a notebook's
`.ipynb`, or the OpenAPI document a page is made from.

`page.markdown.url` is where the page is as Markdown, whatever it's
written in, which the built-in theme offers in its `<head>`, for whatever
reads it better than HTML:

```html
{% if page.markdown.url %}
<link rel="alternate" type="text/markdown" href="{{ page.markdown.url }}">
{% endif %}
```

Test for each first: the 404 page has neither, nor has a redirect, or a
page whose `source` is off, and most pages a plugin adds have no
`page.source.url`. Each URL already has the path of the site's `url`.

## When a page last changed

`page.modified` is when the page last changed, and `page.created` when it
was created, as git has them, for a theme to show:

```html
{% if page.modified %}
<p>Last updated on <time datetime="{{ page.modified }}">
  {{ page.modified | dateformat(format="%-d %B %Y") }}</time>.</p>
{% endif %}
```

Each is a time, like `2026-11-19T02:37:42Z`, which the
[`dateformat` filter](../reference/template-data.md#filters) writes as its
`format` says, here as `19 November 2026`. Test for one before you write
around it, as [a page can have none](../reference/template-data.md#dates),
like one that isn't committed yet.

## A copyright notice

A site's `copyright` is a
[key of its own](../reference/settings.md#your-own-settings), which the
built-in theme
[reads](../getting-started/configuring.md#adding-a-copyright-notice), so a
theme that reads it suits a site as it is. Set what a site can leave out,
its `enabled` and its `rights`, in your theme's `little.yml`:

```yaml
# my-theme/little.yml
site:
  copyright:
    enabled: true
    rights: All rights reserved.
```

Write the notice for a site that names its `holder`:

```html
{% if site.copyright.enabled and site.copyright.holder %}
<p>&copy; {{ site.modified | default(site.built) | dateformat(format="%Y") }}
  {{ site.copyright.holder }}. {{ site.copyright.rights }}</p>
{% endif %}
```

`site.modified` is when the site's newest commit was made, so the notice
has the year the site last changed, without editing it each January.
`site.built`, when little builds the site, stands in on a site that isn't
in git, which has no `site.modified`.

## What built the site

`site.generator` is what built the site: little's `name`, its `version`,
and the `url` of this manual. Write the first two as each page's
[`generator`](https://html.spec.whatwg.org/multipage/semantics.html#meta-generator)
tag, and link to the third where your theme credits little:

```html
<!-- In <head> -->
{% if site.generator.enabled %}
<meta name="generator" content="{{ site.generator.name }} {{ site.generator.version }}">
{% endif %}

<!-- In the footer -->
{% if site.generator.enabled %}
<p>Built with <a href="{{ site.generator.url }}">{{ site.generator.name }}</a></p>
{% endif %}
```

Wrap each in `{% if site.generator.enabled %}`, as above, since a site can
[turn it off](../getting-started/configuring.md#saying-what-built-the-site),
and then has none of the three.
