# 0104 — What the built-in theme says, in `theme.text`

- Status: accepted
- Date: 2026-12-13
- Amends: [0033](./0033-the-built-in-themes-design.md),
  [0034](./0034-the-built-in-themes-script.md),
  [0096](./0096-the-built-in-themes-footer.md)

## Context
The built-in theme says 23 things of its own, beside what a site's pages
say: "On this page", "Next", "Edit this page", the names a screen reader
reads for its nav and its buttons, and what a redirect's page says. Each is
in English, in its templates
([0033](./0033-the-built-in-themes-design.md),
[0096](./0096-the-built-in-themes-footer.md)), and two are in its script
([0034](./0034-the-built-in-themes-script.md)).

A site sets its language
([0093](./0093-a-sites-language-and-territory-from-little.md)), and writes
its pages in it, and its theme still speaks English. To change a word, it
builds a theme on the built-in one, with a copy of `default.html`
([0003](./0003-choosing-and-layering-themes.md)), which it keeps in step
with little's from then on.

It's the first thing little needs before a site can be in any language, or
in several: its own text out of its code. A page's direction, and dates and
an order by language, are the rest of that. Translations of the text, and
a site built in each of its languages, come after. This record is about the
theme's text alone.

Five of the phrases have something of the page's in them: "Version 1.4",
the name of the button that opens the menu of versions
([0059](./0059-the-menu-of-versions-as-a-popover.md)), "These docs are for
version 2.0.", "Go to version 1.4", "Built with little.", where little is
a link, and "This page has moved to Install.", where the page is. Each was
written as the words before the thing, the thing, and the words after,
which is where English puts it.

The theme's script is a static file, copied as it is, so a template can't
write a setting into it.

Other generators, each read in its documentation on 2026-12-13, which is
for VitePress 2.0.0-alpha.21, Docusaurus 3.10.2, and Zola 0.22, and names
no version for the rest:

- **A setting for each phrase:** VitePress's default theme has one for
  each, like `outline.label`, `docFooter.prev` and `next`,
  `skipToContentLabel`, `sidebarMenuLabel`, and `darkModeSwitchLabel`, with
  its English as the default. A site in another language sets them, under
  that locale's `themeConfig`.
- **A catalogue for each language:** Starlight reads
  `src/content/i18n/fr.json`, whose keys are like `skipLink.label`,
  `tableOfContents.onThisPage`, and `page.nextLink`, and has its own for 37
  languages. Docusaurus reads `i18n/fr/code.json`, and has its own for its
  theme's labels. A phrase of either can name what it's about, as
  `{{title}}` in Starlight and `{count}` in Docusaurus.
- **A catalogue in the config:** Zola has `[translations]`, and
  `[languages.fr.translations]`, which a template reads with
  `trans(key="title")`.
- **A template to replace:** Material for MkDocs has `theme.language`, with
  its own translations for more than 60 languages, and a site changes one
  phrase by replacing a partial, `partials/languages/custom.html`.

## Options considered
- **Where a phrase is set:**
  - in the templates, as now, for a site to replace;
  - in a catalogue of the theme's, a file for each language, as Starlight
    and Docusaurus have: a second way to set what a theme draws, beside the
    cascade, with rules of its own for which file is read, and what goes
    over what;
  - or in the theme's settings, as VitePress has them, which a `little.yml`
    already holds, a theme defaults, and a site changes
    ([0097](./0097-theme-and-plugins-beside-site-and-page.md)).
- **One group, or each phrase with its part:** `theme.footer.title`, beside
  `theme.footer.links` (0096), and so on, so a part's settings are
  together; or one group of all the theme says, so there's one place to
  translate, and a test can check that a translation has every phrase.
- **Its keys:** flat, like `next` and `skip`, with a group only where a
  part has several phrases, so a part's second phrase would put a group
  where a value was, which
  [0080](./0080-settings-in-groups-under-site-and-page.md) set out to end;
  or a group for each part, from the start.
- **Something of the page's in a phrase:** the words before it and the
  words after it, as two phrases, which fixes where it goes; a mark like
  `%s`, which doesn't say what it stands for; or its name in braces, like
  `{version}`, as Docusaurus has, which does, and goes wherever a language
  puts it.
- **Who writes it there:** a filter of little's, for any theme's phrases;
  or the theme, with MiniJinja's own `replace` and `split`, while this is
  the only theme with phrases.
- **The menu of versions' button:** its words in a `<span>` only a screen
  reader reads, before the version it shows, which keeps them before it; or
  the version alone, with the whole phrase as the button's name, in
  `aria-label`.
- **The script's two phrases:** in the script, in English, for a site to
  replace the file; in a block of JSON on each page, for the script to
  parse; or as attributes of the element whose code blocks it adds buttons
  to.
- **A page that gives the script no phrases,** like one from a copy of
  `default.html` made before this: a button named in English, with the
  phrase still in the script; a button with no name; or no button.
- **Checking that nothing's left in English:** by reading the templates for
  words, which reads no page as it's built; or by building a site in
  another alphabet, with a mark in place of each phrase, and reading its
  pages for Latin letters.
- **Translations of little's own:** now, in a few languages, which each
  site would copy into its `little.yml`; or once little can choose a file
  of settings by a site's language, which is for a later record.

## Decision
- The built-in theme's `little.yml` sets each of its phrases, under
  `theme.text`, in a group for the part of the page it's in:

  ```yaml
  theme:
    text:
      content:
        skip: Skip to content
      navigation:
        title: Main
        open: Menu
        close: Close menu
      version:
        title: "Version {version}"
        note: "These docs are for version {version}."
        root: "Go to version {version}"
      colors:
        dark: Dark mode
      repository:
        title: Repository
        edit: Edit this page
        view: View source of this page
      breadcrumb:
        title: Breadcrumbs
      outline:
        title: On this page
      pager:
        title: Previous and next pages
        previous: Previous
        next: Next
      code:
        copy: Copy code
        copied: Copied
      footer:
        title: Footer
        generator: "Built with {name}."
      error:
        home: Go to the home page
      redirect:
        title: Redirecting
        moved: "This page has moved to {page}."
  ```

- Its templates write each from there, and no words of their own. A site
  changes one in its `little.yml`, key by key, as any setting (0080), and
  so does a theme that builds on the built-in one, for each site that uses
  it. This amends 0033 and 0096, where the phrases were the templates'.
- A group has the name little gives its part, where it has one:
  `navigation`, `version`, `repository`, `breadcrumb`, `outline`, `error`,
  and `redirect`. A part's `title` is what it's called, whether the page
  shows it, as it shows "On this page", or a screen reader reads it, as it
  reads "Main" for the nav.
- A name in braces is where the theme writes what a phrase is about:

  | Name | In | Is |
  | ---- | -- | -- |
  | `{version}` | `version`'s three | a version's title: the one being read, or, in `root`, the one at the root of the site |
  | `{name}` | `footer.generator` | `site.generator.name`, as a link to its `url` |
  | `{page}` | `redirect.moved` | the title of the page a redirect leads to, or its address, as a link to it |

  A phrase that leaves its name out is written as it is, without the thing.
  A phrase is text, escaped as any setting is, so it holds no markup.
- The theme fills each name in itself: with `replace`, where a title goes
  there, and with a macro, `phrase`, where a link or a `<strong>` does,
  which splits the phrase at its name. little has no filter for it.
- The button that opens the menu of versions shows the version alone, and
  has the phrase as its `aria-label`, like "Version 1.4".
- The script reads its two phrases from the page, where the template
  writes them: `data-code-copy` and `data-code-copied`, on the `<article>`
  of a page's content. A button needs a name, so a page without the first
  has no buttons to copy code. This amends 0034, where the script named
  them.
- A test builds a site in Greek, with each part the theme draws, and a mark
  in place of each phrase. No page of it has a Latin letter in its text, or
  in an `aria-label`, a `title`, an `alt`, or a `placeholder`; each mark is
  on one of its pages, so `theme.text` holds no phrase the theme doesn't
  write; and the script sets no text of its own.
- little has no translations of its own yet, and chooses nothing by
  `site.language`.
- The manual's "Changing what the theme says", in "Configuring", lists the
  phrases, and "Choosing a theme" names the two attributes, for a theme
  with its own copy of `default.html`.
- It isn't a breaking change: how the built-in theme's pages are written
  isn't public
  ([0051](./0051-semantic-versioning-and-conventional-commits.md)). It's a
  feature, so it raises little's minor version
  ([0058](./0058-features-raise-the-minor-version.md)).
- No new crates, and none of little's code changes, but for its tests.

## Consequences
- A site in another language translates its theme in its own `little.yml`,
  with no theme of its own, and a site in English rewords a phrase in three
  lines.
- A site that sets none has the pages it had, but for the `aria-label` on
  the menu of versions' button, in place of its `<span>`, and the two
  attributes on each page's `<article>`.
- A translation of the built-in theme is a `theme.text`, whole, so it can
  be a file of settings, which a later record can have little choose by a
  site's language, with nothing new for a theme to learn.
- A theme with its own copy of `default.html` from before this says what
  its copy says, and has no buttons to copy code until its `<article>` has
  the two attributes.
- `little config` prints `theme.text`, for a site with the built-in theme.
- The test found a phrase the survey of little's text had missed: comrak
  names the link beside each heading, as "Link to heading 'Install'", in
  an `aria-label`. It's in a page's content, which the theme doesn't write,
  so the test passes it over.
- Limits, for now:
  - what's in a page's content is still in English, whatever `theme.text`
    says: a callout's title, like "Note"; the name of the link beside each
    heading, and of a footnote's link back to where it's cited, "Back to
    reference 1", which are comrak's; and "Home", little's title for a home
    page that has none;
  - the search box's words are Pagefind's, which says them in the page's
    language where it has it, and `theme.text` has none of them;
  - a plugin's own words, like the "Parameters" of an API reference, are
    the plugin's;
  - a phrase can't say one thing of one and another of several, as "1
    result" and "2 results" would: the theme counts nothing;
  - the copyright notice's full stop, after its holder (0096), is the
    template's;
  - nothing checks a site's `theme.text`, as nothing checks any of a
    theme's settings.
