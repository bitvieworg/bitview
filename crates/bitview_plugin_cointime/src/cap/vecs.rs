use bitview_primitives::{PartsPerMillion32, PartsPerMillionSigned32};
use bitview_traversable::{RunningTotal, State, Traversable};
use bitview_vecs::{FiatPerBlock, LazyFiatPerBlock, LazyPerBlock, LazyPercentPerBlock};
use bitview_primitives::{Cents, CentsSigned, Dollars};
use vecdb::{Rw, StorageMode};

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    /// Thermo capitalization: cumulative USD value, at each issuance block's
    /// spot price, of the derived subsidy component equal to coinbase output
    /// value minus transaction fees, floored at zero. It estimates the historical value assigned
    /// to miners through issuance, rather than valuing subsidies at current spot.
    #[traversable(
        lead = "Thermo cap: all the new bitcoin miners were ever paid, each coin valued at the price when mined."
    )]
    pub thermo: LazyFiatPerBlock<Cents, RunningTotal>,
    /// Investor capitalization: realized capitalization minus thermo
    /// capitalization. It estimates the creation-date capital left after
    /// removing the issuance-date value assigned to miners, and turns negative
    /// when coins moved again for less than the value issued.
    #[traversable(lead = "Investor cap: the realized cap without what miners received.")]
    pub investor: FiatPerBlock<CentsSigned, State, M>,
    /// Active capitalization: market capitalization multiplied by liveliness,
    /// the value of the active supply. Reported in US dollars.
    #[traversable(lead = "Active cap: what the bitcoin judged in use is worth at the price of the day.")]
    pub active: LazyPerBlock<Dollars, State>,
    /// Vaulted capitalization: market capitalization multiplied by vaultedness,
    /// the value of the vaulted supply. Reported in US dollars.
    #[traversable(lead = "Vaulted cap: the market value of the supply sitting unmoved.")]
    pub vaulted: LazyPerBlock<Dollars, State>,
    /// Cointime capitalization: cumulative sum of spot price times coinblocks
    /// destroyed, divided by cumulative coinblocks stored, then multiplied by
    /// circulating supply. It values the supply using the average destroyed
    /// value per unit of holding time that remains stored.
    #[traversable(lead = "Cointime cap: the value of the holding time spent, against the time stored, for the whole supply.")]
    pub cointime: FiatPerBlock<Cents, State, M>,
    /// Investor capitalization's share of realized capitalization, negative while investor
    /// capitalization is. Undefined (null) while realized capitalization is zero.
    #[traversable(priced)]
    #[traversable(lead = "Investorness: the investor cap as a share of the realized cap.")]
    pub investorness: LazyPercentPerBlock<PartsPerMillionSigned32, State>,
    /// Thermo capitalization's share of realized capitalization, above 100% while investor
    /// capitalization is negative. Undefined (null) while realized capitalization is zero.
    #[traversable(priced)]
    #[traversable(lead = "Producerness: what miners were paid in new bitcoin since the start, as a share of the realized cap.")]
    pub producerness: LazyPercentPerBlock<PartsPerMillion32, State>,
}
