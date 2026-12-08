use crate::tombstone::Policy;
use crate::tombstone::instruct::spans::{Sentence, Shape};
use crate::tombstone::instruct::{AVOID, Declared, GENERIC, read, sentences, slots, walk};
use crate::tombstone::names::{canon, key};
use std::collections::BTreeSet;

/// One sentence per line: `text || declared || binds`, synthetic text
/// only. `declared` is a comma list of declared spellings or `-`;
/// `binds` the canonical spellings the read frames bind — every quoted
/// or identifier candidate, and a plain or shed one only when declared —
/// or `-`.
/// A line starting `#` is the reason for the rows under it.
const ROWS: &str = r#"
# F1: a place word ends a listing walk; before any item it marks the
# next item as a place; a window never crosses one.
remove old_flag from config_loader || - || old_flag
remove old_flag in config_loader || - || old_flag
remove `a_b`, `c_d` from `e_f` || - || a_b c_d
delete from config_loader the old_flag || - || old_flag
don't use old_flag in new_code || - || old_flag
remove the retry count from the loader config || retry_count,loader_config || retry_count
remove from the loader config the retry count || retry_count,loader_config || -
# F1: a Chinese place item is passed, never bound; `在` alone marks no place.
把 old_flag 从 config_loader 中删掉 || - || old_flag
把 old_flag 在 config_loader 里删掉 || - || old_flag
old_flag 从 config_loader 里删掉 || - || old_flag
删掉 config_loader 里的 old_flag || - || old_flag
在 config_loader 里删掉 old_flag || - || old_flag
从 config_loader 里把 old_flag 删掉 || - || old_flag
现在 old_flag 删掉吧 || - || old_flag
# F2: after a clause break an item binds only as a list continuation:
# the end, a break, an item, joiner or place word, or `list_join_en` next.
remove `old_flag`, `new_flag` replaces it || - || old_flag
remove `old_flag`: `new_flag` stays || - || old_flag
remove `a_b`, `c_d` and `e_f` || - || a_b c_d e_f
remove `a_b`, `c_d`, `e_f`. || - || a_b c_d e_f
remove `a_b`, `c_d` too || - || a_b c_d
don't use `old_api`, `new_api` is fine || - || old_api
删掉 old_flag，new_flag 保留 || - || old_flag
删掉 old_flag，new_flag || - || old_flag new_flag
# F3: pre-verb words between the object and the form are shed.
把 old_flag 给删掉 || - || old_flag
把 old_flag 都删掉 || - || old_flag
old_flag 全部删掉 || - || old_flag
把 old_flag 直接去掉吧 || - || old_flag
把旧开关都删掉 || 旧开关 || 旧开关
# F5: an item's head noun is part of the item phrase: it passes, never
# ends a list, and a clause-break test looks past it.
remove the old `foo` helper and the `bar` option || - || foo bar
remove the `a_b` flags and the `c_d` options || - || a_b c_d
remove `a_b` first and `c_d` stays || - || a_b
remove `a_b` function because `c_d` needs it || - || a_b
remove the `a_b` flag, the `c_d` option and the `e_f` helper || - || a_b c_d e_f
remove the `a_b` flag, the `c_d` option replaces it || - || a_b
remove the `a_b` option from the `c_d` module || - || a_b
don't use the `old_api` helper, the `new_api` helper is fine || - || old_api
删掉 `a_b` 函数和 `c_d` 选项 || - || a_b c_d
把 `a_b` 函数和 `c_d` 选项删掉 || - || a_b c_d
把 `a_b` 函数删掉，`c_d` 函数保留 || - || a_b
删掉 a_b 这个函数 || - || a_b
# F3: pre-verb words are shed as alternatives admitted only when
# declared: a declared word ending in one keeps it; a place stays a place.
把安全删掉 || 安全 || 安全
把安全都删掉 || 安全 || 安全
在 config_loader 里都删掉 old_flag || - || old_flag
"#;

/// The canonical spellings the read frames of `text` bind (ROWS).
fn binds(text: &str, declared: &BTreeSet<String>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for sentence in sentences(text).0 {
        let s = Sentence::new(sentence);
        let frames = slots::frames_of(&s).unwrap_or_default();
        for f in frames.iter().filter(|f| f.kind != AVOID || f.initial) {
            let bound = walk::candidates(&s, &frames, f).into_iter();
            out.extend(
                bound
                    .filter(|c| {
                        matches!(c.shape, Shape::Quoted | Shape::Ident)
                            || declared.contains(&c.text)
                    })
                    .map(|c| c.text),
            );
        }
    }
    out
}

#[test]
fn places_continuations_and_pre_verb_words_bind_as_defined() {
    let rows = ROWS
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'));
    for line in rows {
        let cols: Vec<&str> = line.split(" || ").collect();
        let set = |cell: &str, sep: char| -> BTreeSet<String> {
            match cell {
                "-" => BTreeSet::new(),
                list => list.split(sep).map(canon).collect(),
            }
        };
        let got = binds(cols[0], &set(cols[1], ','));
        assert_eq!(got, set(cols[2], ' '), "row `{line}`");
    }
}

/// With nothing declared a wide phrase reads as before this follow-up:
/// the phrase whole, admitted by length only; its shed alternative is
/// neither a name nor a refusal.
#[test]
fn an_undeclared_shed_is_neither_a_name_nor_a_refusal() {
    struct Nothing;
    impl Declared for Nothing {
        fn declares(&self, _: u64) -> bool {
            false
        }
        fn any(&self) -> bool {
            false
        }
    }
    let r = read("把旧的重试逻辑都删掉", &Policy::default(), &Nothing);
    let names: Vec<(u64, u8)> = r.names.iter().map(|n| (n.key, n.shapes)).collect();
    let want = vec![(key("旧的重试逻辑都"), GENERIC)];
    assert_eq!((r.frames, r.refused, names), (1, 0, want));
}
