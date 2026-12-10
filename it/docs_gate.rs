//! G2 generated-docs drift gate (M8; the notice_gate / regen_tables
//! stance). The GENERATED FILE INVENTORY is exactly
//! docs/reference/cli.md and docs/reference/ce-toml.md — only this
//! generator writes them (CE_BLESS=1); a plain run byte-compares, so
//! a hand edit, or a surface change without a regen, is a red CI leg.
//!
//! No second authority anywhere: the CLI page is the real binary's
//! own `--help` output with the subcommand set parsed from the root
//! help (clap enumerates itself); the config page's key population
//! is harvested from serde's deny_unknown_fields refusal (probe,
//! don't guess — the hs_boot lesson), defaults from the ONE Debug
//! rendering of Config::default(), and only the per-key prose is
//! authored here — as a single TSV literal (the main_lang shape; a
//! tuple table would chain against HS_LICENSES under T2).

use crate::common;
use crate::common::repo_root;

use std::collections::BTreeSet;

/// Per-key prose, the only authored content. Key set is asserted
/// equal to the schema both ways: an undocumented field and a dead
/// key are each a red gate naming the offender.
const KEY_DOC_TSV: &str = "\
exclude\tExtra exclude globs, added on top of the built-in defaults (plan §4.1); gitignore syntax, `/` separators only — a `\\` (an escape in this syntax, never a separator) and a leading `!` or `#` are refused by name, a literal metacharacter is written as a class (`[*]`), `dir/` names a directory. A committed ratchet row whose file an exclude (or an ignore file) hides is `dropped`, not removed: `ce check` fails by name (`rows_dropped`, 6.4.0) until `CE_ACCEPT_FENCE=1 ce baseline` owns the exclusion
thresholds.file_lines_warn\tWarn once a source file passes this line count
thresholds.file_lines_fail\tHard file budget: scan fails past it, and the guard refuses a write that grows a file past it (a file already past it may keep or shrink, so it can be split one step at a time)
thresholds.fn_lines_warn\tWarn once a function passes this line count
thresholds.fn_lines_fail\tFail once a function passes this line count
thresholds.params_warn\tWarn once a function takes more parameters than this
thresholds.cyclomatic_warn\tWarn past this cyclomatic complexity
thresholds.cognitive_warn\tWarn past this cognitive complexity
thresholds.cognitive_fail\tFail past this cognitive complexity. `0` — the default — is the published \"no hard line\", so the complexity axis ships with no absolute limit at all: the plan's own §4.1 evidence row records that cognitive complexity has no support on the correctness axis, and a metric this project declines to over-claim gets no wall by default. Declaring one arms `ce scan`'s fail tier (and `[[rules.class]]`) and nothing else — the score's complexity axis still charges against `cognitive_warn` alone, so turning this on never moves a score, and the PreToolUse hook never reads it (its budget legs are line counts; the hook's only parse is the flow class's lowering, which reads no complexity)
thresholds.nesting_warn\tWarn past this block-nesting depth
guard.mode\tExplicit hook tier for the classes `[guard]` owns — the T1/T2 duplicate write and the hard-budget breach: observe / warn / ask / deny; unset = per-class route defaults (deny for those two FPR-promoted classes, observe otherwise). The tombstone class is NOT one of them: a class with a key of its own decides at that key (`[tombstone] tier`). Any other value is a typo, not a tier: it resolves to observe and the SessionStart line, `ce doctor` and the observe feed all name it, so a mistyped mode can never look armed
guard.zone_tiers\tArm the graded-zone tier map (plan v2.7): a write landing <25% into (softLine, hard budget] stays observe, 25–75% warns, >75% asks. Default OFF — the measured record is the `zone_tiers` section of docs/FPR-REPLAY.md (one corpus over the 1% line, so the default stays off) and the factory value is held against that ledger by cli/tests/it/fpr_zone_gate.rs; until a repo opts in the zone is feed-only, and the observe feed records the mapped tier when armed
dedup.budget\tOnly-shrink clone-block budget; `ce dedup --check` fails when the repo exceeds it
deadcode.block\tThe states that fail `ce deadcode --check` and `ce check` (`dead_added`), out of `\"orphaned\"` (the baseline's graph held the file and did not call it unreferenced) and `\"born\"` (that graph did not hold it); default empty — an unreferenced file is listed and blocks nothing (plan v2.35, the dead-file amendment). Every unreferenced file's state, root or dependent, is read against what `ce-baseline.json` records (`deadPoint`: the day's file nodes and the unreferenced ones among them, written by `ce baseline`); the unreferenced files in a listed state form a set whose roots block, so both commands fail exactly when that set is not empty. Declared while `ce-baseline.json` holds no comparison point, both commands refuse by name (exit 2) until `CE_ACCEPT_BASELINE=1 ce baseline .` writes one (then commit the file). `\"standing\"` is refused at load with its reason — the inventory never blocks: declare an entry or delete the file — and any other word by name. A file renamed after the baseline reads `born`. Order and repeats do not matter: the list enters the knob fingerprint as a sorted set, the empty default leaves it alone
graph.entry_globs\tExtra liveness roots for the deadcode judgment, beyond the mechanical entry conventions; the exclude list's dialect (`dir/` selects the directory's files; `src/**/*.ts` and every other pattern read as written)
graph.crate_roots\tRust crate roots of a tree whose manifest lives elsewhere (the test-suite submodule is a slice of the `cli` package): root-relative exact paths. A declared root mounts its `mod` children and anchors `crate::` paths like a manifest target, and is one for the deadcode entry role; a declared path that is not a walked Rust file is refused by name
graph.scc_floor\tThe cycle floor: the smallest strongly connected component the graph's cycle table and the score's cycle axis count as a cycle — one knob, two faces (graph/1 `sccFloor`, verdict/1 threshold `cycleFloor`). Absent = 2, a lone file is never a cycle; 1 counts a file exactly when it imports itself; 0 is refused by name
graph.search_roots\tA table of language name → root-relative directories that language's ladder consults (plan v2.30): `c = [\"third_party/include\"]` is where a C or C++ `#include \"x.h\"` looks when the including file's directory holds no `x.h` (two declared roots holding two different files refuse as ambiguous; the compile database answers after them (`compile_commands.json`, `build/compile_commands.json` or `compile_flags.txt`, the three names clangd probes), and for a file no compile chain reaches an `include` directory beside the including file's directory or any ancestor of it is read by convention, undeclared); `java = [\"src/main/java\"]` settles a class or a package that two walked files or directories answer — one package in two source roots — by the one under a declared directory, where the ladder otherwise refuses as ambiguous; `lua = [\"lib\"]` joins the directories a `require` searches (the requiring file's own directory, the root, `src`, `lua` and every template the tree's own files write into `package.path`), each tried as `name.lua` then `name/init.lua` (a `vendor` directory would be refused: the walk excludes it by name, so it holds no walked file); `r = [\"lib\"]` is where a `source(\"x.R\")` looks after the sourcing file's directory and the root; `html = [\"site\"]` is the deployment root a page's root-relative `/x` resolves under; declared, it replaces the root the page's own URL derives (its canonical, `og:url` or own-language `hreflang` alternate) and the one ancestor directory holding the path, which are read only when nothing is declared (two declared roots holding it refuse as ambiguous). The keys are `c` (C++ shares it), `lua`, `java`, `r`, `html`; any other key is refused at load, and a directory holding no walked file is refused by the walk
score.weights\tPer-axis weight numerators by axis name (size / complexity / clone / docdup / deadcode / churn / cycle); an unlisted axis keeps the equal default — except `deadcode`, which weighs 0 unless named (plan v2.35, the dead-file amendment: a class that may not block by default may not pull the score under a floor by default either; `deadcode = 1` turns the axis on as it was before). The weights layer the extent: the heaviest axes' named lines count fully before a lighter axis's join them, and a weight of 0 takes its axis out of the score
score.soft_line_k\tRelative soft line: the multiplicative-MAD exponent k in S = clamp(median*r^k, [200,500]) (default 2)
score.rewrite_num\tChurn axis rewrite-share threshold, ratio numerator (cross-multiplied); ≥ 1 — at 0 every churned entity would read rewrite-heavy, so 0 is refused at load by name
score.rewrite_den\tChurn axis rewrite-share threshold, ratio denominator
score.cochange_floor\tCo-change count at which a pair counts as entangled; ≥ 1 — at 0 every pair would read hot, so 0 is refused at load by name
score.viol_cost\tThe score's strictness dial, relative to its neutral value 10 (`violCostNeutral`): score = ⌊scale · (1 − (viol_cost ⁄ 10) · E ⁄ L)⌋, floored at 0, where E is the lines a finding names and L the tree's lines — at 10 the score is the scale times the share of lines no finding names, above 10 harsher (it may reach 0 by choice), below 10 gentler; ≥ 1 — at 0 the score sits at the scale and no floor can fail, so 0 is refused at load by name
score.default_weight\tWeight of any axis the weights table does not name (the dead axis excepted: unnamed, it weighs 0)
score.score_scale\tThe score's full scale (per-mille by default)
score.tol_num\tRatchet ratio leg numerator: a ceiling may grow to ceiling*tol_num/tol_den in one edit
score.tol_den\tRatchet ratio leg denominator
score.tol_abs\tRatchet absolute leg on the file-lines rows: or by this many lines, whichever is larger
score.tol_abs_coc\tRatchet absolute leg on the function cognitive-complexity rows: or by this many points, whichever is larger (9.0.0; default 1 — the +10 lines leg never applied to a complexity row)
structure.layout\tDeclared directory weights the divergence axis judges against; keys are root-relative directories, \".\" the catch-all bin
trend.min_points\tHistory points required before a slope is judged
trend.decline_floor_micro\tDecline floor in millionths of the full scale per day (one point a day at scale 1000 = 1000); declaring it arms the trend fail bit
rules.class	Path classes with their own size and complexity lines (plan v2.13): an array of tables, each with a local `name`, its `globs` (the exclude list's dialect through the exclude list's own parser — gitignore syntax, `dir/` the directory's files; the first declared match owns a path, an unmatched path keeps the global table) and `knobs` — `file_lines_warn`, `file_lines_fail`, `cognitive_warn`, `cognitive_fail`, `fn_lines_warn`, `fn_lines_fail`, `ratchet_tolerance`, `cognitive_ratchet_tolerance`; an absent knob inherits the global line. The score reads the size and complexity three, the scan ladder the six lines — `cognitive_fail` (v2.24) among them, so a class may carry a complexity wall the rest of the tree does not — and `ratchet_tolerance` (5.1.0) is the class's own ADR-006 allowance in lines: declared, it replaces BOTH global legs, so `0` freezes the class at its current ceilings and the global `max(+2%, +10)` never applies; `cognitive_ratchet_tolerance` (6.4.0) is the same allowance for the fn-complexity rows alone — declared, it replaces `ratchet_tolerance` for those rows, so a class may freeze its lines and still allow complexity growth, or the reverse. At most 64 classes, each class's ladder must climb, and only a class's index and knobs ever cross the wire. Since 6.0.0 the baseline records a fingerprint of the WHOLE parsed config — every table, not just this one — and since O39 that fingerprint is the CANONICAL effective knob set: the values that differ from the shipped defaults, so comments, key order, a knob spelled at its default and an optional knob nobody declared leave it alone, and a class's `name` is a label outside it (a rename is silence); editing any effective knob fails `ce check` by name (`knobs_digest`) until `CE_ACCEPT_FENCE=1 ce baseline` re-pins the same ceilings under the new config (refused when anything else held) or `CE_ACCEPT_BASELINE=1` names a new floor, so neither a glob edit nor a `[score]` edit can move every line in silence. Since 6.4.0 `ce scan` judges the same fence (`knobs_digest` among its named conditions, exit 1), and the PreToolUse hook judges budgets with the SHIPPED thresholds, exclude list and classes while the config drifts, naming the fence in its deny reason — a drifted config is an unverified document, and a hook that kept any part of it would let the edit that produced the drift choose its own budget. Enabling classes changes what the score judges a file against — scores are not comparable across that switch
rules.pack.no_dir_cycles	The built-in rule pack (plan v2.33): the `[rules.pack]` table switches on common architecture checks without writing CE Datalog. The core renders each declared item to CE Datalog — assertions and helper rules spelled `pack_…`, a reserved prefix (a rule of yours that defines one is program error 7) — and lexes that text between the prelude and the rules file, so `ce rules`, the MCP `rules` tool, the GUI's Query screen and `ce query` judge the pack beside the rules file's assertions, every violation a witness row with its proof; `ce query --prelude` prints the rendered text. Like `file`, the table is never a knob — the knob fingerprint drops it (config::canonical rule 7), so switching a check on touches no baseline. `true`: no two directories reference each other, directly or through others — `pack_no_dir_cycles(D, E)`, one row per pair, over the transitive closure of the prelude's `dir_ref`
rules.pack.fan_in_max	A file referenced by more than this many other files is a violation, `pack_fan_in_max(G, N)` (file nodes only, any reference kind); absent = not judged
rules.pack.fan_out_max	A file referencing more than this many other files is a violation, `pack_fan_out_max(F, N)` (file nodes only, any reference kind); absent = not judged
rules.pack.layers	Ordered globs, top layer first (the rules file's glob dialect, read through its own `in(F, \"glob\")`): a file in a lower layer may not reference a file in a higher one (file nodes only: an asset or a prose page a glob matches is no file) — one assertion `pack_layers_<i>_<j>(F, G)` per ordered pair i > j, a file belonging to every layer whose glob it matches. Fewer than two globs, more than 16, or a glob holding a quote or a newline is refused by name; a glob the dialect cannot read is an error at its place in the pack (`pack line:column`)
rules.pack.forbid	Pairs `[from, to]` of globs: a file matching the first may not reference a file matching the second (file nodes only) — `pack_forbid_<k>(F, G)` per pair, at most 64 pairs; a glob holding a quote or a newline is refused by name, and one the dialect cannot read is an error at its place in the pack
rules.file\tThe rules file `ce rules` judges and `ce query` builds on (plan v2.31 step 2): a path relative to the project root, never a knob — the knob fingerprint drops it (config::canonical rule 7), so naming or moving it touches no baseline. Unset = `ce.rules` at the root when it exists, and no file at all is zero assertions (`ce rules` says so and exits 0); a file named here must exist, and a missing one is refused by name. `ce query --file` and the MCP tools' `file` argument override it for one question
tombstone.tier\tThe tombstone class's own hook tier: observe / warn / ask / deny; unset = the core's factory value `deny` (plan v2.36 step 7, argued by the record in docs/FPR-TOMBSTONE.md: strict 4 of 852 events on this repository, 0 of 400 on requests). `[guard] mode` does not reach this class — a class with a key of its own decides at that key. `tier = \"observe\"` is the one-line way back: measured and recorded, silent. A site only an instruction made speaks at warn at most, whatever the tier. Any other value is refused at load by name, so a mistyped tier can never look armed
tombstone.budget\tSites one changeset may carry before the class's condition holds (`sites > budget`, judged by the core over tombstone/2); unset = the factory value 0, whether or not a tier is declared (plan v2.36 step 7), so a project that declares a tier and no budget speaks at that tier on the first site; the judgment reaches the observe feed either way
tombstone.ledger\tFiles declared to hold the changelog role, in the exclude list's dialect (`dir/` the directory's files): exempt whole and counted `declared` in the feed — the backstop for a ledger neither the path, the shape nor the segment witness reads
tombstone.terms\tThe repository's own vocabulary: words that never spell a name, whole or as a word of a compound (`pork` declared keeps `braise_pork` out and leaves `braise` in); matched case-insensitively
tombstone.instructions\tWhether the UserPromptSubmit leg reads the prompt at all; unset = true. The leg records only fingerprints of the names a prompt asks to remove or avoid (keys and counts, never text), and the PreToolUse, Stop and `ce commitmsg` legs bind the live ones as one more tombstone source, a site only an instruction made capped at warn; `false` = nothing is read, no line is written and no leg binds an instructed name
cancel.tier\tThe cancel class's hook tier for every kind `[cancel.kinds]` does not name (plan v2.36 steps 5-7): code a change left in place but disabled, kind 0 `commented` (code lines that became comment lines or a bare string with the same text), kind 1 `switched` (kept code turned off by a new constant-false condition, or left after a jump statement where it can no longer run), kind 2 `overridden` (a kept write overridden by a new one before anything reads it, or a kept definition replaced by a new one of the same name), kind 3 `inverse` (one term added and subtracted in the same sum, or a statement directly undone by the next) and kind 4 `shell` (a unit that kept its signature and lost its body, or a parameter renamed to `_` plus its old name while its reads were cut): off / observe / warn / deny. Unset = each kind at the core's factory tier, set by the kind's own record in docs/FPR-RESIDUE.md: `commented` and `overridden` deny, `switched`, `inverse` and `shell` off. `off` = not measured: no hook leg reads a file for the kind or writes a line; `tier = \"off\"` is the one-line way back for the whole class. `ask` and any other value are refused at load by name
cancel.budget\tSites one changeset may carry before the cancel class's condition holds, one number for the class, judged by the core over cancel/1 per tier group: the deny kinds' sites block past it, the warn-or-deny kinds' sites are said past it, an observe kind's are recorded only (a warn kind never helps a block); unset = the factory value 0, whether or not a tier is declared (plan v2.36 step 7); the judgment reaches the observe feed either way
cancel.kinds\tA table of kind name → tier (`[cancel.kinds]`, plan v2.36 step 7): a kind named there judges at that tier whatever `tier` says, so a project turns one kind up or down without carrying the other four (`switched = \"warn\"`, `commented = \"off\"`). The tiers are `tier`'s four; a name that is no kind of the class is refused at load by name
flow.tier\tThe intra-function dead-code class's own hook tier (plan v2.31 step 5): observe / warn / ask / deny; unset = observe. `[guard] mode` does not reach this class, and a tier speaks only for a finding in a language the precision gate admitted (`flow::judged_mask`: the languages whose blind-reviewed exam passed), so a finding in any other language, and every unused parameter, stays advisory; the Stop leg never blocks at any tier, and `ce flow --check` exits 1 only at `deny` with a judged finding. Any other value is refused at load by name, so a mistyped tier can never look armed
ui.lang\tThe project's console language, `en` or `zh` (any other value is refused at load by name): the third selector — `--lang` wins, then `CE_LANG`, then this key — read where the console face loads its config, so `ce` commands, the hooks' refusal sentences and the git hooks answer in it; never `--help`, which renders before a project is known, and never the GUI, which keeps its own language button. Outside the knob fingerprint: a language moves no line
";

/// Keys a section still parses but the loader refuses by name: they are
/// not documented as keys (no row), the section states the refusal once.
/// `section \t keys (space separated) \t the sentence under the section`.
const RETIRED_TSV: &str = "\
score\tsize_penalty_max dead_indeg_ceil\t`size_penalty_max` and `dead_indeg_ceil` retired in 1.10.0: the score is the extent law, and the split advisory's P_max is a constant of the core. A `ce.toml` that declares either is refused at load by name: `ce.toml [score] <key>: retired in 1.10.0 (the score no longer reads it); remove the key`.
";

const GEN_BANNER: &str = "<!-- GENERATED — do not edit. \
Regenerate: CE_BLESS=1 cargo test --manifest-path cli/Cargo.toml \
--test it docs_gate::. \
CI reddens when this file drifts from its regeneration. \
Length rides the CLI surface (a machine-generated projection, the \
hs_boot stance), so the scan's file-lines warn on the CLI page is an \
accounted standing warn, not maintained prose over budget. -->";

/// One `--help` face off the real binary, language pinned to en.
fn help_of(sub: Option<&str>) -> String {
    let args: Vec<&str> = sub.into_iter().chain(["--help"]).collect();
    let out = common::run_ce_env(std::path::Path::new(env!("CARGO_MANIFEST_DIR")), &args, &[]);
    assert!(out.status.success(), "`ce {sub:?} --help` exited nonzero");
    String::from_utf8(out.stdout)
        .expect("utf8")
        .replace("\r\n", "\n")
}

/// Subcommand names off the root help's `Commands:` section — clap's
/// own enumeration, so a new subcommand reaches the page with no
/// second list to forget. Name lines sit at exactly two spaces;
/// wrapped about-text is indented deeper.
fn subcommands(root_help: &str) -> Vec<String> {
    root_help
        .split("Commands:")
        .nth(1)
        .expect("root help has a Commands: section")
        .lines()
        .skip_while(|l| l.trim().is_empty())
        .take_while(|l| l.starts_with("  "))
        .filter(|l| !l.starts_with("    "))
        .filter_map(|l| l.split_whitespace().next())
        .filter(|n| *n != "help")
        .map(str::to_string)
        .collect()
}

fn cli_page() -> String {
    let root = help_of(None);
    let mut s = format!(
        "{GEN_BANNER}\n\n# `ce` command reference\n\nEvery block below is \
         the binary's own `--help` output (English face; `--lang zh`, \
         `CE_LANG=zh` or the project's `[ui] lang = \"zh\"` in ce.toml switches \
         the console at runtime, in that order of precedence).\n\nA `[ROOT]` names the \
         analysis SCOPE; the project's state (`ce.toml`, `ce-baseline.json`, `.ce/`) belongs \
         to the nearest ancestor holding a `ce.toml` or a `.git`. A scope below that project \
         keeps its own index at `.ce/scope/<scope>/index.db` and its report paths stay \
         relative to the scope; the project's shared `.ce/index.db`, the one the hooks read, \
         is written only by a run rooted at the project. Every path git answers is read \
         relative to the root, so a `ce.toml` project below git's toplevel sees its own \
         history.\n\nA core is killed after `CE_CORE_DEADLINE_SECS` s (default 60) without progress \
         (request bytes taken or CPU spent) or past `CE_CORE_CPU_BUDGET_SECS` CPU s (default 600) on one \
         request; the command fails naming the request (kind, line bytes), the bytes written, the core's CPU and \
         its page faults on the request (page-ins on macOS).\n\n## ce\n\n```text\n{root}```\n"
    );
    for sub in subcommands(&root) {
        let h = help_of(Some(&sub));
        // a nested subcommand would silently under-document — red
        // here forces the generator to grow with the surface
        assert!(!h.contains("Commands:"), "nested commands under `ce {sub}`");
        s += &format!("\n## ce {sub}\n\n```text\n{h}```\n");
    }
    s
}

/// serde's own field list for one ce.toml table, harvested from the
/// deny_unknown_fields refusal a canary key provokes: every
/// backticked name after "expected".
fn probed_keys(section: Option<&str>) -> BTreeSet<String> {
    let doc = match section {
        None => "__canary__ = 1".to_string(),
        Some(s) => format!("[{s}]\n__canary__ = 1"),
    };
    let err = toml::from_str::<codeeraser::config::Config>(&doc)
        .expect_err("canary key must be refused")
        .to_string();
    let tail = err
        .split("expected")
        .nth(1)
        .unwrap_or_else(|| panic!("no expected-fields list in: {err}"));
    tail.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

/// (field, value-literal) pairs at one brace depth of a Debug
/// rendering — Config::default() is the single machine source for
/// every default shown on the page.
fn debug_pairs(dbg: &str) -> Vec<(String, String)> {
    let inner = dbg
        .split_once('{')
        .and_then(|(_, r)| r.rsplit_once('}'))
        .expect("struct Debug shape")
        .0;
    let (mut out, mut depth, mut start) = (Vec::new(), 0usize, 0);
    for (i, b) in inner.bytes().enumerate() {
        match b {
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth -= 1,
            b',' if depth == 0 => {
                push_pair(&mut out, &inner[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    push_pair(&mut out, &inner[start..]);
    out
}

fn push_pair(out: &mut Vec<(String, String)>, field: &str) {
    if let Some((k, v)) = field.split_once(':') {
        out.push((k.trim().to_string(), v.trim().to_string()));
    }
}

/// Empty containers and None all mean the same thing on this page.
fn default_cell(v: &str) -> String {
    match v {
        "None" | "[]" | "{}" => "*(absent)*".into(),
        _ => format!("`{v}`"),
    }
}

/// A section's fields: serde's key list held to its Debug fields (a
/// future rename would split the two sources — red, never a silently
/// wrong page), every sub-table spread into its own dotted keys
/// (`[rules.pack]`'s five as `pack.no_dir_cycles` … under `[rules]`).
fn held(section: &str, dbg: &str) -> Vec<(String, String)> {
    let fields = debug_pairs(dbg);
    let named: BTreeSet<String> = fields.iter().map(|(k, _)| k.clone()).collect();
    let probed = probed_keys(Some(section));
    assert_eq!(probed, named, "[{section}] serde/Debug field sets differ");
    let mut out = Vec::new();
    for (k, v) in fields {
        if is_section(&v) {
            let sub = held(&format!("{section}.{k}"), &v);
            out.extend(sub.into_iter().map(|(n, d)| (format!("{k}.{n}"), d)));
        } else {
            out.push((k, v));
        }
    }
    out
}

/// One markdown table for one group of keys, defaults joined from
/// the Debug pairs, prose from the TSV; `used` collects coverage for
/// the final set-equality check.
fn key_table(prefix: &str, fields: &[(String, String)], used: &mut BTreeSet<String>) -> String {
    let doc: std::collections::HashMap<&str, &str> = KEY_DOC_TSV
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .collect();
    let mut s = String::from("| key | default | meaning |\n|---|---|---|\n");
    for (k, v) in fields {
        let full = if prefix.is_empty() {
            k.clone()
        } else {
            format!("{prefix}.{k}")
        };
        let text = doc
            .get(full.as_str())
            .unwrap_or_else(|| panic!("no TSV doc line for `{full}`"));
        s += &format!("| `{k}` | {} | {text} |\n", default_cell(v));
        used.insert(full);
    }
    s
}

fn config_page() -> String {
    let dbg = format!("{:?}", codeeraser::config::Config::default());
    let top = debug_pairs(&dbg);
    let mut used = BTreeSet::new();
    let mut s = format!(
        "{GEN_BANNER}\n\n# `ce.toml` reference\n\nDeclarative-only by design \
         (plan §5.9): no executable fields, ever. An unknown key is a parse \
         error (`deny_unknown_fields`) — the guard then degrades to observe \
         and NAMES the error instead of silently dropping a mistyped policy. \
         An *(absent)* judgment knob means the Haskell core's own default \
         judges; every report echoes its effective values under `knobs`.\n"
    );
    let leaves: Vec<_> = top
        .iter()
        .filter(|(_, v)| !is_section(v))
        .cloned()
        .collect();
    s += &format!("\n## Top level\n\n{}", key_table("", &leaves, &mut used));
    for (name, v) in top.iter().filter(|(_, v)| is_section(v)) {
        let (keys, note) = retired_in(name);
        let mut fields = held(name, v);
        let before = fields.len();
        fields.retain(|(k, _)| !keys.contains(&k.as_str()));
        assert_eq!(
            before - fields.len(),
            keys.len(),
            "[{name}] a retired key is not a field: {keys:?}"
        );
        s += &format!("\n## [{name}]\n\n{}", key_table(name, &fields, &mut used));
        if let Some(note) = note {
            s += &format!("\n{note}\n");
        }
    }
    let tsv: BTreeSet<String> = KEY_DOC_TSV
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(k, _)| k.to_string())
        .collect();
    assert_eq!(
        tsv, used,
        "TSV keys != schema keys (dead or missing doc line)"
    );
    s
}

/// The retired keys of one section and the sentence that states their refusal.
fn retired_in(section: &str) -> (Vec<&'static str>, Option<&'static str>) {
    RETIRED_TSV
        .lines()
        .filter_map(|l| {
            let mut cols = l.splitn(3, '\t');
            Some((cols.next()?, cols.next()?, cols.next()?))
        })
        .find(|(sec, _, _)| *sec == section)
        .map_or((Vec::new(), None), |(_, keys, note)| {
            (keys.split(' ').collect(), Some(note))
        })
}

fn is_section(v: &str) -> bool {
    v.split_once(" {")
        .is_some_and(|(t, _)| t.chars().all(|c| c.is_ascii_alphanumeric()))
}

#[test]
fn cli_reference_matches_its_regeneration() {
    common::assert_matches_golden(&cli_page(), &repo_root().join("docs/reference/cli.md"));
}

#[test]
fn config_reference_matches_its_regeneration() {
    // the top-level probe must see every section the page renders —
    // ties the section walk itself to serde's own key list
    let probed = probed_keys(None);
    let dbg = format!("{:?}", codeeraser::config::Config::default());
    let named: BTreeSet<String> = debug_pairs(&dbg).iter().map(|(k, _)| k.clone()).collect();
    assert_eq!(probed, named, "top-level serde/Debug field sets differ");
    common::assert_matches_golden(
        &config_page(),
        &repo_root().join("docs/reference/ce-toml.md"),
    );
}
