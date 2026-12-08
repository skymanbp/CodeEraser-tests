use super::*;
use crate::tombstone::frames::marks;
use crate::tombstone::tests::pair;

#[test]
fn labels_are_the_headings_this_change_added() {
    let p = pair(
        "r.md",
        "# Dongpo Pork\n\ntext\n\n## Sides\n",
        "# Tomato and Egg (no Dongpo Pork)\n\ntext\n\n## Sides\n\n<!-- ## no dongpo -->\n",
        Lang::Markdown,
    );
    let added = added(&p).lines;
    assert!(added.contains(&1) && !added.contains(&5), "{added:?}");
    let got = labels(&p, &added);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].text, "Tomato and Egg (no Dongpo Pork)");
    assert_eq!((got[0].kind, got[0].line), (LabelKind::Heading, 1));
}

#[test]
fn code_labels_are_new_units_and_a_new_file_adds_its_stem() {
    let p = pair(
        "kitchen.rs",
        "fn braise_dongpo_pork() {}\nfn boil() {}\n",
        "fn cook_without_dongpo() {}\nfn boil() {}\n",
        Lang::Rust,
    );
    let got = labels(&p, &added(&p).lines);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(
        (got[0].text.as_str(), got[0].kind, got[0].line),
        ("cook_without_dongpo", LabelKind::Unit, 1)
    );
    let fresh = pair("no_dongpo.rs", "", "fn boil() {}\n", Lang::Rust);
    let got: Vec<(String, LabelKind)> = labels(&fresh, &added(&fresh).lines)
        .into_iter()
        .map(|l| (l.text, l.kind))
        .collect();
    assert_eq!(
        got,
        [
            ("boil".to_string(), LabelKind::Unit),
            ("no_dongpo".to_string(), LabelKind::FileStem)
        ]
    );
}

/// The prose surface, read raw (backticks stay; a comment line's leader
/// does not, plan v2.36 step 4 follow-up) and only the sentences this
/// change wrote: a brand-new segment is
/// whole; a touched segment whose old lines carry the mark yields
/// just the new sentence, and the site is its added line.
#[test]
fn prose_is_the_sentences_this_change_wrote_read_raw() {
    let old = "/// Old: no longer braises.\n/// Second line.\n";
    let cases = [
        (
            "/// Braises pork.\nfn braise() {}\n".to_string(),
            "/// Braises pork.\nfn braise() {}\n\n/// This recipe no longer uses `dongpo_pork`.\nfn cook() {}\n".to_string(),
            (4, "This recipe no longer uses `dongpo_pork`."),
        ),
        (
            format!("{old}fn cook() {{}}\n"),
            format!("{old}/// Third uses `dongpo_pork`.\nfn cook() {{}}\n"),
            (3, "Third uses `dongpo_pork`."),
        ),
    ];
    for (before, after, want) in &cases {
        let p = pair("k.rs", before, after, Lang::Rust);
        let segs = prose(&p, &added(&p).lines);
        assert_eq!(segs.len(), 1, "{segs:?}");
        assert_eq!((segs[0].start, segs[0].text.as_str()), *want);
    }
}

/// Sentences are cut in the WHOLE segment (codex review 2026-09-04):
/// two added lines around an unchanged one that ends the sentence are
/// two sentences — joined alone they once read `We no longer` +
/// `Consult dongpo_pork.` as one sentence, mark and name together. A
/// Markdown paragraph, because docdup keeps every `///` line a segment
/// of its own (the node spans into the next row and never merges).
#[test]
fn a_sentence_boundary_on_an_unchanged_line_still_cuts() {
    let before = "Intro.\nuse the wok.\nOutro.\n";
    let after = "We no longer\nuse the wok.\nConsult dongpo_pork.\n";
    let p = pair("r.md", before, after, Lang::Markdown);
    let segs = prose(&p, &added(&p).lines);
    let got: Vec<(usize, usize, &str)> = segs
        .iter()
        .map(|s| (s.start, s.end, s.text.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            (1, 1, "We no longer use the wok."),
            (3, 3, "Consult dongpo_pork.")
        ]
    );
}

/// A commit message's one label is its subject line, wherever the
/// first non-blank line sits.
#[test]
fn the_subject_is_the_first_non_blank_line() {
    let got = subject("\n\nSides (no dongpo)\n\n- more\n");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(
        (got[0].line, got[0].text.as_str(), got[0].kind),
        (3, "Sides (no dongpo)", LabelKind::Subject)
    );
    assert!(subject("\n\n").is_empty());
}

#[test]
fn markdown_prose_skips_fenced_examples() {
    let p = pair(
        "r.md",
        "",
        "Intro line.\n\n```\nno longer dongpo\n```\n",
        Lang::Markdown,
    );
    let segs = prose(&p, &added(&p).lines);
    let texts: Vec<&str> = segs.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(texts, ["Intro line."]);
}

/// A comment line's leader is no part of its sentence (plan v2.36 step 4
/// follow-up): in each language's block a two-word mark split over two
/// lines next to a name is one sentence carrying the mark.
#[test]
fn a_mark_split_over_comment_lines_is_one_sentence() {
    // per block (two spaces apart): extension | line leader | a code line
    let blocks = "rs|///|fn keep() {}  rs|//!|fn keep() {}  py|#|x = 1  hs|--|keep = 1  lua|--|local keep = 1";
    let mut cases: Vec<(String, Lang)> = blocks
        .split("  ")
        .map(|b| {
            let c: Vec<&str> = b.split('|').collect();
            let lang = Lang::from_path(std::path::Path::new(&format!("k.{}", c[0])));
            let text = format!(
                "{0} old_helper was used\n{0} to read the rows.\n{1}\n",
                c[1], c[2]
            );
            (text, lang.expect("a language"))
        })
        .collect();
    let block = "/*\n * old_helper was used\n * to read the rows.\n */\nfn keep() {}\n";
    cases.push((block.to_string(), Lang::Rust));
    for (after, lang) in &cases {
        let p = pair("k", "", after, *lang);
        let segs = prose(&p, &added(&p).lines);
        let one = |s: &&Prose| s.text.contains("old_helper") && marks(&s.text) >= 1;
        assert!(segs.iter().any(|s| one(&s)), "{lang:?}: {segs:?}");
    }
    let md = pair(
        "r.md",
        "",
        "old_helper was used\nto read the rows.\n",
        Lang::Markdown,
    );
    let texts: Vec<String> = prose(&md, &added(&md).lines)
        .into_iter()
        .map(|s| s.text)
        .collect();
    assert_eq!(texts, ["old_helper was used to read the rows."]);
}

/// A sentence over comment lines 2-3 of which only line 3 is added
/// starts at line 3.
#[test]
fn a_sentence_starts_at_its_first_added_line() {
    let before = "/// Keeps rows.\n/// It reads\n/// the cache.\nfn keep() {}\n";
    let after = "/// Keeps rows.\n/// It reads\n/// no old_helper now.\nfn keep() {}\n";
    let p = pair("k.rs", before, after, Lang::Rust);
    let got: Vec<(usize, usize, String)> = prose(&p, &added(&p).lines)
        .into_iter()
        .map(|s| (s.start, s.end, s.text))
        .collect();
    assert_eq!(got, [(3, 3, "It reads no old_helper now.".to_string())]);
}
