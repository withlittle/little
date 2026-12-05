//! A little plugin that adds attributes to the elements of each page that
//! a CSS selector matches, like `target="_blank"` to each link to another
//! site. It reads its `rules` in its `setup` hook, each a selector and the
//! attributes to add, and rewrites each page the theme writes in its `html`
//! hook, with lol_html.

// Built for anything but WebAssembly, the plugin is only its tests.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use std::borrow::Cow;

use lol_html::html_content::Element;
use lol_html::{ElementContentHandlers, RewriteStrSettings, Selector, rewrite_str};
use serde::Deserialize;
use serde_json::{Map, Value};

/// The attributes whose value is a list of tokens, with spaces between
/// them, which a rule adds to. It sets any other.
const TOKEN_LISTS: [&str; 2] = ["class", "rel"];

/// The plugin's settings, as little gives them to its `setup` hook.
#[derive(Deserialize)]
struct Settings {
    #[serde(default)]
    rules: Vec<RuleSettings>,
}

/// A rule, as `little.yml` has it.
#[derive(Deserialize)]
struct RuleSettings {
    selector: String,
    attributes: Map<String, Value>,
}

/// A selector, and the attributes to add to each element it matches.
struct Rule {
    selector: Selector,
    /// Each attribute's name and value, in the order `little.yml` has them.
    attributes: Vec<(String, String)>,
}

/// A site's rules, in the order `little.yml` has them, which is the order
/// they're applied in.
struct Rules(Vec<Rule>);

impl Rules {
    /// No rules, which leave each page as it is.
    const fn new() -> Rules {
        Rules(Vec::new())
    }

    /// Reads the plugin's settings, `json`, as little gives them to it. A
    /// selector lol_html can't read is an error, which names it.
    fn from_settings(json: &str) -> Result<Rules, String> {
        let settings: Settings = serde_json::from_str(json).map_err(|e| {
            format!("its settings aren't `rules`, each a `selector` and its `attributes`: {e}")
        })?;
        let rule = |rule: RuleSettings| -> Result<Rule, String> {
            let selector = (rule.selector.parse::<Selector>())
                .map_err(|e| format!("it can't read the selector `{}`: {e}", rule.selector))?;
            let attributes = (rule.attributes.into_iter())
                .map(|(name, value)| match value {
                    Value::String(value) => (name, value),
                    // A number, or `true`, as YAML reads one that isn't
                    // quoted.
                    other => (name, other.to_string()),
                })
                .collect();
            Ok(Rule {
                selector,
                attributes,
            })
        };
        (settings
            .rules
            .into_iter()
            .map(rule)
            .collect::<Result<_, _>>())
        .map(Rules)
    }

    /// `html`, a page, with each rule's attributes added to each element
    /// its selector matches. An element that more than one rule matches
    /// gets each one's, in the rules' order.
    fn apply(&self, html: &str) -> Result<String, String> {
        if self.0.is_empty() {
            return Ok(html.to_string());
        }
        let mut settings = RewriteStrSettings::new();
        for rule in &self.0 {
            let add = |element: &mut Element| {
                for (name, value) in &rule.attributes {
                    add(element, name, value)?;
                }
                Ok(())
            };
            settings = settings.append_element_content_handler((
                Cow::Borrowed(&rule.selector),
                ElementContentHandlers::default().element(add),
            ));
        }
        rewrite_str(html, settings).map_err(|e| e.to_string())
    }
}

/// Adds the attribute `name` to `element`, as `value`. A `class` or a `rel`
/// the element has already gains each token of `value` it doesn't have, and
/// any other attribute it has is replaced.
fn add(
    element: &mut Element,
    name: &str,
    value: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let has = element.get_attribute(name);
    let value = match has {
        Some(has) if TOKEN_LISTS.contains(&name.to_ascii_lowercase().as_str()) => {
            let mut tokens: Vec<&str> = has.split_ascii_whitespace().collect();
            for token in value.split_ascii_whitespace() {
                if !tokens.contains(&token) {
                    tokens.push(token);
                }
            }
            tokens.join(" ")
        }
        _ => value.to_string(),
    };
    element
        .set_attribute(name, &value)
        .map_err(|e| format!("it can't add the attribute `{name}`: {e}"))?;
    Ok(())
}

#[cfg(target_arch = "wasm32")]
mod plugin {
    wit_bindgen::generate!({
        path: "../../wit/plugin.wit",
        inline: "
            package little:attributes;

            world attributes {
                export little:plugin/setup@0.2.1;
                export little:plugin/html@0.2.1;
            }
        ",
        world: "little:attributes/attributes",
        generate_all,
    });

    use std::sync::Mutex;

    use exports::little::plugin::{html, setup};

    /// The rules of the site that's being built, once `setup` has read
    /// them.
    static RULES: Mutex<super::Rules> = Mutex::new(super::Rules::new());

    struct Plugin;

    impl setup::Guest for Plugin {
        fn setup(settings: String) -> Result<(), String> {
            *RULES.lock().unwrap() = super::Rules::from_settings(&settings)?;
            Ok(())
        }
    }

    impl html::Guest for Plugin {
        fn html(_: String, html: String) -> Result<String, String> {
            RULES.lock().unwrap().apply(&html)
        }
    }

    export!(Plugin);
}

#[cfg(test)]
mod tests;
