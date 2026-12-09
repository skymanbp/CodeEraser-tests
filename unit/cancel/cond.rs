//! Every `false_literals`, `groups`, `conjunctions` and `guards` row
//! proven on its grammar (plan v2.36 step 6): a file whose conditional
//! is the row's form, read as kind 1 (g) reads it.

use super::*;
use crate::cancel::table::{mismatches, parsed};

/// The literally false guards of one source, as the table writes them.
fn false_guards(cells: &[String]) -> String {
    let (lang, source, tree) = parsed(cells);
    assert!(!tree.root_node().has_error(), "{source} parses whole");
    let table = crate::cancel::spec::spec(lang).expect("a cancel table");
    let found: Vec<String> = guards(tree.root_node(), source.as_bytes(), table)
        .iter()
        .map(|g| {
            let lines: Vec<String> = g.governed.iter().map(|l| (l + 1).to_string()).collect();
            format!("{}:{}", g.cond_line + 1, lines.join(","))
        })
        .collect();
    if found.is_empty() {
        "-".into()
    } else {
        found.join(";")
    }
}

/// `language | source (⏎ = a line break) | the literally false guards`,
/// each `condition line:governed lines` (1-based, `,` between lines, `;`
/// between guards; `-` = none).
const GUARDS: &str = "\
python | if False:⏎    x = 1 | 1:2
python | if (False):⏎    x = 1 | 1:2
python | if False and x:⏎    x = 1 | 1:2
python | if x and y and False:⏎    x = 1 | 1:2
python | if x:⏎    x = 1⏎elif False:⏎    x = 2 | 3:4
python | while False:⏎    x = 1 | 1:2
python | if True:⏎    x = 1 | -
python | if False or x:⏎    x = 1 | -
python | if not False:⏎    x = 1 | -
python | if 0:⏎    x = 1 | 1:2
python | if None:⏎    x = 1 | 1:2
python | if 0.0:⏎    x = 1 | -
python | if 1:⏎    x = 1 | -
python | if False:⏎    x = 1⏎else:⏎    x = 2 | 1:2
typescript | if (false) {⏎  x = 1;⏎} | 1:2
typescript | if (false && x) {⏎  x = 1;⏎} | 1:2
typescript | while (false) {⏎  x = 1;⏎} | 1:2
typescript | if (x) {⏎  x = 1;⏎} else if (false) {⏎  x = 2;⏎} | 3:4
typescript | if (false || x) {⏎  x = 1;⏎} | -
typescript | if (0) {⏎  x = 1;⏎} | 1:2
typescript | if (null) {⏎  x = 1;⏎} | 1:2
typescript | if (undefined) {⏎  x = 1;⏎} | 1:2
typescript | if (1) {⏎  x = 1;⏎} | -
tsx | if (false) {⏎  x = 1;⏎} | 1:2
rust | fn f() {⏎    if false {⏎        g();⏎    }⏎} | 2:3
rust | fn f() {⏎    if (false) {⏎        g();⏎    }⏎} | 2:3
rust | fn f() {⏎    if false && x {⏎        g();⏎    }⏎} | 2:3
rust | fn f() {⏎    while false {⏎        g();⏎    }⏎} | 2:3
rust | fn f() {⏎    if true {⏎        g();⏎    }⏎} | -
go | package p⏎func f() {⏎	if false {⏎		g()⏎	}⏎} | 3:4
go | package p⏎func f() {⏎	if (false) {⏎		g()⏎	}⏎} | 3:4
go | package p⏎func f() {⏎	if false && x {⏎		g()⏎	}⏎} | 3:4
go | package p⏎func f() {⏎	for false {⏎		g()⏎	}⏎} | 3:4
go | package p⏎func f() {⏎	for i := 0; i < 3; i++ {⏎		g()⏎	}⏎} | -
c | void f(void) {⏎    if (0) {⏎        g();⏎    }⏎} | 2:3
c | void f(void) {⏎    if (false) {⏎        g();⏎    }⏎} | 2:3
c | void f(void) {⏎    if (0 && x) {⏎        g();⏎    }⏎} | 2:3
c | void f(void) {⏎    while (0) {⏎        g();⏎    }⏎} | 2:3
c | void f(void) {⏎    if (1) {⏎        g();⏎    }⏎} | -
c | void f(void) {⏎    if (NULL) {⏎        g();⏎    }⏎} | 2:3
c | #if 0⏎int x = 1;⏎#endif | 1:2
c | #if 0⏎int x = 1;⏎#else⏎int x = 2;⏎#endif | 1:2
c | #if A⏎int x = 1;⏎#elif 0⏎int x = 2;⏎#endif | 3:4
c | #if 1⏎int x = 1;⏎#endif | -
cpp | void f() {⏎    if (0) {⏎        g();⏎    }⏎} | 2:3
cpp | void f() {⏎    while (false) {⏎        g();⏎    }⏎} | 2:3
cpp | void f() {⏎    if (false && x) {⏎        g();⏎    }⏎} | 2:3
cpp | #if 0⏎int x = 1;⏎#endif | 1:2
cpp | void f() {⏎    if (nullptr) {⏎        g();⏎    }⏎} | 2:3
java | class A {⏎  void f() {⏎    if (false) {⏎      g();⏎    }⏎  }⏎} | 3:4
java | class A {⏎  void f() {⏎    if (false && x) {⏎      g();⏎    }⏎  }⏎} | 3:4
java | class A {⏎  void f() {⏎    while (false) {⏎      g();⏎    }⏎  }⏎} | 3:4
lua | if false then⏎  g()⏎end | 1:2
lua | if (false) then⏎  g()⏎end | 1:2
lua | if false and x then⏎  g()⏎end | 1:2
lua | if x then⏎  g()⏎elseif false then⏎  h()⏎end | 3:4
lua | while false do⏎  g()⏎end | 1:2
lua | if nil then⏎  g()⏎end | 1:2
lua | if 0 then⏎  g()⏎end | -
r | if (FALSE) {⏎  g()⏎} | 1:2
r | if (FALSE && x) {⏎  g()⏎} | 1:2
r | while (FALSE) {⏎  g()⏎} | 1:2
r | if (TRUE) {⏎  g()⏎} | -
r | if (0) {⏎  g()⏎} | 1:2
r | if (0L) {⏎  g()⏎} | -";

#[test]
fn every_guard_row_reads_its_form() {
    let wrong = mismatches(GUARDS, false_guards);
    assert!(wrong.is_empty(), "guard rows:\n{}", wrong.join("\n"));
}
