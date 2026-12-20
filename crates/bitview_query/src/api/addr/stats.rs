use bitview_plugin_addresses::FundedAddressData;
use bitview_primitives::{AddrHash, TxOutIndex, TypeIndex};
use bitview_types::{AddressChainStats, AddressStats};
use brk_types::{Address, AddressBytes, AddressMempoolStats, Cents, Dollars, OutputType, Sats};
use vecdb::ReadableVec;

use super::parse_addr;
use crate::{Error, OptionData, Query, Result, check_bound};

impl Query {
    pub fn addr(&self, addr: Address) -> Result<AddressStats> {
        let bytes = parse_addr(&addr)?;
        // The mempool first (it never leads the chain), then the address state, published with the
        // lengths under this lock, then the pin: the state and the pin are of one publication, and
        // a mempool behind it is read as the pin sees it (`with_pending`).
        let mempool = self.mempool();
        let state = self
            .plugins()
            .addresses
            .read_state()
            .ok_or_else(|| Error::updating())?;
        let pin = self.pin_safe_lengths()?;
        // Only a rollback, a failed write or a long catch-up leaves it at another length.
        if state.written() != Some(pin.lengths().height) {
            return Err(Error::updating());
        }
        let (type_index, data, funded) = match self.find_addr_bytes(&bytes, &pin)? {
            Some((output_type, index)) => {
                let (mut data, mut funded) = state.addr_data(output_type, index)?;
                // The genesis output, which the address's record and every supply leave out as
                // Bitcoin Core does, counted as its address's as explorers (Esplora) count it and
                // as its UTXOs list it; at no price, so no realized cap.
                if let Some(value) = self.genesis_output_of(output_type, index)? {
                    data.receive_outputs(value, Cents::ZERO, 1);
                    funded = true;
                }
                (Some(index), data, funded)
            }
            // Never confirmed: zeroed counters, as Esplora answers.
            None => Default::default(),
        };
        drop(state);
        let mempool_stats = self.with_pending(mempool.as_deref(), &pin, |mempool, view| {
            mempool.addr_stats(&bytes, view)
        })?;
        build_addr_stats(addr, &bytes, type_index, &data, funded, mempool_stats)
    }

    /// Non-blocking residency-guarded fast path for [`Self::addr`], safe on a Tokio worker thread.
    /// Returns `None` if any lock is contended, any touched disk page is not resident, the address
    /// is not in frozen `h2i` (live Fjall or never confirmed), `type_index == 0` (genesis output
    /// check), or the mempool trails the pinned tip; the caller falls back to [`Self::addr`].
    pub fn try_addr_inline(&self, addr: &Address) -> Option<Result<AddressStats>> {
        let bytes = match parse_addr(addr) {
            Ok(bytes) => bytes,
            Err(err) => return Some(Err(err)),
        };
        let mempool = self.mempool();
        let state = self.plugins().addresses.try_read_state()?;
        let pin = match self.pin_raw() {
            Ok(pin) => pin,
            Err(err) => return Some(Err(err)),
        };
        if state.written() != Some(pin.lengths().height) {
            return None;
        }
        let output_type = OutputType::from(&bytes);
        let hash = AddrHash::from(&bytes);
        let type_index = match self
            .indexer()
            .stores()
            .try_addr_index_resident(output_type, &hash)?
        {
            Ok(ti) => ti,
            Err(err) => return Some(Err(err.into())),
        };
        let bound = pin.lengths().to_type_index(output_type);
        if let Err(err) = check_bound(&pin, type_index, bound) {
            return Some(Err(err));
        }
        if type_index >= bound || type_index == TypeIndex::new(0) {
            return None;
        }
        let (data, funded) = match state.try_addr_data_resident(output_type, type_index)? {
            Ok(res) => res,
            Err(err) => return Some(Err(err.into())),
        };
        drop(state);
        let mempool_stats = match mempool.as_deref() {
            None => AddressMempoolStats::default(),
            Some(mempool) => {
                let tip = pin.tip();
                if mempool.tip() != Some(tip) {
                    return None;
                }
                match mempool.addr_stats_at_tip(&bytes, &tip) {
                    Ok(stats) => stats,
                    Err(err) => return Some(Err(err.into())),
                }
            }
        };
        Some(build_addr_stats(
            addr.clone(),
            &bytes,
            Some(type_index),
            &data,
            funded,
            mempool_stats,
        ))
    }
}

fn build_addr_stats(
    address: Address,
    bytes: &AddressBytes,
    type_index: Option<TypeIndex>,
    data: &FundedAddressData,
    funded: bool,
    mempool_stats: AddressMempoolStats,
) -> Result<AddressStats> {
    let chain_stats = addr_chain_stats(type_index, data, funded);
    let balance = pending_balance(
        chain_stats.balance,
        mempool_stats.funded_txo_sum,
        mempool_stats.spent_txo_sum,
    )?;
    Ok(AddressStats {
        address,
        address_type: OutputType::from(bytes),
        chain_stats,
        mempool_stats,
        balance,
    })
}

impl Query {
    /// The genesis output's value, when it pays this address: the chain's first output, as the
    /// indexer stored it (its key differs by network, and on testnet4 it is no address).
    pub(super) fn genesis_output_of(
        &self,
        output_type: OutputType,
        type_index: TypeIndex,
    ) -> Result<Option<Sats>> {
        if type_index != TypeIndex::new(0) {
            return Ok(None);
        }
        // The chain's first output is index 0 of its type, so its type alone says whether it
        // pays this address.
        let outputs = &self.indexer().vecs().outputs;
        let first = TxOutIndex::ZERO;
        if outputs.output_type.collect_one(first).data()? != output_type {
            return Ok(None);
        }
        Ok(Some(outputs.value.collect_one(first).data()?))
    }
}

fn addr_chain_stats(
    type_index: Option<TypeIndex>,
    addr_data: &FundedAddressData,
    is_funded: bool,
) -> AddressChainStats {
    let balance = addr_data.balance();
    let realized_price = bitview_vecs::first_price_height().map(|_| {
        if is_funded && !balance.is_zero() {
            addr_data
                .realized_cap_raw()
                .realized_price(balance)
                .to_dollars()
        } else {
            Dollars::ZERO
        }
    });

    AddressChainStats {
        balance,
        type_index,
        funded_txo_count: addr_data.funded_txo_count,
        funded_txo_sum: addr_data.received,
        spent_txo_count: addr_data.spent_txo_count,
        spent_txo_sum: addr_data.sent,
        tx_count: addr_data.tx_count,
        realized_price,
    }
}

fn pending_balance(chain: Sats, pending_received: Sats, pending_sent: Sats) -> Result<Sats> {
    // Pending stats are read as the pin sees them; reject inconsistent totals.
    u64::from(chain)
        .checked_add(pending_received.into())
        .and_then(|value| value.checked_sub(pending_sent.into()))
        .map(Sats::from)
        .ok_or_else(|| Error::updating())
}
