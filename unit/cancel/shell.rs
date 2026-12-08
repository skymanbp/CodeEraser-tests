use crate::cancel::KIND_SHELL;
use crate::cancel::table::{holds, mismatches, units_aside};

/// `language | before | after | rows / counts aside` (table.rs), kind
/// 4's (h) way: a body hollowed to one stub (a raiser sets bit 2, a
/// docstring is no statement, TypeScript's empty statement neither);
/// one returned constant is the near miss `const`; a stub that stays a
/// stub, a new unit and a real rewrite are nothing. Part C: an
/// anonymous unit is read by neither way (a closure added before
/// another shifts no ordinal into a row; a delegation carrying a new
/// `|_| None` closure is no row), a bound function value is read; among
/// same-key units, `@overload` stubs inserted before a definition pair
/// nothing, an unchanged twin pairs first and leaves the hollowed one
/// its row, and a same-key unit added beside a hollowed one leaves the
/// pairing ambiguous, so no row.
const HOLLOWED: &str = "\
python | def f(items, rate):⏎    total = sum(items)⏎    return total * rate | def f(items, rate):⏎    pass | 1,10,2,1,0 / 0,0,0,0,0
python | def f(items, rate):⏎    total = sum(items)⏎    return total * rate | def f(items, rate):⏎    raise NotImplementedError | 1,10,2,1,4 / 0,0,0,0,0
python | def f(items, rate):⏎    total = sum(items)⏎    return total * rate | def f(items, rate):⏎    \"\"\"Totals the items.\"\"\" | 1,10,2,0,0 / 0,0,0,0,0
python | def f(items, rate):⏎    total = sum(items)⏎    return total * rate | def f(items, rate):⏎    return 0 | - / 0,0,1,0,0
python | def f(items, rate):⏎    pass | def f(items, rate):⏎    return None | - / 0,0,0,0,0
python | def f(items, rate):⏎    total = sum(items)⏎    return total * rate | def f(items, rate):⏎    total = sum(items)⏎    return total * rate⏎⏎⏎def g(x):⏎    pass | - / 0,0,0,0,0
python | def f(items, rate):⏎    total = sum(items)⏎    return total * rate | def f(items, rate):⏎    return max(items) * rate | - / 0,0,0,0,0
typescript | function f(a, b) {⏎  const s = a + b;⏎  return s * 2;⏎} | function f(a, b) {⏎  return;⏎} | 1,12,2,1,0 / 0,0,0,0,0
typescript | function f(a, b) {⏎  const s = a + b;⏎  return s * 2;⏎} | function f(a, b) {⏎  ;⏎} | 1,12,2,0,0 / 0,0,0,0,0
rust | fn f(v: &[u8]) -> u8 {⏎    v.iter().map(|x| { let y = x * 2; y + 1 }).sum()⏎} | fn f(v: &[u8]) -> u8 {⏎    v.iter().inspect(|_| ()).map(|x| { let y = x * 2; y + 1 }).sum()⏎} | - / 0,0,0,0,0
rust | fn f(v: &[u8]) -> Option<u8> {⏎    v.iter().find_map(|x| { let y = x * 2; Some(y + 1) })⏎} | fn f(v: &[u8]) -> Option<u8> {⏎    g(v, |_| None)⏎} | - / 0,0,0,0,0
typescript | const f = (a, b) => {⏎  const s = a + b;⏎  return s * 2;⏎}; | const f = (a, b) => {⏎  return;⏎}; | 1,12,2,1,0 / 0,0,0,0,0
python | def total(items, rate):⏎    subtotal = sum(items)⏎    return subtotal * rate | @overload⏎def total(items: list, rate: int) -> int: ...⏎@overload⏎def total(items: list, rate: float) -> float: ...⏎def total(items, rate):⏎    subtotal = sum(items)⏎    return subtotal * rate | - / 0,0,0,0,0
python | def f(a, b):⏎    t = a + b⏎    return t⏎def f(a, b):⏎    u = a * b⏎    return u * 2 | def f(a, b):⏎    t = a + b⏎    return t⏎def f(a, b):⏎    pass | 4,9,2,1,0 / 0,0,0,0,0
python | def f(a, b):⏎    u = a * b⏎    return u * 2 | def f(a, b):⏎    pass⏎def f(a, b):⏎    return a - b | - / 0,0,0,0,0";

#[test]
fn hollowed_bodies_read_their_stubs() {
    holds(KIND_SHELL, HOLLOWED);
}

/// `language | before | after | rearity lines / collapsed before tokens`: a
/// hollow unit under a new arity beside a live namesake is `rearity`,
/// beside a hollow one it is not; three statements collapsed to one
/// plain statement keep their tokens, two do not.
const UNITS: &str = "\
python | def f(a, b):⏎    t = a + b⏎    return t * 2 | def f(a):⏎    pass | 1 / -
python | def f(a, b):⏎    pass | def f(a):⏎    pass | - / -
python | def f(a, b):⏎    t = a + b⏎    u = t * 2⏎    return u | def f(a, b):⏎    return a | - / 12
python | def f(a, b):⏎    t = a + b⏎    return t * 2 | def f(a, b):⏎    return a | - / -";

#[test]
fn unit_near_misses_are_counted() {
    let wrong = mismatches(UNITS, units_aside);
    assert!(wrong.is_empty(), "unit near misses:\n{}", wrong.join("\n"));
}
