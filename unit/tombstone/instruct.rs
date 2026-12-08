use super::*;
use crate::tombstone::names::key;
use std::collections::{BTreeMap, BTreeSet};

/// A repository declaring these spellings (empty = none at all).
struct Repo(&'static [&'static str]);

impl Declared for Repo {
    fn declares(&self, k: u64) -> bool {
        self.0.iter().any(|s| key(s) == k)
    }
    fn any(&self) -> bool {
        !self.0.is_empty()
    }
}

/// One prompt per line: `prompt || declared || frames kept || names`.
/// `declared` is a comma list of declared spellings or `-`; each name
/// is `spelling:kind:shapes` with shapes as letters (q quoted, i ident,
/// d declared, g generic), or `-` for none. A line starting `#` is the
/// reason for the row under it. Synthetic text only.
const CASES: &str = r#"
# T2b: an item binds, so the slot binds no plain windows (was + retry_logic:1:g).
remove the `retry` logic || - || 1 0 || retry:1:q
# T2b: the quoted span is the item; the run inside it is not a second one (was qig).
don't mention `shipping_fee` in this function || - || 1 0 || shipping_fee:2:q
delete the file || - || 1 0 || -
去掉这个 || - || 1 0 || -
不要写树上的猴子 || - || 1 0 || 树上的猴子:2:g
不要删 `apply_coupon` || - || 0 1 || -
don't delete the cache || - || 0 1 || -
never remove legacy_rate || - || 0 1 || -
do not change parse_row || - || 0 1 || -
drop the price cache || price_cache || 1 0 || price_cache:1:d
drop the price cache || legacy_mode || 1 0 || -
# T2b: the identifier run binds and no windows follow (was ig).
remove FooBar from the list || - || 1 0 || foo_bar:1:i
# T2b: quoted items only (was qig).
remove `old_flag`. Never write `old_flag`. || - || 2 0 || old_flag:3:q
# T2b: quoted item only (was qig).
删掉 `tmp_dir` || - || 1 0 || tmp_dir:1:q
# T2b: quoted item only (was qig).
`tmp_dir` 删掉 || - || 1 0 || tmp_dir:1:q
把东坡肉删掉 || 东坡肉 || 1 0 || 东坡肉:1:d
把东坡肉删掉 || - || 1 0 || -
# T2b: quoted item only (was qig).
不要写 `tmp_dir` || - || 1 0 || tmp_dir:2:q
call delete_user now || - || 0 0 || -
# T2b: quoted item only (was qig).
don't add 'cache_key' here || - || 1 0 || cache_key:2:q
remove `ab` || - || 1 0 || -
remove `the` || - || 1 0 || -
add shipping_fee back to the total || - || 0 0 || -
# A clause break and the next verb end the walk.
don't use foo_bar, use baz_qux || - || 1 0 || foo_bar:2:i
remove foo_bar and add baz_qux || - || 1 0 || foo_bar:1:i
# No item: the one plain window `caching` is under the generic floor.
remove caching and add retry_count || - || 1 0 || -
# The walk binds all three; each is under the name floor (3 chars), so none is a name.
remove `a_b`, `c_d` and `e_f` || - || 1 0 || -
remove `abc_d`, `cde_f` and `efg_h` || - || 1 0 || abc_d:1:q cde_f:1:q efg_h:1:q
remove foo_bar and baz_qux || - || 1 0 || foo_bar:1:i baz_qux:1:i
删掉foo_bar这个函数 || - || 1 0 || foo_bar:1:i
去掉这个 retry_count 字段 || - || 1 0 || retry_count:1:i
把 foo_bar 删掉，然后跑测试 || - || 1 0 || foo_bar:1:i
去掉 foo_bar，换成 baz_qux || - || 1 0 || foo_bar:1:i
不要写旧版的 foo_bar || - || 1 0 || foo_bar:2:i
删掉 foo_bar 和 baz_qux || - || 1 0 || foo_bar:1:i baz_qux:1:i
# Since the plan v2.36 step-4 follow-up a head noun after an item is part of
# its phrase: `helper` no longer ends the list, so `bar` is bound too.
remove the old `foo` helper and the `bar` option || - || 1 0 || foo:1:q bar:1:q
# Since plan v2.36 step 4 the item after the break opens the next clause (`is`
# follows it): it is no list continuation and binds nothing.
don't mention foo_bar, baz_qux is the new name || - || 1 0 || foo_bar:2:i
先加上 baz_qux，然后把 foo_bar 删掉 || - || 1 0 || foo_bar:1:i
remove the helper named `foo_bar` now || - || 1 0 || foo_bar:1:q
# Particles after the form leave the run ending with it: the part before binds.
把东坡肉删掉了 || 东坡肉 || 1 0 || 东坡肉:1:d
删掉了 foo_bar || - || 1 0 || foo_bar:1:i
不要写了 || - || 1 0 || -
# Step 4: an avoid frame that opens its clause is read, with or
# without lead words before it, after a comma that is a clause break,
# a Chinese one with a lead particle glued or apart.
please don't use foo_bar || - || 1 0 || foo_bar:2:i
and also never write foo_bar || - || 1 0 || foo_bar:2:i
ok, don't use foo_bar || - || 1 0 || foo_bar:2:i
不要写 foo_bar || - || 1 0 || foo_bar:2:i
了不要写 foo_bar || - || 1 0 || foo_bar:2:i
了，不要写 foo_bar || - || 1 0 || foo_bar:2:i
# Step 4: a subject, a relative clause, a noun before the negation:
# the avoid frame is not read (`ship` and `list` are no avoid verbs, so
# those two sentences open no frame at all; their analogues do).
we do not ship foo_bar || - || 0 0 || -
we do not use foo_bar || - || 0 0 || -
the keys you do not list keep their values || - || 0 0 || -
the keys you do not mention keep their values || - || 0 0 || -
他们不要写 foo_bar || - || 0 0 || -
# Step 4: remove frames are not touched.
we remove foo_bar || - || 1 0 || foo_bar:1:i
# Step 4: the backward scan skips fillers and ends at a
# coordinating word, the sentence start or a clause break.
remove `abc_d` and do not write foo_bar || - || 2 0 || abc_d:1:q foo_bar:2:i
controls and masks you do not mention keep foo_bar || - || 0 0 || -
Please do not use foo_bar || - || 1 0 || foo_bar:2:i
abc_d，也不要写 foo_bar || - || 1 0 || foo_bar:2:i
abc_d 也不要写 foo_bar || - || 1 0 || foo_bar:2:i
你不要写 foo_bar || - || 1 0 || foo_bar:2:i
# Step 4: a hortative subject opens the order (`let's not`); a third-person
# one describes (above), as does the English `we` (`we do not ship`, above).
我们不要写 retry_count || - || 1 0 || retry_count:2:i
咱们别用 old_flag || - || 1 0 || old_flag:2:i
"#;

fn shapes(letters: &str) -> u8 {
    letters.chars().fold(0, |m, c| {
        m | match c {
            'q' => QUOTED,
            'i' => IDENT,
            'd' => DECLARED,
            _ => GENERIC,
        }
    })
}

/// A name cell `spelling:kind:shapes` as (key, kind, shapes).
fn expected(cell: &str) -> (u64, u8, u8) {
    let parts: Vec<&str> = cell.split(':').collect();
    let kind = parts[1].parse().expect("a kind mask");
    (key(parts[0]), kind, shapes(parts[2]))
}

#[test]
fn every_case_reads_its_frames_and_names() {
    for line in CASES
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let cols: Vec<&str> = line.split(" || ").collect();
        let declared: Vec<&'static str> = match cols[1] {
            "-" => Vec::new(),
            list => list.split(',').map(|s| &*s.to_string().leak()).collect(),
        };
        let repo = Repo(declared.leak());
        let r = read(cols[0], &Policy::default(), &repo);
        let counts: Vec<usize> = cols[2].split(' ').map(|n| n.parse().unwrap()).collect();
        assert_eq!((r.frames, r.kept), (counts[0], counts[1]), "case `{line}`");
        let want: BTreeSet<(u64, u8, u8)> = match cols[3] {
            "-" => BTreeSet::new(),
            cells => cells.split(' ').map(expected).collect(),
        };
        let got: BTreeSet<(u64, u8, u8)> =
            r.names.iter().map(|n| (n.key, n.kind, n.shapes)).collect();
        assert_eq!(got, want, "case `{line}`");
    }
}

/// A wide name carries its char count; an ASCII one carries none; the
/// names come out ascending by key.
#[test]
fn wide_names_carry_their_length_and_names_are_sorted() {
    let r = read(
        "不要写树上的猴子，remove `old_flag`",
        &Policy::default(),
        &Repo(&[]),
    );
    let wide: Vec<Option<usize>> = r.names.iter().map(|n| n.wide).collect();
    assert!(wide.contains(&Some(5)) && wide.contains(&None), "{wide:?}");
    assert!(r.names.windows(2).all(|p| p[0].key < p[1].key));
}

/// Lines inside a code fence are pasted material: the frame in them is
/// not read.
#[test]
fn fenced_lines_are_not_read() {
    let prompt = "remove `kept_name`\n```\nremove `pasted_name`\n```\n";
    let (r, only) = keeps_only(prompt, "kept_name", "pasted_name");
    assert!(only && r.frames == 1);
}

/// The reading of `prompt` with no index, and whether it names `kept`
/// and not `dropped`.
fn keeps_only(prompt: &str, kept: &str, dropped: &str) -> (Reading, bool) {
    let r = read(prompt, &Policy::default(), &Repo(&[]));
    let has = |s: &str| r.names.iter().any(|n| n.key == key(s));
    let only = has(kept) && !has(dropped);
    (r, only)
}

/// The char cap cuts the prompt and the name cap the names; either
/// sets `clipped`.
#[test]
fn caps_cut_and_say_so() {
    let tail = "x".repeat(v().instruct_char_cap);
    let long = format!("remove `head_name` {tail} remove `tail_name`");
    let (r, only) = keeps_only(&long, "head_name", "tail_name");
    assert!(r.clipped && only);
    let many: Vec<String> = (0..v().instruct_name_cap + 6)
        .map(|i| format!("`name_{i}x`"))
        .collect();
    let r = read(
        &format!("remove {}", many.join(" ")),
        &Policy::default(),
        &Repo(&[]),
    );
    assert!(r.clipped && r.names.len() == v().instruct_name_cap);
    assert!(!read("remove `short_one`", &Policy::default(), &Repo(&[])).clipped);
}

/// The package's instruction tables (10.1.0): English entries lower-case,
/// Chinese ones wide, quote pairs paired, the floors and caps sane.
#[test]
fn the_instruction_tables_read_as_written() {
    let t = v();
    let en = [t.remove_en, t.avoid_neg_en, t.avoid_verb_en, t.keep_verb_en].concat();
    let zh = [t.remove_zh, t.avoid_neg_zh, t.avoid_verb_zh, t.keep_verb_zh].concat();
    let particles = [t.zh_lead, t.zh_tail].concat();
    assert!(
        en.iter().all(|w| !w.is_empty() && *w == w.to_lowercase()),
        "{en:?}"
    );
    let wide = |w: &&str| !w.is_empty() && w.chars().all(|c| !c.is_ascii());
    assert!(
        zh.iter().chain(&particles).all(wide),
        "{zh:?} {particles:?}"
    );
    assert_eq!(t.quote_open.len(), t.quote_close.len());
    assert!(t.min_generic_words >= 2 && t.min_generic_wide > t.min_wide_name);
    assert!(t.instruct_name_cap > 0 && t.instruct_char_cap > 0);
}

/// A refused candidate is counted; an empty prompt reads nothing.
#[test]
fn refusals_count_and_nothing_reads_nothing() {
    let r = read("remove `ab`", &Policy::default(), &Repo(&[]));
    assert!(r.names.is_empty() && r.refused > 0);
    assert_eq!(read("", &Policy::default(), &Repo(&[])), Reading::default());
}

#[test]
fn wide_hits_slide_every_live_length() {
    let live: BTreeMap<usize, BTreeSet<u64>> = [
        (5, [key("树上的猴子")].into()),
        (2, [key("猴子")].into()),
        (9, [key("一二三四五六七八九")].into()),
    ]
    .into();
    let hits = wide_hits("这里写了树上的猴子吗", &live);
    assert_eq!(hits, [key("树上的猴子"), key("猴子")].into());
    assert!(wide_hits("没有猴", &live).is_empty(), "a miss");
    assert_eq!(
        wide_hits("猴子", &live),
        [key("猴子")].into(),
        "a run shorter than a window"
    );
}

/// Each frame names the vocabulary entry that opened it, and whether a
/// char of its own wide run stands before the entry (the replay's
/// per-entry counts; `特别` holds `别`).
#[test]
fn frames_name_the_entry_that_opened_them() {
    let r = read(
        "never write foo_bar. 特别写树上的猴子。删掉 baz_qux",
        &Policy::default(),
        &Repo(&[]),
    );
    assert_eq!(r.entries, [("never", false), ("别", true), ("删掉", false)]);
}
