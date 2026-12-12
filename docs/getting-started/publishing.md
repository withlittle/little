---
title: Publishing
description: Publish a site on a static host, or on GitHub Pages with a workflow.
---

# Publishing

```sh
little build
```

This builds your site into `dist/`, for a [static host](#choosing-a-host)
to serve. On GitHub Pages, a [workflow](#publishing-on-github-pages) can
publish it each time you push.

## Choosing the site's URL

If your site is published under a path, like `https://example.com/docs`,
set `url` to its address:

```yaml
# little.yml
site:
  url: https://example.com/docs
```

little adds the path, `/docs`, to every link, so write links without it.
`little serve` serves the site under the path too, at
<http://127.0.0.1:8080/docs/>, so you see it as it'll be published.

A site at the root of its domain, like `https://docs.example.com`, needs
`url` only for what's written with its whole address, like its
[link previews](#link-previews) and its [sitemap](#a-sitemap).

## Choosing a host

little builds each page into a file named for it, so the page at
`/guide/install` is `dist/guide/install.html`. Your host must serve that
file at the page's URL, without the `.html`, as GitHub Pages does. Some
hosts call this clean URLs, and have a setting to turn it on.

## A 404 page

A theme's 404 page is built to `dist/404.html`, where most hosts look for
one, and `little serve` shows it too. The built-in theme has one. To change
what it says, set `error`:

```yaml
# little.yml
site:
  error:
    title: Nothing here
    description: This page has moved, or never was.
```

Its link to the home page is one of the
[theme's phrases](configuring.md#changing-what-the-theme-says).

## Link previews

Where a link to one of your pages is shared, in a chat or on a social
network, it shows the page's title and description, which the built-in
theme writes as [Open Graph](https://ogp.me/) tags. To show an image too,
set `image`, beside the site's `url`:

```yaml
# little.yml
site:
  url: https://example.com/docs
  image:
    url: /images/card.jpg
    type: image/jpeg
    width: 1200
    height: 630
    alt: My Project's display image
```

`image.url` is the image's URL from the root of your site, so this one is
`docs/images/card.jpg`, or its whole address, for an image that's
elsewhere. A JPEG or PNG of 1200 × 630 pixels, under 5 MB, is what most
apps ask for. The other keys are optional: `type`, `width`, and `height`
tell an app what the image is before it loads it, and `alt` describes it to
a reader who can't see it.

A preview gives the site's
[language and territory](configuring.md#choosing-the-sites-language) too,
as `en_US`.

A page's [frontmatter](../writing/frontmatter.md) can set its own `image`
and `territory`. Each key it sets goes over the site's, so a page with an
image as large as the site's sets only its `url` and `alt`:

```markdown
---
image:
  url: /images/install.jpg
  alt: little, installing in a terminal
---
```

On a site with [versions](../writing/versions.md), each version shows its
own file at `image.url`. To show one image in them all, give its whole
address.

## A sitemap

For search engines, the [`sitemap`](../plugins/sitemap.md) plugin writes a
`sitemap.xml` of your site's pages. For AI agents, the
[`llmstxt`](../plugins/llms-txt.md) plugin writes an `llms.txt` of them.

## Checking it first

```sh
little build --strict
```

This fails on anything [`little build`](../reference/commands.md#little-build)
warns of, like a broken link. Run it in CI, so a broken site isn't
published.

## Publishing on GitHub Pages

To publish your site each time you push to `main`:

1. In `little.yml`, set `url` to the address GitHub Pages gives you, like
   `https://<owner>.github.io/<repo>`.
2. In your repository's settings, under **Pages**, set **Source** to
   **GitHub Actions**.
3. Add this workflow:

   ```yaml
   # .github/workflows/docs.yml
   name: Docs

   on:
     push:
       branches: [main]

   permissions:
     contents: read
     pages: write
     id-token: write

   concurrency:
     group: pages
     cancel-in-progress: false

   jobs:
     build:
       runs-on: ubuntu-latest
       steps:
         - uses: actions/checkout@v7
         - run: |
             curl -fsSL https://github.com/withlittle/little/releases/download/v0.4.0/little-x86_64-unknown-linux-musl.tar.gz \
               | sudo tar -xz -C /usr/local/bin little
         - run: little build --strict
         - uses: actions/upload-pages-artifact@v5
           with:
             path: dist

     deploy:
       needs: build
       runs-on: ubuntu-latest
       environment:
         name: github-pages
         url: ${{ steps.deployment.outputs.page_url }}
       steps:
         - id: deployment
           uses: actions/deploy-pages@v5
   ```

The workflow downloads the version of little in its `curl` URL, so every
build uses the same little until you change it to a newer
[release](https://github.com/withlittle/little/releases). For a site in
its own folder, like `website/`, run `little -C website build --strict`,
and upload `website/dist`.

If you publish from a branch instead, put an empty `.nojekyll` file at its
root. Without one, GitHub Pages builds the branch with Jekyll, which makes
a page of its own from each
[page's file](../writing/pages-and-files.md#a-pages-file).
