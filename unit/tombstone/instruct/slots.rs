use crate::tombstone::Policy;
use crate::tombstone::instruct::{Declared, Reading, read, sentences};
use crate::tombstone::vocab::v;

/// No declared unit: the reading a repository without an index gets.
struct NoIndex;

impl Declared for NoIndex {
    fn declares(&self, _: u64) -> bool {
        false
    }
    fn any(&self) -> bool {
        false
    }
}

/// Plan v2.36 step 4: an avoid frame not opening its clause is counted, its
/// candidates are refusals, and it still names its entry.
#[test]
fn an_avoid_frame_inside_its_clause_is_counted_not_read() {
    let r = read("we do not use `foo_bar`", &Policy::default(), &NoIndex);
    let counts = (r.frames, r.not_initial, r.refused, r.names.len());
    assert_eq!(counts, (0, 1, 1, 0));
    assert_eq!(r.entries, [("do not", false)]);
}

/// `别` glued inside a longer word (`特别`, `区别`) opens no clause: the
/// frame is counted, not read; after a coordinating or filler word it is.
#[test]
fn a_negation_inside_a_longer_word_is_not_read() {
    let reading = |text: &str| {
        let r = read(text, &Policy::default(), &NoIndex);
        (r.frames, r.not_initial, r.names.len())
    };
    assert_eq!(reading("特别用 foo_bar 这个名字"), (0, 1, 0));
    assert_eq!(reading("区别写 foo_bar"), (0, 1, 0));
    assert_eq!(reading("也别用 foo_bar"), (1, 0, 1));
    assert_eq!(reading("千万别用 foo_bar"), (1, 0, 1));
}

/// Plan v2.36 step 4: a prompt of `instruct_prompt_sentences` sentences is
/// read; one sentence more and it yields nothing but `long` — no frame,
/// no keep sentence; fenced lines are not counted.
#[test]
fn a_prompt_past_the_sentence_cap_reads_nothing() {
    let cap = v().instruct_prompt_sentences;
    let prompt = |n: usize| {
        let mut lines = vec![
            "remove `old_flag`".to_string(),
            "don't delete `kept_one`".into(),
        ];
        lines.extend((lines.len()..n).map(|i| format!("line {i}")));
        lines.join("\n")
    };
    assert_eq!(sentences(&prompt(cap)).0.len(), cap);
    let at = read(&prompt(cap), &Policy::default(), &NoIndex);
    let counts = (at.long, at.frames, at.kept, at.names.len());
    assert_eq!(counts, (false, 1, 1, 1));
    let past = read(&prompt(cap + 1), &Policy::default(), &NoIndex);
    let want = Reading {
        long: true,
        ..Reading::default()
    };
    assert_eq!(past, want);
    let fenced = format!("{}\n```\n{}```\n", prompt(cap), "pasted line\n".repeat(cap));
    assert!(!read(&fenced, &Policy::default(), &NoIndex).long);
}
