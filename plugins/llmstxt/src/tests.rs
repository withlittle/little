use serde_json::{Value, json};

use super::{LlmsTxt, check_settings};

/// An `llms.txt` of a site with `nav`, published at
/// `https://example.com/docs`, once `site` has read it.
fn llms_txt(nav: Value) -> LlmsTxt {
    let mut llms_txt = LlmsTxt::new();
    let site = json!({
        "name": "My Project",
        "description": "Docs that\njust work.",
        "url": "https://example.com/docs",
        "navigation": { "items": nav },
    });
    llms_txt.site(&site.to_string()).unwrap();
    llms_txt
}

/// A `page`, as little gives one to the `page` hook, titled `title`, at
/// `url`, and, as Markdown, at `url` with `.md`, with each key of `more`,
/// like its `description`.
fn page(title: &str, url: &str, more: Value) -> String {
    let mut page = json!({
        "type": "page",
        "url": url,
        "title": title,
        "content": "<p>Its content.</p>",
        "source": { "url": format!("{url}.md") },
        "markdown": { "url": format!("{url}.md") },
    });
    for (key, value) in more.as_object().unwrap() {
        page[key] = value.clone();
    }
    page.to_string()
}

/// What `llms_txt` writes, as text.
fn written(llms_txt: &LlmsTxt) -> String {
    String::from_utf8(llms_txt.write().unwrap()).unwrap()
}

#[test]
fn it_has_no_settings() {
    assert_eq!(check_settings("{}"), Ok(()));
    assert_eq!(check_settings(r#"{ "read": [] }"#), Ok(()));
    assert_eq!(
        check_settings(r#"{ "read": [], "full": true }"#),
        Err(
            "it has no setting `full`, only `read`, which it doesn't need: little gives it each \
             page"
                .to_string()
        )
    );
    assert_eq!(
        check_settings("true"),
        Err("its settings must be a mapping, not true".to_string())
    );
}

#[test]
fn each_page_is_listed_where_the_nav_has_it() {
    let nav = json!([
        { "title": "Home", "url": "/docs/", "children": [] },
        { "title": "Guide", "url": "/docs/guide/", "children": [
            { "title": "Install", "url": "/docs/guide/install", "children": [] },
            { "title": "More", "children": [
                { "title": "Deep", "url": "/docs/guide/more/deep", "children": [] },
            ] },
            { "title": "Elsewhere", "url": "https://example.org/", "children": [] },
        ] },
        // A label, with nothing of the site's under it, is no section.
        { "title": "Links", "children": [
            { "title": "Elsewhere", "url": "https://example.org/", "children": [] },
        ] },
        { "title": "Changes", "url": "/docs/changes", "children": [] },
        // Listed once, where the nav first has it.
        { "title": "Start here", "children": [
            { "title": "Install", "url": "/docs/guide/install", "children": [] },
            { "title": "Use", "url": "/docs/use", "children": [] },
        ] },
    ]);
    let mut llms_txt = llms_txt(nav);
    let described = json!({ "description": "How to\n  install it." });
    for (title, url, more) in [
        ("Use it", "/docs/use", json!({})),
        ("Orphan", "/docs/orphan", json!({})),
        ("Another", "/docs/another", json!({})),
        ("Deep", "/docs/guide/more/deep", json!({})),
        ("Installing", "/docs/guide/install", described),
        (
            "The guide",
            "/docs/guide/",
            json!({ "markdown": { "url": "/docs/guide/README.md" } }),
        ),
        (
            "My Project",
            "/docs/",
            json!({ "markdown": { "url": "/docs/README.md" } }),
        ),
        ("Changes", "/docs/changes", json!({ "description": "" })),
    ] {
        assert_eq!(llms_txt.page(&page(title, url, more)), Ok(()), "{url}");
    }
    assert_eq!(
        written(&llms_txt),
        "\
# My Project

> Docs that just work.

- [My Project](https://example.com/docs/README.md)
- [Changes](https://example.com/docs/changes.md)

## Guide

- [The guide](https://example.com/docs/guide/README.md)
- [Installing](https://example.com/docs/guide/install.md): How to install it.
- [Deep](https://example.com/docs/guide/more/deep.md)

## Start here

- [Use it](https://example.com/docs/use.md)

## Optional

- [Another](https://example.com/docs/another.md)
- [Orphan](https://example.com/docs/orphan.md)
"
    );
}

#[test]
fn a_site_without_pages_has_its_name_alone() {
    let mut llms_txt = LlmsTxt::new();
    let site = json!({ "name": "My Project", "url": "https://example.com" });
    llms_txt.site(&site.to_string()).unwrap();
    assert_eq!(written(&llms_txt), "# My Project\n");
}

#[test]
fn only_pages_that_can_be_read_as_markdown_are_listed() {
    let mut llms_txt = llms_txt(json!([]));
    let off = json!({ "source": { "enabled": false }, "markdown": {} });
    for page in [
        page("Guide", "/docs/guide", json!({})),
        // With its `source` off.
        page("Private", "/docs/private", off),
        page("Not found", "/docs/404.html", json!({ "type": "404" })),
        page("Moved", "/docs/old", json!({ "type": "redirect" })),
        // Frontmatter has the last word on where a page's Markdown is.
        page(
            "Elsewhere",
            "/docs/elsewhere",
            json!({ "markdown": { "url": "//example.org/a.md" } }),
        ),
        page("Odd", "/docs/odd", json!({ "markdown": "odd.md" })),
    ] {
        assert_eq!(llms_txt.page(&page), Ok(()), "{page}");
    }
    assert_eq!(
        written(&llms_txt),
        "# My Project\n\n> Docs that just work.\n\n## Optional\n\n\
         - [Guide](https://example.com/docs/guide.md)\n"
    );
}

#[test]
fn a_link_is_written_so_it_reads_as_one() {
    let mut llms_txt = llms_txt(json!([]));
    let markdown = json!({ "markdown": { "url": "/docs/my guide/f(x)[1].md" } });
    let page = page("Arrays [1]\nand \\", "/docs/my guide/f(x)[1]", markdown);
    assert_eq!(llms_txt.page(&page), Ok(()));
    let text = written(&llms_txt);
    let entry = "- [Arrays \\[1\\] and \\\\](https://example.com/docs/my%20guide/f%28x%29[1].md)\n";
    assert!(text.ends_with(entry), "{text}");
}

#[test]
fn a_site_needs_a_name_and_a_url() {
    let site = |site: Value| LlmsTxt::new().site(&site.to_string());
    assert_eq!(
        site(json!({ "name": "My Project" })),
        Err(
            "an llms.txt lists each page's whole address, so set `site.url` to where the site is \
             published, like https://example.com/docs"
                .to_string()
        )
    );
    for (url, shown) in [
        (json!("example.com"), "`example.com`"),
        (json!(8080), "8080"),
    ] {
        assert_eq!(
            site(json!({ "name": "My Project", "url": url })),
            Err(format!(
                "`site.url` is {shown}, which isn't where a site is published, like \
                 https://example.com/docs"
            ))
        );
    }
    for name in [json!(null), json!(" "), json!(1)] {
        assert_eq!(
            site(json!({ "name": name, "url": "https://example.com" })),
            Err(
                "an llms.txt opens with the site's name, so set `site.name`, like My Project"
                    .to_string()
            ),
            "{name}"
        );
    }
}

#[test]
fn the_host_is_as_little_reads_it() {
    let mut llms_txt = LlmsTxt::new();
    let site = json!({ "name": "My Project", "url": "HTTPS://Example.COM:443/docs/" });
    llms_txt.site(&site.to_string()).unwrap();
    assert_eq!(
        llms_txt.page(&page("Guide", "/docs/guide", json!({}))),
        Ok(())
    );
    let text = written(&llms_txt);
    assert!(
        text.ends_with("- [Guide](https://example.com/docs/guide.md)\n"),
        "{text}"
    );
}

#[test]
fn half_a_list_isnt_written_after_a_crash() {
    // little starts the plugin again, and calls no `site` hook a second
    // time.
    let mut llms_txt = LlmsTxt::new();
    assert_eq!(llms_txt.page(&page("Guide", "/guide", json!({}))), Ok(()));
    assert_eq!(
        llms_txt.write(),
        Err("it crashed earlier in the build, and lost the pages it had noted".to_string())
    );
}
