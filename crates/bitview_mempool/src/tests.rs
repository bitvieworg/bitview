use std::sync::Arc;

use bitcoin::hashes::Hash;
use bitcoin::{ScriptBuf, Witness};
use bitview_cpfp::Cluster;
use bitview_primitives::{BlockHash, Chain, CpfpClusterTxIndex, FeeRate, MempoolEntryInfo, Sats, SigOps, Timestamp, Transaction, TxIn, TxOut, TxStatus, Txid, VSize, Vout, Weight};
use bitview_api::MempoolTxSummary;
use rapidhash::{RapidHashMap, RapidHashSet};
use serde_json::{Value, to_value};
use smallvec::SmallVec;

use crate::{
    MempoolBlockSource, Mined, Pooled, ReadOnlyState, State,
    snapshot::Rebuilder,
    snapshot::{
        SnapTx, Snapshot, TxIndex,
        builder::{ChunkCache, TxidIndex},
        cluster,
        partition::{Chunks, partition},
    },
    state::TxEntry,
    state::{Ancestry, Block},
    steps::TxRemoval,
    steps::{Confirmed, applier, preparer, prevouts},
    stores::{TxGraveyard, TxStore, Upkeep, tx_store::TxRecord},
};

/// Random pools (chains, fans, sigop-heavy transactions), the last transaction a chunk no block
/// can hold unless the pool fits: each member once, after its parents, every block but the last within Core's budgets, the oversized
/// chunk in the last, which then holds more than a block, and packing ends whatever is left (a
/// remainder of the oversized chunk alone included).
#[test]
fn projected_blocks_follow_dependencies_and_budgets() {
    for (n, fits) in [(30_000, false), (60, false), (60, true), (1, false)] {
        let mut txs = pool(n);
        if fits {
            let last = &mut txs[n - 1];
            last.weight = Weight::from(1_000u64);
            last.vsize = VSize::from(last.weight);
        }
        let projection = partition(&txs, &chunks(&txs), 7, &mut ChunkCache::default());
        let blocks = &projection.blocks;
        assert!(blocks.len() <= 7);
        assert_eq!(
            projection.overflow, !fits,
            "the last block holds more than a block"
        );
        let mut placed = vec![false; n];
        for (b, block) in blocks.iter().enumerate() {
            let (mut weight, mut sigops) = (Weight::default(), SigOps::ZERO);
            for &(m, _) in block {
                let t = &txs[m.as_usize()];
                assert!(!placed[m.as_usize()], "a transaction in two blocks");
                assert!(
                    t.parents.iter().all(|p| placed[p.as_usize()]),
                    "before a parent"
                );
                placed[m.as_usize()] = true;
                weight += t.weight;
                sigops += t.sigops;
            }
            if b + 1 < blocks.len() {
                assert!(weight < Weight::from(3_992_000u64) && sigops < SigOps::new(79_600));
            }
        }
        assert!(placed.iter().all(|&p| p), "a transaction left out");
        let last = blocks.last().expect("blocks");
        let oversized = last.iter().any(|&(m, _)| m.as_usize() == n - 1);
        assert!(fits || oversized, "the oversized chunk waits for the last");
    }
}

/// `n` transactions, each parent earlier than its children; the last one oversized.
fn pool(n: usize) -> Vec<SnapTx> {
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let mut next = |bound: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % bound
    };
    let mut txs: Vec<SnapTx> = (0..n)
        .map(|i| {
            let mut bytes = [0u8; 32];
            bytes[..8].copy_from_slice(&next(u64::MAX).to_le_bytes());
            let weight = Weight::from(400 + next(4_000));
            let sigops = SigOps::new(if next(50) == 0 { 2_000 } else { next(8) });
            let mut parents: SmallVec<[TxIndex; 2]> = SmallVec::new();
            if i > 0 && next(3) == 0 {
                parents.push(TxIndex::from(i - 1 - next(i.min(20) as u64) as usize));
            }
            let fee = Sats::from(next(40_000));
            SnapTx {
                txid: Txid::from(bitcoin::Txid::from_byte_array(bytes)),
                fee,
                modified: u64::from(fee) as i64,
                vsize: sigops.adjust_vsize(VSize::from(weight)),
                weight,
                size: 0,
                sigops,
                chunk_rate: FeeRate::default(),
                parents,
                children: SmallVec::new(),
            }
        })
        .collect();
    let last = &mut txs[n - 1];
    last.weight = Weight::from(3_995_000u64);
    last.vsize = VSize::from(last.weight);
    last.fee = Sats::from(100_000_000u64);
    last.modified = 100_000_000;
    for i in 0..n {
        for p in txs[i].parents.clone() {
            txs[p.as_usize()].children.push(TxIndex::from(i));
        }
    }
    txs
}

/// A CPFP answer read from the snapshot's linearization is the one a fresh linearization gives:
/// the same cluster, chunks and effective rate, for every member of random pools.
#[test]
fn cpfp_answers_match_a_fresh_linearization() {
    let txs = pool(2_000);
    let snapshot = Snapshot::build(
        txs.clone(),
        &[Vec::new()],
        TxidIndex::default(),
        chunks(&txs),
        FeeRate::default(),
    );
    for i in 0..txs.len() {
        let seed = TxIndex::from(i);
        let ours = snapshot.cpfp_info_at(seed);
        let mut graph = Cluster::default();
        let members = cluster::load(&txs, &cluster::walk(&txs, seed), &mut graph);
        let local = members.iter().position(|&m| m == seed).unwrap() as u32;
        let (cluster, rate) = graph.project(CpfpClusterTxIndex::from(local), |l| {
            let t = &txs[members[l].as_usize()];
            (t.txid, t.weight)
        });
        assert_eq!(
            to_value(&ours.cluster).unwrap(),
            to_value(&cluster).unwrap()
        );
        assert_eq!(ours.effective_fee_per_vsize, rate);
    }
}

/// Every component's chunks, as the snapshot builds them.
fn chunks(txs: &[SnapTx]) -> Chunks {
    let mut chunks = Chunks::default();
    let mut visited = vec![false; txs.len()];
    let mut graph = Cluster::default();
    for seed in 0..txs.len() {
        if visited[seed] {
            continue;
        }
        let component = cluster::walk(txs, TxIndex::from(seed));
        for m in &component {
            visited[m.as_usize()] = true;
        }
        let order = cluster::load(txs, &component, &mut graph);
        graph.linearize(|local, _| {
            let members = local.iter().map(|&l| order[u32::from(l) as usize]);
            chunks.push_chunk(members.clone(), cluster::paid_rate(txs, members));
        });
        chunks.end_component();
    }
    chunks
}

/// Served blocks through publication: block 0 and the projection's, but the dump, past the
/// projection; an unchanged block keeps its hash; a capture keeps its own bodies; a diff knows no
/// other block's hash, and forgets copies history evicted.
#[test]
fn served_blocks_publish_and_diff() {
    let (a, b, c, d, e) = (body(1), body(2), body(3), body(4), body(5));
    let mut state = ReadOnlyState::default();
    state.publish_projection(snapshot(&[&[&a], &[&b, &c, &d], &[&e]], 1));
    let (block0, since) = (served(&state, 0).hash(), served(&state, 1).hash());
    assert!(state.mempool_block_source(2).unwrap().is_none(), "the dump");
    assert!(
        state.mempool_block_source(3).unwrap().is_none(),
        "past the projection"
    );

    let captured = served(&state, 1);
    // c's body changes under its txid (a prevout filled), d leaves block 1, e joins it.
    let c2 = Arc::new(Transaction {
        fee: c.fee + Sats::from(1u64),
        ..(*c).clone()
    });
    state.publish_projection(snapshot(&[&[&a], &[&b, &c2, &e]], 1));
    assert_eq!(
        served(&state, 0).hash(),
        block0,
        "an unchanged block keeps its hash"
    );
    let built: Value = serde_json::from_slice(&captured.json()).unwrap();
    assert_eq!(
        built["hash"],
        to_value(since).unwrap(),
        "a capture outlives newer publications"
    );
    let bodies: Vec<&Value> = built["transactions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tx| &tx["fee"])
        .collect();
    let txids: Vec<&Value> = built["transactions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tx| &tx["txid"])
        .collect();
    let id = |tx: &Arc<Transaction>| to_value(tx.txid).unwrap();
    assert_eq!(
        txids,
        [&id(&b), &id(&c), &id(&d)],
        "its own bodies, in its order"
    );
    assert_eq!(
        *bodies[1],
        to_value(c.fee).unwrap(),
        "c's body as it was then"
    );
    assert_ne!(served(&state, 1).hash(), since);
    // A copy history doesn't hold diffs from no copy, said by `since` "0": every transaction
    // new, nothing removed.
    let from_nothing = |state: &ReadOnlyState, index| {
        let diff = to_value(
            state
                .resolve_mempool_block_diff(served(state, index), since)
                .build(),
        )
        .unwrap();
        diff["order"]
            .as_array()
            .unwrap()
            .iter()
            .all(Value::is_object)
            && diff["removed"] == serde_json::json!([])
            && diff["since"] == "0"
    };
    assert!(
        from_nothing(&state, 0),
        "block 1's hash is no copy of block 0"
    );

    // Past the history's bound (block 0 unchanged, each block 1 another pair of bodies).
    for first in 100..140 {
        for second in 140..170 {
            let block = [&body(first), &body(second)];
            state.publish_projection(snapshot(&[&[&a], &block], 1));
        }
    }
    assert!(from_nothing(&state, 1), "evicted");
}

/// An address's pending view, through ingestion, prevout fills and a publication: a transaction
/// folds in as far as it is known (h's output at once, its input once resolved, and its child hc
/// whole, h's output being pooled); behind the reader, the pool goes without what the newer
/// blocks mined (m), conflicted (c) or what descends from a conflicted one (d), while a mined
/// one's child (k) and the unrelated (u) stay pending; past a reorg that left the pool's tip,
/// without what's in limbo (h and hc, spending from what only the left block mined).
#[test]
fn pending_views_settle_what_newer_blocks_mined_or_conflicted() {
    Chain::MAIN.activate().unwrap();
    let script = ScriptBuf::new_p2wpkh(&bitcoin::WPubkeyHash::from_byte_array([7; 20]));
    let raw = |spends: bitcoin::OutPoint, sats: u64| bitcoin::Transaction {
        version: bitcoin::transaction::Version::TWO,
        lock_time: bitcoin::absolute::LockTime::ZERO,
        input: vec![bitcoin::TxIn {
            previous_output: spends,
            script_sig: ScriptBuf::new(),
            sequence: bitcoin::Sequence::MAX,
            witness: Witness::new(),
        }],
        output: vec![bitcoin::TxOut {
            value: bitcoin::Amount::from_sat(sats),
            script_pubkey: script.clone(),
        }],
    };
    let confirmed =
        |seed: u8| bitcoin::OutPoint::new(bitcoin::Txid::from_byte_array([seed; 32]), 0);
    let m = raw(confirmed(80), 1_000);
    let k = raw(bitcoin::OutPoint::new(m.compute_txid(), 0), 600);
    let c = raw(confirmed(81), 700);
    let d = raw(bitcoin::OutPoint::new(c.compute_txid(), 0), 300);
    let u = raw(confirmed(82), 200);
    // Its prevout resolves late; its child's (h's output) at once. Both pay another address.
    let other_script = ScriptBuf::new_p2wpkh(&bitcoin::WPubkeyHash::from_byte_array([8; 20]));
    let mut h = raw(confirmed(83), 50);
    h.output[0].script_pubkey = other_script.clone();
    let mut hc = raw(bitcoin::OutPoint::new(h.compute_txid(), 0), 25);
    hc.output[0].script_pubkey = other_script.clone();
    let txs = [&m, &k, &c, &d, &u, &h, &hc];
    let id = |tx: &bitcoin::Transaction| Txid::from(tx.compute_txid());
    let mut state = State::default();
    let new: Vec<_> = txs
        .iter()
        .map(|&tx| {
            let info = MempoolEntryInfo {
                txid: id(tx),
                wtxid: tx.compute_wtxid(),
                vsize: VSize::from(Weight::from(tx.weight())),
                weight: Weight::from(tx.weight()),
                fee: Sats::from(1_000u64),
                first_seen: Timestamp::now(),
            };
            (info, tx.clone())
        })
        .collect();
    let diff = preparer::prepare(&[], new, &Confirmed::default(), &state);
    applier::apply(
        &mut state,
        &Snapshot::default(),
        diff,
        &Confirmed::default(),
        &RapidHashSet::default(),
    );
    let funding = TxOut::from((script.clone(), Sats::from(5_000u64)));
    let addr = funding.addr_bytes().unwrap();
    prevouts::fill(&mut state, |holes: &[(Txid, Vout)]| {
        holes
            .iter()
            .filter(|(txid, _)| *txid != Txid::from(confirmed(83).txid))
            .map(|&hole| (hole, funding.clone()))
            .collect::<RapidHashMap<_, _>>()
    });
    let mut rebuilder = Rebuilder::default();
    let tip = BlockHash::default();
    let hash = |seed: u8| BlockHash::from(bitcoin::BlockHash::from_byte_array([seed; 32]));
    // The tip's block mined what h spends, after its coinbase.
    let spent_by_h = Txid::from(confirmed(83).txid);
    let tip_block = Block {
        hash: tip,
        txids: Arc::from([txid(9), spent_by_h]),
    };
    state
        .ancestry
        .follow(tip, &[Block::unread(hash(4)), tip_block]);
    let mut publish = |state: &State, previous: &ReadOnlyState| {
        rebuilder.tick(state, FeeRate::default(), &[]);
        previous
            .updated(state, tip, rebuilder.snapshot().clone(), |_| None)
            .expect("published")
    };
    let read = publish(&state, &ReadOnlyState::default());

    let at = read.view_at(&tip).unwrap();
    let stats = read.addr_stats(&addr, &at).unwrap();
    // h's input isn't known yet; each confirmed input spends one of the address's outputs.
    assert_eq!(stats.tx_count, 5);
    assert_eq!(u64::from(stats.funded_txo_sum), 2_800);
    assert_eq!(u64::from(stats.spent_txo_sum), 3 * 5_000 + 1_000 + 700);
    assert!(
        !read.addr_has_tx(&addr, &id(&h), &at).unwrap(),
        "what it spends isn't known yet"
    );
    let other = TxOut::from((other_script.clone(), Sats::ZERO))
        .addr_bytes()
        .unwrap();
    let stats = read.addr_stats(&other, &at).unwrap();
    assert_eq!(stats.tx_count, 2, "h's output, and hc spending it");
    assert_eq!(u64::from(stats.funded_txo_sum), 50 + 25);
    assert_eq!(u64::from(stats.spent_txo_sum), 50);

    // Past the pool's tip: a block mined m and spent c's input in another transaction.
    let conflict = id(&raw(confirmed(81), 1));
    let to_spend = |outpoint: bitcoin::OutPoint| (Txid::from(outpoint.txid), Vout::from(0usize));
    let reader = BlockHash::from(bitcoin::BlockHash::from_byte_array([2; 32]));
    let mined = |pooled: Pooled<'_>| -> bitview_error::Result<_> {
        let spends = [
            (to_spend(confirmed(80)), id(&m)),
            (to_spend(confirmed(81)), conflict),
        ];
        Ok(Mined {
            txids: spends.iter().map(|(_, spender)| *spender).collect(),
            unpooled_spends: spends
                .iter()
                .filter(|(_, spender)| !pooled.contains(spender))
                .map(|(outpoint, _)| *outpoint)
                .collect(),
        })
    };
    let behind = read.view_behind(reader, 0, mined).unwrap();
    let again = read
        .view_behind(reader, 0, |_| -> bitview_error::Result<Mined> {
            panic!("read once for the moment")
        })
        .unwrap();
    assert!(
        Arc::ptr_eq(&again, &behind),
        "one view for every read of that moment"
    );
    let stats = read.addr_stats(&addr, &behind).unwrap();
    assert_eq!(stats.tx_count, 2, "k and u");
    assert_eq!(u64::from(stats.funded_txo_sum), 800);
    assert_eq!(
        u64::from(stats.spent_txo_sum),
        1_000 + 5_000,
        "m's output, u's input"
    );
    let page: RapidHashSet<Txid> = read
        .addr_txs(&addr, None, 10, &behind)
        .unwrap()
        .iter()
        .map(|published| published.tx.txid)
        .collect();
    assert_eq!(page, [id(&k), id(&u)].into_iter().collect());
    for (tx, pending) in [
        (&m, false),
        (&k, true),
        (&c, false),
        (&d, false),
        (&u, true),
    ] {
        assert_eq!(read.is_pending(&id(tx), &behind).unwrap(), pending);
    }
    let utxos = read.addr_pending_utxos(&addr, usize::MAX, &behind).unwrap();
    assert_eq!(utxos.created.len(), 2, "k's and u's outputs");
    let mut spends = utxos.spends();
    assert!(spends.spent(&id(&m), Vout::from(0usize)));
    assert_ne!(
        spends.token(),
        utxos.token,
        "the spenders met are part of the token"
    );
    assert!(
        read.view_at(&BlockHash::from(bitcoin::BlockHash::from_byte_array(
            [1; 32]
        )))
        .is_err(),
        "another tip"
    );
    // Past a reorg that left the pool's tip block: what only it mined (its coinbase aside) and
    // what the pool holds spending from it (h, and hc from h) are in limbo, out of the view.
    let none = |_: Pooled<'_>| -> bitview_error::Result<_> {
        Ok(Mined {
            txids: Vec::new(),
            unpooled_spends: Vec::new(),
        })
    };
    let forked = read.view_behind(hash(3), 1, none).unwrap();
    for (txid, limbo) in [
        (spent_by_h, true),
        (id(&h), true),
        (id(&hc), true),
        (txid(9), false),
        (id(&u), false),
    ] {
        assert_eq!(forked.in_limbo(&txid), limbo);
    }
    assert!(!read.is_pending(&id(&hc), &forked).unwrap());
    assert!(read.is_pending(&id(&u), &forked).unwrap());
    // The ancestry: back to the fork after a reorg, to the fork itself when one only shortened
    // the chain.
    let mut ancestry = Ancestry::default();
    ancestry.follow(hash(2), &[1, 2].map(|seed| Block::unread(hash(seed))));
    ancestry.follow(hash(5), &[1, 5].map(|seed| Block::unread(hash(seed))));
    assert_eq!(
        ancestry.blocks(),
        [1, 5].map(|seed| Block::unread(hash(seed)))
    );
    ancestry.follow(hash(1), &[Block::unread(hash(1))]);
    assert_eq!(ancestry.blocks(), [Block::unread(hash(1))]);

    prevouts::fill(&mut state, |holes: &[(Txid, Vout)]| {
        holes
            .iter()
            .map(|&hole| (hole, funding.clone()))
            .collect::<RapidHashMap<_, _>>()
    });
    let read = publish(&state, &read);
    let at = read.view_at(&tip).unwrap();
    let stats = read.addr_stats(&addr, &at).unwrap();
    assert_eq!(stats.tx_count, 6, "h spends one of its outputs");
    assert_eq!(u64::from(stats.spent_txo_sum), 4 * 5_000 + 1_000 + 700);
    assert!(read.addr_has_tx(&addr, &id(&h), &at).unwrap());
    // Pages: newest first, a cursor continuing after itself, ending past the oldest.
    let page = |after: Option<&Txid>, limit| -> Vec<Txid> {
        read.addr_txs(&addr, after, limit, &at)
            .unwrap()
            .iter()
            .map(|published| published.tx.txid)
            .collect()
    };
    let all = page(None, 10);
    assert_eq!(all.len(), 6);
    let (first, second) = (page(None, 2), page(Some(&all[1]), 10));
    assert_eq!(first, all[..2]);
    assert_eq!(second, all[2..]);
    assert!(page(Some(&all[5]), 10).is_empty());
}

/// The graveyard saved and read back: every tombstone, its removal (a replacement's link
/// included), body, prevouts, entry and chunk rate; a file that doesn't read is set aside, and
/// nothing is read in its place.
#[test]
fn graveyard_outlives_a_restart() {
    Chain::MAIN.activate().unwrap();
    use crate::stores::tx_graveyard::GraveyardFile;
    let dir = std::env::temp_dir().join(format!("bitview-graveyard-{}", std::process::id()));
    let file = GraveyardFile::new(dir.join("graveyard"));
    let script = ScriptBuf::new_p2wpkh(&bitcoin::WPubkeyHash::from_byte_array([3; 20]));
    // A body as the preparer builds one: weight, size and fee its entry's, sigops counted.
    let body = |seed: u8| {
        let mut tx = (*body(seed)).clone();
        tx.input = vec![TxIn {
            txid: txid(90 + seed),
            vout: Vout::from(0usize),
            prevout: Some(TxOut::from((script.clone(), Sats::from(5_000u64)))),
            script_sig: ScriptBuf::new(),
            witness: Witness::new(),
            is_coinbase: false,
            sequence: 0xffff_fffd,
        }];
        tx.output = vec![TxOut::from((script.clone(), Sats::from(4_000u64)))];
        let raw = bitcoin::Transaction::from(&tx);
        tx.txid = Txid::from(raw.compute_txid());
        tx.total_size = raw.total_size();
        tx.weight = Weight::from(raw.weight());
        tx.fee = Sats::from(1_000u64);
        tx.refresh_sigops();
        (tx, raw)
    };
    let replacer = body(2).0.txid;
    // 4 was replaced by 5, pending when saved: its tree's head goes with it.
    let (head, head_raw) = body(5);
    let (mut graveyard, mut upkeep) = (TxGraveyard::default(), Upkeep::default());
    let mut buried = Vec::new();
    for (seed, removal) in [
        (
            1,
            TxRemoval::Replaced {
                by: replacer,
                direct: true,
            },
        ),
        (2, TxRemoval::Mined),
        (3, TxRemoval::Vanished),
        (
            4,
            TxRemoval::Replaced {
                by: head.txid,
                direct: true,
            },
        ),
    ] {
        let (tx, raw) = body(seed);
        let info = MempoolEntryInfo {
            txid: tx.txid,
            wtxid: raw.compute_wtxid(),
            vsize: VSize::from(tx.weight),
            weight: tx.weight,
            fee: tx.fee,
            first_seen: Timestamp::from(1_700_000_000usize + usize::from(seed)),
        };
        buried.push(tx.txid);
        let record = TxRecord::new(
            Arc::new(tx),
            TxEntry::new(&info, raw.total_size() as u64, true),
        );
        graveyard.bury(
            record,
            FeeRate::from_milli(1_234 * u64::from(seed)),
            removal,
            &mut upkeep,
        );
    }
    graveyard.set_confirmed_tip(
        BlockHash::from(bitcoin::BlockHash::from_byte_array([5; 32])),
        &mut upkeep,
    );
    let head_info = MempoolEntryInfo {
        txid: head.txid,
        wtxid: head_raw.compute_wtxid(),
        vsize: VSize::from(head.weight),
        weight: head.weight,
        fee: head.fee,
        first_seen: Timestamp::from(1_700_000_005usize),
    };
    let head = TxRecord::new(
        Arc::new(head),
        TxEntry::new(&head_info, head_raw.total_size() as u64, true),
    );
    let head_rate = FeeRate::from_milli(7_777);
    let pending = |txid: &Txid| (*txid == head.entry.txid).then_some((&head, head_rate));
    let taken = std::time::Instant::now();
    file.save(&graveyard, pending, None, taken).unwrap();
    let (loaded, pool) = file.load();
    assert!(pool.is_empty(), "a periodic save carries no pool");
    for txid in &buried {
        let (original, back) = (graveyard.get(txid).unwrap(), loaded.get(txid).unwrap());
        assert_eq!(
            format!("{:?}", back.removal),
            format!("{:?}", original.removal)
        );
        assert_eq!(back.chunk_rate, original.chunk_rate);
        assert_eq!(
            back.record.entry.first_seen,
            original.record.entry.first_seen
        );
        assert_eq!(back.record.entry.wtxid, original.record.entry.wtxid);
        assert!(back.record.entry.rbf);
        assert_eq!(
            back.record.digest, original.record.digest,
            "the same body, prevouts too"
        );
        assert_eq!(
            back.removed_at, original.removed_at,
            "buried when it was, however long ago"
        );
        assert!(
            back.removed_at <= loaded.confirmed_at().unwrap(),
            "buried before it was told"
        );
    }
    assert!(
        loaded.consistent(&Upkeep::of(&loaded)),
        "its bookkeeping rebuilt"
    );
    assert_eq!(
        loaded
            .predecessors_of(&replacer)
            .map(|(txid, _)| *txid)
            .collect::<Vec<_>>(),
        [buried[0]],
        "the replacement's link"
    );
    assert_eq!(
        loaded.confirmed_tip(),
        graveyard.confirmed_tip(),
        "the tip its blocks were told"
    );
    let restored_head = loaded.get(&head.entry.txid).expect("the pending head");
    assert!(matches!(restored_head.removal, TxRemoval::Vanished));
    assert_eq!(restored_head.chunk_rate, head_rate);
    assert_eq!(restored_head.record.entry.first_seen, head.entry.first_seen);
    assert_eq!(
        loaded
            .predecessors_of(&head.entry.txid)
            .map(|(txid, _)| *txid)
            .collect::<Vec<_>>(),
        [buried[3]]
    );
    assert_eq!(file.saved_revision(), Some(graveyard.revision()));
    // A clean shutdown's save of the same publication carries the pool, the head pending in it:
    // a restore puts it back, its tombstone exhumed.
    let mut txs = TxStore::default();
    txs.insert(head.tx.clone(), head.entry.clone());
    file.save(&graveyard, pending, Some(&txs.read_only_clone()), taken)
        .unwrap();
    let (loaded, pool) = file.load();
    assert_eq!(pool.len(), 1);
    assert_eq!(pool[0].digest, head.digest, "the same body, prevouts too");
    let state = State::restored(loaded, pool);
    assert!(state.txs.contains(&head.entry.txid));
    assert!(state.graveyard.get(&head.entry.txid).is_none(), "exhumed");
    assert_eq!(state.info.count, 1);
    // No periodic save goes over the shutdown's, even of a later publication.
    file.save(
        &graveyard,
        pending,
        None,
        taken + std::time::Duration::from_secs(1),
    )
    .unwrap();
    assert_eq!(file.load().1.len(), 1, "the shutdown's pool kept");
    // Corrupt: set aside, an empty graveyard instead.
    std::fs::write(file.path(), b"not a graveyard").unwrap();
    assert_eq!(file.load().0.replacements_recent_first().count(), 0);
    assert!(file.path().with_extension("unread").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

fn served(state: &ReadOnlyState, index: usize) -> MempoolBlockSource {
    state.mempool_block_source(index).unwrap().expect("served")
}

/// A snapshot projecting `blocks` (block 0 first), block 0 and the `later` blocks after it served.
fn snapshot(blocks: &[&[&Arc<Transaction>]], later: usize) -> Arc<Snapshot> {
    let mut txs: Vec<SnapTx> = Vec::new();
    let indexed: Vec<Vec<(TxIndex, FeeRate)>> = blocks
        .iter()
        .map(|block| {
            block
                .iter()
                .map(|tx| {
                    let rate = FeeRate::from((tx.fee, tx.weight));
                    txs.push(SnapTx {
                        txid: tx.txid,
                        fee: tx.fee,
                        modified: u64::from(tx.fee) as i64,
                        vsize: VSize::from(tx.weight),
                        weight: tx.weight,
                        size: tx.total_size as u64,
                        sigops: tx.total_sigop_cost,
                        chunk_rate: rate,
                        parents: SmallVec::new(),
                        children: SmallVec::new(),
                    });
                    (TxIndex::from(txs.len() - 1), rate)
                })
                .collect()
        })
        .collect();
    let mut snapshot = Snapshot::build(
        txs,
        &indexed,
        TxidIndex::default(),
        Chunks::default(),
        FeeRate::default(),
    );
    let bodies = blocks[..=later]
        .iter()
        .map(|block| {
            block
                .iter()
                .map(|&tx| (tx.clone(), TxRecord::digest_of(tx)))
                .unzip()
        })
        .collect();
    snapshot.set_served(bodies, 0, &[]);
    Arc::new(snapshot)
}

fn txid(seed: u8) -> Txid {
    Txid::from(bitcoin::Txid::from_byte_array([seed; 32]))
}

/// A bare unconfirmed transaction, its txid and fee from `seed`.
fn body(seed: u8) -> Arc<Transaction> {
    Arc::new(Transaction {
        index: None,
        txid: txid(seed),
        version: bitcoin::transaction::Version::TWO.into(),
        lock_time: bitcoin::absolute::LockTime::ZERO.into(),
        input: Vec::new(),
        output: Vec::new(),
        total_size: 100,
        weight: Weight::from(400u64),
        total_sigop_cost: SigOps::ZERO,
        fee: Sats::from(1_000 * u64::from(seed)),
        status: TxStatus::UNCONFIRMED,
    })
}

/// Identical arrays use the same wire representation as separate equal arrays; empty blocks
/// keep an empty order. Applying general diffs reconstructs changed bodies and order exactly.
#[test]
fn block_diff_reconstructs_current_bodies() {
    let (a, b, c) = (body(1), body(2), body(3));
    let changed = Arc::new(Transaction {
        fee: Sats::from(7u64),
        ..(*b).clone()
    });
    let light = |tx: &Arc<Transaction>| to_value(MempoolTxSummary::from(&**tx)).unwrap();
    let cases: Vec<Vec<Arc<Transaction>>> = vec![
        vec![],
        vec![a.clone()],
        vec![a.clone(), b.clone(), c.clone()],
        vec![c.clone(), a.clone(), b.clone()],
        vec![a.clone(), changed],
        vec![c.clone()],
        vec![b.clone(), c.clone(), body(4)],
    ];
    for prior in &cases {
        let prior_refs: Vec<_> = prior.iter().collect();
        for current in &cases {
            let current_refs: Vec<_> = current.iter().collect();
            let mut state = ReadOnlyState::default();
            state.publish_projection(snapshot(&[&prior_refs], 0));
            let since = served(&state, 0).hash();
            state.publish_projection(snapshot(&[&current_refs], 0));
            let source = served(&state, 0);
            let bytes = serde_json::to_vec(
                &state
                    .resolve_mempool_block_diff(source.clone(), since)
                    .build(),
            )
            .unwrap();
            let diff: Value = serde_json::from_slice(&bytes).unwrap();
            let mut rebuilt = Vec::new();
            // Equal hashes deduplicate history to its latest body array.
            let base = if since == source.hash() {
                current
            } else {
                prior
            };
            for entry in diff["order"].as_array().unwrap() {
                if let Some(run) = entry.as_array() {
                    let from = run[0].as_u64().unwrap() as usize;
                    let len = run[1].as_u64().unwrap() as usize;
                    rebuilt.extend(base[from..from + len].iter().map(light));
                } else {
                    rebuilt.push(entry.clone());
                }
            }
            assert_eq!(rebuilt, current.iter().map(light).collect::<Vec<_>>());
            let full: Value = serde_json::from_slice(&source.json()).unwrap();
            assert_eq!(diff["stats"], full["stats"]);
            let expected_removed: Vec<_> = base
                .iter()
                .filter(|old| !current.iter().any(|tx| tx.txid == old.txid))
                .map(|tx| to_value(tx.txid).unwrap())
                .collect();
            assert_eq!(diff["removed"], to_value(expected_removed).unwrap());
            if since == source.hash() {
                // Resolve the old source against a separately built equal body array in history:
                // same bytes through the general algorithm instead of the pointer shortcut.
                state.publish_projection(snapshot(&[&current_refs], 0));
                let general = state.resolve_mempool_block_diff(source, since).build();
                assert_eq!(bytes, serde_json::to_vec(&general).unwrap());
                assert_eq!(
                    diff["order"],
                    if current.is_empty() {
                        serde_json::json!([])
                    } else {
                        serde_json::json!([[0, current.len()]])
                    }
                );
            }
        }
    }
}

/// At every boundary, compare the incremental residual operation to a pool physically rebuilt
/// from survivors. This reference uses no old component identities, edges, chunk sums or ties.
#[test]
fn successive_blocks_match_fresh_surviving_pools() {
    for round in 0..120 {
        let mut txs = pool(30 + round % 10);
        for (i, tx) in txs.iter_mut().enumerate() {
            tx.weight = Weight::from(100_000 + ((i * 389_173 + round * 1_973) % 1_700_000) as u64);
            tx.vsize = VSize::from(tx.weight);
            tx.sigops = SigOps::new(if i % 9 == 0 { 30_000 } else { 0 });
            // Equal-rate runs, promoted and below-floor chunks across chains/fans/diamonds.
            tx.modified = match (i + round) % 7 {
                0 => -10_000,
                1 => 0,
                2..=4 => u64::from(tx.sigops.adjust_weight(tx.weight)) as i64,
                _ => i as i64 * 1_000_000,
            };
        }
        let mut consumed = vec![false; txs.len()];
        let slots = if round % 2 == 0 { 8 } else { 7 };
        let projected = partition(&txs, &chunks(&txs), slots, &mut ChunkCache::default());
        assert!(projected.blocks.len() <= slots);
        for (block_index, block) in projected.blocks.iter().enumerate() {
            let survivors: Vec<usize> = (0..txs.len()).filter(|&i| !consumed[i]).collect();
            let mut remap = vec![usize::MAX; txs.len()];
            for (local, &old) in survivors.iter().enumerate() {
                remap[old] = local;
            }
            let fresh: Vec<SnapTx> = survivors
                .iter()
                .map(|&old| {
                    let mut tx = txs[old].clone();
                    tx.parents = tx
                        .parents
                        .iter()
                        .filter(|p| !consumed[p.as_usize()])
                        .map(|p| TxIndex::from(remap[p.as_usize()]))
                        .collect();
                    tx.children = tx
                        .children
                        .iter()
                        .filter(|c| !consumed[c.as_usize()])
                        .map(|c| TxIndex::from(remap[c.as_usize()]))
                        .collect();
                    tx
                })
                .collect();
            let reference = partition(
                &fresh,
                &chunks(&fresh),
                slots - block_index,
                &mut ChunkCache::default(),
            );
            let expected: Vec<(Txid, FeeRate)> = reference.blocks[0]
                .iter()
                .map(|&(m, r)| (fresh[m.as_usize()].txid, r))
                .collect();
            let actual: Vec<(Txid, FeeRate)> = block
                .iter()
                .map(|&(m, r)| (txs[m.as_usize()].txid, r))
                .collect();
            assert_eq!(actual, expected, "round {round}, block {block_index}");
            for &(member, _) in block {
                assert!(!consumed[member.as_usize()]);
                consumed[member.as_usize()] = true;
            }
        }
        assert!(consumed.into_iter().all(|c| c));
    }
}
