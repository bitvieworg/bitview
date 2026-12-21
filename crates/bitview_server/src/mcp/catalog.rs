use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Map, Value, from_str, to_string};

mod http_operation;
mod parameter;

pub use http_operation::HttpOperation;
pub use parameter::{Parameter, ParameterLocation};

use super::{
    designed,
    guide::{self, Skill},
};

const MANIFEST_JSON: &str = include_str!("../../mcp/manifest.json");

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    schema_version: u32,
    /// What Bitview covers, its terms and help, as bindgen words it.
    about: String,
    /// The reading traps, a Markdown list.
    traps: String,
    /// The skill's frontmatter: its name and description.
    skill: Map<String, Value>,
    operations: Vec<ManifestOperation>,
    /// The GET operations `read_api` doesn't reach, each with why.
    out: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub struct ManifestOperation {
    /// The tool generated for it: its name, description and argument schemas.
    pub tool: Map<String, Value>,
    pub http: HttpOperation,
}

#[derive(Debug)]
pub struct Catalog {
    instructions: String,
    skill: Skill,
    /// The designed tools as one compact JSON array, written once: `tools/list` sends it as it is.
    tools_json: String,
    /// The API's operations `read_api` reaches, by operation id.
    operations: BTreeMap<String, ManifestOperation>,
    /// Those it doesn't, with why.
    out: BTreeMap<String, String>,
}

impl Catalog {
    /// The manifest is generated and checked by bitview_bindgen; here it is only indexed. `tools/list` names the
    /// designed tools; an argument shaped like an operation's takes its schema, and `read_api` reaches every
    /// operation by id. The instructions and the skill name the designed tools, and cite data as served from
    /// `site_url`.
    pub fn embedded(site_url: &str) -> Self {
        let manifest: Manifest =
            from_str(MANIFEST_JSON).expect("generated LLM manifest is valid; run `cargo bindgen`");
        debug_assert_eq!(manifest.schema_version, 5);
        debug_assert!(!manifest.operations.is_empty());

        // `Mcp-Param-*` headers are not checked: no tool may ask for one.
        debug_assert!(!MANIFEST_JSON.contains("x-mcp-header"));
        let like = |tool: &str, argument: &str| {
            manifest
                .operations
                .iter()
                .find(|operation| operation.tool["name"] == tool)
                .and_then(|operation| operation.tool["inputSchema"]["properties"].get(argument))
                .cloned()
                .unwrap_or_else(|| panic!("generated tool {tool} has no argument {argument}; run `cargo bindgen`"))
        };
        let ids = manifest
            .operations
            .iter()
            .map(|operation| operation.tool["name"].as_str().expect("a tool has a name"))
            .collect::<Vec<_>>();
        let tools = designed::TOOLS.iter().map(|tool| tool.json(like, &ids)).collect::<Vec<_>>();
        let tools_json = to_string(&tools).expect("a JSON value serializes");
        let operations = manifest
            .operations
            .into_iter()
            .map(|operation| (operation.tool["name"].as_str().expect("a tool has a name").to_owned(), operation))
            .collect::<BTreeMap<_, _>>();
        for (id, operation) in &operations {
            // `read_api` reads: bindgen keeps only GET operations, and none other may reach it.
            assert_eq!(operation.http.method, "GET", "manifest operation {id} is not a GET; run `cargo bindgen`");
            // Every error `read_api` answers for it closes with this call, so it has to be one that works.
            designed::api_example(id, operation);
        }
        for operation in designed::part_operations() {
            assert!(
                operations.contains_key(operation),
                "a designed tool reads operation {operation}, which the manifest hasn't; run `cargo bindgen`"
            );
        }
        let instructions = guide::instructions(&manifest.about, &manifest.traps, site_url);
        let skill = guide::skill(manifest.skill, &instructions);

        Self {
            instructions,
            skill,
            tools_json,
            operations,
            out: manifest.out,
        }
    }

    pub fn instructions(&self) -> &str {
        &self.instructions
    }

    pub fn skill(&self) -> &Skill {
        &self.skill
    }

    pub fn tools_json(&self) -> &str {
        &self.tools_json
    }

    pub fn operation(&self, id: &str) -> Option<&ManifestOperation> {
        self.operations.get(id)
    }

    /// Why `read_api` doesn't reach the API operation `id`, if it is one it leaves out.
    pub fn out(&self, id: &str) -> Option<&str> {
        self.out.get(id).map(String::as_str)
    }
}
