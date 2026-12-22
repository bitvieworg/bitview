//! Explorer's places: its blocks, transactions, addresses and blocks to come. Any number of them, so each one's head is
//! written as it's asked for, from its address alone (what the chain holds there is for the page to ask), in the words
//! its page keeps (`WORDS`), which its script names the places it opens by too.
use std::collections::HashMap;

use axum::{body::Bytes, http::HeaderValue};
use serde::Deserialize;

use super::{HEAD, Listing, Result, head, index, slot};
use crate::{
    cards,
    website::{ORIGIN, hash},
};

/// Its folder's name.
pub(crate) const NAME: &str = "explorer";
pub(super) const INDEX: &str = "explorer/index.html";
const FOLDER: &str = "/explorer/";
/// Where its page keeps each kind of place's words, by the kind: JSON, up to the script's end.
const WORDS: &str = "<script type=\"application/json\" id=\"places\">";
const KINDS: [&str; 4] = ["block", "tx", "address", "mempool-block"];

/// What a kind of place is called, `{}` where the place's own name goes.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    title: String,
    description: String,
}

/// One of the places: `/explorer/<kind>/<id>`.
struct Place {
    kind: &'static str,
    /// Letters and digits only.
    id: String,
    /// What its words call it (page: `nameOf`).
    name: String,
}

impl Place {
    /// The place `address` names, its letters or digits written any way; none where its shape can name nothing.
    fn read(address: &str) -> Option<Self> {
        let (kind, id) = address.strip_prefix(FOLDER)?.split_once('/')?;
        let kind = KINDS.into_iter().find(|known| *known == kind)?;
        let is_hex = id.bytes().all(|byte| byte.is_ascii_hexdigit());
        let lower = id.to_ascii_lowercase();
        let same = |id: String| (id.clone(), id);
        let (id, name) = match kind {
            "block" if (1..=7).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_digit()) => {
                let height = id.parse().ok()?;
                (u32::to_string(&height), grouped(height))
            }
            "block" | "tx" if id.len() == 64 && is_hex => same(lower),
            // (The first block to come is the home's. The server projects 8.)
            "mempool-block" => match id {
                "1" => (id.to_owned(), "2nd".to_owned()),
                "2" => (id.to_owned(), "3rd".to_owned()),
                "3" | "4" | "5" | "6" | "7" => (id.to_owned(), format!("{}th", id.parse::<u32>().ok()? + 1)),
                _ => return None,
            },
            // An address or a public key, the shortest and the longest there are.
            "address" if (14..=130).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_alphanumeric()) => {
                let any_case = ["bc1", "tb1", "bcrt1"].iter().any(|prefix| lower.starts_with(prefix))
                    || matches!(id.len(), 66 | 130) && is_hex;
                same(if any_case { lower } else { id.to_owned() })
            }
            _ => return None,
        };
        Some(Self { kind, id, name })
    }

    /// Its one address.
    fn address(&self) -> String {
        format!("{FOLDER}{}/{}", self.kind, self.id)
    }

    /// The place at `address`, if that is its one address.
    fn at(address: &str) -> Option<Self> {
        Self::read(address).filter(|place| place.address() == address)
    }
}

/// Whether a place's one address is `address`.
pub(crate) fn is_place(address: &str) -> bool {
    Place::at(address).is_some()
}

/// Where `address`, not a place's one address, opens: the place it names another way, or the home, whose block is the
/// first to come.
pub(super) fn opens(address: &str) -> Option<String> {
    if address.strip_prefix(FOLDER) == Some("mempool-block/0") {
        return Some(FOLDER.to_owned());
    }
    Place::read(address).map(|place| place.address())
}

/// A height as the page writes it: `900,000`.
fn grouped(height: u32) -> String {
    match (height / 1_000_000, height / 1000 % 1000, height % 1000) {
        (0, 0, ones) => ones.to_string(),
        (0, thousands, ones) => format!("{thousands},{ones:03}"),
        (millions, thousands, ones) => format!("{millions},{thousands:03},{ones:03}"),
    }
}

/// Explorer's page, where its head goes, and its places' words.
pub(super) struct Explorer {
    html: Bytes,
    head: (usize, usize),
    policy: Option<HeaderValue>,
    hash: &'static str,
    words: HashMap<String, Words>,
    cards: bool,
}

/// A place's page: Explorer's, with the place's head.
pub(crate) struct Placed<'a> {
    explorer: &'a Explorer,
    head: String,
    /// Its validator.
    pub(crate) tag: String,
}

impl Explorer {
    pub(super) fn load(cards: bool) -> Result<Self> {
        let (file, html) = index(INDEX, cards)?;
        let (_, words) = html.split_once(WORDS).ok_or_else(|| format!("No {WORDS}"))?;
        let (words, _) = words.split_once("</script>").ok_or("Its places' words left open")?;
        let words: HashMap<String, Words> = serde_json::from_str(words)?;
        if words.len() != KINDS.len() || KINDS.iter().any(|kind| !words.contains_key(*kind)) {
            return Err(format!("Its places' words must be of {}", KINDS.join(", ")).into());
        }
        Ok(Self {
            head: slot(&html, HEAD)?,
            html: html.into(),
            policy: file.policy,
            hash: file.hash,
            words,
            cards,
        })
    }

    /// What Explorer makes of `address`: its home is its page as it is.
    pub(super) fn find(&self, address: &str) -> Listing<'_> {
        if address == FOLDER {
            return Listing::Unlisted;
        }
        Place::at(address).map_or(Listing::Unknown, |place| Listing::Placed(self.placed(&place)))
    }

    fn placed(&self, place: &Place) -> Placed<'_> {
        let words = &self.words[place.kind];
        let [title, description] = [&words.title, &words.description].map(|text| text.replace("{}", &place.name));
        let address = place.address();
        // A block's address is its height's, which its hash alone doesn't tell: none is named there, and the script
        // names it once it has the height (Google trusts a script's only where the page names none).
        let is_hash = place.kind == "block" && place.id.len() == 64;
        let canonical = (!is_hash).then(|| format!("{ORIGIN}{address}"));
        let image = self.cards.then(|| cards::image(&address));
        let head = head(&title, &description, canonical.as_deref(), None, image.as_deref());
        let tag = hash([self.hash, "\0", &head].concat().as_bytes());
        Placed { explorer: self, head, tag }
    }
}

impl Placed<'_> {
    pub(crate) fn policy(&self) -> Option<HeaderValue> {
        self.explorer.policy.clone()
    }

    pub(crate) fn contents(&self) -> Bytes {
        let Explorer { html, head: (start, end), .. } = self.explorer;
        [&html[..*start], self.head.as_bytes(), &html[*end..]].concat().into()
    }
}
