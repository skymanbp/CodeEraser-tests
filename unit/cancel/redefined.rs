//! Kind 2 way (n) by statement list (plan v2.36 step 6, ruling C4):
//! `language | before | after | rows / degraded,far,consts,unread,
//! unparsed`, then the near misses decorated definitions leave.

use super::KIND;
use crate::cancel::measure;
use crate::cancel::table::holds;
use crate::scan::lang::Lang;

const LISTS: &str = "\
python | class A:⏎    def x(self):⏎        return 1 | class A:⏎    def x(self):⏎        return 1⏎⏎    def x(self):⏎        return 2 | 2,2,1,1,1 / 0,0,0,0,0
python | class A:⏎    def x(self):⏎        return 1⏎⏎class B:⏎    pass | class A:⏎    def x(self):⏎        return 1⏎⏎class B:⏎    def x(self):⏎        return 2 | - / 0,0,0,0,0
python | if c:⏎    def g():⏎        return 1⏎else:⏎    pass | if c:⏎    def g():⏎        return 1⏎else:⏎    def g():⏎        return 2 | - / 0,0,0,0,0
python | def f(x):⏎    return x | def f(x):⏎    return x⏎⏎def f(x):⏎    return 2 * x⏎⏎def f(x):⏎    return 3 * x | 1,2,1,2,1 / 0,0,0,0,0
python | def f(x):⏎    return x⏎⏎def f(x):⏎    return 2 * x | def f(x):⏎    return x⏎⏎def f(x):⏎    return 2 * x⏎⏎def h(x):⏎    return x | - / 0,0,0,0,0
lua | function M.f()⏎  local function g() return 1 end⏎  return g()⏎end | function M.f()⏎  local function g() return 1 end⏎  local function g() return 2 end⏎  return g()⏎end | 2,2,1,1,1 / 0,0,0,0,0
r | f <- function() {⏎  g <- function() 1⏎  g()⏎} | f <- function() {⏎  g <- function() 1⏎  g <- function() 2⏎  g()⏎} | 2,1,1,1,1 / 0,0,0,0,0
lua | foo = function() return 1 end | foo = function() return 1 end⏎foo = function() return 2 end | 1,2,1,1,1 / 0,0,0,0,0
lua | foo = function() return 1 end⏎check(foo) | foo = function() return 1 end⏎check(foo)⏎foo = function() return 2 end | - / 0,0,0,0,0
python | def f():⏎    return 1⏎⏎f() | def f():⏎    return 1⏎⏎f()⏎⏎def f():⏎    return 2 | - / 0,0,0,0,0";

#[test]
fn a_later_definition_in_the_same_list_is_a_row() {
    holds(KIND, LISTS);
    // ruling K1: the earlier definition used between is the near miss
    let before = "foo = function() return 1 end\ncheck(foo)\n";
    let after = format!("{before}foo = function() return 2 end\n");
    assert_eq!(measure(before, &after, Lang::Lua).redefined_used, 1);
}

/// A decorated later definition (`@x.deleter`) under a decorated kept
/// one and under a plain kept one: each the near miss, no row.
#[test]
fn a_decorated_definition_is_not_read() {
    let near = |before: &str, after: &str| {
        let m = measure(before, after, Lang::Python);
        let rows = m.rows.iter().filter(|r| r.kind == KIND).count();
        (rows, m.decorated)
    };
    let kept = "    def x(self):\n        return 1\n";
    let deleter = "\n    @x.deleter\n    def x(self):\n        pass\n";
    for head in ["class A:\n    @property\n", "class A:\n"] {
        let before = format!("{head}{kept}");
        let after = format!("{before}{deleter}");
        assert_eq!(near(&before, &after), (0, 1), "{head}");
        // a standing decorated pair the change did not touch: no near miss
        let touched = format!("{after}\nTAX = 1\n");
        assert_eq!(near(&after, &touched), (0, 0), "{head}");
    }
}
