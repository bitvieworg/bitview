//! What an MCP client reads beside `tools/list`: the server's instructions, and the same guide as Bitview's skill
//! (SEP-2640) with each tool's arguments. Both are written once at startup around the designed tools.

use std::fmt::Write;

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use super::designed::{POINT, TOOLS};

/// The opening, which clients keep when they cut the rest (OpenAI reads 512 characters): the tools for any question,
/// and how to cite.
const START: &str = "Bitview: Bitcoin data read from a full node. `search` finds metrics by plain words, or a block, \
transaction, address or pool by its id; `get_series` reads a metric's values at a block or date, over a range or the \
latest; `compute` evaluates a formula over metrics without reading the rows; blocks, transactions, addresses, mempool, \
mining and coin distributions have one tool each. Each data answer carries `cite`: give each value with its unit and \
block, and end with each cite line as given, links included.";

/// The skill served over the skills extension, its files with the digest and size its listing carries.
#[derive(Debug)]
pub struct Skill {
    pub frontmatter: Map<String, Value>,
    /// `SKILL.md` first.
    pub files: Vec<SkillFile>,
}

#[derive(Debug)]
pub struct SkillFile {
    pub path: &'static str,
    /// `sha256:<hex>` of the text's UTF-8 bytes.
    pub digest: String,
    pub size: usize,
    pub text: String,
}

/// How to answer with the tools, around what bindgen says Bitview covers (`about`) and its reading `traps`.
pub fn instructions(about: &str, traps: &str, site_url: &str) -> String {
    format!(
        "{START}\n\n\
{about}\n\n\
To answer with a metric:\n\n\
1. `search` with plain words; each result's title gives the series id, its value type and what it measures.\n\
2. `fetch` a result when its meaning, unit or indexes need reading.\n\
3. `get_series` for its values (at a block: index `height`, `at` the block), or `compute` to combine several or reduce \
a range.\n\
4. For how much bitcoin was held by age, by price paid, or in profit or loss, with bounds of your own: `coins`, one \
rule over every unspent coin at any block or date.\n\
5. For what made the number of coins rise or fall between two dates: `read_api`, operation `get_utxo_set`, with \
`index` `year1` at each date, and subtract year by year (`origins.date` names the years).\n\n\
An answer that opens with `more` was cut to fit: `more` says which rows it holds and the call that reads the next.\n\n\
Anything else the API reads (chain tips, soft-fork deployments, a series' version, merkleblock proofs) is `read_api`, by \
operation id; the other tools answer first.\n\n\
Never invent a series id: only ids `search` returned exist.\n\n\
{traps}\
- In `at`, `start` and `end`: {POINT}\n\n\
Source of this data: Bitview ({site_url})."
    )
}

/// `SKILL.md`: the instructions under `frontmatter`, then each tool with its arguments.
pub fn skill(frontmatter: Map<String, Value>, instructions: &str) -> Skill {
    let name = frontmatter["name"].as_str().expect("the skill has a name");
    let description = frontmatter["description"].as_str().expect("the skill has a description");
    let mut text = format!(
        "---\nname: {name}\ndescription: \"{description}\"\n---\n\n# Bitview\n\n{instructions}\n\n## Tools\n\n\
Each with its arguments (`*` required); its description in the tool list says what it returns.\n\n"
    );
    for tool in &TOOLS {
        writeln!(text, "- {}", tool.outline()).unwrap();
    }
    let digest = Sha256::digest(text.as_bytes())
        .iter()
        .fold(String::from("sha256:"), |mut hex, byte| {
            write!(hex, "{byte:02x}").unwrap();
            hex
        });
    let file = SkillFile { path: "SKILL.md", digest, size: text.len(), text };
    Skill { frontmatter, files: vec![file] }
}
