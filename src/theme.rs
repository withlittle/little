//! A theme: the templates that turn a site's pages into HTML, the static files
//! that go with them, and optional config (see `config`).
//!
//! ```text
//! my-theme/
//! ├── _sass/        optional: Sass for its stylesheets to load
//! ├── _static/      optional: copied to the site's root, Sass compiled to CSS
//! ├── _templates/   the templates; default.html is required
//! └── little.yml    optional: the theme's config
//! ```
//!
//! A theme can build on another (see `config`). Its files then go over the
//! other theme's, file by file, so it only needs the ones it changes: a
//! stylesheet over the CSS file it's compiled to, and the other way round. A
//! theme is built into little, in a folder, or downloaded (see `download`).
//! Once its files are read, and layered, a plugin's `theme` hook can change
//! them (see `plugin`).
//!
//! little adds three filters to a theme's templates. Two are for URLs the
//! theme writes itself: `url` puts the path of the site's `url` before a URL
//! from the root of the site, and `absolute_url` its scheme and host before
//! one that has the path. `dateformat` writes a date, like `site.built`, as
//! the theme chooses.
//!
//! An HTML template escapes the text it prints, as MiniJinja's do, but for
//! its `/`s, which little leaves as they are (see `emit`), so a URL needs
//! no `safe`.

use anyhow::{Context, Result, bail};
use minijinja::value::Kwargs;
use minijinja::{
    AutoEscape, Environment, ErrorKind, Output, State, Value, default_auto_escape_callback,
    escape_formatter,
};
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use time::format_description::well_known::Rfc3339;
use time::format_description::{parse_borrowed, parse_strftime_owned};
use time::{Date, OffsetDateTime};
use walkdir::WalkDir;

use crate::config::SiteUrl;
use crate::plugin::{HookedFile, Plugins};
use crate::sass;

/// The folder of a theme's templates, which can extend and include each other.
const TEMPLATES_DIR: &str = "_templates";
/// The folder of a theme's static files, copied to the site's root, but for
/// its Sass stylesheets, which are compiled to CSS (see `sass`).
const STATIC_DIR: &str = "_static";
/// The folder of the Sass a theme's stylesheets load. It isn't published.
const SASS_DIR: &str = "_sass";
/// The template for any type of page without its own. Every theme has one.
const DEFAULT_TEMPLATE: &str = "default.html";
/// How an HTML template escapes what it prints: by a name of little's, which
/// MiniJinja leaves to `emit`, rather than as [`AutoEscape::Html`], which
/// MiniJinja escapes itself.
const HTML: AutoEscape = AutoEscape::Custom(Cow::Borrowed("html"));

/// little's built-in theme: the `theme/` folder, compiled into the binary so a
/// site needs nothing but its Markdown. Every file in `theme/` is listed here.
pub mod builtin {
    /// Its config.
    pub const CONFIG: &str = include_str!("../theme/little.yml");
    /// Its templates, by name.
    pub const TEMPLATES: &[(&str, &str)] = &[
        ("404.html", include_str!("../theme/_templates/404.html")),
        (
            "default.html",
            include_str!("../theme/_templates/default.html"),
        ),
        (
            "redirect.html",
            include_str!("../theme/_templates/redirect.html"),
        ),
    ];
    /// Its static files, by their path from `_static/`.
    pub const STATIC: &[(&str, &[u8])] = &[
        (
            "assets/script.js",
            include_bytes!("../theme/_static/assets/script.js"),
        ),
        (
            "assets/style.css",
            include_bytes!("../theme/_static/assets/style.css"),
        ),
    ];
}

/// The types of page little builds. A theme can give each one its own
/// template, named after the type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PageType {
    /// The source folder's `README`, like `README.md`: the site's home page.
    Home,
    /// A subfolder's `README`, like `README.md`: that folder's home page.
    Section,
    /// Any other Markdown file, or file a plugin's `formats` hook reads.
    Page,
    /// The page a host shows for a URL that has no page.
    NotFound,
    /// A page at a URL one of the site's `redirects` is from, which sends
    /// its reader on to where the redirect leads.
    Redirect,
}

impl PageType {
    const ALL: [Self; 5] = [
        Self::Home,
        Self::Section,
        Self::Page,
        Self::NotFound,
        Self::Redirect,
    ];

    /// What a template sees as `page.type`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Section => "section",
            Self::Page => "page",
            Self::NotFound => "404",
            Self::Redirect => "redirect",
        }
    }

    /// The type's own template, named after it, like `home.html`.
    pub fn template(self) -> String {
        format!("{}.html", self.name())
    }
}

/// Where a theme is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Location {
    /// little's built-in theme.
    BuiltIn,
    /// A theme in a folder.
    Folder(PathBuf),
    /// A theme downloaded from `url` and unpacked into `dir`.
    Downloaded { url: String, dir: PathBuf },
}

impl Location {
    /// The theme's folder, unless it's built in.
    pub fn folder(&self) -> Option<&Path> {
        match self {
            Self::BuiltIn => None,
            Self::Folder(dir) | Self::Downloaded { dir, .. } => Some(dir),
        }
    }

    /// Name the file at `path` in the theme, for an error.
    pub fn describe(&self, path: &str) -> String {
        match self {
            Self::BuiltIn => format!("{path} in little's built-in theme"),
            Self::Folder(dir) => dir.join(path).display().to_string(),
            // Its folder is named with a hash, so its URL says more.
            Self::Downloaded { url, .. } => format!("{path} in the theme from {url}"),
        }
    }

    /// The theme's own files in `folder`, like `_static`, each by its path
    /// from there, like `assets/style.css`, with `/` between its parts. The
    /// built-in theme has no `_sass/`.
    fn files_in(&self, folder: &str) -> Result<Vec<(String, ThemeFile)>> {
        let Some(dir) = self.folder() else {
            let file = |path: &str, contents: &[u8]| {
                let origin = self.describe(&format!("{folder}/{path}"));
                let contents = contents.to_vec();
                (path.to_string(), ThemeFile { origin, contents })
            };
            return Ok(match folder {
                TEMPLATES_DIR => (builtin::TEMPLATES.iter())
                    .map(|&(path, source)| file(path, source.as_bytes()))
                    .collect(),
                STATIC_DIR => (builtin::STATIC.iter())
                    .map(|&(path, contents)| file(path, contents))
                    .collect(),
                _ => Vec::new(),
            });
        };
        let root = dir.join(folder);
        let mut files = Vec::new();
        if !root.is_dir() {
            return Ok(files);
        }
        for entry in WalkDir::new(&root).sort_by_file_name() {
            let entry = entry?;
            if entry.file_type().is_dir() {
                continue;
            }
            let path = entry.path();
            let rel = path.strip_prefix(&root)?;
            let file = ThemeFile {
                origin: self.describe(&Path::new(folder).join(rel).display().to_string()),
                contents: std::fs::read(path)
                    .with_context(|| format!("reading {}", path.display()))?,
            };
            files.push((rel.to_string_lossy().replace('\\', "/"), file));
        }
        Ok(files)
    }
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::BuiltIn => f.write_str("little's built-in theme"),
            Self::Folder(dir) => write!(f, "{}", dir.display()),
            Self::Downloaded { url, .. } => f.write_str(url),
        }
    }
}

/// A file, read: a static file, ready to copy to the site's root, or one in
/// a theme's `_sass/`, for stylesheets to load.
#[derive(Clone, Debug)]
pub struct StaticFile {
    /// Its path from `_static/`, and so from the site's root, or `_sass/`.
    pub path: PathBuf,
    /// The file it's read from, to name it in errors.
    pub origin: String,
    pub contents: Vec<u8>,
}

/// One of a theme's files, read.
#[derive(Clone, Debug)]
struct ThemeFile {
    /// The file it's read from, or the plugin that gave it, to name it in
    /// errors.
    origin: String,
    contents: Vec<u8>,
}

/// The files of the theme a site chose, and of each it builds on, layered,
/// each by its path from a theme's folder, like `_templates/default.html`:
/// each template, and each file in `_sass/`, from the nearest theme that has
/// it, and each static file from the nearest theme with one published at its
/// path, so a stylesheet replaces a CSS file, and a CSS file a stylesheet.
#[derive(Clone, Debug)]
pub struct ThemeFiles {
    files: BTreeMap<String, ThemeFile>,
}

impl ThemeFiles {
    /// Read the files of the first of `themes`, which builds on the rest in
    /// turn. Fails on a Sass partial in a theme's `_static/`, or two files
    /// there published at one path, or if none of them has
    /// `_templates/default.html`.
    pub fn read(themes: &[Location]) -> Result<ThemeFiles> {
        let Some(top) = themes.first() else {
            bail!("little can't build a site without a theme (`site.theme.enabled: false`) yet");
        };
        let mut files = BTreeMap::new();
        let mut published = HashSet::new();
        for theme in themes {
            for folder in [TEMPLATES_DIR, SASS_DIR] {
                for (path, file) in theme.files_in(folder)? {
                    files.entry(format!("{folder}/{path}")).or_insert(file);
                }
            }
            let own = theme.files_in(STATIC_DIR)?;
            let at = publish(
                own.iter()
                    .map(|(path, file)| (path.as_str(), file.origin.as_str())),
            )?;
            for ((path, file), at) in own.into_iter().zip(at) {
                if published.insert(at) {
                    files.insert(format!("{STATIC_DIR}/{path}"), file);
                }
            }
        }
        if !files.contains_key(&default_path()) {
            bail!(
                "theme {top} has no {}, which every theme needs",
                default_path()
            );
        }
        Ok(ThemeFiles { files })
    }

    /// The files, as each of `plugins`' `theme` hooks changes them, in turn,
    /// with each a plugin changes named for it. Stops at the first that
    /// fails, or gives back files that aren't a theme's: one outside
    /// `_templates/`, `_static/`, and `_sass/`, a Sass partial in `_static/`,
    /// two published at one path, or none at `_templates/default.html`.
    pub fn hooked(self, plugins: &mut Plugins) -> Result<ThemeFiles> {
        let mut origins = HashMap::new();
        let files = (self.files.into_iter())
            .map(|(path, ThemeFile { origin, contents })| {
                origins.insert(path.clone(), origin);
                HookedFile {
                    path,
                    contents,
                    plugin: None,
                }
            })
            .collect();
        let origin = |file: &HookedFile| match &file.plugin {
            Some(plugin) => format!("plugin `{plugin}`'s {}", file.path),
            None => (origins.get(&file.path).cloned()).unwrap_or_else(|| file.path.clone()),
        };
        let hooked = plugins.theme(files, |plugin, files| {
            let mut statics = Vec::new();
            for file in files {
                match file.path.split_once('/') {
                    Some((STATIC_DIR, path)) => statics.push((path, origin(file))),
                    Some((TEMPLATES_DIR | SASS_DIR, _)) => {}
                    _ => bail!(
                        "plugin `{plugin}`'s `theme` hook gives back a file at `{}`, but a \
                         theme's files are in {TEMPLATES_DIR}/, {STATIC_DIR}/, or {SASS_DIR}/",
                        file.path
                    ),
                }
            }
            if !files.iter().any(|file| file.path == default_path()) {
                bail!(
                    "plugin `{plugin}`'s `theme` hook removes {}, which every theme needs",
                    default_path()
                );
            }
            publish(
                statics
                    .iter()
                    .map(|(path, origin)| (*path, origin.as_str())),
            )?;
            Ok(())
        })?;
        let files = (hooked.into_iter())
            .map(|file| {
                let origin = origin(&file);
                let contents = file.contents;
                (file.path, ThemeFile { origin, contents })
            })
            .collect();
        Ok(ThemeFiles { files })
    }

    /// Hash its templates, by their names, into `state`: all of it a page is
    /// rendered from.
    pub fn hash_templates(&self, state: &mut impl Hasher) {
        for (name, file) in self.in_folder(TEMPLATES_DIR) {
            (name, &file.contents).hash(state);
        }
    }

    /// The theme's static files, by their path from `_static/`, and so from
    /// the site's root, with each Sass stylesheet compiled to the CSS file at
    /// its path, loading from `_sass/`.
    pub fn static_files(&self) -> Result<Vec<StaticFile>> {
        let read = |(path, file): (&str, &ThemeFile)| StaticFile {
            path: PathBuf::from(path),
            origin: file.origin.clone(),
            contents: file.contents.clone(),
        };
        let sass: BTreeMap<PathBuf, StaticFile> = (self.in_folder(SASS_DIR).map(read))
            .map(|file| (file.path.clone(), file))
            .collect();
        let mut files = BTreeMap::new();
        for mut file in self.in_folder(STATIC_DIR).map(read) {
            if sass::is_sass(&file.path) {
                file.contents = sass::compile(&file, &sass)?;
                file.path.set_extension("css");
            }
            files.insert(file.path.clone(), file);
        }
        Ok(files.into_values().collect())
    }

    /// Each file in `folder`, like `_templates`, by its path from there.
    fn in_folder<'a>(
        &'a self,
        folder: &'a str,
    ) -> impl Iterator<Item = (&'a str, &'a ThemeFile)> + 'a {
        (self.files.iter()).filter_map(move |(path, file)| {
            let path = path.strip_prefix(folder)?.strip_prefix('/')?;
            Some((path, file))
        })
    }
}

/// The path of the template every theme has, from the theme's folder.
fn default_path() -> String {
    format!("{TEMPLATES_DIR}/{DEFAULT_TEMPLATE}")
}

/// Where each of a theme's static `files`, each by its path from `_static/`
/// and the file it's read from, is published, from the site's root: at its
/// own path, or, for a Sass stylesheet, at the CSS file it's compiled to.
/// Fails on a Sass partial, which is for stylesheets to load, or two files
/// published at one path.
fn publish<'a>(files: impl IntoIterator<Item = (&'a str, &'a str)>) -> Result<Vec<String>> {
    let mut origins = HashMap::new();
    let mut published = Vec::new();
    for (path, origin) in files {
        let path = Path::new(path);
        let at = if sass::is_partial(path) {
            bail!(
                "{origin} is a Sass partial, for stylesheets to load: move it to {SASS_DIR}/, \
                 where they load from"
            );
        } else if sass::is_sass(path) {
            path.with_extension("css")
        } else {
            path.to_path_buf()
        };
        let at = at.to_string_lossy().replace('\\', "/");
        if let Some(other) = origins.insert(at.clone(), origin) {
            let mut both = [other, origin];
            both.sort();
            bail!(
                "{} and {} would both be /{at}: remove or rename one",
                both[0],
                both[1]
            );
        }
        published.push(at);
    }
    Ok(published)
}

/// A theme, loaded and ready to render pages.
pub struct Theme {
    env: Environment<'static>,
    /// The template each type of page is rendered with. A type that isn't
    /// here isn't rendered at all.
    templates: HashMap<PageType, String>,
}

impl Theme {
    /// Load the theme whose `files` are read, for a site published at `url`.
    /// A build does this before it touches its destination, so a theme that
    /// can't build the site doesn't cost it its last build.
    pub fn load(files: &ThemeFiles, url: &SiteUrl) -> Result<Self> {
        let mut env = Environment::new();
        env.set_auto_escape_callback(|name| match default_auto_escape_callback(name) {
            AutoEscape::Html => HTML,
            other => other,
        });
        env.set_formatter(emit);
        let site = url.clone();
        env.add_filter("url", move |value: Value| {
            url_filter(value, |url| site.link(url))
        });
        let site = url.clone();
        env.add_filter("absolute_url", move |value: Value| {
            url_filter(value, |url| site.absolute(url))
        });
        env.add_filter("dateformat", dateformat);
        // Templates are compiled as they're needed, by name, so a theme's
        // `_templates/` can hold other files (a README, say) without little
        // trying to parse them.
        let templates: HashMap<String, Vec<u8>> = (files.in_folder(TEMPLATES_DIR))
            .map(|(name, file)| (name.to_string(), file.contents.clone()))
            .collect();
        env.set_loader(move |name| match templates.get(name) {
            None => Ok(None),
            Some(contents) => String::from_utf8(contents.clone()).map(Some).map_err(|_| {
                minijinja::Error::new(ErrorKind::InvalidOperation, "a template must be UTF-8")
            }),
        });
        // Loading a template compiles it, so a broken one fails the build now,
        // rather than when the first page needs it.
        let has_template = |name: &str| match env.get_template(name) {
            Ok(_) => Ok(true),
            Err(e) if e.kind() == ErrorKind::TemplateNotFound => Ok(false),
            Err(e) => {
                let path = format!("{TEMPLATES_DIR}/{name}");
                let file = (files.files.get(&path)).map_or(path, |file| file.origin.clone());
                Err(anyhow::Error::new(e).context(format!("loading {file}")))
            }
        };

        if !has_template(DEFAULT_TEMPLATE)? {
            bail!(
                "the theme has no {}, which every theme needs",
                default_path()
            );
        }
        let mut templates = HashMap::new();
        for page_type in PageType::ALL {
            let template = page_type.template();
            if has_template(&template)? {
                templates.insert(page_type, template);
            } else if !matches!(page_type, PageType::NotFound | PageType::Redirect) {
                // A 404 page has no content for default.html to show, so
                // without a 404.html the site gets none, and its host shows
                // its own. Nor has a redirect, which default.html wouldn't
                // send on, so without a redirect.html the site gets none.
                templates.insert(page_type, DEFAULT_TEMPLATE.to_string());
            }
        }

        Ok(Self { env, templates })
    }

    /// Whether it renders pages of type `page_type`, as it doesn't the 404
    /// page without a `404.html`, or a redirect without a `redirect.html`.
    pub fn renders(&self, page_type: PageType) -> bool {
        self.templates.contains_key(&page_type)
    }

    /// Render a page of type `page_type` from `ctx`, or `None` if the theme
    /// doesn't render that type of page.
    pub fn render(&self, page_type: PageType, ctx: Value) -> Result<Option<String>> {
        let Some(name) = self.templates.get(&page_type) else {
            return Ok(None);
        };
        Ok(Some(self.env.get_template(name)?.render(ctx)?))
    }
}

/// Write `value`, where a template prints it. In an HTML template, text is
/// escaped as MiniJinja escapes it, but for its `/`s, which MiniJinja writes
/// as `&#x2f;`: a `/` ends nothing in HTML, so a URL, or a title like
/// "CI/CD", reads in a page's source as it's written, as Jinja2 writes it.
///
/// MiniJinja's own escape can't be changed, so HTML templates are escaped
/// as [`HTML`], which MiniJinja leaves to this: for what a template prints,
/// for its `escape` filter, and for what a filter like `replace` joins to
/// safe text. A template that asks for `{% autoescape "html" %}` gets the
/// same.
fn emit(out: &mut Output, state: &mut State, value: &Value) -> Result<(), minijinja::Error> {
    let html = matches!(
        state.auto_escape(),
        AutoEscape::Html | AutoEscape::Custom(_)
    );
    if !html || value.is_safe() {
        return escape_formatter(out, state, value);
    }
    let written = match value.as_str() {
        Some(text) => write!(out, "{}", Escaped(text)),
        None => write!(out, "{}", Escaped(&value.to_string())),
    };
    written.map_err(minijinja::Error::from)
}

/// Text, escaped for HTML, in an element or a quoted attribute's value: its
/// `&`, `<`, `>`, `"`, and `'`, each as MiniJinja writes it.
struct Escaped<'a>(&'a str);

impl fmt::Display for Escaped<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut rest = self.0;
        // Each is one byte, so the text splits at it.
        let special = |byte| matches!(byte, b'&' | b'<' | b'>' | b'"' | b'\'');
        while let Some(at) = rest.bytes().position(special) {
            let (before, from) = rest.split_at(at);
            f.write_str(before)?;
            f.write_str(match from.as_bytes()[0] {
                b'&' => "&amp;",
                b'<' => "&lt;",
                b'>' => "&gt;",
                b'"' => "&quot;",
                _ => "&#x27;",
            })?;
            rest = &from[1..];
        }
        f.write_str(rest)
    }
}

/// Apply `change` to `value`, if it's text, which stays safe if it was.
fn url_filter(value: Value, change: impl Fn(&str) -> Cow<'_, str>) -> Value {
    let Some(url) = value.as_str() else {
        return value; // nothing to change, like an undefined value
    };
    let changed = change(url).into_owned();
    if value.is_safe() {
        Value::from_safe_string(changed)
    } else {
        Value::from(changed)
    }
}

/// Write `value`, a date, as `format` says, in `strftime`'s codes, like
/// `%-d %B %Y`, which a template gives by name. A date is a date and time as
/// RFC 3339 writes it, like `2026-11-19T02:37:42Z`, as little gives a theme
/// its dates, written in the zone it's in, or a date alone, like
/// `2026-11-19`, as an author writes one, taken as midnight, UTC. A value
/// that isn't there is left as it is, as `url_filter` leaves one.
fn dateformat(
    value: Value,
    unnamed: Option<Value>,
    kwargs: Kwargs,
) -> Result<Value, minijinja::Error> {
    let stop = |why: String| minijinja::Error::new(ErrorKind::InvalidOperation, why);
    // The template's mistakes first, so they stop the build whether or not
    // the page it renders has the date.
    let like = r#"like `dateformat(format="%-d %B %Y")`"#;
    if unnamed.is_some() {
        return Err(stop(format!(
            "`dateformat` takes its format by name, {like}"
        )));
    }
    let Some(format) = kwargs.get::<Option<&str>>("format")? else {
        return Err(stop(format!("`dateformat` needs a `format`, {like}")));
    };
    kwargs.assert_all_used()?;
    let items = parse_strftime_owned(format).map_err(|e| {
        stop(format!(
            "`dateformat` can't read the format `{format}`: {e}"
        ))
    })?;
    if value.is_undefined() || value.is_none() {
        return Ok(value);
    }
    let time = value.as_str().and_then(date_in).ok_or_else(|| {
        stop(format!(
            "`dateformat` can't read `{value}` as a date: write one like `2026-11-19`, or \
             `2026-11-19T02:37:42Z`"
        ))
    })?;
    let written = time.format(&items).map_err(|e| {
        stop(format!(
            "`dateformat` can't write `{value}` as `{format}`: {e}"
        ))
    })?;
    Ok(Value::from(written))
}

/// The time `text` is: a date and time as RFC 3339 writes it, or a date
/// alone, like `2026-11-19`, as midnight, UTC.
fn date_in(text: &str) -> Option<OffsetDateTime> {
    if let Ok(time) = OffsetDateTime::parse(text, &Rfc3339) {
        return Some(time);
    }
    let date = parse_borrowed::<2>("[year]-[month]-[day]").ok()?;
    Some(Date::parse(text, &date).ok()?.midnight().assume_utc())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin::tests::started;
    use crate::testing::{scratch, site_url};
    use minijinja::context;
    use serde_json::json;

    /// Load the first of `themes`, which builds on the rest, for a site at
    /// `url`.
    fn load_chain(themes: &[Location], url: &SiteUrl) -> Result<Theme> {
        Theme::load(&ThemeFiles::read(themes)?, url)
    }

    /// Load the theme in `dir`, which builds on nothing, for a site at the
    /// root of its domain.
    fn load(dir: &Path) -> Result<Theme> {
        load_chain(&[Location::Folder(dir.to_path_buf())], &SiteUrl::default())
    }

    /// The static files of the first of `themes`, which builds on the rest.
    fn static_files(themes: &[Location]) -> Result<Vec<StaticFile>> {
        ThemeFiles::read(themes)?.static_files()
    }

    /// The static files of the theme in `dir`, which builds on nothing.
    fn static_files_in(dir: &Path) -> Result<Vec<StaticFile>> {
        static_files(&[Location::Folder(dir.to_path_buf())])
    }

    /// What `theme` renders for each type of page, `None` for types it skips.
    fn render_each(theme: &Theme) -> Vec<Option<String>> {
        PageType::ALL
            .iter()
            .map(|&page_type| {
                let ctx = context! { page => context! { type => page_type.name() } };
                theme.render(page_type, ctx).unwrap()
            })
            .collect()
    }

    /// Each static file's path and contents, as text.
    fn contents(files: &[StaticFile]) -> Vec<(String, String)> {
        files
            .iter()
            .map(|file| {
                let path = file.path.to_string_lossy().replace('\\', "/");
                (path, String::from_utf8_lossy(&file.contents).into_owned())
            })
            .collect()
    }

    #[test]
    fn each_type_of_page_uses_its_own_template_or_the_default() {
        let (_tmp, dir) = scratch(&[
            ("_templates/default.html", "default:{{ page.type }}"),
            ("_templates/section.html", "section:{{ page.type }}"),
        ]);
        let rendered = render_each(&load(&dir).unwrap());
        let expect = |s: &str| Some(s.to_string());
        assert_eq!(
            rendered,
            [
                expect("default:home"),
                expect("section:section"),
                expect("default:page"),
                None, // no 404.html, so no 404 page: default.html has nothing to show
                None, // nor a redirect.html, so no redirects
            ]
        );

        for page_type in PageType::ALL {
            let path = dir.join(TEMPLATES_DIR).join(page_type.template());
            std::fs::write(path, "own:{{ page.type }}").unwrap();
        }
        let rendered = render_each(&load(&dir).unwrap());
        assert_eq!(
            rendered,
            [
                expect("own:home"),
                expect("own:section"),
                expect("own:page"),
                expect("own:404"),
                expect("own:redirect"),
            ]
        );
    }

    #[test]
    fn templates_can_extend_and_include_each_other() {
        let (_tmp, dir) = scratch(&[
            (
                "_templates/default.html",
                r#"{% extends "layouts/base.html" %}{% block body %}default{% endblock %}"#,
            ),
            (
                "_templates/layouts/base.html",
                r#"<{% include "partials/brand.html" %}>{% block body %}{% endblock %}"#,
            ),
            ("_templates/partials/brand.html", "little"),
            // Other files can sit alongside the templates.
            ("_templates/README.md", "How to use {{ this theme"),
        ]);
        let theme = load(&dir).unwrap();
        let html = theme.render(PageType::Page, context! {}).unwrap();
        assert_eq!(html.as_deref(), Some("<little>default"));
    }

    #[test]
    fn url_filters_put_the_sites_path_and_address_before_a_url() {
        let (_tmp, dir) = scratch(&[(
            "_templates/default.html",
            "{{ '/assets/style.css' | url }} {{ page.url | absolute_url }} \
                 {{ '/og.png' | url | absolute_url }} {{ 'https://example.com/' | url }} \
                 {{ '/search?q=a&b' | url }} {{ '/a&amp;b' | safe | url }} [{{ missing | url }}]",
        )]);
        let render = |url: &SiteUrl| {
            let theme = load_chain(&[Location::Folder(dir.clone())], url).unwrap();
            let page_url = format!("{}/guide/", url.path);
            let ctx = context! { page => context! { url => page_url } };
            theme.render(PageType::Page, ctx).unwrap().unwrap()
        };

        let project = site_url();
        assert_eq!(
            render(&project),
            "/little/assets/style.css https://withlittle.github.io/little/guide/ \
             https://withlittle.github.io/little/og.png https://example.com/ \
             /little/search?q=a&amp;b /little/a&amp;b []"
        );

        // Without a url, URLs are left as they are, escaped as any text is.
        assert_eq!(
            render(&SiteUrl::default()),
            "/assets/style.css /guide/ /og.png https://example.com/ \
             /search?q=a&amp;b /a&amp;b []"
        );
    }

    #[test]
    fn an_html_template_escapes_text_but_for_its_slashes() {
        let (_tmp, dir) = scratch(&[
            (
                "_templates/default.html",
                // What a template prints, its `escape` filter, and what a
                // filter, or `~`, joins to safe text, then what isn't
                // escaped: safe text, a number, and a value that isn't
                // there.
                "{{ page.title }}|{{ page.title | e }}|{{ page.title | escape }}|\
                 {{ page.title | replace('CD', '<b>CD</b>' | safe) }}|\
                 {{ [page.title, '<br>' | safe] | join(' ') }}|{{ page.title ~ ('<br>' | safe) }}|\
                 {% autoescape 'html' %}{{ page.title }}{% endautoescape %}|\
                 {{ page.content | safe }}|{{ page.count }}|{{ page.missing }}|\
                 {% autoescape false %}{{ page.title }}|{{ page.title | e }}{% endautoescape %}|\
                 {% include 'plain.txt' %}",
            ),
            // Only an HTML template escapes.
            ("_templates/plain.txt", "{{ page.title }}"),
        ]);
        let title = r#"CI/CD & <"it's">"#;
        let page = context! { title => title, content => "<p>a/b</p>", count => 2 };
        let theme = load(&dir).unwrap();
        let html = theme.render(PageType::Page, context! { page => page });
        let escaped = "CI/CD &amp; &lt;&quot;it&#x27;s&quot;&gt;";
        assert_eq!(
            html.unwrap().unwrap().split('|').collect::<Vec<_>>(),
            [
                escaped,
                escaped,
                escaped,
                "CI/<b>CD</b> &amp; &lt;&quot;it&#x27;s&quot;&gt;",
                &format!("{escaped} <br>"),
                &format!("{escaped}<br>"),
                escaped,
                "<p>a/b</p>",
                "2",
                "",
                title,
                escaped,
                title,
            ]
        );
    }

    #[test]
    fn dateformat_writes_a_date_as_its_format_says() {
        // What a template writes of `page.date`, or why the build stops.
        let render = |template: &str, date: Value| {
            let (_tmp, dir) = scratch(&[("_templates/default.html", template)]);
            let ctx = context! { page => context! { date => date } };
            let html = load(&dir).and_then(|theme| theme.render(PageType::Page, ctx));
            html.map(Option::unwrap).map_err(|e| format!("{e:#}"))
        };
        let written = |format: &str, date: &str| {
            let template = format!(r#"{{{{ page.date | dateformat(format="{format}") }}}}"#);
            render(&template, Value::from(date))
        };
        let ok = |text: &str| Ok(text.to_string());

        // As little gives a theme its dates, in UTC.
        let built = "2026-11-19T02:37:42Z";
        assert_eq!(written("%-d %B %Y", built), ok("19 November 2026"));
        assert_eq!(written("%Y", built), ok("2026"));
        assert_eq!(written("%Y-%m-%d", built), ok("2026-11-19"));
        let long = written("%A, %d %b %Y at %H:%M:%S %z", built);
        assert_eq!(long, ok("Thursday, 19 Nov 2026 at 02:37:42 +0000"));
        // As an author writes one: a date alone is midnight, UTC, and a time
        // is written in the zone it's in.
        assert_eq!(
            written("%-d %B %Y %H:%M", "2026-11-01"),
            ok("1 November 2026 00:00")
        );
        let sydney = written("%-d %B %Y %H:%M %z", "2026-01-01T09:00:00+11:00");
        assert_eq!(sydney, ok("1 January 2026 09:00 +1100"));
        // What's written is escaped, as any text a template writes is.
        assert_eq!(written("<%Y & %m>", built), ok("&lt;2026 &amp; 11&gt;"));

        // A date that isn't there is left that way, so nothing's written,
        // and a filter after it still sees none.
        let missing = r#"[{{ page.missing | dateformat(format="%Y") }}] {{
                         page.missing | dateformat(format="%Y") | default("never") }}"#;
        assert_eq!(render(missing, Value::from(built)), ok("[] never"));

        // A value that isn't a date stops the build.
        for date in [
            Value::from("soon"),
            Value::from("2026-11-1"),
            Value::from(2026),
        ] {
            let message = render(r#"{{ page.date | dateformat(format="%Y") }}"#, date.clone());
            let expected = format!(
                "`dateformat` can't read `{date}` as a date: write one like `2026-11-19`, or \
                 `2026-11-19T02:37:42Z`"
            );
            let message = message.unwrap_err();
            assert!(message.contains(&expected), "{message}");
        }
        // And so does a template that gives no format, or one `strftime`
        // doesn't have, whether or not the page has the date.
        let like = r#"like `dateformat(format="%-d %B %Y")`"#;
        for (filter, expected) in [
            (
                "dateformat",
                format!("`dateformat` needs a `format`, {like}"),
            ),
            (
                "dateformat('%Y')",
                format!("`dateformat` takes its format by name, {like}"),
            ),
            (
                "dateformat(format='%Q')",
                "`dateformat` can't read the format `%Q`: ".to_string(),
            ),
            (
                "dateformat(format='%Z')",
                "`dateformat` can't read the format `%Z`: ".to_string(),
            ),
            ("dateformat(format='%Y', tz='UTC')", "tz".to_string()),
        ] {
            for value in ["page.date", "page.missing"] {
                let template = format!("{{{{ {value} | {filter} }}}}");
                let message = render(&template, Value::from(built)).unwrap_err();
                assert!(message.contains(&expected), "{template}: {message}");
            }
        }
    }

    #[test]
    fn a_theme_replaces_the_files_of_the_one_it_builds_on() {
        let (_tmp, root) = scratch(&[
            (
                "base/_templates/default.html",
                r#"<{% include "partials/brand.html" %}>{{ page.type }}"#,
            ),
            ("base/_templates/partials/brand.html", "base"),
            ("base/_static/logo.svg", "base logo"),
            ("base/_static/css/style.css", "base style"),
            // Only what it changes.
            ("company/_templates/partials/brand.html", "company"),
            ("company/_static/logo.svg", "company logo"),
        ]);
        let (company, base) = (root.join("company"), root.join("base"));
        let chain = [
            Location::Folder(company.clone()),
            Location::Folder(base.clone()),
        ];
        let theme = load_chain(&chain, &SiteUrl::default()).unwrap();

        let ctx = context! { page => context! { type => "page" } };
        let html = theme.render(PageType::Page, ctx).unwrap();
        assert_eq!(html.as_deref(), Some("<company>page"));
        let files = static_files(&chain).unwrap();
        assert_eq!(
            contents(&files),
            [
                ("css/style.css".into(), "base style".into()),
                ("logo.svg".into(), "company logo".into()),
            ]
        );
        let css = base.join(STATIC_DIR).join("css").join("style.css");
        let logo = company.join(STATIC_DIR).join("logo.svg");
        assert_eq!(files[0].origin, css.display().to_string());
        assert_eq!(files[1].origin, logo.display().to_string());

        // A broken template is named as the file it's read from.
        let home = company.join("_templates").join("home.html");
        std::fs::write(&home, "{% if %}").unwrap();
        let message = format!(
            "{:#}",
            load_chain(&chain, &SiteUrl::default()).err().unwrap()
        );
        let expected = format!("loading {}", home.display());
        assert!(message.starts_with(&expected), "{message}");
    }

    #[test]
    fn a_theme_needs_a_working_default_template() {
        let error = |files: &[(&str, &str)]| {
            let (_tmp, dir) = scratch(files);
            format!("{:#}", load(&dir).err().unwrap())
        };

        let message = error(&[("_templates/page.html", "")]);
        assert!(message.contains("has no _templates/default.html, which every theme needs"));
        // The layout before `_templates/`, as older themes have it.
        let message = error(&[("templates/page.html", ""), ("assets/style.css", "")]);
        assert!(message.contains("has no _templates/default.html"));

        // A broken template fails the load, not the first page that needs it.
        let message = error(&[
            ("_templates/default.html", ""),
            ("_templates/home.html", "{% if %}"),
        ]);
        let home = Path::new("_templates").join("home.html");
        assert!(
            message.contains(&format!("{}: syntax error", home.display())),
            "{message}"
        );

        // A template is text.
        let (_tmp, dir) = scratch(&[("_templates/default.html", "")]);
        let file = dir.join("_templates").join("home.html");
        std::fs::write(&file, [0xff, 0xfe]).unwrap();
        let message = format!("{:#}", load(&dir).err().unwrap());
        assert!(
            message.starts_with(&format!("loading {}: ", file.display())),
            "{message}"
        );
        assert!(message.contains("a template must be UTF-8"), "{message}");
    }

    #[test]
    fn static_files_are_optional() {
        let (_tmp, dir) = scratch(&[("_templates/default.html", "")]);
        assert!(static_files_in(&dir).unwrap().is_empty());

        let png: &[u8] = &[0x89, b'P', b'N', b'G', 0x00, 0xff];
        std::fs::create_dir_all(dir.join("_static/img")).unwrap();
        std::fs::write(dir.join("_static/img/logo.png"), png).unwrap();
        let files = static_files_in(&dir).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, Path::new("img").join("logo.png"));
        assert_eq!(files[0].contents, png); // byte for byte
    }

    #[test]
    fn stylesheets_are_compiled_with_what_they_load_from_sass() {
        let (_tmp, dir) = scratch(&[
            ("_templates/default.html", ""),
            (
                "_static/assets/style.scss",
                "@use 'colors';\na { color: colors.$link; }",
            ),
            (
                "_static/assets/print.sass",
                "@use 'colors'\nbody\n  color: black\n",
            ),
            ("_static/assets/notes.md", "Not Sass"),
            ("_sass/_colors.scss", "$link: teal;"),
            ("_sass/README.md", "Not published"),
        ]);
        let files = static_files_in(&dir).unwrap();
        assert_eq!(
            contents(&files),
            [
                ("assets/notes.md".into(), "Not Sass".into()),
                (
                    "assets/print.css".into(),
                    "body {\n  color: black;\n}\n".into()
                ),
                ("assets/style.css".into(), "a {\n  color: teal;\n}\n".into()),
            ]
        );
        // Named as the stylesheet it's compiled from, in a broken link, say.
        let origin = dir.join("_static").join("assets").join("style.scss");
        assert_eq!(files[2].origin, origin.display().to_string());
    }

    #[test]
    fn a_theme_replaces_the_sass_of_the_one_it_builds_on() {
        let (_tmp, root) = scratch(&[
            ("base/_templates/default.html", ""),
            (
                "base/_static/style.scss",
                "@use 'colors';\na { color: colors.$link; }",
            ),
            ("base/_static/print.css", "base print"),
            ("base/_static/extra.scss", "a {"), // replaced, so never compiled
            ("base/_sass/_colors.scss", "$link: teal;"),
            ("company/_static/print.scss", "body { color: black; }"),
            ("company/_static/extra.css", "company extra"),
            ("company/_sass/_colors.scss", "$link: navy;"),
        ]);
        let chain = [
            Location::Folder(root.join("company")),
            Location::Folder(root.join("base")),
        ];
        assert_eq!(
            contents(&static_files(&chain).unwrap()),
            [
                ("extra.css".into(), "company extra".into()),
                ("print.css".into(), "body {\n  color: black;\n}\n".into()),
                ("style.css".into(), "a {\n  color: navy;\n}\n".into()),
            ]
        );
    }

    #[test]
    fn sass_in_the_wrong_place_stops_the_build() {
        let error = |files: &[(&str, &str)]| {
            let (_tmp, dir) = scratch(files);
            let message = format!("{:#}", static_files_in(&dir).unwrap_err());
            (dir, message)
        };

        // A partial is for stylesheets to load, and they load from `_sass/`.
        let (dir, message) = error(&[
            ("_templates/default.html", ""),
            ("_static/assets/style.scss", "@use 'colors';"),
            ("_static/assets/_colors.scss", "$link: teal;"),
        ]);
        let partial = dir.join("_static").join("assets").join("_colors.scss");
        let expected = format!(
            "{} is a Sass partial, for stylesheets to load: move it to _sass/, where they load from",
            partial.display()
        );
        assert_eq!(message, expected);

        // Two files in one theme that would be the same file.
        for other in ["style.css", "style.sass"] {
            let (dir, message) = error(&[
                ("_templates/default.html", ""),
                ("_static/style.scss", ""),
                (&format!("_static/{other}"), ""),
            ]);
            let static_dir = dir.join("_static");
            let mut both = [static_dir.join(other), static_dir.join("style.scss")];
            both.sort();
            let expected = format!(
                "{} and {} would both be /style.css: remove or rename one",
                both[0].display(),
                both[1].display()
            );
            assert_eq!(message, expected);
        }
    }

    #[test]
    fn a_plugins_theme_hook_is_given_the_layered_files_by_their_paths() {
        let (_tmp, root) = scratch(&[
            ("company/_static/assets/style.scss", "a { color: navy; }"),
            ("company/_sass/_colors.scss", "$link: navy;"),
        ]);
        let chain = [Location::Folder(root.join("company")), Location::BuiltIn];
        let mut plugins = started(&json!({ "theme": { "list": "_static/paths.txt" } }).to_string());
        let files = ThemeFiles::read(&chain).unwrap().hooked(&mut plugins);
        let files = files.unwrap().static_files().unwrap();
        let paths = files
            .iter()
            .find(|file| file.path == Path::new("paths.txt"));
        assert_eq!(
            String::from_utf8_lossy(&paths.unwrap().contents),
            // The company's style.scss replaces the built-in style.css.
            "_sass/_colors.scss\n_static/assets/script.js\n_static/assets/style.scss\n\
             _templates/404.html\n_templates/default.html\n_templates/redirect.html"
        );
    }

    #[test]
    fn a_plugins_theme_hook_changes_the_theme() {
        let (_tmp, dir) = scratch(&[
            (
                "_templates/default.html",
                "{% include 'og.html' %}{{ page.type }}",
            ),
            ("_static/logo.svg", "logo"),
            ("_static/style.css", "a {}"),
        ]);
        let read = || ThemeFiles::read(&[Location::Folder(dir.clone())]).unwrap();
        let settings = json!({
            "theme": {
                "remove": ["_static/style.css"],
                "add": [
                    { "path": "_templates/og.html", "text": "<meta>" },
                    { "path": "_static/style.scss", "text": "@use 'colors';\na { color: colors.$link; }" },
                    { "path": "_sass/_colors.scss", "text": "$link: teal;" },
                ],
            },
        });
        let mut plugins = started(&settings.to_string());
        let hooked = read().hooked(&mut plugins).unwrap();
        let theme = Theme::load(&hooked, &SiteUrl::default()).unwrap();
        let ctx = context! { page => context! { type => "page" } };
        let html = theme.render(PageType::Page, ctx).unwrap();
        assert_eq!(html.as_deref(), Some("<meta>page"));
        let files = hooked.static_files().unwrap();
        assert_eq!(
            contents(&files),
            [
                ("logo.svg".into(), "logo".into()),
                ("style.css".into(), "a {\n  color: teal;\n}\n".into()),
            ]
        );
        // A file the plugin gives back as it was is still the theme's.
        let logo = dir.join(STATIC_DIR).join("logo.svg");
        assert_eq!(files[0].origin, logo.display().to_string());
        assert_eq!(files[1].origin, "plugin `test`'s _static/style.scss");

        // A template it breaks is named for it.
        let broken = json!({ "add": [{ "path": "_templates/home.html", "text": "{% if %}" }] });
        let hooked = read()
            .hooked(&mut started(&json!({ "theme": broken }).to_string()))
            .unwrap();
        let message = format!(
            "{:#}",
            Theme::load(&hooked, &SiteUrl::default()).err().unwrap()
        );
        assert!(
            message.starts_with("loading plugin `test`'s _templates/home.html: syntax error"),
            "{message}"
        );

        // What it gives back must be a theme's files.
        let error = |theme: serde_json::Value| {
            let hooked = read().hooked(&mut started(&json!({ "theme": theme }).to_string()));
            format!("{:#}", hooked.unwrap_err())
        };
        let add = |path: &str| json!({ "add": [{ "path": path, "text": "" }] });
        for path in ["style.css", "_assets/style.css"] {
            assert_eq!(
                error(add(path)),
                format!(
                    "plugin `test`'s `theme` hook gives back a file at `{path}`, but a theme's \
                     files are in _templates/, _static/, or _sass/"
                )
            );
        }
        assert_eq!(
            error(json!({ "remove": ["_templates/default.html"] })),
            "plugin `test`'s `theme` hook removes _templates/default.html, which every theme \
             needs"
        );
        assert_eq!(
            error(add("_static/_colors.scss")),
            "plugin `test`'s _static/_colors.scss is a Sass partial, for stylesheets to load: \
             move it to _sass/, where they load from"
        );
        let css = dir.join(STATIC_DIR).join("style.css");
        assert_eq!(
            error(add("_static/style.sass")),
            format!(
                "{} and plugin `test`'s _static/style.sass would both be /style.css: remove or \
                 rename one",
                css.display()
            )
        );
    }

    #[test]
    fn the_builtin_theme_is_the_theme_folder() {
        // Compiled in, its files are listed by hand: this catches one that's
        // added to theme/ but not to `builtin`.
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("theme");
        let mut on_disk: Vec<(PathBuf, Vec<u8>)> = WalkDir::new(&dir)
            .into_iter()
            .map(Result::unwrap)
            .filter(|entry| entry.file_type().is_file())
            .map(|entry| {
                let path = entry.path().strip_prefix(&dir).unwrap().to_path_buf();
                (path, std::fs::read(entry.path()).unwrap())
            })
            .collect();
        let mut listed = vec![(PathBuf::from("little.yml"), builtin::CONFIG.into())];
        for (name, source) in builtin::TEMPLATES {
            listed.push((
                Path::new(TEMPLATES_DIR).join(name),
                source.as_bytes().into(),
            ));
        }
        for (path, contents) in builtin::STATIC {
            listed.push((Path::new(STATIC_DIR).join(path), contents.to_vec()));
        }
        on_disk.sort();
        listed.sort();

        let paths = |files: &[(PathBuf, Vec<u8>)]| -> Vec<PathBuf> {
            files.iter().map(|(path, _)| path.clone()).collect()
        };
        assert_eq!(paths(&listed), paths(&on_disk), "list every file in theme/");
        assert!(listed == on_disk, "a listed file includes another file");
    }
}
