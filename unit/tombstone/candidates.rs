//! The candidate rows one side offers (codex review 2026-09-04): a
//! compound `[tombstone] terms` entry is matched whole, a message is a
//! surface and not a side, a name written twice is one name, and a
//! row carries its names' sources and its sentence's negations.

use crate::scan::lang::Lang;
use crate::tombstone::instruct::Binding;
use crate::tombstone::tests::{carried, declared, none, pair, plain, rows};
use crate::tombstone::{Kind, Policy, Session, measure, measure_with, names};

/// A compound term is matched whole and canonically (codex review
/// 2026-09-04): `terms = ["DongpoPork"]` keeps `dongpo_pork` out of
/// every name while `braise_dongpo_pork`, whose other word still
/// names, stays one.
#[test]
fn a_compound_term_is_matched_whole_and_canonically() {
    let policy = declared("[tombstone]\nterms = [\"DongpoPork\"]\n");
    let text = "fn dongpo_pork() {}\nfn braise_dongpo_pork() {}\n";
    let got: Vec<String> = names::names_of(text, Lang::Rust, &policy)
        .into_iter()
        .map(|n| n.text)
        .collect();
    assert!(!got.iter().any(|n| n == "dongpo_pork"), "{got:?}");
    assert!(got.iter().any(|n| n == "braise_dongpo_pork"), "{got:?}");
}

/// A message is a SURFACE, not a side (codex review 2026-09-04): its
/// subject line is its one label, its sentences are prose, and the
/// list lead `- dongpo …` — a structural position that keeps a name
/// alive in a FILE — declares nothing, so R stays the pairs' own; no
/// witness reads it.
#[test]
fn a_message_offers_surfaces_but_keeps_no_name_alive() {
    let text = "Sides (no dongpo)\n\n- dongpo is no longer needed.\n";
    let code = || pair("k.rs", "fn dongpo() {}\n", "fn other() {}\n", Lang::Rust);
    let msg = pair("COMMIT_EDITMSG", "", text, Lang::Markdown);
    let f = measure_with(
        &[code()],
        &[msg],
        &none(),
        &Binding::default(),
        &Policy::default(),
    );
    assert_eq!(f.erased.len(), 1, "{:?}", f.erased);
    // the subject is a label row; as a paragraph it is also a mark-less
    // prose row the core will not seat; the item's two overlapping
    // marks (`no longer`, `is no longer needed`) both count
    assert_eq!(
        rows(&f),
        [
            (1, Kind::Bracketed, 0, true),
            (1, Kind::Prose, 0, true),
            (3, Kind::Prose, 2, true)
        ]
    );
    assert!(f.exempt.is_empty(), "no witness reads a message");
    let as_file = pair("notes.md", "", text, Lang::Markdown);
    let f = plain(&[code(), as_file], &none());
    assert!(
        f.erased.is_empty() && f.rows.is_empty(),
        "as a file, the list lead keeps the name alive: {:?}",
        f.rows
    );
}

/// A name written twice in one surface is one name (codex review
/// 2026-09-04): `names` counts distinct keys, on labels as on prose.
#[test]
fn a_name_written_twice_in_one_surface_is_one_name() {
    let after =
        "# Sides (no dongpo, no dongpo)\n\nWe no longer braise dongpo, and dongpo is out.\n";
    let f = plain(
        &[pair("r.md", "# dongpo\n", after, Lang::Markdown)],
        &none(),
    );
    let names: Vec<(Kind, usize)> = f.rows.iter().map(|r| (r.kind, r.names)).collect();
    assert_eq!(
        names,
        [(Kind::Bracketed, 1), (Kind::Prose, 1)],
        "{:?}",
        f.rows
    );
}

/// The menu edit every source row measures: the heading `dongpo` gone
/// or not, then one prose sentence naming `dongpo` with a negation.
fn sourced(before: &str, session: &Session, binding: &Binding) -> Vec<(Kind, usize, u8)> {
    let after = "# Menu\n\nDongpo is gone.\n";
    let pairs = [pair("r.md", before, after, Lang::Markdown)];
    let f = measure(&pairs, session, binding, &Policy::default());
    f.rows.iter().map(|r| (r.kind, r.negs, r.source)).collect()
}

/// A row's `source` is the or of the sources of the names it binds:
/// erased by this changeset (1), earlier in the session (2), instructed
/// to remove (4) or to avoid (8); and a prose row carries its negations
/// (`gone`), a label none.
#[test]
fn a_row_carries_the_sources_of_its_names_and_its_negations() {
    let k = names::key("dongpo");
    let set = || std::iter::once(k).collect();
    let remove = Binding {
        remove: set(),
        ..Binding::default()
    };
    let avoid = Binding {
        avoid: set(),
        ..Binding::default()
    };
    let menu = "# Menu\n";
    let got = [
        sourced("# Menu\n# dongpo\n", &none(), &Binding::default()),
        sourced(menu, &carried(&[k]), &Binding::default()),
        sourced(menu, &none(), &remove),
        sourced(menu, &none(), &avoid),
    ];
    let one = |source| vec![(Kind::Prose, 1, source)];
    assert_eq!(got, [one(1), one(2), one(4), one(8)]);
    // one sentence, an erased name and an instructed one: 1 | 4
    let after = "# Menu\n\nNo dongpo, no shipping_fee.\n";
    let fee = Binding {
        remove: std::iter::once(names::key("shipping_fee")).collect(),
        ..Binding::default()
    };
    let pairs = [pair("r.md", "# dongpo\n", after, Lang::Markdown)];
    let f = measure(&pairs, &none(), &fee, &Policy::default());
    let rows: Vec<(Kind, usize, usize, u8)> = f
        .rows
        .iter()
        .map(|r| (r.kind, r.names, r.negs, r.source))
        .collect();
    assert_eq!(rows, [(Kind::Prose, 2, 2, 5)], "{:?}", f.rows);
}

/// A wide name an earlier edit erased binds inside a longer run on a
/// later edit through the session's wide map (instruct::wide_hits) —
/// a Chinese sentence is one word, so its key alone cannot.
#[test]
fn a_wide_session_name_binds_inside_a_longer_run() {
    let k = names::key("东坡肉");
    let wide = Session {
        keys: [k].into(),
        wide: [(3, [k].into())].into(),
    };
    let after = "# Menu\n\n我们不再做东坡肉了。\n";
    let pairs = [pair("r.md", "# Menu\n", after, Lang::Markdown)];
    let measured = |s: &Session| -> Vec<(usize, u8)> {
        let f = measure(&pairs, s, &Binding::default(), &Policy::default());
        f.rows.iter().map(|r| (r.names, r.source)).collect()
    };
    assert_eq!(measured(&wide), [(1, 2)]);
    assert_eq!(
        measured(&carried(&[k])),
        [(0, 0)],
        "the key alone misses it"
    );
}

/// A message surface binds the erased and session sources only: the
/// subject's instruction binds the pairs' surfaces, never the message
/// that gave it (`retry_count is no longer used.` is a mark-only row).
#[test]
fn a_message_takes_no_source_from_the_instruction() {
    let fee = Binding {
        remove: std::iter::once(names::key("retry_count")).collect(),
        ..Binding::default()
    };
    let code = pair(
        "k.rs",
        "fn keep() {}\n",
        "fn keep() {}\nfn more() {}\n",
        Lang::Rust,
    );
    let text = "Remove retry_count\n\nretry_count is no longer used.\n";
    let msg = pair("COMMIT_EDITMSG", "", text, Lang::Markdown);
    let f = measure_with(&[code], &[msg], &none(), &fee, &Policy::default());
    let rows: Vec<(usize, u8)> = f.rows.iter().map(|r| (r.names, r.source)).collect();
    assert_eq!(rows, [(0, 0)], "{:?}", f.rows);
}
