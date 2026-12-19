//! Studio's pages, written from the facts scripts/studio-seo.mjs keeps beside its page (`FACTS`): its catalog of
//! thousands of pages is about a sixth of the size this way.
use std::collections::HashMap;

use serde::Deserialize;

use super::{Result, Source};
use crate::website;

/// The file of a folder's facts, in place of its page info.
pub(super) const FACTS: &str = "studio-facts.json.gz";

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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PresetFacts {
    address: String,
    title: String,
    description: String,
    name: String,
    /// Each layer as the chart's Markdown lists it.
    layers: Vec<String>,
    index: String,
    series: Vec<String>,
    /// Its URPD cohorts, each with its weight.
    urpd: Vec<String>,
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
pub(super) fn pages(facts: &[u8], origin: &str) -> Result<Vec<(String, Source)>> {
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
    let presets = facts.presets.iter().map(|preset| (preset.address.as_str(), preset.name.as_str()));
    for (address, name) in sections.chain(presets) {
        children.entry(parent(address)).or_default().push((address, name));
    }
    let HomeFacts { address, title, description } = facts.home;
    let canonical = format!("{origin}{address}");
    let mut pages = vec![(
        address,
        Source {
            json_ld: application(&canonical, &description),
            markdown: format!(
                "# Bitview Studio\n\n{description}\n\n[Browse the presets]({origin}/presets/)\n\n[Guide for assistants]({origin}/llms.txt)\n"
            ),
            title,
            description,
            canonical,
            image: Some(image.clone()),
        },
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
            canonical,
            image: Some(image.clone()),
        };
        pages.push((section.address.clone(), source));
    }
    for preset in facts.presets {
        let canonical = format!("{origin}{}", preset.address);
        // (URPD answers JSON only: no CSV is named for it.)
        let downloads: Vec<Download> = preset
            .series
            .iter()
            .flat_map(|name| {
                [("json", "application/json", "JSON"), ("csv", "text/csv", "CSV")].map(|(format, kind, label)| Download {
                    name: name.clone(),
                    kind,
                    label,
                    url: format!("{site}/api/series/{name}/{}?format={format}", preset.index),
                })
            })
            .chain(preset.urpd.iter().map(|cohort| Download {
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
            json(&preset.name),
            json(&preset.description),
            json(&canonical),
            distribution.join(",")
        );
        let layers: Vec<String> = ('A'..)
            .zip(&preset.layers)
            .map(|(letter, layer)| format!("- {letter}: {layer}"))
            .collect();
        let sources: Vec<String> = downloads
            .iter()
            .map(|Download { name, label, url, .. }| format!("- {name}: [{label}]({url})"))
            .collect();
        let markdown = format!(
            "# {}\n\n{}\n\n[Open this chart]({canonical})\n\n## What the chart shows\n\n{}\n\n## Data sources\n\n{}\n",
            preset.name,
            preset.description,
            layers.join("\n"),
            sources.join("\n")
        );
        let source = Source {
            title: preset.title,
            description: preset.description,
            canonical,
            json_ld,
            markdown,
            image: None,
        };
        pages.push((preset.address, source));
    }
    Ok(pages)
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
