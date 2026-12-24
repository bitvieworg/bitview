use std::{collections::HashMap, mem};

use bitcoin::Script;
use bitview_api::{AddressLookAlike, AddressTxBrief};
use bitview_primitives::{Address, Height, OutputType};

/// Characters a look-alike of the address asked for shares with it at the start, past what every address
/// of its type begins with. This and the next two as rbitcoin.space.
const HEAD_OWN: usize = 2;
/// The same between two other addresses of the page.
const HEAD: usize = 3;
/// Characters any two that look alike share at the end.
const TAIL: usize = 4;

/// All a reader who doesn't check every character sees: the start with `head` characters past the
/// type's, and the end, in lower case.
fn ends(address: &Address, head: usize) -> [u8; 13] {
    // `bc1` and the version's character, or the one a Base58 address begins with.
    let shared = if address.starts_with(['b', 't']) { address.rfind('1').map_or(1, |at| at + 2) } else { 1 };
    let (text, start) = (address.as_bytes(), shared + head);
    let mut ends = [0; 13];
    ends[..start].copy_from_slice(&text[..start]);
    ends[13 - TAIL..].copy_from_slice(&text[text.len() - TAIL..]);
    ends.make_ascii_lowercase();
    ends
}

/// An address the page names, and where on the page the oldest transaction naming it is.
struct Named {
    address: Address,
    oldest: usize,
}

/// Gives each of `txs`, a page of transactions of the address `own`, the addresses it names that look like
/// `own`, or like one that another of them names: address poisoning leaves such pairs, and nothing here
/// tells the genuine one. Two first named in the same transaction aren't compared: whoever pays picks both.
/// `scripts` are those each of `txs` spends and pays.
pub(super) fn mark_look_alikes<'a>(
    own: &Address,
    txs: &mut [AddressTxBrief],
    scripts: impl Iterator<Item = Vec<&'a Script>>,
) {
    // Outsiders choose the scripts: std's keyed SipHash.
    let mut ids = HashMap::new();
    let mut named: Vec<Named> = Vec::new();
    // Those each transaction names, each once.
    let mut names = vec![Vec::new(); txs.len()];
    for (at, scripts) in scripts.enumerate() {
        for script in scripts {
            let id = *ids.entry(script).or_insert_with(|| {
                let address = Address::from_standard_script(script, OutputType::from(script))?;
                (address != *own).then(|| {
                    named.push(Named { address, oldest: usize::MAX });
                    named.len() - 1
                })
            });
            if let Some(id) = id && mem::replace(&mut named[id].oldest, at) != at {
                names[at].push(id);
            }
        }
    }

    // Of the addresses with the same ends, the newest and the oldest: if any stands in another
    // transaction than a given one, one of these two does.
    let mut same_ends = HashMap::new();
    for (id, one) in named.iter().enumerate() {
        let [newest, oldest] = same_ends.entry(ends(&one.address, HEAD)).or_insert([id; 2]);
        if one.oldest < named[*newest].oldest {
            *newest = id;
        } else if one.oldest > named[*oldest].oldest {
            *oldest = id;
        }
    }
    let own_ends = ends(own, HEAD_OWN);
    let heights: Vec<Option<Height>> = txs.iter().map(|tx| tx.height).collect();
    let like = |one: &Named| -> Option<(&Address, Option<Height>)> {
        if ends(&one.address, HEAD_OWN) == own_ends {
            return Some((own, None));
        }
        let two = &same_ends[&ends(&one.address, HEAD)];
        let like = two.iter().map(|&id| &named[id]).find(|other| other.oldest != one.oldest)?;
        Some((&like.address, heights[like.oldest]))
    };
    for (tx, names) in txs.iter_mut().zip(names) {
        tx.look_alikes.extend(names.into_iter().filter_map(|id| {
            let (like, like_height) = like(&named[id])?;
            Some(AddressLookAlike { address: named[id].address.clone(), like: like.clone(), like_height })
        }));
        // Those like the address itself first.
        tx.look_alikes.sort_by_key(|row| row.like != *own);
    }
}
