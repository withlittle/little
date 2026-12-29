//! Draw each Mermaid diagram in a page as SVG, with merman, before comrak
//! writes the page: a ```` ```mermaid ```` block becomes an `<svg>` with the
//! id `mermaid-1`, `mermaid-2`, and so on, in the order they come in the
//! page, which its own styles are scoped to. Each starts from the site's
//! `theme.mermaid`, Mermaid's own config, which chooses how it looks.

use comrak::nodes::{AstNode, NodeValue};
use merman::model::runtime::RuntimePolicy;
use merman::model::time::CivilDate;
use merman::svg::{RootBackgroundPostprocessor, SvgPipeline, SvgRenderOptions};
use merman::{
    MermaidEngine, OperationControl, ParseOptions, RenderError, RenderOutput, RenderRequest,
    Renderer, SourcePresentationConfig, SvgRequest,
};
use serde_json::json;
use time::OffsetDateTime;

use crate::config::Markdown;
use crate::plugin;

/// A diagram merman can't draw, which is written as code instead, as with
/// `markdown.mermaid: false`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unrendered {
    /// The line of its file its block starts on, if its file is Markdown,
    /// not one a plugin's `formats` hook reads.
    pub line: Option<usize>,
    /// Why, as merman says, on one line, like
    /// `Diagram parse error (flowchart-v2): …`.
    pub reason: String,
}

/// Draw each Mermaid block in the document at `root` as SVG, if `markdown`
/// says to, with `now` as Mermaid's today. A block's line in its file is
/// `lines_before` after its line in the document, for the frontmatter comrak
/// didn't read, or `None` for one in a part a `formats` hook gives back.
/// Returns each diagram that couldn't be drawn.
pub fn draw<'a>(
    root: &'a AstNode<'a>,
    markdown: &Markdown,
    now: OffsetDateTime,
    lines_before: Option<usize>,
) -> Vec<Unrendered> {
    let mut unrendered = Vec::new();
    let Some(config) = &markdown.mermaid else {
        return unrendered;
    };
    // Made only for a page with a diagram in it, as it takes a moment.
    let mut renderer = None;
    let mut diagrams = 0;
    for node in root.descendants() {
        let mut data = node.data.borrow_mut();
        let NodeValue::CodeBlock(block) = &data.value else {
            continue;
        };
        if plugin::language(&block.info) != "mermaid" {
            continue;
        }
        // One that can't be drawn keeps its number, so those after it keep
        // their ids while its author fixes it.
        diagrams += 1;
        let renderer = renderer.get_or_insert_with(|| renderer_at(now, config));
        match svg(renderer, &block.literal, format!("mermaid-{diagrams}")) {
            Ok(svg) => data.value = NodeValue::Raw(format!("{}\n", svg.trim_end())),
            Err(reason) => unrendered.push(Unrendered {
                line: lines_before.map(|before| before + data.sourcepos.start.line),
                reason,
            }),
        }
    }
    unrendered
}

/// A renderer that draws a diagram the same in each build: with Mermaid's
/// random seeds fixed, and its today `now`, in UTC. A gantt chart is drawn
/// 800 pixels wide, as little can't measure the page, and each diagram on a
/// transparent background, so it's on the theme's. The site's `config` goes
/// over little's, so a theme can widen a gantt chart, and a diagram's own
/// config over that.
fn renderer_at(now: OffsetDateTime, config: &serde_json::Value) -> Renderer {
    let little = json!({
        "handDrawnSeed": 1,
        "gitGraph": { "seed": 1 },
        "gantt": { "useWidth": 800 },
    });
    let today = CivilDate::new(now.year(), u8::from(now.month()).into(), now.day().into());
    let mut policy = RuntimePolicy::deterministic().with_fixed_today(today);
    if let Ok(millis) = i64::try_from(now.unix_timestamp_nanos() / 1_000_000) {
        policy = policy.with_fixed_unix_millis(millis);
    }
    if let Ok(utc) = policy.clone().try_with_fixed_local_offset_minutes(0) {
        policy = utc;
    }
    let engine = MermaidEngine::new()
        .with_site_config(SourcePresentationConfig::from_value(little))
        .with_site_config(SourcePresentationConfig::from_value(config.clone()));
    Renderer::new()
        .with_presentation_engine(engine)
        .with_runtime_policy(policy)
        .with_parse_options(ParseOptions::strict())
}

/// `diagram` drawn as SVG, with `id` as its id, or why merman can't draw it,
/// on one line.
fn svg(renderer: &Renderer, diagram: &str, id: String) -> Result<String, String> {
    let request = SvgRequest {
        pipeline: Some(
            SvgPipeline::parity()
                .with_postprocessor(RootBackgroundPostprocessor::new("transparent")),
        ),
        options: SvgRenderOptions {
            diagram_id: Some(id),
            ..Default::default()
        },
        ..Default::default()
    };
    let request = RenderRequest::svg(diagram, OperationControl::new(), request);
    let reason = match renderer.render(request) {
        Ok(RenderOutput::Svg(Some(svg))) => return Ok(svg.svg().to_string()),
        Ok(_) | Err(RenderError::NoDiagram) => "No diagram type detected".to_string(),
        // In merman's words, it's "No Mermaid diagram type detected".
        Err(RenderError::Parse(error))
            if error.terminal_diagnostic_details().code == "merman.parse.no_diagram_detected" =>
        {
            "No diagram type detected".to_string()
        }
        Err(error) => error.to_string(),
    };
    Err(reason.split_whitespace().collect::<Vec<_>>().join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::SiteUrl;
    use crate::render::Rendered;
    use crate::testing::render_at;

    const FLOWCHART: &str = "```mermaid\nflowchart LR\n  A --> B\n```\n";

    /// Render `md` with `markdown`, as if built at the start of 2026.
    fn render_with(md: &str, markdown: &Markdown) -> Rendered {
        render_at(md, "/", &SiteUrl::default(), markdown).unwrap()
    }

    /// Render `md` with little's defaults, which draw diagrams as SVG.
    fn render(md: &str) -> Rendered {
        render_with(md, &Markdown::default())
    }

    #[test]
    fn each_diagram_is_an_svg() {
        let r = render(&format!(
            "Before\n\n{FLOWCHART}\nBetween\n\n{FLOWCHART}\nAfter\n"
        ));
        assert!(
            r.html.starts_with("<p>Before</p>\n<svg id=\"mermaid-1\" "),
            "{}",
            r.html
        );
        assert!(
            r.html
                .contains("</svg>\n<p>Between</p>\n<svg id=\"mermaid-2\" "),
            "{}",
            r.html
        );
        assert!(r.html.ends_with("</svg>\n<p>After</p>\n"), "{}", r.html);
        assert!(!r.html.contains("<pre"), "{}", r.html);
        assert_eq!(r.unrendered_diagrams, []);
    }

    #[test]
    fn a_block_is_mermaid_by_its_language() {
        for fence in [
            "mermaid",
            "Mermaid",
            "MERMAID",
            "mermaid,ignore",
            "mermaid title",
        ] {
            let r = render(&format!("```{fence}\nflowchart LR\n  A --> B\n```\n"));
            assert!(
                r.html.starts_with("<svg id=\"mermaid-1\" "),
                "{fence}: {}",
                r.html
            );
        }
        for fence in ["", "mermaidjs", "text mermaid"] {
            let r = render(&format!("```{fence}\nflowchart LR\n  A --> B\n```\n"));
            assert!(r.html.starts_with("<pre"), "{fence}: {}", r.html);
        }
        // An indented block has no language.
        let r = render("    flowchart LR\n      A --> B\n");
        assert!(r.html.starts_with("<pre"), "{}", r.html);
    }

    #[test]
    fn mermaid_false_leaves_diagrams_as_code() {
        let markdown = Markdown {
            mermaid: None,
            ..Markdown::default()
        };
        let r = render_with(FLOWCHART, &markdown);
        let expected = "<pre class=\"highlight\"><code class=\"language-mermaid\">\
                        flowchart LR\n  A --&gt; B\n</code></pre>\n";
        assert_eq!(r.html, expected);
        assert_eq!(r.unrendered_diagrams, []);
    }

    #[test]
    fn a_diagram_that_cant_be_drawn_is_code() {
        let md = "---\ntitle: Flows\n---\n# Flows\n\n```mermaid\nflowchart LR\n  A -->\n```\n\n\
                  ```mermaid\nflowchat LR\n  A --> B\n```\n\n{FLOWCHART}";
        let r = render(&md.replace("{FLOWCHART}", FLOWCHART));
        assert!(
            r.html.contains(
                "<pre class=\"highlight\"><code class=\"language-mermaid\">flowchart LR\n"
            ),
            "{}",
            r.html
        );
        // Each keeps its number, so the diagram after them is still the third.
        assert!(r.html.contains("<svg id=\"mermaid-3\" "), "{}", r.html);
        // Each is noted at the line its block starts on in the file, past the
        // frontmatter, and why, on one line.
        let lines: Vec<_> = r.unrendered_diagrams.iter().map(|d| d.line).collect();
        assert_eq!(lines, [Some(6), Some(11)]);
        let reasons: Vec<_> = r
            .unrendered_diagrams
            .iter()
            .map(|d| d.reason.as_str())
            .collect();
        assert!(
            reasons[0].starts_with("Diagram parse error (flowchart"),
            "{reasons:?}"
        );
        assert!(!reasons[0].contains('\n'), "{reasons:?}");
        assert_eq!(reasons[1], "No diagram type detected");
    }

    #[test]
    fn a_diagram_is_drawn_the_same_each_time() {
        let md = "```mermaid\ngitGraph\n  commit\n  branch dev\n  commit\n  checkout main\n  \
                  merge dev\n```\n\n```mermaid\nstateDiagram-v2\n  [*] --> Still\n  Still --> \
                  [*]\n```\n\n```mermaid\ngantt\n  dateFormat YYYY-MM-DD\n  section Build\n  \
                  Draw :a1, 2025-12-01, 60d\n```\n";
        let first = render(md);
        assert_eq!(first.unrendered_diagrams, []);
        assert_eq!(first.html.matches("<svg id=\"mermaid-").count(), 3);
        assert_eq!(render(md).html, first.html);

        // A gantt chart's today is the build's, not the machine's, so one
        // drawn as of a day later differs.
        let gantt =
            "gantt\n  dateFormat YYYY-MM-DD\n  section Build\n  Draw :a1, 2025-12-01, 60d\n";
        let at = |now| svg(&renderer_at(now, &json!({})), gantt, "g".into()).unwrap();
        let new_year = OffsetDateTime::from_unix_timestamp(1_767_225_600).unwrap();
        assert_ne!(at(new_year), at(new_year + time::Duration::DAY));
    }

    /// little's defaults, drawing diagrams with Mermaid's `config`.
    fn with_config(config: serde_json::Value) -> Markdown {
        Markdown {
            mermaid: Some(config),
            ..Markdown::default()
        }
    }

    #[test]
    fn the_site_chooses_how_diagrams_look() {
        // The default theme's nodes are lavender, and forest's green.
        let fill = |html: &str| html.contains("#mermaid-1 .node path{fill:#cde498;");
        assert!(!fill(&render(FLOWCHART).html));
        let forest = with_config(json!({ "theme": "forest" }));
        let r = render_with(FLOWCHART, &forest);
        assert!(fill(&r.html), "{}", r.html);

        // A diagram's own config goes over the site's.
        let dark = "```mermaid\n%%{init: {\"theme\": \"dark\"}}%%\nflowchart LR\n  A --> B\n```\n";
        let r = render_with(dark, &forest);
        assert!(
            r.html.contains("#mermaid-1 .node path{fill:#1f2020;"),
            "{}",
            r.html
        );
    }

    #[test]
    fn a_diagram_can_look_hand_drawn() {
        let md = FLOWCHART.replace(
            "flowchart LR",
            "%%{init: {'look': 'handDrawn'}}%%\nflowchart LR",
        );
        let rendered = render(&md);
        assert_eq!(rendered.unrendered_diagrams, []);
        assert!(
            rendered.html.contains(r#"data-look="handDrawn""#),
            "{}",
            rendered.html
        );
    }

    #[test]
    fn the_site_can_widen_a_gantt_chart() {
        let gantt = "```mermaid\ngantt\n  dateFormat YYYY-MM-DD\n  section Build\n  \
                     Draw :a1, 2025-12-01, 60d\n```\n";
        let r = render(gantt);
        assert!(r.html.contains(" viewBox=\"0 0 800 "), "{}", r.html);
        let r = render_with(
            gantt,
            &with_config(json!({ "gantt": { "useWidth": 1000 } })),
        );
        assert!(r.html.contains(" viewBox=\"0 0 1000 "), "{}", r.html);
    }
}
