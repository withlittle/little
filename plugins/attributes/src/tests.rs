use serde_json::{Value, json};

use super::Rules;

/// The rules of a site whose `little.yml` gives the plugin `rules`.
fn rules(rules: Value) -> Rules {
    Rules::from_settings(&json!({ "read": [], "rules": rules }).to_string()).unwrap()
}

/// Why the plugin can't read `settings`.
fn error(settings: Value) -> String {
    match Rules::from_settings(&settings.to_string()) {
        Ok(_) => panic!("it read {settings}"),
        Err(error) => error,
    }
}

/// Rules that open each link to another site in a new tab.
fn new_tab() -> Rules {
    rules(json!([{
        "selector": "a[href^=\"http\"]",
        "attributes": { "target": "_blank", "rel": "noopener noreferrer" },
    }]))
}

#[test]
fn a_rule_adds_its_attributes_to_each_element_its_selector_matches() {
    let html =
        r#"<p><a href="https://google.com">Google</a>, or the <a href="/guide">guide</a>.</p>"#;
    assert_eq!(
        new_tab().apply(html).unwrap(),
        r#"<p><a href="https://google.com" target="_blank" rel="noopener noreferrer">Google</a>, or the <a href="/guide">guide</a>.</p>"#
    );
}

#[test]
fn a_page_is_otherwise_as_it_was() {
    let html = "<!DOCTYPE html>\n<html lang=en>\n<body class='a'>\n  <p>Caf\u{e9} &amp; <br/>\n<!-- a --></body>\n</html>\n";
    assert_eq!(new_tab().apply(html).unwrap(), html);
    assert_eq!(rules(json!([])).apply(html).unwrap(), html);
}

#[test]
fn settings_without_rules_leave_a_page_as_it_was() {
    let rules = Rules::from_settings(r#"{ "read": [] }"#).unwrap();
    let html = r#"<a href="https://google.com">Google</a>"#;
    assert_eq!(rules.apply(html).unwrap(), html);
}

#[test]
fn a_class_and_a_rel_gain_the_tokens_they_dont_have() {
    let rules = rules(json!([{
        "selector": "a",
        "attributes": { "class": "external link", "rel": "noopener noreferrer" },
    }]));
    assert_eq!(
        rules
            .apply(r#"<a class="link  button" rel="nofollow noopener" href="/">A</a>"#)
            .unwrap(),
        r#"<a class="link button external" rel="nofollow noopener noreferrer" href="/">A</a>"#
    );
}

#[test]
fn any_other_attribute_is_replaced() {
    let rules = rules(json!([{
        "selector": "a",
        "attributes": { "target": "_blank", "title": "Opens in a new tab" },
    }]));
    assert_eq!(
        rules
            .apply(r#"<a target="_self" title="Here" href="/">A</a>"#)
            .unwrap(),
        r#"<a target="_blank" title="Opens in a new tab" href="/">A</a>"#
    );
}

#[test]
fn rules_apply_in_order_to_an_element_each_matches() {
    let rules = rules(json!([
        { "selector": "a", "attributes": { "class": "link", "target": "_self" } },
        { "selector": "p > a", "attributes": { "class": "inline", "target": "_blank" } },
    ]));
    assert_eq!(
        rules
            .apply(r#"<p><a href="/">A</a></p><a href="/">B</a>"#)
            .unwrap(),
        r#"<p><a href="/" class="link inline" target="_blank">A</a></p><a href="/" class="link" target="_self">B</a>"#
    );
}

#[test]
fn a_selector_reaches_the_themes_markup() {
    let rules = rules(json!([{
        "selector": "article table:not(.plain)",
        "attributes": { "class": "striped" },
    }]));
    assert_eq!(
        rules
            .apply("<table></table><article><div><table></table><table class=plain></table></div></article>")
            .unwrap(),
        "<table></table><article><div><table class=\"striped\"></table><table class=plain></table></div></article>"
    );
}

#[test]
fn a_value_is_escaped_and_one_yaml_reads_as_a_number_or_a_boolean_is_written_as_text() {
    let rules = rules(json!([{
        "selector": "img",
        "attributes": { "alt": "A \"quote\" & more", "width": 600, "hidden": true },
    }]));
    assert_eq!(
        rules.apply("<img src=a.png>").unwrap(),
        r#"<img src=a.png alt="A &quot;quote&quot; & more" width="600" hidden="true">"#
    );
}

#[test]
fn a_selector_it_cant_read_is_an_error_that_names_it() {
    let rule = |selector: &str| json!({ "rules": [{ "selector": selector, "attributes": {} }] });
    assert_eq!(
        error(rule("h2 + p")),
        "it can't read the selector `h2 + p`: Unsupported combinator `+` in selector."
    );
    for selector in ["a:has(img)", "a:hover", "a["] {
        let error = error(rule(selector));
        let names_it = format!("it can't read the selector `{selector}`: ");
        assert!(error.starts_with(&names_it), "{error}");
    }
}

#[test]
fn settings_that_arent_rules_are_an_error() {
    assert_eq!(
        error(json!({ "rules": [{ "selector": "a" }] })),
        "its settings aren't `rules`, each a `selector` and its `attributes`: missing field \
         `attributes` at line 1 column 26"
    );
}

#[test]
fn an_attribute_whose_name_cant_be_written_is_an_error() {
    let rules = rules(json!([{ "selector": "a", "attributes": { "data x": "1" } }]));
    assert_eq!(
        rules.apply("<a>A</a>").unwrap_err(),
        "it can't add the attribute `data x`: ` ` character is forbidden in the attribute name"
    );
}
