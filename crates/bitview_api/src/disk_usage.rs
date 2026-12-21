use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct DiskUsage {
    /// Human-readable Bitview data size (e.g., "48.8 GiB")
    pub bitview: String,
    /// Bitview data size in bytes: the indexer stores' table files plus the allocated bytes of the
    /// other files, the server's logs left out
    pub bitview_bytes: u64,
    /// Human-readable size of the node's block and undo files
    pub bitcoin: String,
    /// The node's own estimate of its block and undo files' bytes (`size_on_disk`)
    pub bitcoin_bytes: u64,
    /// Ratio of Bitview bytes to Bitcoin bytes; zero when Bitcoin bytes are zero.
    pub ratio: f64,
    /// Deprecated, the same as `bitview`; answered until at least June 2027
    #[schemars(extend("deprecated" = true))]
    pub brk: String,
    /// Deprecated, the same as `bitview_bytes`; answered until at least June 2027
    #[schemars(extend("deprecated" = true))]
    pub brk_bytes: u64,
}

impl DiskUsage {
    pub fn new(bitview_bytes: u64, bitcoin_bytes: u64) -> Self {
        let ratio = if bitcoin_bytes > 0 {
            bitview_bytes as f64 / bitcoin_bytes as f64
        } else {
            0.0
        };
        let bitview = format_bytes(bitview_bytes);
        Self {
            brk: bitview.clone(),
            brk_bytes: bitview_bytes,
            bitview,
            bitview_bytes,
            bitcoin: format_bytes(bitcoin_bytes),
            bitcoin_bytes,
            ratio,
        }
    }
}

fn format_bytes(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = KIB * 1024;
    const GIB: u64 = MIB * 1024;
    const TIB: u64 = GIB * 1024;

    if bytes >= TIB {
        format!("{:.2} TiB", bytes as f64 / TIB as f64)
    } else if bytes >= GIB {
        format!("{:.2} GiB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB {
        format!("{:.2} MiB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{:.2} KiB", bytes as f64 / KIB as f64)
    } else {
        format!("{} B", bytes)
    }
}
