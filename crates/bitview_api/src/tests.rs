use serde::de::{DeserializeOwned, IntoDeserializer, value::Error};

use crate::de_plain;
use bitview_primitives::OutputType;
use crate::{AddressOutputType, Cpfp};

fn plain<T: DeserializeOwned>(text: &str) -> Option<T> {
    de_plain::<_, T>(IntoDeserializer::<Error>::into_deserializer(text)).ok()
}

/// A URL's number has one spelling, whatever the type it's read into.
#[test]
fn plain_numbers() {
    assert_eq!(plain::<u32>("0"), Some(0));
    assert_eq!(plain::<u32>("600"), Some(600));
    assert_eq!(plain::<Option<u32>>("600"), Some(Some(600)));
    for spelling in ["0600", "00", "+600", "-1", " 600", "600 ", "6e2", "0x258", "", "4294967296"] {
        assert_eq!(plain::<u32>(spelling), None, "`{spelling}`");
    }
    assert_eq!(plain::<Option<u32>>("null"), None);
}

/// Each of mempool.space's CPFP shapes decodes to its own variant (untagged: first match wins).
#[test]
fn cpfp_shapes() {
    let decode = |json: &str| serde_json::from_str::<Cpfp>(json).unwrap();
    let txid = "\"965f866bf8623bbf956c1b2aeec1efc1ad162fd428ab7fb89f128a0754ebbc32\"";
    let entry = format!("{{\"txid\":{txid},\"weight\":616,\"fee\":155500}}");
    let cluster = format!(
        "{{\"txs\":[{{\"txid\":{txid},\"weight\":694,\"fee\":174000,\"parents\":[]}}],\"chunks\":[{{\"txs\":[0],\"feerate\":1000.0}}],\"chunkIndex\":0}}"
    );
    let mempool = format!(
        "{{\"ancestors\":[{entry}],\"bestDescendant\":null,\"descendants\":[],\"effectiveFeePerVsize\":1000.0,\"sigops\":0,\"fee\":174000,\"vsize\":174,\"adjustedVsize\":174,\"cluster\":{cluster}}}"
    );
    let confirmed = format!(
        "{{\"ancestors\":[{entry}],\"descendants\":[],\"effectiveFeePerVsize\":1000.0,\"cluster\":{cluster}}}"
    );
    assert!(matches!(decode(&mempool), Cpfp::Mempool(_)));
    assert!(matches!(decode(&confirmed), Cpfp::Confirmed(_)));
    assert!(matches!(decode("{\"ancestors\":[]}"), Cpfp::Empty(_)));
    assert_eq!(
        serde_json::to_string(&Cpfp::EMPTY).unwrap(),
        "{\"ancestors\":[]}"
    );
}

/// The address types are exactly the output types that have addresses.
#[test]
fn address_output_types() {
    let names = [
        "p2pk65",
        "p2pk33",
        "p2pkh",
        "p2ms",
        "p2sh",
        "op_return",
        "p2wpkh",
        "p2wsh",
        "p2tr",
        "p2a",
        "empty_script",
        "unknown_script",
    ];
    assert_eq!(names.len(), OutputType::COUNT);
    for name in names {
        let json = format!("\"{name}\"");
        let output_type = serde_json::from_str::<OutputType>(&json).unwrap();
        let parsed = serde_json::from_str::<AddressOutputType>(&json);
        assert_eq!(parsed.is_ok(), output_type.is_addr(), "{name}");
        if let Ok(address_type) = parsed {
            assert_eq!(serde_json::to_string(&address_type).unwrap(), json);
        }
    }
}
