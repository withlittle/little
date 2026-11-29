# 0092 — A `/` in a template, as it's written

- Status: accepted
- Date: 2026-11-29
- Amends: [0014](./0014-site-url-and-its-path.md),
  [0091](./0091-link-previews-as-open-graph-tags.md)

## Context
MiniJinja escapes the text an HTML template prints: its `&`, `<`, `>`,
`"`, and `'`, and each `/` too, as `&#x2f;`. Jinja2, which MiniJinja is
like in most things, escapes the first five, and leaves a `/`, which ends
nothing in HTML: not an element, nor a quoted attribute's value.

Whatever parses a page reads `&#x2f;` as a `/`, so a page works either
way. Its source doesn't read as it's written, though, and little had
worked around that in two ways, each for URLs:

- `url` and `absolute_url` escaped what they gave back themselves, then
  put its `/`s back, and marked it safe
  ([0014](./0014-site-url-and-its-path.md)).
- For the URLs little gives a theme, like `page.url`, "Making a theme"
  said to write each with `safe`, and the built-in theme's templates had
  fourteen. `safe` turns off the rest of the escaping too, so a URL's `&`
  was written bare, and a `"` in one would have ended its attribute.

Text has neither. [0091](./0091-link-previews-as-open-graph-tags.md)'s
tags print an image's `type` as `image&#x2f;png`, and noted it as a
consequence. A page titled "CI/CD" has `CI&#x2f;CD` in its `<title>`, its
preview, and the nav.

## Options considered
- **Leave it,** as every parser reads the same page.
- **Fix the one tag,** in the built-in theme, by putting its `/` back:
  the next tag, and the next theme, would do the same. `safe` wouldn't
  do, on a `type` a page's frontmatter can set.
- **Escape in little,** for every template. MiniJinja's own escape can't
  be changed, but an environment can:
  - set a formatter, which writes what a template prints. Its `escape`
    filter, and the filters that join text to safe text, like `replace`
    and `join`, call MiniJinja's own escape instead, so they'd still write
    `&#x2f;`. The built-in theme breaks long names with `replace`
    ([0037](./0037-wrapping-long-names-in-the-built-in-theme.md)), so the
    nav would;
  - or name a format of its own for HTML templates, which MiniJinja
    leaves to the formatter wherever it escapes: what a template prints,
    its `escape` filter, and what it joins to safe text.
- **What escapes the text:** MiniJinja's `HtmlEscape`, which writes the
  `/`; comrak's, which leaves a `'`, so it can't write a value in single
  quotes; html-escape, which little would depend on for one function; or
  a dozen lines of little's own.

## Decision
- An HTML template escapes the text it prints as before, each character
  as MiniJinja writes it, `&amp;`, `&lt;`, `&gt;`, `&quot;`, and `&#x27;`,
  and leaves each `/` as it is. Safe text, like `page.content | safe`, is
  written as it is, as before.
- `Theme::load` names the escaping of each template MiniJinja would escape
  as HTML, by its file's extension, as a format of little's, and sets a
  formatter, `emit`, that escapes for it. Any other template is
  MiniJinja's to write, as before. A template that asks for
  `{% autoescape "html" %}` has what it prints escaped the same.
- `url` and `absolute_url` give back plain text, which the template
  escapes as it does any other, or safe text, if they're given it.
- The built-in theme writes little's URLs without `safe`, and "Making a
  theme" no longer says to.
- It isn't a breaking change: a `safe` on a URL does what it did, and a
  page says the same to whatever parses it. It's a fix
  ([0051](./0051-semantic-versioning-and-conventional-commits.md)).
- No new crates.

## Consequences
- A page's source reads as it's written: its URLs, an `image/png`, and a
  title like "CI/CD".
- A theme needs `safe` only for HTML, like `page.content`. A URL with an
  `&` in it is written as `&amp;`, where `safe` wrote it bare.
- A theme that still writes `{{ item.url | safe }}` works as it did.
- little's templates differ from MiniJinja's docs in this one thing,
  which "Making a theme" says.
- A test in `src/theme.rs` holds each place MiniJinja escapes to it: what
  a template prints, `escape` and `e`, `replace`, `join`, and `~`. A
  MiniJinja that escaped somewhere new would need the same.
- A build is no slower for it, though each thing a template prints now
  goes through little's formatter. On the site `scripts/bench.sh` makes,
  of 2,041 pages, three builds took 8.1, 7.7, and 7.7 s before, and 7.5,
  7.4, and 7.4 s after, and their links were checked in 4.0, 3.8, and
  4.0 s before, and 3.7, 4.0, and 3.8 s after, on an Apple silicon Mac.
- Limits, for now:
  - inside `{% autoescape "html" %}`, the `escape` filter is MiniJinja's
    own, and writes the `/`;
  - the templates in little's tests keep their `safe` on URLs.
