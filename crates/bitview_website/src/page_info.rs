//! Address-specific content owned by a website folder, loaded when its router starts, each page written when asked for.
use std::{
    collections::HashMap,
    io::Read,
    path::{Path, PathBuf},
    time::Instant,
};

use axum::{body::Bytes, http::HeaderValue};
use flate2::read::GzDecoder;
use serde::Deserialize;
use tracing::info;

pub(crate) mod explorer;
mod studio;

use explorer::Explorer;

use crate::{
    cards,
    website::{self, EMBEDDED, File, Made, ORIGIN, Routes, hash},
};

const NAME: &str = "page-info.json.gz";
/// Beside a folder's page info, where its addresses once were: a line each, the old address and where it opens now,
/// tab-separated, both folder-relative (the second may carry a fragment). Written by the folder's own generator.
const MOVED: &str = "moved.txt";
/// A folder's page, at the folder's address.
const INDEX: &str = "index.html";
/// What a page's address takes to name its Markdown twin, a folder's page being its `index.html`
/// (`/studio/index.html.md`, `/studio/presets/price/all-time-high.md`): where llmstxt.org has readers look.
const TWIN: &str = ".md";
const HEAD: (&str, &str) = ("<!-- page-info-head -->", "<!-- /page-info-head -->");
const BODY: (&str, &str) = ("<!-- page-info-body -->", "<!-- /page-info-body -->");

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
/// Where a page's two slots begin and end in its folder's index: the head's, then the body's.
type Slots = ((usize, usize), (usize, usize));

/// The address of the Markdown twin of the page at `address`.
pub(crate) fn twin(address: &str) -> String {
    let index = if address.ends_with('/') { INDEX } else { "" };
    format!("{address}{index}{TWIN}")
}

/// The address of the page whose Markdown twin `address` would be.
pub(crate) fn twin_page(address: &str) -> Option<&str> {
    let page = address.strip_suffix(TWIN)?;
    Some(match page.strip_suffix(INDEX) {
        Some(folder) if folder.ends_with('/') => folder,
        _ => page,
    })
}

/// A page as its head and Markdown twin are written from: its JSON-LD as text, and the image it names, if any.
#[derive(Clone)]
struct Source {
    title: String,
    description: String,
    /// Its own address in full: its canonical, unless it's a section of a page.
    address: String,
    json_ld: String,
    markdown: String,
    image: Option<String>,
}

/// A page's info written out in full (`NAME`).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    title: String,
    description: String,
    canonical: String,
    json_ld: serde_json::Value,
    markdown: String,
}

impl From<Written> for Source {
    fn from(written: Written) -> Self {
        let image = written
            .json_ld
            .get("image")
            .and_then(|image| image.as_str())
            .map(str::to_owned);
        Self {
            title: written.title,
            description: written.description,
            address: written.canonical,
            json_ld: written.json_ld.to_string(),
            markdown: written.markdown,
            image,
        }
    }
}

/// What a page is kept as.
enum Content {
    Whole(Source),
    /// One of Studio's thousands of charts: its facts take a sixth of the page written from them.
    Chart(studio::PresetFacts),
}

impl Content {
    fn source(&self) -> Source {
        match self {
            Self::Whole(source) => source.clone(),
            Self::Chart(facts) => facts.source(),
        }
    }
}

struct Page {
    content: Content,
    /// What its `og:image` names, where that isn't its index's.
    image: Option<String>,
    /// The page's validator and its twin's, made as the site loads.
    tags: [String; 2],
    /// Whether its `og:image` names its card made on demand.
    card: bool,
}

/// A folder's index with its slots found: a page is three slices of it around the page's head and body, and nothing is
/// searched per request.
struct Template {
    html: Bytes,
    slots: Slots,
    policy: Option<HeaderValue>,
    /// The page its folder's addresses are sections of, if they are.
    whole: Option<String>,
}

struct Folder {
    template: Template,
    pages: HashMap<String, Page>,
    /// Each old address, as requested, and where it opens now (`MOVED`).
    moved: HashMap<String, String>,
}

/// The two ways a listed address is sent: the page, and its Markdown twin at an address of its own (`twin`).
#[derive(Clone, Copy)]
pub(crate) enum Form {
    Html,
    Markdown,
}

impl Form {
    pub(crate) fn content_type(self) -> &'static str {
        match self {
            Self::Html => "text/html; charset=utf-8",
            Self::Markdown => "text/markdown; charset=utf-8",
        }
    }
}

/// What a folder's page info makes of an address its index answers.
pub(crate) enum Listing<'a> {
    /// The folder keeps no page info, or the address is Explorer's home: its index as it is.
    Unlisted,
    /// One of Explorer's places, if anything is there (`Said`).
    Placed(explorer::Placed<'a>),
    /// One of the folder's addresses.
    Listed(Listed<'a>),
    /// Not one of the folder's addresses, which its page info lists in full or Explorer's places are shaped as: nothing
    /// is there.
    Unknown,
}

/// One of a folder's addresses: its content, to write into the folder's index or to send as Markdown.
pub(crate) struct Listed<'a> {
    template: &'a Template,
    page: &'a Page,
}

impl Listed<'_> {
    /// The validator of a form, known without its bytes.
    pub(crate) fn tag(&self, form: Form) -> &str {
        let [html, markdown] = &self.page.tags;
        match form {
            Form::Html => html,
            Form::Markdown => markdown,
        }
    }

    /// A form's policy: the folder's index's for the page, none for Markdown.
    pub(crate) fn policy(&self, form: Form) -> Option<HeaderValue> {
        match form {
            Form::Html => self.template.policy.clone(),
            Form::Markdown => None,
        }
    }

    /// The bytes of a form, written here, in microseconds.
    pub(crate) fn contents(&self, form: Form) -> Bytes {
        let Self { template, page } = self;
        let source = page.content.source();
        match form {
            Form::Markdown => source.markdown.into(),
            Form::Html => {
                let [head, body] = source.head_and_body(template.whole.as_deref(), page.image.as_deref());
                written(&template.html, template.slots, head.as_bytes(), body.as_bytes())
            }
        }
    }
}

pub(crate) struct Pages {
    folders: HashMap<PathBuf, Folder>,
    explorer: Explorer,
}

/// Every folder's page info as embedded, decoded, which needs nothing of the served site.
pub(crate) struct Decoded(Vec<(&'static Path, Sources)>);

/// A folder's pages, each at its folder-relative address.
type Sources = Vec<(String, Content)>;

/// Every folder's page info decoded (`Decoded`), its file named in an error, with the files made from it for the site
/// as served (Studio's sitemap).
pub(crate) fn decode() -> std::result::Result<(Decoded, Vec<Made>), String> {
    let start = Instant::now();
    let mut decoded = Vec::new();
    let mut made = Vec::new();
    for file in EMBEDDED.iter().filter(|file| {
        Path::new(file.path)
            .file_name()
            .is_some_and(|name| name == NAME || name == studio::FACTS)
    }) {
        let path = Path::new(file.path);
        let decode = || -> Result<(Sources, Option<Made>)> {
            let bytes = file.read_bytes();
            let mut text = Vec::new();
            GzDecoder::new(&bytes[..]).read_to_end(&mut text)?;
            if path.ends_with(studio::FACTS) {
                let (pages, sitemap) = studio::decode(path, &text)?;
                return Ok((pages, Some(sitemap)));
            }
            let written: HashMap<String, Written> = serde_json::from_slice(&text)?;
            let pages = written
                .into_iter()
                .map(|(address, written)| (address, Content::Whole(written.into())))
                .collect();
            Ok((pages, None))
        };
        let (sources, file) = decode().map_err(|error| format!("{}: {error}", path.display()))?;
        decoded.push((path, sources));
        made.extend(file);
    }
    info!(elapsed = ?start.elapsed(), "Website page info decoded");
    Ok((Decoded(decoded), made))
}

impl Pages {
    /// The pages of every folder's page info, `decoded`, written into the folder's index as served. With `cards`,
    /// each page's `og:image` names its own card made on demand, or the image its JSON-LD names, in place of its index's.
    pub(crate) fn load(Decoded(decoded): Decoded, cards: bool) -> Result<Self> {
        let start = Instant::now();
        // The embedded site's files are what they are for good: its templates and tags are made here, once.
        let explorer = Explorer::load(cards).map_err(|error| format!("{}: {error}", explorer::INDEX))?;
        let mut folders = HashMap::with_capacity(decoded.len());
        for (path, sources) in decoded {
            let load = || -> Result<Folder> {
                let at = path.with_file_name(INDEX);
                let (template, html) = index(at.to_str().ok_or("Non-UTF-8 index path")?, cards)?;
                let slots = slots(&html)?;
                // Kept by the address as requested: the folder's own path, then the key.
                let folder = path
                    .parent()
                    .and_then(Path::to_str)
                    .ok_or("Non-UTF-8 website folder")?;
                let prefix = if folder.is_empty() {
                    String::new()
                } else {
                    format!("/{folder}")
                };
                // A listed address is a section of its folder's page, near all of it the page's own words: the page is
                // the one to index.
                let whole = (template.routes == Some(Routes::Listed)).then(|| format!("{ORIGIN}{prefix}/"));
                let mut pages = HashMap::with_capacity(sources.len());
                for (address, content) in sources {
                    if !address.starts_with('/') || address.contains(['?', '#']) {
                        return Err("Page-info keys must be folder-relative addresses starting with /, without query or fragment".into());
                    }
                    let address = format!("{prefix}{address}");
                    let source = content.source();
                    // A page that names its own image (Studio's folders, which show no chart to shoot) keeps it.
                    let own = source.image.as_deref();
                    let card = cards && own.is_none();
                    let image = match (cards, own) {
                        (false, _) => None,
                        (true, None) => Some(cards::image(&address)),
                        (true, Some(own)) => Some(website::with_version(own).ok_or_else(|| {
                            format!("{address}: its JSON-LD image is no file of the site: {own}")
                        })?),
                    };
                    // The page's from the index's hash and what is written in, so no page is rendered to name it.
                    let [head, body] = source.head_and_body(whole.as_deref(), image.as_deref());
                    let written = [template.hash, "\0", &head, "\0", &body].concat();
                    let tags = [hash(written.as_bytes()), hash(source.markdown.as_bytes())];
                    let page = Page { content, image, tags, card };
                    if pages.insert(address.clone(), page).is_some() {
                        return Err(format!("{address}: two pages at this address").into());
                    }
                }
                // (Only a page that makes the addresses under its folder is served at them.)
                let own = format!("{prefix}/");
                if let Some(below) = pages.keys().filter(|address| **address != own).min()
                    && template.routes.is_none()
                {
                    return Err(format!(
                        "{below} is under a page that doesn't make it: its head needs {}",
                        website::routes_tag()
                    )
                    .into());
                }
                let moved_path = path.with_file_name(MOVED);
                let moved_path = moved_path.to_str().ok_or("Non-UTF-8 moved path")?;
                let moved = match website::embedded_file(moved_path) {
                    Some(moved) => {
                        let bytes = moved.read_bytes();
                        std::str::from_utf8(&bytes)?
                            .lines()
                            .map(|line| {
                                let (from, to) = line
                                    .split_once('\t')
                                    .filter(|(from, to)| {
                                        from.starts_with('/') && to.starts_with('/')
                                    })
                                    .ok_or_else(|| {
                                        format!("{MOVED}: not an old and a new address: {line}")
                                    })?;
                                let from = format!("{prefix}{from}");
                                let to = format!("{prefix}{to}");
                                // (A row for a live address would never be reached: the page
                                // answers first. The other slash spelling may be a row: an old
                                // folder address beside a live preset of its name.)
                                if pages.contains_key(&from) {
                                    return Err(format!("{MOVED}: {from} is still a page").into());
                                }
                                // (Each to a page of the folder: never a redirect to a 404, or to
                                // another.)
                                let place =
                                    to.split_once('#').map_or(to.as_str(), |(place, _)| place);
                                if !pages.contains_key(place) {
                                    return Err(
                                        format!("{MOVED}: {from} opens no page: {to}").into(),
                                    );
                                }
                                Ok((from, to))
                            })
                            .collect::<Result<_>>()?
                    }
                    None => HashMap::new(),
                };
                Ok(Folder {
                    template: Template {
                        html: html.into(),
                        slots,
                        policy: template.policy,
                        whole,
                    },
                    pages,
                    moved,
                })
            };
            let folder = load().map_err(|error| format!("{}: {error}", path.display()))?;
            info!(file = %path.display(), entries = folder.pages.len(), "Loaded website page info");
            if folders.insert(path.with_file_name(INDEX), folder).is_some() {
                return Err(
                    format!("{}: a second page info for its folder", path.display()).into(),
                );
            }
        }
        info!(elapsed = ?start.elapsed(), "Website page info ready");
        Ok(Self { folders, explorer })
    }

    /// Every address the folder of `index` lists whose `og:image` names its card made on demand.
    pub(crate) fn carded(&self, index: &str) -> impl Iterator<Item = &str> {
        self.folders.get(Path::new(index)).into_iter().flat_map(|folder| {
            folder
                .pages
                .iter()
                .filter(|(_, page)| page.card)
                .map(|(address, _)| address.as_str())
        })
    }

    /// Where `address` opens in the folder of `index`: itself if the folder lists it, else where the folder says it
    /// opens now if it once was one of its addresses (`MOVED`). One of Explorer's, written the one way.
    pub(crate) fn opens(&self, index: &Path, address: &str) -> Option<String> {
        if index == Path::new(explorer::INDEX) {
            return explorer::opens(address);
        }
        let folder = self.folders.get(index)?;
        if folder.pages.contains_key(address) {
            Some(address.to_owned())
        } else {
            folder.moved.get(address).cloned()
        }
    }

    /// What the folder of `index`, the file that answers `address`, makes of it: only that folder owns the
    /// address's content.
    pub(crate) fn find(&self, index: &Path, address: &str) -> Listing<'_> {
        if index == Path::new(explorer::INDEX) {
            return self.explorer.find(address);
        }
        let Some(folder) = self.folders.get(index) else {
            return Listing::Unlisted;
        };
        match folder.pages.get(address) {
            Some(page) => Listing::Listed(Listed {
                template: &folder.template,
                page,
            }),
            None => Listing::Unknown,
        }
    }
}

/// The index at `path` as served, and its markup, without its `og:image` where `cards` are made.
fn index(path: &str, cards: bool) -> Result<(File, String)> {
    let file = website::get_file(path).map_err(|_| "Cannot read index.html")?;
    let html = String::from_utf8(file.contents().to_vec())?;
    let html = if cards { without_image(&html)? } else { html };
    Ok((file, html))
}

/// A folder's index without its `og:image`, which each of its pages names in its own head instead.
fn without_image(html: &str) -> Result<String> {
    const TAG: &str = "<meta property=\"og:image\" ";
    let start = html.find(TAG).ok_or("No og:image to give each page its own card")?;
    let end = start + html[start..].find('>').ok_or("An og:image tag left open")? + 1;
    Ok([&html[..start], &html[end..]].concat())
}

/// An explicit replacement slot, there exactly once.
fn slot(html: &str, (open, close): (&str, &str)) -> Result<(usize, usize)> {
    if html.matches(open).count() != 1 || html.matches(close).count() != 1 {
        return Err(format!("Expected one {open} and {close}").into());
    }
    let start = html.find(open).unwrap() + open.len();
    let end = html.find(close).unwrap();
    if start > end {
        return Err(format!("Reversed {open} slot").into());
    }
    Ok((start, end))
}

/// The two slots, in document order.
fn slots(html: &str) -> Result<Slots> {
    let head = slot(html, HEAD)?;
    let body = slot(html, BODY)?;
    if head.1 >= body.0 {
        return Err("Page-info head must precede body".into());
    }
    Ok((head, body))
}

/// What a page's head says of it: its title and description, its address if it's known (`whole`'s its canonical, if it's
/// a section of that page), and its card if it's its own.
fn head(title: &str, description: &str, address: Option<&str>, whole: Option<&str>, image: Option<&str>) -> String {
    let title = escape(title);
    let description = escape(description);
    let mut head = format!(
        "\n<title>{title}</title>\n<meta name=\"description\" content=\"{description}\">\n<meta property=\"og:title\" content=\"{title}\">\n<meta property=\"og:description\" content=\"{description}\">\n"
    );
    if let Some(address) = address {
        let [canonical, address] = [whole.unwrap_or(address), address].map(escape);
        head.push_str(&format!("<link rel=\"canonical\" href=\"{canonical}\">\n<meta property=\"og:url\" content=\"{address}\">\n"));
    }
    if let Some(image) = image {
        head.push_str(&format!("<meta property=\"og:image\" content=\"{}\">\n", escape(image)));
    }
    head
}

impl Source {
    /// A page's content as written into its folder's index. `whole` is the page it's a section of, if it is one.
    fn head_and_body(&self, whole: Option<&str>, image: Option<&str>) -> [String; 2] {
        let mut head = head(&self.title, &self.description, Some(&self.address), whole, image);
        let twin = escape(&twin(&self.address));
        // JSON inside a script is raw text: escaping '<' prevents any case of </script> ending it.
        let json = self.json_ld.replace('<', "\\u003c");
        head.push_str(&format!(
            "<link rel=\"alternate\" type=\"text/markdown\" href=\"{twin}\">\n<script type=\"application/ld+json\">{json}</script>\n"
        ));
        [head, markdown(&self.markdown)]
    }
}

/// An index `html` with a page's `head` and `body` in its slots.
fn written(html: &[u8], (head_slot, body_slot): Slots, head: &[u8], body: &[u8]) -> Bytes {
    [&html[..head_slot.0], head, &html[head_slot.1..body_slot.0], body, &html[body_slot.1..]].concat().into()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Inline text and links only; HTML and unsafe link schemes are always plain text.
fn inline(mut text: &str) -> String {
    let mut html = String::new();
    while let Some(start) = text.find('[') {
        html.push_str(&escape(&text[..start]));
        text = &text[start..];
        if let Some((label, rest)) = text[1..].split_once("](")
            && let Some((url, after)) = rest.split_once(')')
            && (url.starts_with("https://")
                || url.starts_with("http://")
                || url.starts_with('/')
                || url.starts_with('#'))
        {
            html.push_str(&format!(
                "<a href=\"{}\">{}</a>",
                escape(url),
                escape(label)
            ));
            text = after;
        } else {
            html.push('[');
            text = &text[1..];
        }
    }
    html.push_str(&escape(text));
    html
}

/// A deliberately small Markdown subset: headings, paragraphs, unordered lists and links.
fn markdown(text: &str) -> String {
    let mut html = String::new();
    let mut open = "";
    for line in text.lines().map(str::trim) {
        let heading = line.bytes().take_while(|b| *b == b'#').count();
        let tag = if line.is_empty() {
            ""
        } else if line.starts_with("- ") {
            "ul"
        } else {
            "p"
        };
        if open != tag || (1..=6).contains(&heading) && line.as_bytes().get(heading) == Some(&b' ')
        {
            if !open.is_empty() {
                html.push_str(&format!("</{open}>\n"));
            }
            open = "";
        }
        if (1..=6).contains(&heading) && line.as_bytes().get(heading) == Some(&b' ') {
            html.push_str(&format!(
                "<h{heading}>{}</h{heading}>\n",
                inline(&line[heading + 1..])
            ));
        } else if !tag.is_empty() {
            if open.is_empty() {
                html.push_str(&format!("<{tag}>"));
                open = tag;
            }
            if tag == "ul" {
                html.push_str(&format!("<li>{}</li>\n", inline(&line[2..])));
            } else {
                html.push_str(&inline(line));
                html.push('\n');
            }
        }
    }
    if !open.is_empty() {
        html.push_str(&format!("</{open}>\n"));
    }
    html
}
