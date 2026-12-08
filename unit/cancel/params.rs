use crate::cancel::KIND_SHELL;
use crate::cancel::table::holds;

/// `language | before | after | rows / counts aside` (table.rs), kind
/// 4's (p) way: `n` → `_n` with its reads cut is one row, tokens = the
/// before reads; a trait impl's fixed signature sets bit 0; a parameter
/// never read is the near miss `unread`; a renamed parameter still read
/// is nothing; a closure's parameter is not read (part C: its list
/// belongs to the function it is passed to).
const RENAMED: &str = "\
rust | fn f(ctx: u8, x: u8) -> u8 {⏎    ctx + ctx + x⏎} | fn f(_ctx: u8, x: u8) -> u8 {⏎    x⏎} | 1,2,1,1,2 / 0,0,0,0,0
rust | impl T for S {⏎fn f(ctx: u8, x: u8) -> u8 {⏎    ctx + ctx + x⏎}⏎} | impl T for S {⏎fn f(_ctx: u8, x: u8) -> u8 {⏎    x⏎}⏎} | 2,2,1,1,3 / 0,0,0,0,0
rust | fn f(ctx: u8, x: u8) -> u8 {⏎    x + 1⏎} | fn f(_ctx: u8, x: u8) -> u8 {⏎    x + 2⏎} | - / 0,0,0,1,0
rust | fn f(ctx: u8, x: u8) -> u8 {⏎    ctx + ctx + x⏎} | fn f(_ctx: u8, x: u8) -> u8 {⏎    _ctx + x⏎} | - / 0,0,0,0,0
rust | fn f(v: &[&str]) -> usize {⏎    v.iter().filter(|path| path.len() > 1).count()⏎} | fn f(v: &[&str]) -> usize {⏎    v.iter().filter(|_path| true).count()⏎} | - / 0,0,0,0,0";

#[test]
fn underscore_renames_read_their_parameters() {
    holds(KIND_SHELL, RENAMED);
}
