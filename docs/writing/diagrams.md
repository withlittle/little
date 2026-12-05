---
title: Diagrams
description: Mermaid diagrams, drawn as SVG as each page is built, and choosing how they look.
---

# Diagrams

Write a diagram in [Mermaid](https://mermaid.js.org), in a
```` ```mermaid ```` block:

````markdown
```mermaid
flowchart LR
  docs["docs/"] --> build(["little build"]) --> dist["dist/"]
```
````

little draws it as SVG as it builds the page, so browsers show it without
JavaScript:

```mermaid
flowchart LR
  docs["docs/"] --> build(["little build"]) --> dist["dist/"]
```

It draws flowcharts, sequence, class, state, and ER diagrams, gantt and pie
charts, git graphs, mindmaps, and Mermaid's other types:

```mermaid
sequenceDiagram
  actor You
  participant serve as little serve
  participant Browser
  You->>serve: Save a page
  serve->>serve: Build the site
  serve->>Browser: Reload the page
```

A diagram can look a little different from how Mermaid's own script would
draw it. If little can't read one, like one with a typo in its type, it
writes it as code, and warns of it:

```text
warning: can't draw the diagram on line 12 of ./docs/guide.md: No diagram type detected
```

A diagram is drawn when the site is built, so a gantt chart's line at
today's date marks the day it was built, in UTC, or that of
[`SOURCE_DATE_EPOCH`](../reference/template-data.md#dates). To
leave the line out, write `todayMarker off` in the chart.

## Choosing how diagrams are drawn

`markdown.mermaid` chooses how a ```` ```mermaid ```` block is written:

```yaml
# little.yml
site:
  markdown:
    mermaid: false
```

| Value | A diagram is written… |
| ----- | --------------------- |
| `svg` | as an `<svg>`, drawn as little builds the page. little's default. |
| `false` | as a `<code class="language-mermaid">`, for Mermaid's own script to draw in the browser |

## Choosing how diagrams look

`theme.mermaid` holds
[Mermaid's own config](https://mermaid.js.org/config/schema-docs/config.html),
the settings you'd pass to `mermaid.initialize()`, in Mermaid's own names.
Each diagram little draws starts from it. little and the built-in theme set
none, so diagrams are drawn in Mermaid's default look.

The built-in theme shows flowcharts, and sequence, class, state, and ER
diagrams, in its own colours, so they follow
[`theme.colors`](../getting-started/configuring.md#the-built-in-themes-settings)
and turn dark in dark mode. A colour you give a node, with `style` or
`classDef`, stays as you wrote it. Once you set Mermaid's `theme`, the
built-in theme leaves every diagram in that theme's colours.

To give diagrams your colours, start from Mermaid's `base` theme, and
[set its variables](https://mermaid.js.org/config/theming.html):

```yaml
# little.yml
theme:
  mermaid:
    theme: base
    themeVariables:
      primaryColor: "#f3eefc"
      primaryBorderColor: "#6f42c1"
      lineColor: "#6f42c1"
      fontFamily: Inter, sans-serif
```

- Mermaid's `theme` is one of its own: `default`, `base`, `dark`, `forest`,
  `neutral`, `neo`, `neo-dark`, `redux`, `redux-dark`, `redux-color`, or
  `redux-dark-color`.
- `themeVariables` change only `base`. Mermaid works out the colours you
  don't set from those you do, so each must be hex, in quotes, like
  `"#6f42c1"`, not `purple`.
- Mermaid's other settings work too, like `look: handDrawn` or
  `flowchart: { curve: linear }`.
- `theme: default`, `look: classic`, and `layout: dagre` together draw
  diagrams as Mermaid 11 did.
- A gantt chart is drawn 800 pixels wide. A theme with a wider page can set
  `gantt: { useWidth: 1000 }`.
- A diagram's own config goes over it, like `%%{init: {"theme": "dark"}}%%`
  on its first line. In the built-in theme, that changes a diagram's
  colours only on a site that sets Mermaid's `theme`.

Each diagram is drawn in one look, so one in Mermaid's colours doesn't turn
dark in dark mode. The built-in theme shows each on a light card there, and
a dark theme can set `mermaid: { theme: dark }`.

With [`markdown.mermaid: false`](#choosing-how-diagrams-are-drawn), the
theme's script draws diagrams, and can read these settings as
`theme.mermaid`.
