//! Explorer's places: its blocks, transactions, addresses and blocks to come. Any number of them, so each one's page is
//! written as it's asked for: its head from its address, in the words its page keeps (`WORDS`), which its script names
//! the places it opens by too, and what the server says is there (`Said`), which the script draws over.
use std::collections::HashMap;

use axum::{body::Bytes, http::HeaderValue};
use serde::Deserialize;

use super::{Listing, Result, Slots, escape, head, index, slots, written};
use crate::{
    cards,
    said::Said,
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
pub(crate) struct Place {
    pub(crate) kind: &'static str,
    /// Letters and digits only.
    pub(crate) id: String,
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
    pub(crate) fn at(address: &str) -> Option<Self> {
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

/// Explorer's page, where a place's head and words go, and what its places are called.
pub(super) struct Explorer {
    html: Bytes,
    slots: Slots,
    policy: Option<HeaderValue>,
    hash: &'static str,
    words: HashMap<String, Words>,
    cards: bool,
}

/// A place and the page it opens in.
pub(crate) struct Placed<'a> {
    explorer: &'a Explorer,
    place: Place,
}

/// A place's page: Explorer's, with the place's head and what is said of it.
pub(crate) struct PlacePage<'a> {
    explorer: &'a Explorer,
    head: String,
    /// After what the page itself has there, which stays for the eye. Empty where nothing is said.
    body: String,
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
            slots: slots(&html)?,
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
        Place::at(address).map_or(Listing::Unknown, |place| Listing::Placed(Placed { explorer: self, place }))
    }
}

impl<'a> Placed<'a> {
    /// What only a release changes of it, whatever is said there: an open page tells a newer one by it.
    pub(crate) fn version(&self) -> &'static str {
        self.explorer.hash
    }

    pub(crate) fn page(&self, said: &Said) -> PlacePage<'a> {
        let Self { explorer, place } = self;
        let sentences = match said {
            Said::Sentences { sentences, .. } => sentences.as_slice(),
            Said::Nothing | Said::Unknown => &[],
        };
        let words = &explorer.words[place.kind];
        let [title, mut description] = [&words.title, &words.description].map(|text| text.replace("{}", &place.name));
        if let Some(first) = sentences.first() {
            description = format!("{first} {description}");
        }
        let address = place.address();
        // A block's address is its height's, which its hash alone doesn't tell: none is named there, and the script
        // names it once it has the height (Google trusts a script's only where the page names none).
        let is_hash = place.kind == "block" && place.id.len() == 64;
        let canonical = (!is_hash).then(|| format!("{ORIGIN}{address}"));
        let image = explorer.cards.then(|| cards::image(&address));
        let mut head = head(&title, &description, canonical.as_deref(), None, image.as_deref());
        // Any made-up transaction has a page too, so a crawler would never be done with these.
        if matches!(place.kind, "tx" | "address") {
            head.push_str("<meta name=\"robots\" content=\"noindex\">\n");
        }
        let body = if sentences.is_empty() { String::new() } else { format!("<p data-said>{}</p>", escape(&sentences.join(" "))) };
        let tag = hash([explorer.hash, "\0", &head, "\0", &body].concat().as_bytes());
        PlacePage { explorer, head, body, tag }
    }
}

impl PlacePage<'_> {
    pub(crate) fn policy(&self) -> Option<HeaderValue> {
        self.explorer.policy.clone()
    }

    pub(crate) fn contents(&self) -> Bytes {
        let Explorer { html, slots, .. } = self.explorer;
        let (_, (start, end)) = *slots;
        written(html, *slots, self.head.as_bytes(), &[&html[start..end], self.body.as_bytes()].concat())
    }
}
