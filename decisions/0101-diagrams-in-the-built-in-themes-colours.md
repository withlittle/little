# 0101 — Diagrams in the built-in theme's colours

- Status: accepted
- Date: 2026-12-05
- Amends: [0028](./0028-how-diagrams-look.md),
  [0033](./0033-the-built-in-themes-design.md),
  [0086](./0086-the-built-in-themes-design-system.md)

## Context
little draws each Mermaid diagram as it builds a page, in one look, from
`theme.mermaid` ([0028](./0028-how-diagrams-look.md)). The built-in theme
sets none, so its diagrams have Mermaid's colours, whatever the site's
primary ([0086](./0086-the-built-in-themes-design-system.md)), and sit on
a light card in dark mode
([0033](./0033-the-built-in-themes-design.md)).

The theme's colours aren't known as a diagram is drawn. A site sets one
colour for each, and the stylesheet works out every shade from it, and a
light and a dark of each role, in CSS, with `oklch(from …)` and
`light-dark()`. Only CSS can follow them.

With merman 0.11, on 2026-12-05:
- a `themeVariables` colour that's a CSS variable, like
  `var(--color-text)`, fails each diagram, as Mermaid works other colours
  out from it;
- `themeCSS` fails each diagram too: merman refuses it unless its host
  allows it;
- a diagram's colours are in three places: its own `<style>`, scoped to
  its id; attributes, like `fill="#EDF2AE"`; and `style` attributes, which
  a colour its author gives a node, with `style` or `classDef`, is written
  in, with `!important`;
- each `<svg>` names its type in `aria-roledescription`, like
  `flowchart-v2`, and each type has classes of its own.

## Options considered
- **How diagrams get the theme's colours:**
  - `theme.mermaid` in the theme's `little.yml`, with `theme: base` and
    `themeVariables`: colours fixed as the site is built, so they don't
    follow `theme.colors`, or dark mode;
  - each diagram drawn twice, in a light and a dark look, for the
    stylesheet to show one, as 0028 considered: dark mode, but not the
    site's colours, with a second config for the dark look, and twice the
    SVG in each page;
  - rules in the theme's stylesheet, which give a diagram's parts the
    theme's roles. 0028 set this aside, as a rule must outweigh an id.
    The theme's CSS is in cascade layers now (0086), where an `!important`
    declaration outweighs every one outside a layer, and a `style`
    attribute's, unless that's `!important` too.
- **Which types:** all of Mermaid's, more than 20, each with its own
  classes, to keep up with merman's; or those most docs draw, as Material
  for MkDocs styles five, with the rest as they are.
- **A site that chooses a Mermaid theme,** like `forest`, whose colours
  the rules would replace: a setting of the theme's, to turn its colours
  off; or the theme stands back once `theme.mermaid.theme` is set, which
  is the site saying what its diagrams' colours are.
- **A diagram that chooses its own theme,** in its config: CSS can't tell
  one from another, so it gets the theme's colours, as the rest do.

## Decision
- The built-in theme's stylesheet gives flowcharts, and sequence, class,
  state, and ER diagrams, its colours, with `!important` rules in
  `little.content`, for each `<svg>` by its `aria-roledescription`:
  `flowchart-v2`, `sequence`, `classDiagram`, `stateDiagram`, and `er`.
- Each of those has seven properties, from the theme's roles: `--diagram-bg`,
  `-node`, `-group`, `-border`, `-line`, `-text`, and `-note`, which is
  the colour of marked text. A stylesheet outside a layer can set them.
- Those diagrams have no card in dark mode. Every other type is as it
  was, on a light card there, with `--color-diagram-bg`.
- A colour an author gives a node, with `style` or `classDef`, wins, as
  it's `!important` on the node.
- The template names `theme.mermaid.theme` on `<html>`, as
  `data-mermaid-theme`, if a site or a theme that builds on this one sets
  it, and the rules don't apply: every diagram is in that theme's colours,
  on a light card in dark mode. Mermaid's other settings, like `look` and
  `gantt.useWidth`, don't turn the rules off.
- little itself doesn't change, and there are no new settings or crates.

## Consequences
- A site's diagrams follow its `theme.colors`, and turn dark with the
  page, in the five types.
- A site that had set `theme.mermaid.theme` sees no change. One that had
  set only `themeVariables`, without `theme: base`, which did nothing,
  still sees the theme's colours.
- The rules name merman's classes, so a newer merman can leave a part in
  Mermaid's colours until the stylesheet is updated.
- A diagram's fonts, sizes, and shadows are still Mermaid's, as its boxes
  are sized for the font it was drawn with.
- Limits, for now:
  - a class diagram's note keeps Mermaid's yellow, which is `!important`
    on the note, with Mermaid's text;
  - a sequence diagram's `rect`, in a colour its author chose for a light
    page, keeps it in dark mode, under the theme's text;
  - a diagram's own `theme`, in its config, doesn't change the five
    types' colours, unless the site sets `theme.mermaid.theme`;
  - `themeCSS` in `theme.mermaid` fails each diagram, though 0028 names
    it.
