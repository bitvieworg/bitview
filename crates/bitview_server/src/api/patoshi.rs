use aide::axum::{ApiRouter, routing::get_with};
use axum::http::HeaderMap;
use bitview_api::PatoshiBlocks;
use bitview_primitives::BlockHashPrefix;

use super::AppState;
use crate::{
    answer::Answer, api::tags, extended::TransformResponseExtended, params::Empty,
    request_state::RequestState,
};

pub(super) fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/api/blocks/patoshi", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond(&headers, state.chain(), |q| {
                let resolved = q.resolve_patoshi_blocks()?;
                let tag = format!("patoshi-{:x}", *BlockHashPrefix::from(&resolved.last_move()));
                let tip = resolved.tip();
                Ok(Answer::json(tag, move |q| q.patoshi_blocks(&resolved)).at_height(Some(tip)))
            }).await
        },
        |op| op.id("get_patoshi_blocks").tag(tags::BLOCKS).summary("Blocks likely mined by Satoshi")
            .description("The blocks `is_patoshi` marks, about 21,000 from 2009 and 2010, by UTC day, with which of their \
                coins have moved, when, and how much never has. It is an estimate: they share one early miner's pattern \
                (Sergio Lerner's 'Patoshi'), often taken to be Satoshi Nakamoto's; the chain shows a way of mining, not \
                who mined. The series `is_patoshi` says how it is read and how far to trust it.\n\n\
                Amounts are in sats. Each block mined `value`, except those in `other_values`; block 0 is there at 0, as \
                its 50 BTC can never be spent. The blocks' amounts less those in `moved` add up to `unmoved`, which is \
                `patoshi_supply` at the latest block.\n\n\
                Beside them, `unmarked_blocks` counts the other blocks up to the last marked one, and \
                `unmarked_unmoved_blocks` those of them whose coins have never moved. Nearly all of the first are other \
                miners'. Of the second, about 1,100 are likely the pattern's own, which the method leaves out (their \
                nonces say how many, not which), so other miners' are nearer 3,800.\n\n\
                The answer changes only when coins of the chain's first 70,000 blocks move: some months never, some days \
                many times. A client that has it gets 304 until then. The `Bitview-Height` header, sent with the 304 \
                too, is the latest block it was checked against. About 136 KB. 404 off mainnet, \
                and until the chain holds block 70,000.")
            .json_response::<PatoshiBlocks>().not_modified().not_found(),
    ))
}
