//! What the step-4 instruments add to the round's walk (round.rs): the
//! evidence-cell scan over each judged edit's shipped measurement, and
//! the binding trace's second pass's Declared set — the names every before-text and
//! after-text of the session's judged edits so far declare.

use super::evidence_cells::{Lists, Measured, RowScan};
use super::instruct::NoIndex;
use super::stream::Edit;
use codeeraser::scan::lang::Lang;
use codeeraser::tombstone::instruct::Declared;
use codeeraser::tombstone::{self, Findings, Judged, PairText, Policy, Session};
use std::collections::BTreeSet;

/// The names the session's judged edits so far declare.
#[derive(Default)]
pub struct Declaring(pub BTreeSet<u64>);

impl Declared for Declaring {
    fn declares(&self, key: u64) -> bool {
        self.0.contains(&key)
    }
    fn any(&self) -> bool {
        !self.0.is_empty()
    }
}

/// The walk's optional readers; all absent = the round of step 3.
#[derive(Default)]
pub struct Extra<'a> {
    pub scan: Option<&'a mut RowScan>,
    pub lists: Lists<'a>,
    pub declaring: Option<Declaring>,
}

impl Extra<'_> {
    /// What a prompt's plain phrase may name: the session's declared
    /// names on the second pass, nothing otherwise.
    pub fn repo(&self) -> &dyn Declared {
        match &self.declaring {
            Some(d) => d,
            None => &NoIndex,
        }
    }

    /// One judged edit's shipped measurement, read by the scan; its two
    /// sides' declared names join the second pass's set.
    pub fn edit(&mut self, e: &Edit, lang: Lang, session: &Session, (f, j): (&Findings, &Judged)) {
        if let Some(scan) = self.scan.as_mut() {
            let pair = PairText {
                rel: &e.path,
                before: &e.before,
                after: &e.after,
                lang,
            };
            let tag = format!("{}:{}", e.stem, e.id);
            let m = Measured {
                pairs: &[pair],
                session,
                findings: f,
                judged: j,
                tag: &tag,
            };
            scan.add(&m, &mut self.lists);
        }
        if let Some(d) = self.declaring.as_mut() {
            for text in [&e.before, &e.after] {
                d.0.extend(tombstone::declared_keys(text, lang, &Policy::default()));
            }
        }
    }
}
