use super::super::{Params, analyze, index::Index};
use super::*;
use crate::testutil::scratch;
use std::path::{Path, PathBuf};

fn seeded(tag: &str) -> PathBuf {
    let root = scratch(tag);
    std::fs::write(root.join("a.rs"), "fn a() { let x = 1; }\n").unwrap();
    std::fs::write(root.join("b.rs"), "fn b() { let y = 2; }\n").unwrap();
    root
}

fn open(root: &Path) -> Index {
    Index::open(&root.join(".ce/index.db"), Params::default()).unwrap()
}

/// The slot key the shipped filter reads on `root`, its index open.
fn shipped_slot(root: &Path) -> (Index, i64, Filter) {
    let f = Filter {
        min_tokens: Params::default().guarantee(),
        min_distinct: crate::dedup::pairs::default_min_distinct(),
    };
    let idx = open(root);
    let d = digest(idx.raw()).unwrap();
    (idx, d, f)
}

/// The real pipeline answers on `root` (nothing shared), and the
/// scratch root goes.
fn recomputes_nothing(root: &Path, why: &str) {
    let (found, _) = analyze(root, None, None, None).unwrap();
    assert!(found.blocks.is_empty(), "{why}");
    let _ = std::fs::remove_dir_all(root);
}

fn poison() -> Blocks {
    Blocks {
        blocks: vec![crate::dedup::pairs::Block {
            a_file: "poison.rs".into(),
            a_start: 1,
            a_end: 2,
            b_file: "poison.rs".into(),
            b_start: 3,
            b_end: 4,
            tokens: 99,
            distinct: 99,
            a_tok: 0,
            b_tok: 0,
        }],
        groups: Vec::new(),
        hot_chained: 0,
        stale_skipped: 0,
        low_diversity_suppressed: 0,
        distincts: Vec::new(),
    }
}

/// The decisive counterfactual pair: a poisoned slot under the
/// CURRENT digest comes back verbatim (so the hit path really
/// serves the cache, not a recompute that happens to agree), and
/// one content change makes the real pipeline run again.
#[test]
fn the_hit_path_serves_the_slot_and_a_content_move_invalidates_it() {
    let root = seeded("rescache-poison");
    let (found, _) = analyze(&root, None, None, None).unwrap();
    assert!(found.blocks.is_empty(), "two tiny files share nothing");
    let (idx, d, f) = shipped_slot(&root);
    store(idx.raw(), d, f, &poison()).unwrap();
    drop(idx);
    let (served, _) = analyze(&root, None, None, None).unwrap();
    assert_eq!(served.blocks.len(), 1, "the poisoned slot must be served");
    assert_eq!(served.blocks[0].a_file, "poison.rs");
    std::fs::write(root.join("a.rs"), "fn a() { let x = 3; }\n").unwrap();
    recomputes_nothing(&root, "a moved digest recomputes");
}

/// A run that recomputed must leave the slot describing ITS
/// result — the store rides every miss, which is the invariant
/// the poison test's third act depends on.
#[test]
fn keys_partition_by_digest_and_by_filter() {
    let root = seeded("rescache-keys");
    analyze(&root, None, None, None).unwrap();
    let idx = open(&root);
    let f = Filter {
        min_tokens: 40,
        min_distinct: 7,
    };
    let d = digest(idx.raw()).unwrap();
    store(idx.raw(), d, f, &poison()).unwrap();
    assert!(load(idx.raw(), d, f).unwrap().is_some());
    assert!(load(idx.raw(), d ^ 1, f).unwrap().is_none(), "digest keys");
    let other = Filter {
        min_tokens: 41,
        ..f
    };
    assert!(load(idx.raw(), d, other).unwrap().is_none(), "filter keys");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_unparseable_slot_is_a_miss_not_an_error() {
    let root = seeded("rescache-corrupt");
    let idx = open(&root);
    idx.raw()
        .execute(
            "INSERT OR REPLACE INTO result_cache
                 (k, digest, min_tokens, min_distinct, blocks)
                 VALUES (1, 7, 40, 7, 'not json')",
            (),
        )
        .unwrap();
    let f = Filter {
        min_tokens: 40,
        min_distinct: 7,
    };
    assert!(load(idx.raw(), 7, f).unwrap().is_none());
    let _ = std::fs::remove_dir_all(&root);
}

/// v2.35 G2 (R2-4): the slot key moves with the definition package's
/// digest, with `hot_cap` and with the selection rule (imports lane, R2:
/// the capability that kept the blocks), and only with them — the same
/// files under the same seed key the same slot, and a slot stored under
/// another rule is a miss.
#[test]
fn the_slot_key_moves_with_the_package_the_hot_cap_and_the_rule() {
    let root = seeded("rescache-seed");
    let idx = {
        analyze(&root, None, None, None).unwrap();
        open(&root)
    };
    let key = |seed| digest_under(idx.raw(), seed).unwrap();
    // same seed, same key; a moved package; a moved hot cap; another rule
    let base = (7, 64, cover::CAP);
    let moved = [
        base,
        (8, 64, cover::CAP),
        (7, 65, cover::CAP),
        (7, 64, "lines/0"),
    ]
    .map(|seed| key(seed) != key(base));
    assert_eq!(
        moved,
        [false, true, true, true],
        "the key follows its seed only"
    );
    let pack = crate::tables::get();
    let product = digest(idx.raw()).unwrap();
    assert_eq!(
        product,
        key((pack.digest, pack.limits.dedup.hot_cap, cover::CAP)),
        "the package's seed under this rule"
    );
    // a slot another rule filled is a miss: the single slot now holds it
    // under its own key, and this rule's key finds nothing
    let f = Filter {
        min_tokens: 50,
        min_distinct: pack.limits.dedup.min_distinct,
    };
    let other = key((pack.digest, pack.limits.dedup.hot_cap, "lines/0"));
    store(idx.raw(), other, f, &poison()).unwrap();
    assert!(
        load(idx.raw(), product, f).unwrap().is_none(),
        "another rule's slot"
    );
    assert!(
        load(idx.raw(), other, f).unwrap().is_some(),
        "under its own key"
    );
    drop(idx);
    let _ = std::fs::remove_dir_all(&root);
}

/// A slot written before blocks carried their token offsets (plan v2.36
/// step 7) does not parse into today's block: a cache MISS, and the real
/// pipeline answers — never an error, never a block with made-up
/// offsets.
#[test]
fn a_slot_without_token_offsets_is_a_miss_and_recomputes() {
    let root = seeded("rescache-old-slot");
    analyze(&root, None, None, None).unwrap();
    let (idx, d, f) = shipped_slot(&root);
    let mut old = serde_json::to_value(poison()).unwrap();
    for b in old["blocks"].as_array_mut().unwrap() {
        let b = b.as_object_mut().unwrap();
        assert!(b.remove("a_tok").is_some() && b.remove("b_tok").is_some());
    }
    idx.raw()
        .execute(
            "INSERT OR REPLACE INTO result_cache (k, digest, min_tokens, min_distinct, blocks)
             VALUES (1, ?1, ?2, ?3, ?4)",
            (
                d,
                f.min_tokens as i64,
                f.min_distinct as i64,
                old.to_string(),
            ),
        )
        .unwrap();
    assert!(
        load(idx.raw(), d, f).unwrap().is_none(),
        "an old slot is a miss"
    );
    drop(idx);
    recomputes_nothing(&root, "the pipeline answered, not the slot");
}
