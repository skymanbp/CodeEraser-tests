//! Every `stub_statements` and `fixed_signature` row proven on its
//! grammar (plan v2.36 step 5): a one-unit file whose body is the row's
//! form, read through the lowering as kind 4 reads it.

use super::*;
use crate::cancel::shell::{Units, classes};
use crate::cancel::table::{lang, mismatches};

/// `language | source (⏎ = a line break) | the body's classes`, one
/// class per top-level statement (`-` = no row matched).
const STUBS: &str = "\
python | def f(x):⏎    pass | empty
python | def f(x):⏎    ... | empty
python | def f(x):⏎    return | silent
python | def f(x):⏎    return None | silent
python | def f(x):⏎    raise NotImplementedError | raiser
python | def f(x):⏎    raise NotImplementedError(\"later\") | raiser
python | def f(x):⏎    \"\"\"doc\"\"\"⏎    return 0 | const
python | def f(x):⏎    return 1.5 | const
python | def f(x):⏎    return \"s\" | const
python | def f(x):⏎    return True | const
python | def f(x):⏎    return False | const
python | def f(x):⏎    raise ValueError(x) | raiser
python | def f(x):⏎    raise | raiser
python | def f(x):⏎    return None, None | silent
python | def f(x):⏎    return 0, None | const
python | def f(x):⏎    return None, x | -
typescript | function f(x) { {} } | empty
typescript | function f(x) { ; } | none
typescript | function f(x) { return; } | silent
typescript | function f(x) { return null; } | silent
typescript | function f(x) { return undefined; } | silent
typescript | const f = (x) => null; | silent
typescript | const f = (x) => undefined; | silent
typescript | function f(x) { throw new Error(\"later\"); } | raiser
typescript | function f(x) { return 0; } | const
typescript | function f(x) { return \"s\"; } | const
typescript | function f(x) { return true; } | const
typescript | function f(x) { return false; } | const
typescript | const f = (x) => 0; | const
typescript | const f = (x) => \"s\"; | const
typescript | const f = (x) => true; | const
typescript | const f = (x) => false; | const
tsx | function f(x) { throw new Error(\"later\"); } | raiser
typescript | function f(x) { throw new TypeError(x); } | raiser
rust | fn f(x: u8) { {} } | empty
rust | fn f(x: u8) { return; } | silent
rust | fn f(x: u8) { return (); } | silent
rust | fn f(x: u8) { () } | silent
rust | fn f(x: u8) { todo!() } | raiser
rust | fn f(x: u8) { unimplemented!(\"later\"); } | raiser
rust | fn f(x: u8) -> u8 { return 0; } | const
rust | fn f(x: u8) -> f64 { return 0.5; } | const
rust | fn f(x: u8) -> &'static str { return \"s\"; } | const
rust | fn f(x: u8) -> bool { return true; } | const
rust | fn f(x: u8) -> u8 { 0 } | const
rust | fn f(x: u8) -> f64 { 0.5 } | const
rust | fn f(x: u8) -> &'static str { \"s\" } | const
rust | fn f(x: u8) -> bool { false } | const
rust | fn f(x: u8) { panic!(\"no\") } | raiser
rust | fn f(x: u8) { unreachable!() } | raiser
rust | fn f(x: u8) -> Option<u8> { None } | silent
rust | fn f(x: u8) -> Result<(), E> { Ok(()) } | silent
rust | fn f(x: u8) -> Option<u8> { return None; } | silent
rust | fn f(x: u8) -> Result<(), E> { return Ok(()); } | silent
rust | fn f(x: u8) -> Option<u8> { Some(x) } | -
go | package p⏎func f(x int) { {} } | empty
go | package p⏎func f(x int) { return } | silent
go | package p⏎func f(x int) *int { return nil } | silent
go | package p⏎func f(x int) { panic(\"later\") } | raiser
go | package p⏎func f(x int) int { return 0 } | const
go | package p⏎func f(x int) float64 { return 0.5 } | const
go | package p⏎func f(x int) string { return \"s\" } | const
go | package p⏎func f(x int) bool { return true } | const
go | package p⏎func f(x int) bool { return false } | const
go | package p⏎func f(x int) (*int, error) { return nil, nil } | silent
go | package p⏎func f(x int) (int, error) { return 0, nil } | const
go | package p⏎func f(x int) (int, error) { return x, nil } | -
java | class A { void f(int x) { {} } } | empty
java | class A { void f(int x) { return; } } | silent
java | class A { Object f(int x) { return null; } } | silent
java | class A { void f(int x) { throw new UnsupportedOperationException(\"later\"); } } | raiser
java | class A { void f(int x) { throw new IllegalStateException(); } } | raiser
java | class A { int f(int x) { return 0; } } | const
java | class A { double f(int x) { return 0.5; } } | const
java | class A { String f(int x) { return \"s\"; } } | const
java | class A { boolean f(int x) { return true; } } | const
java | class A { boolean f(int x) { return false; } } | const
c | void f(int x) { ; } | empty
c | void f(int x) { {} } | empty
c | void f(int x) { return; } | silent
c | void *f(int x) { return NULL; } | silent
c | int f(int x) { return 0; } | const
c | const char *f(int x) { return \"s\"; } | const
c | int f(int x) { return true; } | const
c | int f(int x) { return false; } | const
cpp | void *f(int x) { return nullptr; } | silent
cpp | void *f(int x) { return NULL; } | silent
cpp | void f(int x) { throw std::logic_error(\"later\"); } | raiser
lua | function f(x) do end end | empty
lua | function f(x) return end | silent
lua | function f(x) return nil end | silent
lua | function f(x) error(\"later\") end | raiser
lua | function f(x) return 0 end | const
lua | function f(x) return \"s\" end | const
lua | function f(x) return true end | const
lua | function f(x) return false end | const
lua | function f(x) return nil, nil end | silent
lua | function f(x) return 0, nil end | const
lua | function f(x) return x, nil end | -
r | f <- function(x) { {} } | empty
r | f <- function(x) { NULL } | silent
r | f <- function(x) { return() } | silent
r | f <- function(x) { return(NULL) } | silent
r | f <- function(x) { invisible(NULL) } | silent
r | f <- function(x) { stop(\"later\") } | raiser
r | f <- function(x) { 0 } | const
r | f <- function(x) { 0L } | const
r | f <- function(x) { \"s\" } | const
r | f <- function(x) { TRUE } | const
r | f <- function(x) { FALSE } | const
r | f <- function(x) { return(x) } | -";

fn class_name(c: &Option<Class>) -> &'static str {
    match c {
        Some(Class::Empty) => "empty",
        Some(Class::Silent) => "silent",
        Some(Class::Raiser) => "raiser",
        Some(Class::Const) => "const",
        None => "-",
    }
}

/// The classes of the first unit's body statements, joined by spaces
/// (`none` = a body of no statement).
fn body_classes(cells: &[String]) -> String {
    let (lang, source) = (lang(&cells[0]), cells[1].clone() + "\n");
    let source = source.as_str();
    let tree = crate::scan::ast::parse_lang(source, lang).expect("parses");
    let units = Units::of(&tree, source, lang).expect("a flow language");
    let view = units.units.first().expect("one unit");
    let unit = view.lowered.as_ref().expect("lowered");
    let table = crate::cancel::spec::spec(lang).expect("a cancel table");
    let got = classes(&units, view, unit, lang, table).expect("a body");
    if got.is_empty() {
        return "none".into();
    }
    got.iter().map(class_name).collect::<Vec<_>>().join(" ")
}

#[test]
fn every_stub_row_matches_its_form() {
    let wrong = mismatches(STUBS, body_classes);
    assert!(wrong.is_empty(), "stub rows:\n{}", wrong.join("\n"));
}

/// `language | source | the first unit's signature is fixed`.
const FIXED: &str = "\
python | @override⏎def f(self, x):⏎    pass | yes
python | @typing.override⏎def f(self, x):⏎    pass | yes
python | @abc.abstractmethod⏎def f(self, x):⏎    pass | yes
python | @cache⏎def f(self, x):⏎    pass | no
python | def f(self, x):⏎    pass | no
typescript | class A { override f(x) { return 0; } } | yes
typescript | class A implements B { f(x) { return 0; } } | yes
typescript | abstract class A implements B { f(x) { return 0; } } | yes
typescript | const A = class implements B { f(x) { return 0; } }; | yes
typescript | class A extends B { f(x) { return 0; } } | no
rust | impl T for S { fn f(&self, x: u8) {} } | yes
rust | impl S { fn f(&self, x: u8) {} } | no
rust | fn f(x: u8) {} | no
java | class A { @Override void f(int x) {} } | yes
java | class A { @Override() void f(int x) {} } | yes
java | class A { @Deprecated void f(int x) {} } | no
cpp | struct S : B { void f(int x) override {} }; | yes
cpp | struct S : B { void f(int x) final {} }; | yes
cpp | struct S : B { void *f(int x) override { return 0; } }; | yes
cpp | struct S { virtual void f(int x) {} }; | yes
cpp | struct S { void f(int x) {} }; | no
go | package p⏎func (s S) f(x int) {} | no
c | void f(int x) {} | no
lua | function f(x) end | no
r | f <- function(x) { x } | no";

/// Whether the first unit's signature is fixed, `yes` or `no`.
fn first_fixed(cells: &[String]) -> String {
    let (lang, source) = (lang(&cells[0]), cells[1].clone() + "\n");
    let tree = crate::scan::ast::parse_lang(&source, lang).expect("parses");
    let scan = crate::scan::spec::spec(lang);
    let units = crate::scan::functions::extract(tree.root_node(), source.as_bytes(), scan);
    let unit = units.first().expect("one unit").node;
    let table = crate::cancel::spec::spec(lang).expect("a cancel table");
    let yes = fixed(unit, source.as_bytes(), lang, table);
    (if yes { "yes" } else { "no" }).to_owned()
}

#[test]
fn every_fixed_signature_row_reads_its_contract() {
    let wrong = mismatches(FIXED, first_fixed);
    assert!(wrong.is_empty(), "fixed rows:\n{}", wrong.join("\n"));
}
