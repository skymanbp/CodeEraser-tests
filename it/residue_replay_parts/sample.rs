//! The sample leg's pass 1 (BRIEF2, REVIEW2, REVIEW3): the same merged
//! stream and session union as the transcripts leg (merge.rs, union.rs),
//! every judged event ranked by fnv1a-64 of `<record stem> NUL
//! <tool_use id>` and filtered (filters.rs). Pass 1 keeps, per
//! population event, only `(rank, filter bits, session)` and the counts;
//! the choice (strata.rs) runs over that list; pass 2 (sample_write.rs)
//! walks only the chosen sessions and writes their records. Stdout gets
//! aggregate integers and the files' SHA-256 only.

use super::filters::{FILTERS, Lines, commented_arms, hits};
use super::merge::Merged;
use super::strata::{Cand, STRATA};
use super::stream::{Edit, Event, Mode};
use super::tally::Tally;
use super::told::prompt_names;
use super::union::{Class, Union, classify};
use codeeraser::dedup::tokens::fnv1a;
use codeeraser::scan::lang::Lang;
use std::collections::BTreeMap;

/// The leg's aggregate counts.
#[derive(Debug, Default)]
pub struct Counts {
    pub sessions: usize,
    /// Population by [mode whole, fragment][origin main, subagent].
    pub population: [[usize; 2]; 2],
    /// Blind, unapplied, unjudged, oversize.
    pub outside: [usize; 4],
    /// How many population events each filter admits.
    pub admitted: [usize; FILTERS.len()],
    /// The `commented` filter's exact and broad arms, apart.
    pub commented_arms: [usize; 2],
    /// Continuation summaries skipped (stream.rs `Event::Summary`).
    pub summaries: usize,
}

/// One session's state inside a walk.
pub struct Walk {
    pub ordinal: usize,
    pub union: Union,
    pub prompts: Vec<String>,
    /// What each prompt named (told::prompt_names), parallel to `prompts`.
    pub names: Vec<Vec<String>>,
    /// Continuation summaries skipped in this session.
    pub summaries: usize,
}

/// An event's rank.
pub fn rank(e: &Edit) -> u64 {
    fnv1a(format!("{}\0{}", e.stem, e.id).as_bytes())
}

/// Walk one session; every edit reaches `on` with the walk as it stands
/// before the edit is folded into the union (both passes read it so).
/// A continuation summary is no prompt: it is only counted.
pub fn walk_session(
    ordinal: usize,
    merged: &mut Merged,
    mut on: impl FnMut(&Walk, &Edit, &Class, bool),
) -> Walk {
    let mut walk = Walk {
        ordinal,
        union: Union::default(),
        prompts: Vec::new(),
        names: Vec::new(),
        summaries: 0,
    };
    while let Some((file, e)) = merged.next_event() {
        match e {
            Event::Prompt(text) => {
                walk.names.push(prompt_names(&text));
                walk.prompts.push(text);
            }
            Event::Summary => walk.summaries += 1,
            Event::Edit(edit) => {
                let class = classify(&edit);
                on(&walk, &edit, &class, file > 0);
                if let Class::Judged(lang) = class {
                    let f = walk.union.measure(&edit, lang);
                    walk.union.fold(&edit, lang, &f);
                }
            }
        }
    }
    walk
}

/// Pass 1: the candidates and the counts.
#[derive(Default)]
pub struct Pass1 {
    pub counts: Counts,
    pub cands: Vec<Cand>,
    /// Population events per session.
    pub per_session: BTreeMap<usize, usize>,
}

impl Pass1 {
    pub fn session(&mut self, ordinal: usize, merged: &mut Merged) {
        let walk = walk_session(ordinal, merged, |walk, e, class, subagent| {
            self.edit(walk, e, class, subagent);
        });
        self.counts.sessions += 1;
        self.counts.summaries += walk.summaries;
    }

    fn edit(&mut self, walk: &Walk, e: &Edit, class: &Class, subagent: bool) {
        let lang = match class {
            Class::Blind => return self.counts.outside[0] += 1,
            Class::Unapplied => return self.counts.outside[1] += 1,
            Class::Unjudged => return self.counts.outside[2] += 1,
            Class::Oversize => return self.counts.outside[3] += 1,
            Class::Judged(lang) => *lang,
        };
        let prose = matches!(lang, Lang::Markdown | Lang::Html);
        let lines = Lines::of(&e.before, &e.after);
        let bits = hits(&lines, prose, &walk.names);
        let c = &mut self.counts;
        c.population[usize::from(e.mode != Mode::Whole)][usize::from(subagent)] += 1;
        for (i, n) in c.admitted.iter_mut().enumerate() {
            *n += usize::from(bits & (1 << i) != 0);
        }
        for (n, arm) in c.commented_arms.iter_mut().zip(commented_arms(&lines)) {
            *n += usize::from(arm);
        }
        *self.per_session.entry(walk.ordinal).or_default() += 1;
        self.cands.push(Cand {
            rank: rank(e),
            bits,
            session: walk.ordinal,
        });
    }
}

/// The first two aggregate lines: the sessions and the population.
pub fn print_population(p: &Pass1, tally: &Tally) {
    let c = &p.counts;
    let [[wm, ws], [fm, fs]] = c.population;
    let [blind, unapplied, unjudged, oversize] = c.outside;
    println!(
        "residue sample: sessions {}, excluded sessions {}, live sessions {}, subagent records {} (unreadable records {})",
        c.sessions, tally.excluded, tally.live, tally.subagent_records, tally.unreadable
    );
    println!(
        "population {}: whole main {wm}, whole subagent {ws}, fragment main {fm}, fragment subagent {fs}; outside: blind {blind}, unapplied {unapplied}, unjudged {unjudged}, oversize {oversize}; sessions with population {}, largest session population {}; continuation summaries skipped {}",
        wm + ws + fm + fs,
        p.per_session.len(),
        p.per_session.values().max().copied().unwrap_or(0),
        c.summaries
    );
    let admitted: Vec<String> = FILTERS
        .iter()
        .zip(c.admitted)
        .map(|(f, n)| format!("{f} {n}"))
        .collect();
    let [exact, broad] = c.commented_arms;
    println!(
        "filters admit: {} (commented arms: exact {exact}, broad {broad})",
        admitted.join(", ")
    );
}

/// The sample's lines: strata filled, how the sample spreads over
/// sessions, and what pass 2 dropped.
pub fn print_sample(choice: &[Vec<Cand>], dropped: [usize; 2], shas: [&str; 2]) {
    let strata: Vec<String> = STRATA
        .iter()
        .zip(choice)
        .map(|(s, c)| format!("{s} {}", c.len()))
        .collect();
    let mut per: BTreeMap<usize, usize> = BTreeMap::new();
    for c in choice.iter().flatten() {
        *per.entry(c.session).or_default() += 1;
    }
    println!(
        "strata filled: {}; distinct sessions in sample {}, largest per-session count in sample {}; oversize_line {}, vanished {}",
        strata.join(", "),
        per.len(),
        per.values().max().copied().unwrap_or(0),
        dropped[0],
        dropped[1]
    );
    println!(
        "events.jsonl sha256 {}; sessions.jsonl sha256 {}",
        shas[0], shas[1]
    );
}
