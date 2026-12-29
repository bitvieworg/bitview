//! What Bitview says of itself, in one place, so it reads the same everywhere: a line, a sentence and a short
//! form. What compiles reads them; `cargo bindgen` writes them into the files that can't (Home, About, the
//! READMEs, the manifests). Changing them is this file and `cargo bindgen`.

macro_rules! the_line {
    () => {
        "See Bitcoin for yourself"
    };
}

pub const LINE: &str = the_line!();

pub const SENTENCE: &str = concat!(
    the_line!(),
    ": free charts of price, fees, mining, holders and other on-chain data, an explorer for every block, \
     transaction and address, and an open API, all open source, so you can run it yourself."
);

/// For the MCP Registry and the server's card, and a terminal.
pub const SHORT: &str = concat!(
    the_line!(),
    ": free on-chain charts, every block, payment and address, and an open API."
);

// The registry refuses a longer description.
const _: () = assert!(SHORT.len() <= 100);
// Bindgen writes them as they are into HTML, JSON and TOML: none may need escaping there.
const _: () = assert!(is_plain(SENTENCE) && is_plain(SHORT));

const fn is_plain(text: &str) -> bool {
    let mut rest = text.as_bytes();
    while let [byte, tail @ ..] = rest {
        if matches!(byte, b'"' | b'&' | b'<' | b'>' | b'\\') {
            return false;
        }
        rest = tail;
    }
    true
}
