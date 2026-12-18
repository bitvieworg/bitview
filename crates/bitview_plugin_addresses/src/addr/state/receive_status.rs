use crate::addr::FundedAddressData;

/// Status of an address before a receive.
pub enum AddrReceiveStatus {
    New,
    /// Already tracked in a cohort (holds UTXOs).
    Tracked,
    /// Received before but holds no UTXOs; rejoins a cohort.
    WasEmpty,
}

impl AddrReceiveStatus {
    pub fn of(data: &FundedAddressData) -> Self {
        if data.funded_txo_count == 0 {
            Self::New
        } else if data.is_funded() {
            Self::Tracked
        } else {
            Self::WasEmpty
        }
    }
}
