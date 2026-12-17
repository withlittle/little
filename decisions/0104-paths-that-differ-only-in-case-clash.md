# 0104 — Paths that differ only in case clash

- Status: accepted
- Date: 2026-12-17
- Amends: [0013](./0013-pages-that-clash.md),
  [0083](./0083-redirects-from-old-urls.md)

## Context
little stops the build when two of the files a site writes would be one
file ([0013](./0013-pages-that-clash.md)), but it compared their paths
exactly. On a disk that ignores case, as macOS's and Windows' do by
default, `Guide/index.html` and `guide/index.html` are one file, so a
redirect from `/Guide/` to `/guide/`
([0083](./0083-redirects-from-old-urls.md)) was written over the page it
leads to, which then sent its reader on to itself, and the build said
nothing. Two pages, or a page and a static file, whose paths differ only
in case replaced each other the same way. On Linux both were written, and
a host that ignores case serves one of them.

## Options considered
- **What to do:** carry on, as before; warn, as `jekyll doctor` does of
  URLs that differ only in case; or stop the build, as Eleventy does: it
  lowercases each file's path before it looks for a clash, and has a
  setting to allow one.
- **Where:** only on a disk that ignores case, where a file is lost; or on
  every system, as a site built on Linux may be served by a host that
  ignores case, and is built by its authors on macOS.
- **On a site with versions,** each version leaves out a redirect from
  where it has a page or a file (0083): leave out one from where it has
  one in another case too, or stop the build.

## Decision
- Two files whose paths differ only in case clash, as two at one path do,
  on every system, and the error says why:
  `the redirect from /Guide/ clashes with the page built from ./docs/guide/README.md on a disk that ignores case, as macOS's and Windows' do`.
- That's so for every file a site writes, as 0013 checks them: pages,
  redirects, static files, a version's folder, and little's own files.
  A page beside a folder of its name in another case, like `Guide.html`
  beside `guide/`, clashes too.
- Paths are compared in lowercase, as Eleventy compares them, and no
  setting allows a clash.
- A redirect gives way to a page or a file in another case wherever it
  gives way to one in the same case: on a site with versions, a version
  leaves it out, and one from every page under a folder gives way to a
  page, a file, or a redirect from that URL alone.

## Consequences
- A redirect, page, or file can't silently replace another on macOS or
  Windows.
- A site with two files whose paths differ only in case, which built on
  Linux, doesn't build until one is renamed.
- A site without versions can't redirect from a page's URL in another
  case, like `/Guide/` to `/guide/`: a host that ignores case serves the
  page there already, and one that keeps case serves nothing.
