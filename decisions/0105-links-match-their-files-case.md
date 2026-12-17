# 0105 — Links match their files' case

- Status: accepted
- Date: 2026-12-17
- Amends: [0016](./0016-checking-links.md)

## Context
lychee looks for a link's file on the disk
([0016](./0016-checking-links.md)). On a disk that ignores case, as
macOS's and Windows' do by default, a link to `Install.md`,
`/Guide/install`, or `Images/logo.png` passed when the files were
`install.md` and `images/`, though a host that keeps case, as most do,
serves nothing there. The same site's links broke on Linux, in CI, with
lychee's "File not found".

## Options considered
- **Where to look:** on the disk, as lychee, html-proofer and htmltest
  do; or among the files the build wrote, as Docusaurus (since 3.1),
  MkDocs, Zola and Sphinx do, which match a link's case.
- **What to say:** lychee's "File not found", as on Linux; or where the
  file is, in its case, so the fix is plain.

## Decision
- A link into the site is looked for among the files the build wrote
  before lychee checks it. One to a file that's there only with its name
  in another case is broken, alike on every system, and the warning says
  where the file is:
  `broken link Install.md in ./docs/guide/README.md: Cannot find file: the page is at /guide/install, in another case`.
- Like any broken link, it's a warning, and `--strict` fails on it.
- A link to a README, whose name can be in any case
  ([0013](./0013-pages-that-clash.md)), still leads to its folder's page.

## Consequences
- A link that works on its author's Mac works on a host that keeps case.
- A site whose links passed on macOS or Windows may warn of some, and fail
  with `--strict`, until each is in its file's case.
- `little serve` still serves a page at a URL in another case on a disk
  that ignores case, though the check warns of a link to it.
