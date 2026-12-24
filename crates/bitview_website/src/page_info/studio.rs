//! Studio's pages, written from the facts scripts/studio-seo.mjs keeps beside its page (`FACTS`): its catalog of
//! thousands of pages is about a sixth of the size this way. Its folder's `SITEMAP` is made from them too.
use std::{
    collections::HashMap,
    fmt::Write,
    mem,
    path::Path,
};

use serde::Deserialize;

use super::{Content, Result, Source, Sources};
use crate::website::{self, Made};

/// The file of a folder's facts, in place of its page info.
pub(super) const FACTS: &str = "studio-facts.json.gz";
const SITEMAP: &str = "sitemap.xml";

/// Studio's facts: its home's title and description, then its sections and charts in the page's order.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Facts {
    home: HomeFacts,
    sections: Vec<SectionFacts>,
    presets: Vec<PresetFacts>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HomeFacts {
    address: String,
    title: String,
    description: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SectionFacts {
    address: String,
    title: String,
    description: String,
    heading: String,
}

/// A chart's facts, kept as they are, each exactly as long as its text: its page is written from them when asked for.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PresetFacts {
    /// Folder-relative in the file, then in full.
    address: Box<str>,
    title: Box<str>,
    description: Box<str>,
    name: Box<str>,
    /// Each layer as the chart's Markdown lists it.
    layers: Box<[Box<str>]>,
    index: Box<str>,
    series: Box<[Box<str>]>,
    /// Its URPD cohorts, each with its weight.
    urpd: Box<[Box<str>]>,
}

/// Studio's pages from its facts file at `path`, `text` its contents, with its folder's sitemap made from them.
pub(super) fn decode(path: &Path, text: &[u8]) -> Result<(Sources, Made)> {
    let folder = path.parent().and_then(Path::to_str).ok_or("Non-UTF-8 website folder")?;
    let origin = format!("{}/{folder}", website::ORIGIN);
    let origin = origin.trim_end_matches('/');
    let pages = pages(text, origin)?;
    let sitemap = sitemap(&pages, origin).into();
    Ok((pages, (path.with_file_name(SITEMAP), sitemap)))
}

/// A chart's data as its JSON-LD and Markdown name it.
struct Download {
    name: String,
    /// Its media type.
    kind: &'static str,
    /// Its name in the Markdown.
    label: &'static str,
    url: String,
}

/// Studio's pages from its facts, `origin` its address (`website::ORIGIN` and its folder, which page-info.js keeps as
/// `STUDIO_ORIGIN`): each section lists the sections and charts whose addresses are
/// in its own, in the facts' order. The JSON-LD is page-info.js's (`studioApplication`, `presetDataset`), which the
/// page sets as it moves: a change to one goes in both.
fn pages(facts: &[u8], origin: &str) -> Result<Sources> {
    const IMAGE: &str = "/assets/cards/studio.jpg";
    let facts: Facts = serde_json::from_slice(facts)?;
    let site = website::ORIGIN;
    let application = |canonical: &str, description: &str| {
        format!(
            r#"{{"@context":"https://schema.org","@type":"WebApplication","name":"Bitview Studio","url":{},"description":{},"applicationCategory":"FinanceApplication","operatingSystem":"Any (a web browser)","isAccessibleForFree":true,"offers":{{"@type":"Offer","price":"0","priceCurrency":"USD"}},"image":"{site}{IMAGE}","publisher":{{"@type":"Organization","name":"Bitview","url":"{site}"}}}}"#,
            json(canonical),
            json(description)
        )
    };
    let image = format!("{site}{IMAGE}");
    let mut children: HashMap<&str, Vec<(&str, &str)>> = HashMap::new();
    let sections = facts.sections.iter().map(|section| (section.address.as_str(), section.heading.as_str()));
    let presets = facts.presets.iter().map(|preset| (&*preset.address, &*preset.name));
    for (address, name) in sections.chain(presets) {
        children.entry(parent(address)).or_default().push((address, name));
    }
    let HomeFacts { address, title, description } = facts.home;
    let canonical = format!("{origin}{address}");
    let mut pages = vec![(
        address,
        Content::Whole(Source {
            json_ld: application(&canonical, &description),
            markdown: format!(
                "# Bitview Studio\n\n{description}\n\n[Browse the presets]({origin}/presets/)\n\n[Guide for assistants]({origin}/llms.txt)\n"
            ),
            title,
            description,
            address: canonical,
            image: Some(image.clone()),
        }),
    )];
    for section in &facts.sections {
        let canonical = format!("{origin}{}", section.address);
        let links: Vec<String> = children
            .get(section.address.as_str())
            .into_iter()
            .flatten()
            .map(|(address, name)| format!("- [{name}]({origin}{address})"))
            .collect();
        let source = Source {
            json_ld: application(&canonical, &section.description),
            markdown: format!(
                "# {}\n\n{}\n\n[Open this page]({canonical})\n\n## Charts and sections\n\n{}\n",
                section.heading,
                section.description,
                links.join("\n")
            ),
            title: section.title.clone(),
            description: section.description.clone(),
            address: canonical,
            image: Some(image.clone()),
        };
        pages.push((section.address.clone(), Content::Whole(source)));
    }
    for mut preset in facts.presets {
        let canonical = format!("{origin}{}", preset.address).into();
        let address = mem::replace(&mut preset.address, canonical);
        pages.push((address.into(), Content::Chart(preset)));
    }
    Ok(pages)
}

impl PresetFacts {
    pub(super) fn source(&self) -> Source {
        let site = website::ORIGIN;
        // (URPD answers JSON only: no CSV is named for it.)
        let downloads: Vec<Download> = self
            .series
            .iter()
            .flat_map(|name| {
                [("json", "application/json", "JSON"), ("csv", "text/csv", "CSV")].map(|(format, kind, label)| Download {
                    name: name.to_string(),
                    kind,
                    label,
                    url: format!("{site}/api/series/{name}/{}?format={format}", self.index),
                })
            })
            .chain(self.urpd.iter().map(|cohort| Download {
                name: format!("Cost basis distribution: {cohort}"),
                kind: "application/json",
                label: "JSON",
                url: format!("{site}/api/urpd/{cohort}"),
            }))
            .collect();
        let distribution: Vec<String> = downloads
            .iter()
            .map(|Download { name, kind, url, .. }| {
                format!(r#"{{"@type":"DataDownload","name":{},"encodingFormat":"{kind}","contentUrl":{}}}"#, json(name), json(url))
            })
            .collect();
        let json_ld = format!(
            r#"{{"@context":"https://schema.org","@type":"Dataset","name":{},"description":{},"url":{},"isAccessibleForFree":true,"license":"https://creativecommons.org/licenses/by/4.0/","creator":{{"@type":"Organization","name":"Bitview","url":"{site}"}},"distribution":[{}]}}"#,
            json(&self.name),
            json(&self.description),
            json(&self.address),
            distribution.join(",")
        );
        let layers: Vec<String> = ('A'..)
            .zip(&self.layers)
            .map(|(letter, layer)| format!("- {letter}: {layer}"))
            .collect();
        let sources: Vec<String> = downloads
            .iter()
            .map(|Download { name, label, url, .. }| format!("- {name}: [{label}]({url})"))
            .collect();
        let markdown = format!(
            "# {}\n\n{}\n\n[Open this chart]({})\n\n## What the chart shows\n\n{}\n\n## Data sources\n\n{}\n",
            self.name,
            self.description,
            self.address,
            layers.join("\n"),
            sources.join("\n")
        );
        Source {
            title: self.title.to_string(),
            description: self.description.to_string(),
            address: self.address.to_string(),
            json_ld,
            markdown,
            image: None,
        }
    }
}

/// A sitemap of `pages`, in their order, at `origin`.
fn sitemap(pages: &[(String, Content)], origin: &str) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for (address, _) in pages {
        let address = address.replace('&', "&amp;");
        writeln!(xml, "<url><loc>{origin}{address}</loc></url>").expect("a String takes any write");
    }
    xml.push_str("</urlset>\n");
    xml
}

/// The address of the folder `address` is in (`/a/` for `/a/b` and `/a/b/`).
fn parent(address: &str) -> &str {
    let trimmed = address.strip_suffix('/').unwrap_or(address);
    &trimmed[..trimmed.rfind('/').map_or(0, |at| at + 1)]
}

/// `text` as a JSON string.
fn json(text: &str) -> String {
    serde_json::to_string(text).expect("a string is always JSON")
}
