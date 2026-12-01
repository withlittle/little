//! A tiny dev server with live reload.
//!
//! Strategy: serve the site's destination over HTTP, expose a
//! `/__little/version` counter, and inject a small polling script into every
//! HTML page. A file watcher rebuilds the site and bumps the counter, so open
//! browsers reload themselves.
//!
//! A site whose `url` puts it under a path, like `/my-project`, is served
//! under it, as it's published, so a link that leaves the path out is broken
//! here too. The root of the domain sends the browser to the site.
//!
//! A page is served from the file named for it, like `guide/install.html`,
//! at its URL, `/guide/install`, as a host serves it, and isn't found at its
//! URL with a `/` at its end, as it isn't on GitHub Pages.
//!
//! After each build, it warns of each broken link within the site. Links
//! that leave it are left to `little build`, so a save never waits on the
//! network. It keeps what it reads from each file, so after a rebuild it
//! reads only the files that wrote, as [`Checker`] does.
//!
//! It rebuilds when anything a build reads changes: the site's config, its
//! source, its themes, and its plugins, with the folders they read, but
//! those that are built in or downloaded, which don't change. Each rebuild
//! builds every version of the site, but a version's git ref isn't watched:
//! a new commit on its branch is built at the next save, or the next start.
//!
//! A rebuild reads the whole site, but writes only what differs from the
//! build before it, as [`site::rebuild`] does, so a save to one page of a
//! large site doesn't wait for the theme to render the rest.

use anyhow::{Result, anyhow};
use mime_guess::{Mime, mime};
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use percent_encoding::percent_decode_str;
use std::ffi::OsStr;
use std::io;
use std::net::Ipv6Addr;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tiny_http::{Header, Response, Server};

use crate::config::Wasm;
use crate::links::{Checker, Scope};
use crate::site::Built;
use crate::theme::Location;
use crate::{config, site};

/// Serve the site at `host` and `port`, or where its config says for either
/// that's `None`.
pub fn serve(site_dir: &Path, host: Option<String>, port: Option<u16>) -> Result<()> {
    let site_dir = site_dir.to_path_buf();

    let cfg = config::load(&site_dir)?;
    let host = host.unwrap_or(cfg.host);
    let port = port.unwrap_or(cfg.port);

    // The last build that worked. A rebuild can move its folder, or the path
    // it's served under.
    let built = site::build(&site_dir)?;
    let mut links = Checker::default();
    warn(&built, &mut links);
    let home = match built.url.path.as_str() {
        "" => String::new(),
        path => format!("{path}/"),
    };
    // Shared with each request, as a build's list of files can be long.
    let built = Arc::new(Mutex::new(Arc::new(built)));

    let version = Arc::new(AtomicU64::new(1));
    spawn_watcher(site_dir.clone(), built.clone(), version.clone(), links);

    let addr = address(&host, port);
    let server =
        Server::http((host.as_str(), port)).map_err(|e| anyhow!("failed to bind {addr}: {e}"))?;
    println!("little serving http://{addr}{home}  (live reload on — edit your docs or the theme)");

    for request in server.incoming_requests() {
        if request.url().starts_with("/__little/version") {
            let body = version.load(Ordering::SeqCst).to_string();
            let _ = request.respond(Response::from_string(body));
            continue;
        }
        let built = Arc::clone(&built.lock().unwrap());
        serve_file(&built, request);
    }
    Ok(())
}

/// `host` and `port` as a URL writes them. An IPv6 address goes in brackets,
/// like `[::1]:8080`, so its colons aren't taken for the port's.
fn address(host: &str, port: u16) -> String {
    if host.parse::<Ipv6Addr>().is_ok() {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

/// Warn of what the site `built` warns of, and each broken link within it,
/// which `links` checks, build after build.
fn warn(built: &Built, links: &mut Checker) {
    for warning in &built.warnings {
        eprintln!("warning: {}", warning.message);
    }
    match links.check(built, Scope::Internal) {
        Ok(broken) => {
            for link in broken {
                eprintln!("warning: {link}");
            }
        }
        Err(e) => eprintln!("link check error: {e:#}"),
    }
}

fn spawn_watcher(
    site_dir: PathBuf,
    last: Arc<Mutex<Arc<Built>>>,
    version: Arc<AtomicU64>,
    mut links: Checker,
) {
    std::thread::spawn(move || {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut sources = match Sources::watch(&site_dir, tx) {
            Ok(sources) => sources,
            Err(e) => {
                eprintln!("watcher error: {e}");
                return;
            }
        };

        // A build that fails as it writes leaves some of the destination
        // newer than the last build that worked, so the next builds it all.
        let mut failed = false;
        // Debounce: wake on the first event, then swallow the burst.
        while rx.recv().is_ok() {
            std::thread::sleep(Duration::from_millis(150));
            while rx.try_recv().is_ok() {}

            // The edit may have moved the site's folders or switched its theme.
            if let Err(e) = sources.follow(&site_dir) {
                eprintln!("watcher error: {e}");
            }

            let before = Arc::clone(&last.lock().unwrap());
            // Each as of when `little serve` started, as the first was built.
            let built = match failed {
                true => site::build_as_of(&site_dir, before.time),
                false => site::rebuild(&site_dir, &before),
            };
            failed = built.is_err();
            match built {
                Ok(built) => {
                    let built = Arc::new(built);
                    *last.lock().unwrap() = Arc::clone(&built);
                    version.fetch_add(1, Ordering::SeqCst);
                    println!("rebuilt");
                    // Once browsers can reload, as it takes longer than building.
                    warn(&built, &mut links);
                }
                Err(e) => eprintln!("build error: {e:#}"),
            }
        }
    });
}

/// A folder a build reads, and the destination, which can be inside it.
type Watched = (PathBuf, PathBuf);

/// Watchers on everything a build reads, sending events as it changes.
struct Sources {
    tx: Sender<notify::Result<Event>>,
    /// The site's config, which chooses the folders below.
    _config: RecommendedWatcher,
    /// The source folder, with the paths it leaves out, and the folder of
    /// each theme in the chain that isn't built in or downloaded.
    source: Option<((Watched, Vec<String>), RecommendedWatcher)>,
    themes: Vec<(Watched, RecommendedWatcher)>,
    /// The file of each plugin that isn't downloaded, and each folder a
    /// plugin reads.
    plugins: Vec<(PathBuf, RecommendedWatcher)>,
    reads: Vec<(Watched, RecommendedWatcher)>,
}

impl Sources {
    fn watch(site_dir: &Path, tx: Sender<notify::Result<Event>>) -> notify::Result<Self> {
        let mut sources = Self {
            _config: watch_file(&site_dir.join(config::CONFIG_FILE), tx.clone())?,
            tx,
            source: None,
            themes: Vec::new(),
            plugins: Vec::new(),
            reads: Vec::new(),
        };
        sources.follow(site_dir)?;
        Ok(sources)
    }

    /// Watch the folders the site's config chooses, unless they already are.
    fn follow(&mut self, site_dir: &Path) -> notify::Result<()> {
        // A config that doesn't work, or a source folder that isn't there,
        // fails the build, which says why; keep watching the last folders
        // until it's fixed.
        let Ok(cfg) = config::load(site_dir) else {
            return Ok(());
        };
        // The source is watched afresh when what it leaves out changes, too.
        let folders = (cfg.source_dir, cfg.destination_dir.clone());
        let source = (folders, cfg.source_exclude);
        let moved = self
            .source
            .as_ref()
            .is_none_or(|(watched, _)| *watched != source);
        let ((dir, destination), exclude) = &source;
        if moved && dir.is_dir() {
            let left_out = Some(exclude.clone());
            let watcher = watch_folder(dir, destination, left_out, self.tx.clone())?;
            self.source = Some((source, watcher));
        }
        let tx = &self.tx;
        let folder =
            |(dir, destination): &Watched| watch_folder(dir, destination, None, tx.clone());
        // The built-in theme is in the binary, and a downloaded theme never
        // changes, so only the folders of the other themes are watched.
        let themes = (cfg.themes.iter())
            .filter_map(|theme| match theme {
                Location::Folder(dir) => Some((dir.clone(), cfg.destination_dir.clone())),
                Location::BuiltIn | Location::Downloaded { .. } => None,
            })
            .collect();
        rewatch(&mut self.themes, themes, folder)?;
        // Like a theme, a downloaded plugin never changes. A plugin's file,
        // or a folder it reads, that isn't there fails the build, which says
        // why; it's watched once it's there and something else changes.
        let plugins = (cfg.plugins.iter())
            .filter_map(|plugin| match &plugin.wasm {
                Wasm::File(file) => Some(file.clone()),
                Wasm::Url(_) => None,
            })
            .filter(|file| file.parent().is_some_and(Path::is_dir))
            .collect();
        rewatch(&mut self.plugins, plugins, |file| {
            watch_file(file, tx.clone())
        })?;
        let reads = (cfg.plugins.iter())
            .flat_map(|plugin| &plugin.read)
            .filter(|read| read.folder.is_dir())
            .map(|read| (read.folder.clone(), cfg.destination_dir.clone()))
            .collect();
        rewatch(&mut self.reads, reads, folder)
    }
}

/// Watch each of `wanted` with `watch`, in place of what's `watched`, unless
/// it's the same.
fn rewatch<T: PartialEq>(
    watched: &mut Vec<(T, RecommendedWatcher)>,
    wanted: Vec<T>,
    watch: impl Fn(&T) -> notify::Result<RecommendedWatcher>,
) -> notify::Result<()> {
    if !wanted.iter().eq(watched.iter().map(|(each, _)| each)) {
        *watched = (wanted.into_iter())
            .map(|each| watch(&each).map(|watcher| (each, watcher)))
            .collect::<notify::Result<_>>()?;
    }
    Ok(())
}

/// Watch a file: the site's config, or a plugin's. A config is optional, and
/// a plugin can be built again, so either may not exist for a while: watch
/// its folder rather than the file, forwarding only changes to the file (the
/// folder may hold the destination too, which every build recreates).
fn watch_file(
    file: &Path,
    tx: Sender<notify::Result<Event>>,
) -> notify::Result<RecommendedWatcher> {
    let name = file.file_name().unwrap_or_default().to_os_string();
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
        if res.as_ref().is_ok_and(|event| changes(event, &name)) {
            let _ = tx.send(res);
        }
    })?;
    let folder = file
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty());
    watcher.watch(
        folder.unwrap_or(Path::new(".")),
        RecursiveMode::NonRecursive,
    )?;
    Ok(watcher)
}

/// Watch a folder a build reads: the source, or a theme's folder, its
/// optional config included. Either can hold the destination (`docs/_build`,
/// or a theme's demo site that sets `theme: ..`), so the build's own output is
/// ignored, or each build would trigger the next. For the source, `left_out`
/// is its `site.source.exclude`, and the files a build leaves out are
/// ignored too: hidden ones, and those it lists. A theme copies its hidden
/// static files, so they count.
fn watch_folder(
    dir: &Path,
    destination: &Path,
    left_out: Option<Vec<String>>,
    tx: Sender<notify::Result<Event>>,
) -> notify::Result<RecommendedWatcher> {
    // Real paths on both sides: some platforms (macOS) report events by them.
    let dir = dir.canonicalize()?;
    let destination = real_path(destination)?;
    let root = dir.clone();
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
        // A read isn't a change: every build opens the files it uses, and
        // some platforms report opens (Linux's inotify does), so counting
        // them would trigger endless rebuilds.
        if !res.as_ref().is_ok_and(|event| {
            event.kind.is_access()
                || is_output(event, &destination)
                || (left_out.as_ref()).is_some_and(|exclude| is_left_out_in(event, &root, exclude))
        }) {
            let _ = tx.send(res);
        }
    })?;
    watcher.watch(&dir, RecursiveMode::Recursive)?;
    Ok(watcher)
}

/// The absolute path `path` really is, even if it doesn't exist yet: what
/// exists is resolved as the system would (following `..` and symlinks, and
/// spelled as on disk), and the rest is taken as written.
fn real_path(path: &Path) -> io::Result<PathBuf> {
    if let Ok(real) = path.canonicalize() {
        return Ok(real);
    }
    let mut real = PathBuf::new();
    for component in std::path::absolute(path)?.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                real.pop();
            }
            Component::Normal(name) => {
                real.push(name);
                if let Ok(canonical) = real.canonicalize() {
                    real = canonical;
                }
            }
            root => real.push(root),
        }
    }
    Ok(real)
}

/// Does this event only touch the build's own output: the destination, what's
/// in it, or a folder that holds it? Each build removes the destination and
/// makes it again, which Windows reports as a change to the folder it's in,
/// though a change to a file there is reported for the file. A folder the
/// system has lost track of, and asks to be scanned again, still counts.
fn is_output(event: &Event, destination: &Path) -> bool {
    !event.paths.is_empty()
        && event.paths.iter().all(|path| {
            path.starts_with(destination) || (destination.starts_with(path) && !event.need_rescan())
        })
}

/// Does this event only touch files in the source folder `source` that a
/// build leaves out: hidden ones, and those `exclude`, its
/// `site.source.exclude`, lists? A file saved by renaming a hidden one over
/// it, as some editors do, isn't left out, so that event still counts.
fn is_left_out_in(event: &Event, source: &Path, exclude: &[String]) -> bool {
    !event.paths.is_empty()
        && event.paths.iter().all(|path| {
            (path.strip_prefix(source))
                .is_ok_and(|rel| site::is_hidden(rel) || site::is_excluded(rel, exclude))
        })
}

/// Does this event, in a watched file's folder, change the file named `name`?
/// A read doesn't, as in `watch_folder`.
fn changes(event: &Event, name: &OsStr) -> bool {
    !event.kind.is_access()
        && event
            .paths
            .iter()
            .any(|path| path.file_name() == Some(name))
}

fn serve_file(built: &Built, request: tiny_http::Request) {
    let base = &built.url.path;
    if let Some(location) = redirect(base, request.url())
        && let Ok(header) = Header::from_bytes(&b"Location"[..], location.as_bytes())
    {
        // Not 301, which a browser would remember after the path changes.
        let _ = request.respond(Response::empty(302).with_header(header));
        return;
    }
    let (full, status) = match respond_with(&built.destination, base, request.url()) {
        Some(found) => found,
        None => {
            let _ = request.respond(Response::from_string("404 Not Found").with_status_code(404));
            return;
        }
    };

    match std::fs::read(&full) {
        Ok(bytes) => {
            let mime = mime_guess::from_path(&full).first_or_octet_stream();
            let content_type = content_type(&mime);
            let header = Header::from_bytes(&b"Content-Type"[..], content_type.as_bytes()).unwrap();
            if mime == mime::TEXT_HTML {
                let html = inject_livereload(String::from_utf8_lossy(&bytes).into_owned());
                let response = Response::from_string(html).with_header(header);
                let _ = request.respond(response.with_status_code(status));
            } else {
                let response = Response::from_data(bytes).with_header(header);
                let _ = request.respond(response.with_status_code(status));
            }
        }
        Err(_) => {
            let _ = request.respond(Response::from_string("404 Not Found").with_status_code(404));
        }
    }
}

/// Where to send the browser instead of `url`, for a site under `base`, like
/// `/my-project`: to the site's home page, from the root of the domain or
/// from `base` without its `/`.
fn redirect(base: &str, url: &str) -> Option<String> {
    let path = url.split(['?', '#']).next().unwrap_or("");
    (!base.is_empty() && (path == "/" || path == base)).then(|| format!("{base}/"))
}

/// The file to answer a request for `url` with, and the status to send: the
/// file at that URL under `base`, the site's path, or else the site's 404
/// page, as a static host would. `None` if there's neither.
fn respond_with(destination: &Path, base: &str, url: &str) -> Option<(PathBuf, u16)> {
    let path = url.split(['?', '#']).next().unwrap_or("");
    let within = path.strip_prefix(base).filter(|rest| rest.starts_with('/'));
    if let Some(path) = within.and_then(|rest| resolve_route(destination, rest)) {
        return Some((path, 200));
    }
    let not_found = destination.join(site::NOT_FOUND_FILE);
    not_found.is_file().then_some((not_found, 404))
}

/// Resolve a request URL to a file in the destination, understanding the
/// pretty, extensionless routes the build emits (`/getting-started` ->
/// `getting-started.html`), as a host that serves a page's file at its URL
/// does. A page asked for with a `/` at its end, like `/getting-started/`,
/// isn't found, as GitHub Pages doesn't find it. The URL is decoded first,
/// as a browser encodes what it can't send as is: the page built from
/// `Incident Response/triage.md` is asked for as `/Incident%20Response/triage`.
/// Returns `None` for anything that doesn't resolve to a real file, and
/// rejects paths that would leave the destination.
fn resolve_route(destination: &Path, url: &str) -> Option<PathBuf> {
    let path = url.split(['?', '#']).next().unwrap_or("");
    let decoded = percent_decode_str(path).decode_utf8().ok()?;
    let trimmed = decoded.trim_start_matches('/');

    // Check the decoded path, where `%2e%2e` is `..`, and check it as the
    // system reads it, so on Windows a `\` (`%5C`) can't climb out either.
    if !Path::new(trimmed)
        .components()
        .all(|component| matches!(component, Component::Normal(_) | Component::CurDir))
    {
        return None;
    }

    let base = if trimmed.is_empty() {
        destination.to_path_buf()
    } else {
        destination.join(trimmed)
    };

    // A folder's index first (covers "/", "/guide/", and a redirect's folder,
    // with or without its "/"), then an exact file (a static file), then the
    // page named for the URL, "<url>.html".
    let candidates = [
        base.join("index.html"),
        base.clone(),
        destination.join(format!("{trimmed}.html")),
    ];
    candidates.into_iter().find(|candidate| candidate.is_file())
}

/// The `Content-Type` a file of type `mime` is sent with, as GitHub Pages
/// sends it, so a page works here as it will there: text, JavaScript, and
/// JSON are marked UTF-8, rather than left for the browser to guess.
fn content_type(mime: &Mime) -> String {
    let text = mime.type_() == mime::TEXT
        || mime.subtype() == mime::JAVASCRIPT
        || mime.subtype() == mime::JSON
        || mime.suffix() == Some(mime::JSON);
    if text {
        format!("{mime}; charset=utf-8")
    } else {
        mime.to_string()
    }
}

fn inject_livereload(mut html: String) -> String {
    const SCRIPT: &str = r#"<script>
(function(){let v=null;async function poll(){try{const r=await fetch('/__little/version',{cache:'no-store'});const t=await r.text();if(v===null){v=t;}else if(t!==v){location.reload();}}catch(e){}}setInterval(poll,400);})();
</script>"#;
    html.insert_str(html.rfind("</body>").unwrap_or(html.len()), SCRIPT);
    html
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{scratch, write};
    use std::sync::mpsc::Receiver;

    #[test]
    fn resolves_pretty_and_asset_routes() {
        // A throwaway `dist/` tree mirroring the pretty-URL output layout: a
        // page in a file named for it, a folder's page in its `index.html`,
        // and a redirect in a folder at the URL it's from.
        let (_tmp, dist) = scratch(&[
            ("index.html", "x"),
            ("getting-started.html", "x"),
            ("guide/index.html", "x"),
            ("guide/install.html", "x"),
            ("guide/setup/index.html", "x"),
            ("assets/style.css", "x"),
        ]);
        let at = |url: &str| resolve_route(&dist, url);

        assert_eq!(at("/"), Some(dist.join("index.html")));
        assert_eq!(
            at("/getting-started"),
            Some(dist.join("getting-started.html"))
        );
        assert_eq!(at("/guide/"), Some(dist.join("guide/index.html")));
        assert_eq!(at("/guide"), Some(dist.join("guide/index.html")));
        assert_eq!(at("/guide/install"), Some(dist.join("guide/install.html")));
        assert_eq!(
            at("/guide/install.html"),
            Some(dist.join("guide/install.html"))
        );
        assert_eq!(at("/assets/style.css"), Some(dist.join("assets/style.css")));
        assert_eq!(
            at("/getting-started?v=2"),
            Some(dist.join("getting-started.html"))
        );
        // A redirect is found with or without the `/` at the end of its URL.
        for url in ["/guide/setup", "/guide/setup/"] {
            assert_eq!(at(url), Some(dist.join("guide/setup/index.html")), "{url}");
        }

        // A page has no `/` at the end of its URL, as on GitHub Pages.
        assert_eq!(at("/getting-started/"), None);
        assert_eq!(at("/guide/install/"), None);
        assert_eq!(at("/does-not-exist"), None);
        assert_eq!(at("/../secret"), None);
    }

    #[test]
    fn files_are_sent_with_their_types() {
        let sent_as =
            |path: &str| content_type(&mime_guess::from_path(path).first_or_octet_stream());
        // Text, JavaScript, and JSON in UTF-8.
        assert_eq!(sent_as("index.html"), "text/html; charset=utf-8");
        assert_eq!(sent_as("notes.txt"), "text/plain; charset=utf-8");
        assert_eq!(sent_as("script.js"), "text/javascript; charset=utf-8");
        // A browser runs a module only if it's sent as JavaScript.
        let module = sent_as("module.mjs");
        assert_eq!(module, "application/javascript; charset=utf-8");
        let json = sent_as("pagefind/pagefind-entry.json");
        assert_eq!(json, "application/json; charset=utf-8");
        let manifest = sent_as("site.webmanifest");
        assert_eq!(manifest, "application/manifest+json; charset=utf-8");
        // And the rest as they are, as a browser streams WebAssembly only if
        // it's sent as WebAssembly.
        assert_eq!(sent_as("plugin.wasm"), "application/wasm");
        assert_eq!(sent_as("fonts/inter.woff2"), "font/woff2");
        assert_eq!(sent_as("logo.svg"), "image/svg+xml");
        let unknown = sent_as("pagefind/index/en_3f9c.pf_index");
        assert_eq!(unknown, "application/octet-stream");
    }

    #[test]
    fn encoded_urls_find_the_files_they_name() {
        // A browser encodes the space in `Incident Response`, and the `é` in
        // `café`, when it asks for them.
        let (_tmp, root) = scratch(&[
            ("dist/index.html", "Home"),
            ("dist/Incident Response/Process/triage.html", "Triage"),
            ("dist/café/index.html", "Café"),
            ("secret/index.html", "Secret"),
        ]);
        let dist = root.join("dist");
        let at = |url: &str| resolve_route(&dist, url);
        let triage = dist.join("Incident Response/Process/triage.html");

        assert_eq!(
            at("/Incident%20Response/Process/triage"),
            Some(triage.clone())
        );
        assert_eq!(
            at("/Incident%20Response/Process/triage?v=2"),
            Some(triage.clone())
        );
        assert_eq!(at("/caf%C3%A9/"), Some(dist.join("café/index.html")));
        // Not UTF-8 once decoded, so it can't be one of little's URLs.
        assert_eq!(at("/caf%E9/"), None);
        // And under a site's path, as `little serve` is asked for it.
        assert_eq!(
            respond_with(
                &dist,
                "/little",
                "/little/Incident%20Response/Process/triage"
            ),
            Some((triage, 200))
        );

        // Decoded, each of these would leave the destination for `secret/`.
        for url in [
            "/%2e%2e/secret/",
            "/%2E%2E%2Fsecret/",
            "/Incident%20Response/..%2F..%2Fsecret/",
        ] {
            assert_eq!(at(url), None, "{url}");
        }
    }

    #[test]
    fn unknown_urls_get_the_sites_404_page() {
        let (_tmp, dist) = scratch(&[("index.html", "Home")]);
        let not_found = dist.join(site::NOT_FOUND_FILE);

        // Without a 404 page, there's nothing to send...
        assert_eq!(respond_with(&dist, "", "/nowhere"), None);

        // ...and with one, it's sent for any URL that has no file.
        std::fs::write(&not_found, "Not found").unwrap();
        assert_eq!(
            respond_with(&dist, "", "/nowhere"),
            Some((not_found.clone(), 404))
        );
        assert_eq!(
            respond_with(&dist, "", "/../secret"),
            Some((not_found.clone(), 404))
        );
        assert_eq!(
            respond_with(&dist, "", "/"),
            Some((dist.join("index.html"), 200))
        );
        assert_eq!(respond_with(&dist, "", "/404.html"), Some((not_found, 200)));
    }

    #[test]
    fn a_site_under_a_path_is_served_under_it() {
        let (_tmp, dist) = scratch(&[
            ("index.html", "Home"),
            ("guide/index.html", "Guide"),
            ("404.html", "Not found"),
        ]);
        let at = |url: &str| respond_with(&dist, "/little", url);
        let found = |file: &str| Some((dist.join(file), 200));
        let not_found = Some((dist.join(site::NOT_FOUND_FILE), 404));

        assert_eq!(at("/little/"), found("index.html"));
        assert_eq!(at("/little/guide/"), found("guide/index.html"));
        assert_eq!(at("/little/guide?v=2"), found("guide/index.html"));
        assert_eq!(at("/little/404.html"), found("404.html"));

        // Outside the path, nothing is the site's, as when it's published, so
        // a link that leaves the path out is broken here too.
        for url in ["/guide/", "/404.html", "/littler/", "/../little/"] {
            assert_eq!(at(url), not_found, "{url}");
        }

        // The root of the domain, and the path without its `/`, go to the
        // site's home page.
        assert_eq!(redirect("/little", "/"), Some("/little/".into()));
        assert_eq!(redirect("/little", "/?v=2"), Some("/little/".into()));
        assert_eq!(redirect("/little", "/little"), Some("/little/".into()));
        for url in ["/little/", "/guide/", "/littler"] {
            assert_eq!(redirect("/little", url), None, "{url}");
        }
        // A site at the root of its domain is already there.
        assert_eq!(redirect("", "/"), None);
    }

    #[test]
    fn ipv6_addresses_go_in_brackets() {
        assert_eq!(address("127.0.0.1", 8080), "127.0.0.1:8080");
        assert_eq!(address("localhost", 3000), "localhost:3000");
        assert_eq!(address("::1", 8080), "[::1]:8080");
    }

    #[test]
    fn only_site_config_changes_trigger_root_rebuilds() {
        use notify::EventKind;
        use notify::event::{AccessKind, CreateKind, ModifyKind, RemoveKind};

        let event = |kind, name: &str| Event::new(kind).add_path(Path::new("/site").join(name));
        let changes_site_config = |event: &Event| changes(event, OsStr::new(config::CONFIG_FILE));

        // Creating, editing, or deleting little.yml rebuilds — including a
        // config that didn't exist when `little serve` started.
        for kind in [
            EventKind::Create(CreateKind::File),
            EventKind::Modify(ModifyKind::Any),
            EventKind::Remove(RemoveKind::File),
        ] {
            assert!(changes_site_config(&event(kind, "little.yml")));
        }

        // Reading it (every build does) and other root churn don't.
        assert!(!changes_site_config(&event(
            EventKind::Access(AccessKind::Any),
            "little.yml"
        )));
        assert!(!changes_site_config(&event(
            EventKind::Remove(RemoveKind::Folder),
            "dist"
        )));
        assert!(!changes_site_config(&event(
            EventKind::Create(CreateKind::File),
            ".little.yml.swp"
        )));
    }

    #[test]
    fn only_the_files_a_build_leaves_out_of_the_source_are_ignored() {
        let source = Path::new("/site/.github");
        let event = |paths: &[&str]| {
            let mut event = Event::new(notify::EventKind::Any);
            for path in paths {
                event = event.add_path(source.join(path));
            }
            event
        };
        let left_out = |paths: &[&str]| is_left_out_in(&event(paths), source, &[]);

        // A build leaves out hidden files and what's in hidden folders.
        assert!(left_out(&[".install.md.swp"]));
        assert!(left_out(&[".drafts/wip.md"]));
        // Only names inside the source count, so it can be hidden itself.
        assert!(!left_out(&["README.md"]));
        // A hidden file renamed over a page changes the page.
        assert!(!left_out(&[".README.md.tmp", "README.md"]));

        // And the files `site.source.exclude` lists, with what's under each.
        let exclude = ["/drafts/".to_string(), "/guide/old.md".to_string()];
        let left_out = |paths: &[&str]| is_left_out_in(&event(paths), source, &exclude);
        for path in [
            "drafts",
            "drafts/wip.md",
            "drafts/2026/plan.md",
            "guide/old.md",
        ] {
            assert!(left_out(&[path]), "{path}");
        }
        assert!(left_out(&["drafts/wip.md", ".drafts/wip.md.swp"]));
        for path in ["drafts.md", "guide/old.md.txt", "guide/new.md", "guide"] {
            assert!(!left_out(&[path]), "{path}");
        }
        // One moved out of a folder that's left out is a new file.
        assert!(!left_out(&["drafts/wip.md", "wip.md"]));
    }

    #[test]
    fn the_builds_output_and_the_folders_that_hold_it_are_ignored() {
        let destination = Path::new("/theme/demo/dist");
        let event = |paths: &[&str]| {
            let mut event = Event::new(notify::EventKind::Any);
            for path in paths {
                event = event.add_path(PathBuf::from(path));
            }
            event
        };

        // What a build writes, and the folder it's in, which Windows reports
        // as changed as the build removes the destination and makes it again.
        for path in [
            "/theme/demo/dist/index.html",
            "/theme/demo/dist",
            "/theme/demo",
        ] {
            assert!(is_output(&event(&[path]), destination), "{path}");
        }
        // Not a file beside it, even one whose name starts with its name.
        for path in ["/theme/demo/README.md", "/theme/demo/distant.md"] {
            assert!(!is_output(&event(&[path]), destination), "{path}");
        }
        assert!(!is_output(
            &event(&["/theme/demo/dist", "/theme/_static/style.css"]),
            destination
        ));
        // Nor a folder that holds it, when it's to be scanned again.
        let rescan = event(&["/theme/demo"]).set_flag(notify::event::Flag::Rescan);
        assert!(!is_output(&rescan, destination));
    }

    /// The files of a throwaway site, with every kind of file a build reads.
    const SITE: [(&str, &str); 7] = [
        (
            "little.yml",
            "theme:\n  source: ./theme\nsite:\n  name: Test\n",
        ),
        ("docs/README.md", "# Home\n"),
        ("docs/guide/install.md", "# Install\n"),
        ("docs/guide/images/diagram.png", "png"),
        ("theme/little.yml", "site: { footer: Thanks }\n"),
        ("theme/_templates/default.html", "{{ page.content | safe }}"),
        ("theme/_static/style.css", "body {}\n"),
    ];

    /// Watch a built site as `serve` does, and wait out any late events from
    /// creating it.
    fn watch_built_site(site_dir: &Path) -> (Sources, Receiver<notify::Result<Event>>) {
        site::build(site_dir).unwrap(); // `serve` builds once before watching
        let (tx, rx) = std::sync::mpsc::channel();
        let sources = Sources::watch(site_dir, tx).unwrap();
        while rx.recv_timeout(Duration::from_millis(300)).is_ok() {}
        (sources, rx)
    }

    /// Check that rebuilding the site doesn't wake the watcher (or each build
    /// would trigger the next), but that editing `file` does.
    fn assert_only_edits_wake(site_dir: &Path, file: &Path) {
        let (_sources, rx) = watch_built_site(site_dir);

        site::build(site_dir).unwrap();
        let event = rx.recv_timeout(Duration::from_millis(500));
        assert!(event.is_err(), "a build woke the watcher: {event:?}");

        std::fs::write(file, "body { margin: 0 }\n").unwrap();
        let event = rx.recv_timeout(Duration::from_secs(5));
        assert!(
            event.is_ok(),
            "editing {} didn't wake the watcher",
            file.display()
        );
    }

    #[test]
    fn a_build_does_not_retrigger_the_watcher() {
        let (_tmp, site_dir) = scratch(&SITE);
        assert_only_edits_wake(&site_dir, &site_dir.join("theme/_static/style.css"));
    }

    #[test]
    fn a_source_can_hold_the_destination() {
        let (_tmp, site_dir) = scratch(&SITE);
        let site_cfg = "theme:\n  source: ./theme\nsite:\n  \
                        destination:\n    directory: ./docs/_build\n";
        std::fs::write(site_dir.join("little.yml"), site_cfg).unwrap();
        assert_only_edits_wake(&site_dir, &site_dir.join("docs/guide/install.md"));
    }

    #[test]
    fn the_watcher_watches_every_theme_in_the_chain() {
        let (_tmp, site_dir) = scratch(&SITE);
        let in_company = "theme:\n  source: ./company\nsite:\n";
        std::fs::write(site_dir.join("little.yml"), in_company).unwrap();
        let company = site_dir.join("company");
        std::fs::create_dir_all(&company).unwrap();
        let company_cfg = company.join("little.yml");
        let on_theme = "theme:\n  source: ../theme\nsite:\n  footer: Company\n";
        std::fs::write(&company_cfg, on_theme).unwrap();

        // The theme it builds on, and its own config. That edit breaks the
        // config, so it goes last.
        assert_only_edits_wake(&site_dir, &site_dir.join("theme/_static/style.css"));
        assert_only_edits_wake(&site_dir, &company_cfg);
    }

    #[test]
    fn the_watcher_skips_downloaded_themes() {
        // A company's theme that builds on a downloaded one...
        let (_tmp, site_dir) = scratch(&SITE);
        let url = "https://example.invalid/fancy-1.0.zip";
        let in_company = "theme:\n  source: ./company\nsite:\n";
        std::fs::write(site_dir.join("little.yml"), in_company).unwrap();
        let company = site_dir.join("company");
        std::fs::create_dir_all(company.join("_static")).unwrap();
        let on_fancy = format!("theme:\n  source: {url}\nsite:\n");
        std::fs::write(company.join("little.yml"), on_fancy).unwrap();
        let company_css = company.join("_static/company.css");
        std::fs::write(&company_css, "body {}\n").unwrap();
        // ...kept where it would be once downloaded, so the test needn't
        // download it.
        let fancy = crate::download::folder(&site_dir, url);
        std::fs::create_dir_all(fancy.parent().unwrap()).unwrap();
        std::fs::rename(site_dir.join("theme"), &fancy).unwrap();

        {
            let (_sources, rx) = watch_built_site(&site_dir);
            std::fs::write(fancy.join("_static/style.css"), "body { margin: 0 }\n").unwrap();
            let event = rx.recv_timeout(Duration::from_millis(500));
            assert!(event.is_err(), "a downloaded theme is watched: {event:?}");
        }
        assert_only_edits_wake(&site_dir, &company_css);
    }

    #[test]
    fn the_watcher_watches_each_plugin_and_the_folders_it_reads() {
        let (_tmp, site_dir) = scratch(&SITE);
        let site_cfg = "theme:\n  source: ./theme\nplugins:\n  test:\n    \
                        wasm: ./plugins/test.wasm\n    read: data\n";
        std::fs::write(site_dir.join("little.yml"), site_cfg).unwrap();
        let wasm = site_dir.join("plugins/test.wasm");
        std::fs::create_dir_all(wasm.parent().unwrap()).unwrap();
        std::fs::copy(crate::plugin::tests::test_plugin(), &wasm).unwrap();
        let data = site_dir.join("data/example.txt");
        std::fs::create_dir_all(data.parent().unwrap()).unwrap();
        std::fs::write(&data, "Hello\n").unwrap();

        // That edit breaks the plugin, so it goes last.
        assert_only_edits_wake(&site_dir, &data);
        assert_only_edits_wake(&site_dir, &wasm);
    }

    #[test]
    fn a_theme_can_hold_the_site_that_uses_it() {
        // A theme's repo with a demo site inside, which uses the theme around
        // it, so the site's destination is inside the watched theme: beside
        // the site's docs, or anywhere else in the theme.
        for destination in ["./dist", "../site"] {
            let demo_cfg = format!(
                "theme:\n  source: ..\nsite:\n  destination:\n    directory: {destination}\n"
            );
            let (_tmp, theme_dir) = scratch(&[
                ("little.yml", "site: { footer: Thanks }\n"),
                ("_templates/default.html", "{{ page.content | safe }}"),
                ("_static/style.css", "body {}\n"),
                ("demo/little.yml", &demo_cfg),
                ("demo/docs/README.md", "# Home\n"),
            ]);
            assert_only_edits_wake(
                &theme_dir.join("demo"),
                &theme_dir.join("_static/style.css"),
            );
        }
    }

    /// Check that once the site's config is `site_cfg`, the watcher ignores
    /// edits to the `old` file but wakes for edits to the `new` one.
    fn assert_follows(site_dir: &Path, site_cfg: &str, old: &str, new: &str) {
        let (mut sources, rx) = watch_built_site(site_dir);

        std::fs::write(site_dir.join("little.yml"), site_cfg).unwrap();
        sources.follow(site_dir).unwrap();
        while rx.recv_timeout(Duration::from_millis(300)).is_ok() {}

        let edit = |file: &str| std::fs::write(site_dir.join(file), "edited\n");
        edit(old).unwrap();
        let event = rx.recv_timeout(Duration::from_millis(500));
        assert!(event.is_err(), "{old} is still watched: {event:?}");

        edit(new).unwrap();
        let event = rx.recv_timeout(Duration::from_secs(5));
        assert!(event.is_ok(), "{new} isn't watched");
    }

    #[test]
    fn the_watcher_follows_the_site_to_another_theme() {
        let (_tmp, site_dir) = scratch(&SITE);
        write(
            &site_dir,
            &[
                ("other/_templates/default.html", "{{ page.content | safe }}"),
                ("other/_static/style.css", "body {}\n"),
            ],
        );
        assert_follows(
            &site_dir,
            "theme:\n  source: ./other\nsite:\n",
            "theme/_static/style.css",
            "other/_static/style.css",
        );
    }

    #[test]
    fn the_watcher_follows_the_site_to_another_source() {
        let (_tmp, site_dir) = scratch(&SITE);
        std::fs::create_dir_all(site_dir.join("pages")).unwrap();
        std::fs::write(site_dir.join("pages/README.md"), "# Home\n").unwrap();
        assert_follows(
            &site_dir,
            "theme:\n  source: ./theme\nsite:\n  source:\n    directory: ./pages\n",
            "docs/README.md",
            "pages/README.md",
        );
    }

    #[test]
    fn the_watcher_skips_hidden_files_in_the_source() {
        // Like an editor's swap files or drafts, which a build leaves out.
        let (_tmp, site_dir) = scratch(&SITE);
        {
            let (_sources, rx) = watch_built_site(&site_dir);
            let docs = site_dir.join("docs");
            std::fs::write(docs.join("guide/.install.md.swp"), "swap\n").unwrap();
            std::fs::create_dir_all(docs.join(".drafts")).unwrap();
            std::fs::write(docs.join(".drafts/wip.md"), "# WIP\n").unwrap();
            let event = rx.recv_timeout(Duration::from_millis(500));
            assert!(event.is_err(), "a hidden file woke the watcher: {event:?}");

            std::fs::write(docs.join("guide/install.md"), "# Installing\n").unwrap();
            let event = rx.recv_timeout(Duration::from_secs(5));
            assert!(event.is_ok(), "editing a page didn't wake the watcher");
        }

        // Only names inside the source count, so it can be hidden itself.
        std::fs::create_dir_all(site_dir.join(".docs")).unwrap();
        std::fs::write(site_dir.join(".docs/README.md"), "# Home\n").unwrap();
        assert_follows(
            &site_dir,
            "theme:\n  source: ./theme\nsite:\n  source:\n    directory: ./.docs\n",
            "docs/README.md",
            ".docs/README.md",
        );
    }
}
