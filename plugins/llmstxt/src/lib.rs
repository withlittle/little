//! A little plugin that writes a site's `llms.txt`, for AI agents, as
//! <https://llmstxt.org/> sets it: the site's name, what it's about, and a
//! link to each page, as Markdown, under the part of the nav it's in. It
//! reads the site's name, address, and nav in its `site` hook, notes each
//! page in its `page` hook, and writes the file in its `destination` hook,
//! at the root of the site, or of the version of it being built.

// Built for anything but WebAssembly, the plugin is only its tests.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::Value;
use url::Url;

/// The heading of the pages the nav doesn't list, which the format sets
/// apart as those an agent can skip.
const OPTIONAL: &str = "Optional";

/// What the plugin reads of `site`, as its `site` hook is given it.
#[derive(Deserialize)]
struct Site {
    url: Option<Value>,
    name: Option<Value>,
    description: Option<Value>,
    #[serde(default)]
    navigation: Navigation,
}

/// What it reads of `site.navigation`.
#[derive(Default, Deserialize)]
struct Navigation {
    #[serde(default)]
    items: Vec<NavItem>,
}

/// An entry in the nav: a page, a link, or a label, with what's under it.
#[derive(Deserialize)]
struct NavItem {
    title: Option<String>,
    url: Option<String>,
    #[serde(default)]
    children: Vec<NavItem>,
}

/// What the plugin reads of a `page`, as its `page` hook is given it.
#[derive(Deserialize)]
struct Page {
    #[serde(rename = "type")]
    page_type: Option<Value>,
    url: Option<Value>,
    title: Option<Value>,
    description: Option<Value>,
    markdown: Option<Value>,
}

/// A page to list.
struct Listed {
    title: String,
    /// Where it is, as Markdown, as the theme gets it, like
    /// `/docs/guide/install.md`.
    markdown: String,
    description: Option<String>,
}

/// What the plugin keeps of `site`.
struct About {
    /// The scheme and host the site is published at, like
    /// `https://example.com/`.
    origin: Url,
    name: String,
    description: Option<String>,
    nav: Vec<NavItem>,
}

/// A site's `llms.txt`, as a build gathers it, from hook to hook.
struct LlmsTxt {
    /// The site, once `site` has read it.
    site: Option<About>,
    /// Each page to list, by its URL, as the theme gets it, like
    /// `/docs/guide/install`. They're in order of URL, so a site builds the
    /// same file each time.
    pages: BTreeMap<String, Listed>,
}

/// Check the plugin's settings, `json`, as little gives them to it: it has
/// none, but the `read` every plugin has.
fn check_settings(json: &str) -> Result<(), String> {
    let settings: serde_json::Map<String, Value> = serde_json::from_str(json)
        .map_err(|_| format!("its settings must be a mapping, not {json}"))?;
    match settings.keys().find(|name| *name != "read") {
        Some(name) => Err(format!(
            "it has no setting `{name}`, only `read`, which it doesn't need: little gives it each \
             page"
        )),
        None => Ok(()),
    }
}

impl LlmsTxt {
    /// An `llms.txt` with nothing in it yet.
    const fn new() -> LlmsTxt {
        LlmsTxt {
            site: None,
            pages: BTreeMap::new(),
        }
    }

    /// Reads `site`, as the `site` hook is given it: its name, which the
    /// file opens with, its description, the scheme and host of its `url`,
    /// which each page's address starts with, and its nav. A site without a
    /// name or a `url` has no file to write.
    fn site(&mut self, site: &str) -> Result<(), String> {
        let site: Site = serde_json::from_str(site).map_err(|e| e.to_string())?;
        let not_an_address = |url: String| {
            format!(
                "`site.url` is {url}, which isn't where a site is published, like \
                 https://example.com/docs"
            )
        };
        let address = match &site.url {
            Some(Value::String(address)) => address,
            Some(other) => return Err(not_an_address(other.to_string())),
            None => {
                return Err(
                    "an llms.txt lists each page's whole address, so set `site.url` to where the \
                     site is published, like https://example.com/docs"
                        .to_string(),
                );
            }
        };
        // Read as little reads it, so both agree on the host: in lowercase,
        // and without a port that's its scheme's own.
        let origin = (Url::parse(address).ok())
            .filter(|url| matches!(url.scheme(), "http" | "https"))
            .and_then(|url| Url::parse(&url.origin().ascii_serialization()).ok())
            .ok_or_else(|| not_an_address(format!("`{address}`")))?;
        let name = (site.name.as_ref().and_then(Value::as_str))
            .map(one_line)
            .filter(|name| !name.is_empty())
            .ok_or("an llms.txt opens with the site's name, so set `site.name`, like My Project")?;
        let description = (site.description.as_ref().and_then(Value::as_str))
            .map(one_line)
            .filter(|description| !description.is_empty());
        self.site = Some(About {
            origin,
            name,
            description,
            nav: site.navigation.items,
        });
        Ok(())
    }

    /// Notes `page`, as the `page` hook is given it, unless it's the 404
    /// page or a redirect, or it can't be read as Markdown, as with its
    /// `source` off.
    fn page(&mut self, page: &str) -> Result<(), String> {
        let page: Page = serde_json::from_str(page).map_err(|e| e.to_string())?;
        let page_type = page.page_type.as_ref().and_then(Value::as_str);
        if matches!(page_type, Some("404" | "redirect")) {
            return Ok(());
        }
        let text = |value: &Option<Value>| value.as_ref().and_then(Value::as_str).map(one_line);
        let from_root = |url: &String| url.starts_with('/') && !url.starts_with("//");
        let markdown = (page.markdown.as_ref())
            .and_then(|markdown| markdown.get("url"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let (Some(url), Some(markdown)) = (text(&page.url), markdown) else {
            return Ok(());
        };
        if !from_root(&markdown) {
            return Ok(());
        }
        let listed = Listed {
            title: text(&page.title).unwrap_or_else(|| url.clone()),
            markdown,
            description: text(&page.description).filter(|description| !description.is_empty()),
        };
        self.pages.insert(url, listed);
        Ok(())
    }

    /// The file `destination` adds, or why it can't be written.
    fn write(&self) -> Result<Vec<u8>, String> {
        // little starts a plugin that crashes again, without what it kept,
        // and half a list is worse than a build that stops.
        let Some(site) = &self.site else {
            return Err(
                "it crashed earlier in the build, and lost the pages it had noted".to_string(),
            );
        };
        Ok(self.text(site).into_bytes())
    }

    /// The file's text: the site's name, its description, then each page,
    /// once, where the nav first has it. A page at the top of the nav is in
    /// a list before any heading, each entry with others under it is a
    /// heading, over every page under it, and the pages the nav doesn't
    /// have are last, under "Optional".
    fn text(&self, site: &About) -> String {
        let mut listed = BTreeSet::new();
        let mut first = Vec::new();
        let mut sections = Vec::new();
        for item in &site.nav {
            let mut urls = Vec::new();
            self.pages_under(item, &mut listed, &mut urls);
            match (&item.title, item.children.is_empty()) {
                (Some(title), false) => sections.push((one_line(title), urls)),
                _ => first.extend(urls),
            }
        }
        let rest = (self.pages.keys())
            .filter(|url| !listed.contains(url.as_str()))
            .map(String::as_str)
            .collect();
        sections.push((OPTIONAL.to_string(), rest));

        let mut text = format!("# {}\n", site.name);
        if let Some(description) = &site.description {
            text.push_str(&format!("\n> {description}\n"));
        }
        let entries = |urls: &[&str]| -> String {
            urls.iter()
                .map(|url| self.entry(&site.origin, &self.pages[*url]))
                .collect()
        };
        if !first.is_empty() {
            text.push_str(&format!("\n{}", entries(&first)));
        }
        for (title, urls) in sections.iter().filter(|(_, urls)| !urls.is_empty()) {
            text.push_str(&format!("\n## {title}\n\n{}", entries(urls)));
        }
        text
    }

    /// Adds to `urls` the URL of each page at `item` in the nav, and under
    /// it, in the nav's order, that isn't `listed` yet.
    fn pages_under<'a>(
        &'a self,
        item: &NavItem,
        listed: &mut BTreeSet<&'a str>,
        urls: &mut Vec<&'a str>,
    ) {
        let page = (item.url.as_ref()).and_then(|url| self.pages.get_key_value(url));
        if let Some((url, _)) = page
            && listed.insert(url)
        {
            urls.push(url);
        }
        for child in &item.children {
            self.pages_under(child, listed, urls);
        }
    }

    /// A page's line in a list: a link to it, as Markdown, by its whole
    /// address, which is `origin`, the site's scheme and host, then its
    /// path, with what a URL can't hold encoded, and its description, if it
    /// has one.
    fn entry(&self, origin: &Url, page: &Listed) -> String {
        let mut address = origin.clone();
        address.set_path(&page.markdown);
        // A parenthesis would end the link's address.
        let address = address.as_str().replace('(', "%28").replace(')', "%29");
        // A bracket would end the link's text.
        let title = page.title.replace('\\', "\\\\");
        let title = title.replace('[', "\\[").replace(']', "\\]");
        match &page.description {
            Some(description) => format!("- [{title}]({address}): {description}\n"),
            None => format!("- [{title}]({address})\n"),
        }
    }
}

/// `text` on one line, with a space where it has any run of spaces or
/// line breaks, as a heading or an entry in a list needs.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(target_arch = "wasm32")]
mod plugin {
    wit_bindgen::generate!({
        path: "../../wit/plugin.wit",
        inline: "
            package little:llmstxt;

            world llmstxt {
                export little:plugin/setup@0.2.1;
                export little:plugin/site@0.2.1;
                export little:plugin/page@0.2.1;
                export little:plugin/destination@0.2.1;
            }
        ",
        world: "little:llmstxt/llmstxt",
        generate_all,
    });

    use std::sync::Mutex;

    use exports::little::plugin::destination::{self, File};
    use exports::little::plugin::{page, setup, site};

    /// The `llms.txt` of the site, or the version of it, that's being
    /// built: a build starts the plugin once for each, and it keeps its
    /// state from hook to hook.
    static LLMS_TXT: Mutex<super::LlmsTxt> = Mutex::new(super::LlmsTxt::new());

    struct Plugin;

    impl setup::Guest for Plugin {
        fn setup(settings: String) -> Result<(), String> {
            super::check_settings(&settings)
        }
    }

    impl site::Guest for Plugin {
        fn site(site: String) -> Result<String, String> {
            LLMS_TXT.lock().unwrap().site(&site)?;
            Ok(site)
        }
    }

    impl page::Guest for Plugin {
        fn page(page: String) -> Result<String, String> {
            LLMS_TXT.lock().unwrap().page(&page)?;
            Ok(page)
        }
    }

    impl destination::Guest for Plugin {
        fn destination(_: Vec<String>) -> Result<Vec<File>, String> {
            Ok(vec![File {
                path: "llms.txt".to_string(),
                contents: LLMS_TXT.lock().unwrap().write()?,
            }])
        }
    }

    export!(Plugin);
}

#[cfg(test)]
mod tests;
