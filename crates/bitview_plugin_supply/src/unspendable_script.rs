use bitcoin::{
    Script, Transaction,
    consensus::deserialize,
    constants::MAX_SCRIPT_ELEMENT_SIZE,
    opcodes::{Class, ClassifyContext, all::*},
    script::{Instruction, read_scriptbool},
};
use bitview_compute::{Inputs, WRITE_INTERVAL, write_chunks, write_locked};
use bitview_error::Result;
use bitview_plugin::UpdateContext;
use bitview_plugin_indexer::{Indexer, is_unspendable};
use bitview_primitives::{OutputType, Sats};
use tracing::info;
use vecdb::{AnyVec, ReadableVec, VecIndex, WritableVec};

use crate::Vecs;

impl Vecs {
    /// The index keeps where an unknown script's transaction lies, not the script: it's read from the
    /// node's block files, from the first block on at the first start, then at each block that holds
    /// one (6 in 100). Such an output is never spent, so a block only adds to the total before it.
    pub(crate) fn compute_unspendable_script(
        &mut self,
        indexer: &Indexer,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        let scripts = &indexer.vecs().scripts.unknown_script;
        let rows = &indexer.vecs().transactions.row;
        let supply = &mut self.unspendable_script.stored;
        let range = Inputs::new(
            scripts.to_tx_index.version() + rows.version(),
            [&scripts.first_index as &dyn AnyVec],
        )
        .prepare([&mut *supply], indexer.compute_start().height.to_usize(), context.exit())?;
        context.announce("Scripts that can only fail", range.clone());

        let (start, blocks) = (range.start, range.len());
        let mut total = start.checked_sub(1).map_or(Sats::ZERO, |before| {
            supply.collect_one_at(before).expect("prepare keeps the rows before range")
        });
        for chunk in write_chunks(range) {
            let mut firsts = scripts.first_index.collect_range_at(chunk.start, chunk.end + 1);
            firsts.resize(chunk.len() + 1, scripts.to_tx_index.len().into());
            let mut txs = scripts.to_tx_index.collect_range(firsts[0], firsts[chunk.len()]);
            txs.dedup();
            let txs: Vec<_> = txs.into_iter().map(VecIndex::to_usize).collect();
            let places: Vec<_> = rows
                .read_sorted_at(&txs)
                .iter()
                .map(|row| (row.position, *row.total_size as usize))
                .collect();
            // What each unknown script locks for good, in the index's order.
            let mut locked = Vec::new();
            for bytes in indexer.read_tx_bytes_batch(&places)?.iter() {
                for output in deserialize::<Transaction>(bytes)?.output {
                    let script = &output.script_pubkey;
                    if OutputType::from(script) == OutputType::UnknownScript {
                        let counts = !is_unspendable(script) && can_only_fail(script);
                        locked.push(if counts { Sats::from(output.value) } else { Sats::ZERO });
                    }
                }
            }
            debug_assert_eq!(
                locked.len(),
                firsts[chunk.len()].to_usize() - firsts[0].to_usize(),
                "unknown scripts read in blocks {chunk:?}"
            );
            let mut locked = locked.into_iter();
            for block in firsts.windows(2) {
                let scripts = block[1].to_usize() - block[0].to_usize();
                total += locked.by_ref().take(scripts).sum::<Sats>();
                supply.push(total);
            }
            write_locked([&mut *supply], context.exit())?;
            let tenths = |height: usize| (height - start) * 10 / blocks;
            if blocks > WRITE_INTERVAL && tenths(chunk.end) > tenths(chunk.start) {
                info!("Scripts that can only fail: {}%", tenths(chunk.end) * 10);
            }
        }
        Ok(())
    }
}

/// Whether reading a locking script once, without running it, shows that it fails whatever its
/// spender provides (Core's `EvalScript`, today's rules). What only running shows is left out: by
/// block 981,373, 17,104 more outputs with 0.042 BTC in all.
fn can_only_fail(script: &Script) -> bool {
    use Instruction::{Op, PushBytes};
    let (mut open_ifs, mut operations, mut last_two) = (0, 0, [None; 2]);
    for instruction in script.instructions() {
        let Ok(instruction) = instruction else { return true }; // a push cut short
        operations += usize::from(instruction.opcode().is_some_and(|op| op.to_u8() > OP_PUSHNUM_16.to_u8()));
        let fails = match instruction {
            PushBytes(value) => value.len() > MAX_SCRIPT_ELEMENT_SIZE,
            Op(OP_ELSE | OP_ENDIF) if open_ifs == 0 => true,
            Op(OP_ENDIF) => { open_ifs -= 1; false }
            Op(OP_IF | OP_NOTIF) => { open_ifs += 1; false }
            // In an IF that isn't taken, only a disabled opcode still fails.
            Op(op) if open_ifs > 0 => op != OP_INVALIDOPCODE && op.classify(ClassifyContext::Legacy) == Class::IllegalOp,
            // A hash compared with a value of another length.
            Op(OP_EQUALVERIFY) => match last_two {
                [Some(Op(OP_RIPEMD160 | OP_SHA1 | OP_HASH160)), Some(PushBytes(value))] => value.len() != 20,
                [Some(Op(OP_SHA256 | OP_HASH256)), Some(PushBytes(value))] => value.len() != 32,
                _ => false,
            },
            Op(op) => matches!(op.classify(ClassifyContext::Legacy), Class::IllegalOp | Class::ReturnOp),
        };
        if fails || operations > 201 {
            return true;
        }
        last_two = [last_two[1], Some(instruction)];
    }
    open_ifs > 0 || matches!(last_two[1], Some(PushBytes(value)) if !read_scriptbool(value.as_bytes()))
}
