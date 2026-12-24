use crate::request_state::RequestState;
use aide::axum::{ApiRouter, routing::get_with};
use axum::http::HeaderMap;
use bitview_api::{MempoolBlock, PreciseRecommendedFees, RecommendedFees, UsualFees};

use crate::{AppState, api::tags, extended::TransformResponseExtended, params::Empty};

pub(super) fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/api/v1/fees/mempool-blocks", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built_now(&headers, |q| q.mempool_blocks_json())
        },
        |op| op.id("get_mempool_blocks").tag(tags::FEES).summary("Projected mempool blocks")
            .description("The next blocks as they'd be mined from the transactions waiting now, each with its size, transaction count and fees. Up to eight are projected, as mempool.space does. Every block, block 0 the next, is packed as Core's block assembler packs (whole CPFP chunks by feerate, in dependency order, within Core's default weight and sigop budgets), ranked by the node's signed modified fees (including `prioritisetransaction`), with paid fees in the statistics. The last holds whatever is left: more than a block when the mempool is busy. `GET /api/mempool-blocks/{index}` serves each with its transactions, except such a last one.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool-blocks-fees)*")
            .json_response::<Vec<MempoolBlock>>().not_modified(),
    )).api_route("/api/v1/fees/recommended", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built_now(&headers, |q| q.recommended_fees_json())
        },
        |op| op.id("get_recommended_fees").tag(tags::FEES).summary("Recommended fees")
            .description("The fee rate to pay for a transaction to confirm in the next block, within half an hour or within an hour, in whole sat/vB (satoshis per virtual byte). `economyFee` is for one that can wait, and `minimumFee` is the lowest rate the mempool takes, rounded up to a whole sat/vB, so at least 1.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-recommended-fees)*")
            .json_response::<RecommendedFees>().not_modified(),
    )).api_route("/api/v1/fees/precise", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built_now(&headers, |q| q.precise_fees_json())
        },
        |op| op.id("get_precise_fees").tag(tags::FEES).summary("Recommended fee rates (precise)")
            .description("The fee rate to pay for a transaction to confirm in the next block, within half an hour or within an hour, in sat/vB (satoshis per virtual byte) to three decimals. The fields are those of `GET /api/v1/fees/recommended`, but, as mempool.space does it, `fastestFee` has 0.5 sat/vB added and is at least 1, and `halfHourFee` has 0.25 added and is at least 0.5; the others can be under 1 sat/vB.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-recommended-fees-precise)*")
            .json_response::<PreciseRecommendedFees>().not_modified(),
    )).api_route("/api/fees/usual", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_tip(&headers, state.chain(), |q, at| q.usual_fees(at)).await
        },
        |op| op.id("get_usual_fees").tag(tags::FEES).summary("Usual fees by hour and day")
            .description("When it has usually been cheaper to pay for a place in a block, by hour of the day and for Sunday against the other days, in UTC. Each figure is the median, over the blocks found then in the last 8 weeks of whole days, of the low end of what a block took (`tx_effective_fee_rate_low_estimate`, in sat/vB); it changes once a day. The figures rank the hours and aren't rates to pay: of the payments waiting at a block's low end or up to 10% over it, only about 60% were in that block. `GET /api/v1/fees/precise` says what to pay now. Usually cheaper, never a promise: on the blocks since 2017, waiting from the afternoon (15:00 to 19:00) for the usually cheapest hour cost 37% less in all, though about one in four who waited paid more, and waiting from the night saved little. The other days are one figure because no order among them has held.")
            .json_response::<UsualFees>().not_modified(),
    ))
}
