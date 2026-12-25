use std::collections::BTreeMap;

use bitview_query::SeriesRegistry;
use bitview_error::Result;

use crate::Snapshot;

/// The Catalog page's two answers, as the server gives them.
pub(crate) fn render_catalog(registry: &SeriesRegistry) -> Result<Snapshot> {
    for fault in catalog_faults(registry) {
        eprintln!("{fault}");
    }
    Ok(Snapshot {
        file: "catalog.json",
        contents: serde_json::to_string(&(registry.front(), registry.sheets()))?,
    })
}

/// What is wrong with the Catalog's figures, which come from the series' own sentences: nothing else says so when one is
/// left out. `bindgen` stops at them, so none is released.
pub fn catalog_faults(registry: &SeriesRegistry) -> Vec<String> {
    let mut faults = registry.catalog_faults().to_vec();
    let mut said = BTreeMap::<_, Vec<_>>::new();
    for sheet in registry.sheets() {
        let name = &sheet.name;
        for figure in sheet.groups.iter().flat_map(|group| &group.figures) {
            if !figure.description.ends_with('.') {
                faults.push(format!("{name}, {0}: no line of its own (\"{0}: what it is.\")", figure.name));
            }
            for words in [&figure.name, &figure.description] {
                said.entry(words).or_default().push(format!("{name}, {}", figure.name));
            }
            let mut told = BTreeMap::<_, Vec<_>>::new();
            for (id, own) in &figure.series {
                told.entry(own).or_default().push(id.as_str());
            }
            for ids in told.into_values().filter(|ids| ids.len() > 1) {
                faults.push(format!("{name}, {}: nothing tells these apart: {}", figure.name, ids.join(", ")));
            }
        }
    }
    for (words, figures) in said.into_iter().filter(|(_, figures)| figures.len() > 1) {
        faults.push(format!("\"{words}\" is said of {} figures: {}", figures.len(), figures.join("; ")));
    }
    faults
}
