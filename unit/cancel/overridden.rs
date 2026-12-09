//! Kind 2's measurement (plan v2.36 step 6): way (n) on the languages
//! whose table says a later definition replaces an earlier one, and on
//! one where it does not compile; way (d) over synthetic flow findings.

use super::KIND;
use crate::cancel::table::{finding, flowed, holds};

/// `language | before | after | rows / degraded,far,consts,unread,unparsed`.
const REDEFINED: &str = "\
python | def f(x):⏎    y = g(x)⏎    return y + 1⏎⏎def h(x):⏎    return x | def f(x):⏎    y = g(x)⏎    return y + 1⏎⏎def h(x):⏎    return x⏎⏎def f(x):⏎    return x | 1,10,1,1,1 / 0,0,0,0,0
python | def f(x):⏎    y = g(x)⏎    return y + 1 | def f(x):⏎    return x⏎⏎def f(x):⏎    y = g(x)⏎    return y + 1 | - / 0,0,0,0,0
lua | function f(x)⏎  local y = g(x)⏎  return y + 1⏎end | function f(x)⏎  local y = g(x)⏎  return y + 1⏎end⏎⏎function f(x)⏎  return x⏎end | 1,11,1,1,1 / 0,0,0,0,0
r | f <- function(x) {⏎  y <- g(x)⏎  y + 1⏎} | f <- function(x) {⏎  y <- g(x)⏎  y + 1⏎}⏎⏎f <- function(x) {⏎  x⏎} | 1,9,1,1,1 / 0,0,0,0,0
typescript | function f(x) {⏎  const y = g(x);⏎  return y + 1;⏎} | function f(x) {⏎  const y = g(x);⏎  return y + 1;⏎}⏎⏎function f(x) {⏎  return x;⏎} | - / 0,0,0,0,0";

#[test]
fn a_later_definition_over_a_kept_one_is_a_row() {
    holds(KIND, REDEFINED);
    // a definition added BEFORE the kept one is the near miss, no row
    let before = "def f(x):
    y = g(x)
    return y + 1
";
    let after = "def f(x):
    return x

def f(x):
    y = g(x)
    return y + 1
";
    let (rows, m) = flowed(before, after, [vec![], vec![]], KIND);
    assert!(rows.is_empty() && m.redefined_before == 1, "{rows:?} {m:?}");
}

#[test]
fn a_kept_write_an_added_one_took_over_is_a_row() {
    let store = |line| finding("dead_store", (line, line), Some("rate"));
    let stores = |before, after, found| {
        let (rows, m) = flowed(before, after, found, KIND);
        (rows, m.store_alone)
    };
    let before = "def f(x):\n    rate = x\n    return rate\n";
    let after = "def f(x):\n    rate = x\n    rate = 0.1\n    return rate\n";
    assert_eq!(
        stores(before, after, [vec![], vec![store(2)]]),
        (vec!["2,3,1,1,0".into()], 0)
    );
    // the dead store was there before: no row
    let was = "def f(x):\n    rate = x\n    rate = 0.2\n    return rate\n";
    let now = "def f(x):\n    rate = x\n    rate = 0.2\n    y = 1\n    return rate\n";
    assert_eq!(
        stores(was, now, [vec![store(2)], vec![store(2)]]),
        (vec![], 0)
    );
    // the later write is the kept one, the dead store the added one: no row
    let added_first = "def f(x):\n    rate = 0.1\n    rate = x\n    return rate\n";
    assert_eq!(
        stores(before, added_first, [vec![], vec![store(2)]]),
        (vec![], 0)
    );
}

/// Ruling K2: a store the before side already found unread is no store
/// a later write took over; one whose read the change removed is.
#[test]
fn a_store_already_unread_is_not_read() {
    let at = |kind, line| finding(kind, (line, line), Some("x"));
    let never = "def f(a):\n    x = g(a)\n    return 0\n";
    let later = "def f(a):\n    x = g(a)\n    x = h(a)\n    return 0\n";
    let (rows, m) = flowed(
        never,
        later,
        [vec![at("unused_local", 2)], vec![at("dead_store", 2)]],
        KIND,
    );
    assert_eq!((rows.len(), m.store_unread), (0, 1), "{rows:?}");
    let read = "def f(a):\n    x = g(a)\n    y = x\n    return y\n";
    let took = "def f(a):\n    x = g(a)\n    x = h(a)\n    return x\n";
    let (rows, m) = flowed(read, took, [vec![], vec![at("dead_store", 2)]], KIND);
    assert_eq!((rows.len(), m.store_unread), (1, 0), "{rows:?}");
}
