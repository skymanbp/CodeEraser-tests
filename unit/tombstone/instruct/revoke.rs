use super::*;
use crate::tombstone::Policy;
use crate::tombstone::instruct::{Declared, read};
use crate::tombstone::names::key;

/// No declared unit: the reading a repository without an index gets.
struct NoIndex;

impl Declared for NoIndex {
    fn declares(&self, _: u64) -> bool {
        false
    }
    fn any(&self) -> bool {
        false
    }
}

/// One prompt per line: `prompt || live || revoked`. `live` and
/// `revoked` are comma lists of spellings (a spelling with no ASCII
/// char is live as a wide name of its char count), `-` for none; a
/// `\n` in the prompt is a line break. Synthetic text only.
const CASES: &str = r#"
add shipping_fee back to the total || shipping_fee || shipping_fee
keep shipping_fee as it was || shipping_fee,retry_count || shipping_fee
add other_fee back to the total || shipping_fee || -
don't add shipping_fee here || shipping_fee || -
shipping_fee is not needed || shipping_fee || -
never mind shipping_fee || shipping_fee || -
add shipping_fee back. Remove shipping_fee again. || shipping_fee || -
把树上的猴子加回来 || 树上的猴子 || 树上的猴子
没有树上的猴子了 || 树上的猴子 || -
不要写树上的猴子 || 树上的猴子 || -
别管树上的猴子 || 树上的猴子 || -
```\nadd shipping_fee back\n``` || shipping_fee || -
add shipping_fee back || - || -
add shipping_fee back\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl || shipping_fee || shipping_fee
add shipping_fee back\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl\nm || shipping_fee || -
"#;

fn list(cell: &str) -> Vec<&str> {
    match cell {
        "-" => Vec::new(),
        cells => cells.split(',').collect(),
    }
}

/// The live set the spellings make: every key, wide ones by char count.
fn live_of(cell: &str) -> Live {
    let mut live = Live::default();
    for s in list(cell) {
        let wide = !s.chars().any(|c| c.is_ascii());
        let chars = wide.then(|| s.chars().count());
        let k = crate::tombstone::instruct::LiveKey {
            chars,
            ..Default::default()
        };
        live.insert(key(s), k);
    }
    live
}

#[test]
fn a_plain_mention_revokes_what_it_spells_and_nothing_else_does() {
    for line in CASES.lines().filter(|l| !l.trim().is_empty()) {
        let cols: Vec<&str> = line.split(" || ").collect();
        let prompt = cols[0].replace("\\n", "\n");
        let reading = read(&prompt, &Policy::default(), &NoIndex);
        let got = revoked(&prompt, &live_of(cols[1]), &reading);
        let mut want: Vec<u64> = list(cols[2]).into_iter().map(key).collect();
        want.sort_unstable();
        assert_eq!(got, want, "case `{line}`");
    }
}
