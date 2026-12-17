# 0106 — Names every system can give a file

- Status: accepted
- Date: 2026-12-17
- Amends: [0041](./0041-version-titles-and-urls.md),
  [0083](./0083-redirects-from-old-urls.md)

## Context
A redirect's `from` ([0083](./0083-redirects-from-old-urls.md)) and a
version's `url` ([0041](./0041-version-titles-and-urls.md)) name the
files and folders a build writes, so little stops the build on one with a
`\`, `:`, or `*` ([0084](./0084-redirects-from-a-folder.md)), which can't
name a file on every system. Windows can't name one with `<`, `>`, `"`, or
`|` either. It drops a `.` or a space at the end of a name, so a redirect
from `/guide./` was written over the page at `/guide/`, and the build said
nothing. A device's name, like `aux` or `nul`, in any case and with
anything after a `.`, is the device, so a redirect from `/aux/` failed, or
made a folder Explorer can't delete. On Linux, each was built.

## Options considered
- **What to do:** carry on, as before; stop the build only on Windows, as
  Hugo does for its aliases, and git for the files it checks out; or stop
  it on every system, as `cargo package` does for a package's files.
- **Which names:** those with a character Windows can't have in a name,
  those ending in a `.` or a space, and those that are a device's:
  `CON`, `PRN`, `AUX`, `NUL`, `COM1` to `COM9`, and `LPT1` to `LPT9`, as
  cargo checks.

## Decision
- A redirect's `from`, and each part of a version's `url`, must be names
  every system can give a file: none has `<`, `>`, `"`, or `|`, ends in a
  `.` or a space, or is a device's name, in any case, alone or before a
  `.`.
- That's so on every system, as for paths that differ only in case
  ([0104](./0104-paths-that-differ-only-in-case-clash.md)): a site built
  on Linux is built by its authors on Windows too.
- Each error says so, with a name of each kind it can't be, like `aux`
  and `old.`.

## Consequences
- A redirect or a version can't silently replace a page, or fail, on
  Windows.
- A site moving from a host on Linux can't redirect from a URL like
  `/aux/`, as it can't from `/a:b/`.
- A page's file isn't checked: git on Windows won't check out a file with
  a name Windows can't give it.
