use crate::request_state::RequestState;
use aide::axum::{ApiRouter, routing::get_with};
use axum::http::HeaderMap;
use bitview_api::{FeeEstimates, FeesNow, MempoolBlock, PreciseRecommendedFees, RecommendedFees, UsualFees};

use crate::{AppState, answer::{Answer, Content}, api::tags, extended::TransformResponseExtended, params::Empty};

/// What every answer here that says what to pay now does without its node (`ReadOnlyState::followed`).
const SILENT: &str = "Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.";

pub(super) fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/api/v1/fees/mempool-blocks", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built_now(&headers, |q| q.mempool_blocks_json())
        },
        |op| op.id("get_mempool_blocks").tag(tags::FEES).summary("Projected mempool blocks")
            .description(&format!("The next blocks as they'd be mined from the transactions waiting now, each with its size, transaction count and fees. Up to eight are projected, as mempool.space does. Every block, block 0 the next, is packed much as Bitcoin Core packs a block (whole CPFP chunks by feerate, in dependency order, within Core's default weight and sigop budgets), ranked by the node's signed modified fees (including `prioritisetransaction`), with paid fees in the statistics. One thing differs from Core: a large transaction, or group of linked ones, that just misses takes the place of the last smaller ones when it pays more than they do together. The last block holds whatever is left: more than a block when the mempool is busy. `GET /api/mempool-blocks/{{index}}` serves each with its transactions, except such a last one.\n\n{SILENT}\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool-blocks-fees)*"))
            .json_response::<Vec<MempoolBlock>>().not_modified(),
    )).api_route("/api/v1/fees/recommended", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built_now(&headers, |q| q.recommended_fees_json())
        },
        |op| op.id("get_recommended_fees").tag(tags::FEES).summary("Recommended fees")
            .description(&format!("The fee rate to pay for a transaction to confirm in the next block, within half an hour or within an hour, in whole sat/vB (satoshis per virtual byte). `economyFee` is for one that can wait, and `minimumFee` is the lowest rate the mempool takes, rounded up to a whole sat/vB, so at least 1. `hourFee` is no promise of an hour: it is worked out from the middle rates of the next three projected blocks, and is lower when they aren't full. When the third block's middle rate is under `minimumFee`, it is `minimumFee`, so it can be 1 here and 1.6 in `GET /api/v1/fees/precise`, whose `minimumFee` can be far under 1. From 19 November to 17 December 2026 it was enough for a block within the hour 82.8% of the time.\n\n{SILENT}\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-recommended-fees)*"))
            .json_response::<RecommendedFees>().not_modified(),
    )).api_route("/api/v1/fees/precise", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built_now(&headers, |q| q.precise_fees_json())
        },
        |op| op.id("get_precise_fees").tag(tags::FEES).summary("Recommended fee rates (precise)")
            .description(&format!("The fee rate to pay for a transaction to confirm in the next block, within half an hour or within an hour, in sat/vB (satoshis per virtual byte) to three decimals. The fields are those of `GET /api/v1/fees/recommended`, but, as mempool.space does it, `fastestFee` has 0.5 sat/vB added and is at least 1, and `halfHourFee` has 0.25 added and is at least 0.5; the others can be under 1 sat/vB. `hourFee` is no promise of an hour: it is worked out from the middle rates of the next three projected blocks, and is lower when they aren't full. From 19 November to 17 December 2026 it was enough for a block within the hour 70.6% of the time; the one of `GET /api/v1/fees/recommended`, never under 1 and most often the higher of the two, 82.8%.\n\n{SILENT}\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-recommended-fees-precise)*"))
            .json_response::<PreciseRecommendedFees>().not_modified(),
    )).api_route("/api/fee-estimates", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built_now(&headers, |q| q.fee_estimates_json())
        },
        |op| op.id("get_fee_estimates").tag(tags::FEES).summary("Fee estimates by blocks to wait")
            .description(&format!("The fee rate to pay, in sat/vB (satoshis per virtual byte), by how many blocks a payment can wait: 1 to 25, 144 (about a day), 504 (about three and a half days) and 1008 (about a week). None of them is a promise. The form is Esplora's, for wallets and libraries written for it. The rates are those of `GET /api/v1/fees/precise`, shared out over the blocks: 1 and 2 are its `fastestFee`, 3 to 5 its `halfHourFee`, 6 to 25 its `hourFee`, 144 and 504 its `economyFee`, 1008 its `minimumFee`. A far target is no forecast: it says what is low now, down to the least the mempool takes, and can be too little if fees rise while the payment waits. `GET /api/fees/now` has prices of its own, and says how often those were enough.\n\n{SILENT}\n\n*[Esplora docs](https://github.com/Blockstream/esplora/blob/master/API.md#get-fee-estimates)*"))
            .json_response::<FeeEstimates>().not_modified(),
    )).api_route("/api/fees/now", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond(&headers, state.mempool(), |q| {
                let (fees, height) = q.fees_now()?;
                Ok(Answer::built(Content::json(&fees)?).at_height(Some(height)))
            }).await
        },
        |op| op.id("get_fees_now").tag(tags::FEES).summary("What to pay now, and how soon each fee rate would get into a block")
            .description(&format!("What to pay for a place in a block now: `within_hour` for the next hour, `within_day` when a day is soon enough, each in sat/vB with how often it was enough lately. `rates` then says what any other fee rate gets.\n\n`within_hour` is just over the rate in the middle of the next block's room, and never under what half of the last 48 blocks took; while less than half a block waits, those 48 alone say it. `within_day` is just over what one in four of those blocks took, so never more. What a block took is the rate its cheapest tenth paid at most. The `Bitview-Height` header is the last of those blocks. Neither is a promise: `in_time` is the share of past minutes, over the last four weeks, at which a block took as little as the price said then, in time, and `minutes_counted` is how many minutes that rests on. Minutes close together share the same blocks: over a single day the share swings by some ten points. When fees climb fast, both miss more often than `in_time` says. `in_time` is null until 1,440 minutes are counted. For the hour these are minutes the server followed the mempool in, so a new server says null for its first day.\n\n`rates` is what a payment of 140 vbytes made now would get, at each of up to a few dozen fee rates, the dearest first: the projected block it would stand in, what is ahead of it, and in how many minutes it should be in a block. A larger payment waits a little longer. `GET /api/tx/{{txid}}/progress` says the same of a payment that already waits; one made now stands behind all who pay the same, one that waits behind half of them.\n\nThe rates are chosen from the mempool. They lie closest together near the front of the queue, where little is ahead, and where the payments at one rate by themselves fill a large stretch of the queue, that rate and the one 0.001 sat/vB above it each have a row. For a rate between two, take the cheaper one's row: it gets that or better. The last is the least the server's node takes.\n\n`minutes` is a range, `early` to `late`, then the `likely` time. It is given for the next three blocks only (`block` 0 to 2), and null there too when the range would be over 6 hours wide. If it is null on the first row, no time can be told for now: the server hasn't followed the mempool for the whole of the last hour, because it has just started or its node stopped answering for a while. `late` is a stricter mark than `within_hour`: a row at that price can say over 60 minutes. `GET /api/tx/{{txid}}/progress` says how often such times were right and where they are weakest.\n\nFor the moment between a new block and the mempool following it, the answer is a 503 with the code `state_updating`: ask again a second later. It is the same until a server just started has its first mempool.\n\n{SILENT}"))
            .json_response::<FeesNow>().not_modified(),
    )).api_route("/api/fees/usual", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_tip(&headers, state.chain(), |q, at| q.usual_fees(at)).await
        },
        |op| op.id("get_usual_fees").tag(tags::FEES).summary("Usual fees by hour and day")
            .description("When it has usually been cheaper to pay for a place in a block, by hour of the day and for Sunday against the other days, in UTC. Each figure is the median, over the blocks found then in the last 8 weeks of whole days, of the low end of what a block took (`tx_effective_fee_rate_low_estimate`, in sat/vB); it changes once a day. The figures rank the hours and aren't rates to pay: of the payments waiting at a block's low end or up to 10% over it, only about 60% were in that block. `GET /api/fees/now` says what to pay now. Usually cheaper, never a promise: on the blocks since 2017, waiting from the afternoon (15:00 to 19:00) for the usually cheapest hour cost 37% less in all, though about one in four who waited paid more, and waiting from the night saved little. The other days are one figure because no order among them has held.")
            .json_response::<UsualFees>().not_modified(),
    ))
}
