use super::*;
use crate::scan::lang::Lang;
use crate::tombstone::instruct::Binding;
use crate::tombstone::names::key;
use crate::tombstone::{PairText, Policy, Session, measure};

/// One edit erasing the headings `before` declares, measured alone.
fn erasing(before: &str) -> Findings {
    let pair = PairText {
        rel: "r.md",
        before,
        after: "# Menu\n",
        lang: Lang::Markdown,
    };
    let none = (Session::default(), Binding::default());
    measure(&[pair], &none.0, &none.1, &Policy::default())
}

/// A per-edit line carries `erased_wide` — `[key, chars]` of each erased
/// name that is one wide run — only when there is one; a Stop line
/// (no session) never does.
#[test]
fn erased_wide_names_the_wide_erased_keys_only_when_any() {
    let f = erasing("# Menu\n## 东坡肉\n## shipping_fee\n");
    let j = feed_json(&f, Some(0), &Ok(Default::default()));
    assert_eq!(
        j["erased_wide"],
        serde_json::json!([[key("东坡肉"), 3]]),
        "{j}"
    );
    assert_eq!(erased_wide(&f), [[key("东坡肉"), 3]]);
    let stop = feed_json(&f, None, &Ok(Default::default()));
    assert!(stop.get("erased_wide").is_none(), "{stop}");
    let ascii = erasing("# Menu\n## shipping_fee\n");
    let j = feed_json(&ascii, Some(0), &Ok(Default::default()));
    assert!(j.get("erased_wide").is_none(), "{j}");
}
