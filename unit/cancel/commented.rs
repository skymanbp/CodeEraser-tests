use crate::cancel::KIND_COMMENTED;
use crate::cancel::table::holds;

/// `language | before | after | rows / counts aside` (table.rs): (u)
/// lines a block comment now holds unchanged; (l) a removed line and a
/// comment in its hunk with the same text; Python's bare string holding
/// a run whose blank line does not end it; a leader match in another
/// hunk counted `far`; a comment that only moved, and a comment turned
/// back into code, no candidate; a second removed line whose own-hunk
/// match is taken is no `far`; a Markdown page is not read. Part C: a
/// line a parse error covers has no role — two fragments cut inside a
/// string correspond through nothing (`unparsed` 1) — and a syntax error
/// in one function leaves a commented block in another found.
const CASES: &str = "\
rust | fn f(x: u8) -> u8 {⏎    let y = x + 1;⏎    let z = y * 2;⏎    z⏎} | fn f(x: u8) -> u8 {⏎    /*⏎    let y = x + 1;⏎    let z = y * 2;⏎    */⏎    x⏎} | 3,14,2,0,7 / 0,0,0,0,0
rust | fn f(x: u8) -> u8 {⏎    let y = x + 1;⏎    let z = y * 2;⏎    z⏎} | fn f(x: u8) -> u8 {⏎    // let y = x + 1;⏎    // let z = y * 2;⏎    x⏎} | 2,14,0,2,7 / 0,0,0,0,0
python | def f(x):⏎    y = x + 1⏎⏎    z = y * 2⏎    return x | def f(x):⏎    \"\"\"⏎    y = x + 1⏎⏎    z = y * 2⏎    \"\"\"⏎    return x | 3,10,2,0,5 / 0,0,0,0,0
python | def f(x):⏎    y = x + 1⏎    return y⏎⏎⏎def g(x):⏎    return x | def f(x):⏎    return x⏎⏎⏎def g(x):⏎    # y = x + 1⏎    return x | - / 0,1,0,0,0
python | def f(x):⏎    # y = x + 1⏎    return x | def f(x):⏎    return x⏎        # y = x + 1 | - / 0,0,0,0,0
python | def f(x):⏎    # y = x + 1⏎    return x | def f(x):⏎    y = x + 1⏎    return x | - / 0,0,0,0,0
python | def f(x):⏎    log(x)⏎    log(x)⏎    return x | def f(x):⏎    # log(x)⏎    return x | 2,4,0,1,4 / 0,0,0,0,0
markdown | # Notes⏎⏎One line.⏎Two line. | # Notes⏎⏎<!--⏎One line.⏎Two line.⏎--> | - / 0,0,0,0,0
python | total = compute(a, b)⏎other = total * 2⏎\"\"\"tail of a docstring | \"\"\"⏎total = compute(a, b)⏎other = total * 2⏎\"\"\"tail of a docstring | - / 0,0,0,0,1
rust | fn broken(x: u8) -> u8 {⏎    let y = x +;⏎    y⏎}⏎⏎fn f(x: u8) -> u8 {⏎    let y = x + 1;⏎    let z = y * 2;⏎    z⏎} | fn broken(x: u8) -> u8 {⏎    let y = x +;⏎    y⏎}⏎⏎fn f(x: u8) -> u8 {⏎    // let y = x + 1;⏎    // let z = y * 2;⏎    x⏎} | 7,14,0,2,7 / 0,0,0,0,1";

#[test]
fn commented_lines_correspond_by_their_two_ways() {
    holds(KIND_COMMENTED, CASES);
}
