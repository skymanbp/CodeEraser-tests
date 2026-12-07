use super::*;
use serde_json::json;

/// One feed line from a spec: `t` a tick, else space-separated parts —
/// `n<key>.<kind>.<shapes>` a names row, `w<key>.<chars>.<kind>.<shapes>`
/// a wide row, `r<key>` a revoked key. Every spec line is an `instruct`
/// line; `x` is a line of another event, which the fold skips.
fn line(spec: &str) -> Value {
    if spec == "x" {
        return json!({"event": "tombstone"});
    }
    let (mut names, mut wide, mut revoked) = (vec![], vec![], vec![]);
    for part in spec.split(' ').filter(|p| *p != "t") {
        let ints: Vec<u64> = part[1..].split('.').map(|n| n.parse().unwrap()).collect();
        match &part[..1] {
            "n" => names.push(ints),
            "w" => wide.push(ints),
            _ => revoked.push(ints[0]),
        }
    }
    json!({"event": "instruct", "names": names, "wide": wide, "revoked": revoked})
}

/// The live set as `key:age:kind:shapes:chars` cells (`-` no chars),
/// space-separated; `-` when empty.
fn cells(live: &Live) -> String {
    let all: Vec<String> = live
        .keys
        .iter()
        .map(|(k, v)| {
            let c = v.chars.map_or("-".into(), |c| c.to_string());
            format!("{k}:{}:{}:{}:{c}", v.age, v.kind, v.shapes)
        })
        .collect();
    if all.is_empty() {
        "-".into()
    } else {
        all.join(" ")
    }
}

/// `lines (| between) => live after them`, the lifetime 2 (the shipped
/// `instruct_live_prompts`). Birth; two ticks; expiry at the boundary
/// (the third tick takes the age past 2); renewal by re-instruction
/// while live (masks or-ed) and afresh once expired; revocation, and a
/// new instruction after it; a wide key; a window that lost the birth
/// line; a GENERIC-only key (live here, binding nothing below); a line
/// of another event is no tick.
const CASES: &str = "
n11.1.2 => 11:0:1:2:-
n11.1.2 | t => 11:1:1:2:-
n11.1.2 | t | t => 11:2:1:2:-
n11.1.2 | t | t | t => -
n11.1.2 | t | n11.2.1 | t | t => 11:2:3:3:-
n11.1.2 | t | t | t | n11.2.1 => 11:0:2:1:-
n11.1.2 | r11 => -
n11.1.2 | r11 | n11.2.2 => 11:0:2:2:-
w33.4.1.2 => 33:0:1:2:4
t | t => -
n44.1.8 | t => 44:1:1:8:-
n11.1.2 | x | x | x => 11:0:1:2:-
";

#[test]
fn the_fold_keeps_what_the_lifetime_keeps() {
    for (spec, want) in crate::testutil::case_table(CASES, 12) {
        let lines: Vec<Value> = spec.split(" | ").map(line).collect();
        assert_eq!(cells(&Live::fold(&lines, 2)), want, "case `{spec}`");
    }
}

/// The boundary, with the shipped value 2: the instructing prompt is age
/// 0; the next three prompts each tick (the key was live before each),
/// the third of them taking it to age 3 — expired; the fourth later
/// prompt finds nothing live and writes nothing.
#[test]
fn ticks_run_until_the_tick_that_records_the_expiry() {
    let mut lines = vec![line("n11.1.2")];
    let mut ticked = 0;
    while Live::fold(&lines, 2).ticks() {
        lines.push(line("t"));
        ticked += 1;
    }
    assert_eq!(ticked, 3);
    assert!(Live::fold(&lines, 2).keys.is_empty());
}

/// The binding set: live keys whose shapes meet the bind mask, split by
/// kind, wide ones by char count; a GENERIC-only key binds nothing.
#[test]
fn the_binding_set_is_the_live_keys_whose_shapes_bind() {
    let lines: Vec<Value> = ["n11.1.2 n22.2.1 n44.1.8 n55.3.4", "w33.4.2.1"]
        .map(line)
        .to_vec();
    let b = Live::fold(&lines, 2).binding(7);
    let got = (
        b.remove.iter().copied().collect::<Vec<_>>(),
        b.avoid.iter().copied().collect::<Vec<_>>(),
        b.wide.get(&4).cloned().unwrap_or_default(),
    );
    assert_eq!(got, (vec![11, 55], vec![22, 33, 55], [33].into()));
    let sources = [11, 22, 44, 55].map(|k| b.source(k));
    assert_eq!(sources, [SOURCE_REMOVE, SOURCE_AVOID, 0, 12]);
    assert!(Live::fold(&[line("n44.1.8")], 2).binding(7).is_empty());
}
