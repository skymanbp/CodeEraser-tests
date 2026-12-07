use super::*;

/// `sentence => negs`. English negation words, absence prefixes and
/// suffixes; an avoid phrase counts once over its words (`do not`,
/// `no more`); Chinese forms heading or ending a run, held inside one,
/// or standing whole; none. Synthetic text only.
const CASES: &str = "
the shipping fee is gone => 1
it is not needed and never was => 2
retry_count is unset, disabled => 2
a cache-free build without retry_count => 2
do not write retry_count => 1
no more retry_count please => 1
无东坡肉 => 1
东坡肉已移除 => 1
不要写东坡肉 => 1
无 => 1
add shipping_fee back to the total => 0
番茄炒蛋 => 0
";

#[test]
fn negs_counts_one_per_negating_word_or_phrase() {
    for (sentence, want) in crate::testutil::case_table(CASES, 12) {
        assert_eq!(negs(sentence).to_string(), want, "case `{sentence}`");
    }
}

/// `sentence || bound names => counts at reach 0 1 2 3` (plan v2.36
/// step 4): a bound name counts when a negation stands within the
/// reach of its span, either side, with no clause break between; the
/// span is one position, distance is in the sentence's own words (a
/// bracket is no word), a negation phrase is as near as its nearest
/// word. Synthetic text only.
const NEAR: &str = "
old_helper not used || old_helper => 0 1 1 1
not old_helper || old_helper => 0 1 1 1
retry_count is not used. || retry_count => 0 0 1 1
never was old_helper here || old_helper => 0 0 1 1
old_helper is still not used || old_helper => 0 0 0 1
never at all old_helper || old_helper => 0 0 0 1
never at all was old_helper || old_helper => 0 0 0 0
do not write old_helper || old_helper => 0 0 1 1
old_helper (not used) || old_helper => 0 1 1 1
old_helper, not now || old_helper => 0 0 0 0
not now, old_helper stays || old_helper => 0 0 0 0
new_helper stays while old_helper is gone || old_helper,new_helper => 0 0 1 1
old_helper is gone and new_helper is gone || old_helper,new_helper => 0 0 2 2
东坡肉已移除 || 东坡肉 => 1 1 1 1
不要写 东坡肉 || 东坡肉 => 0 1 1 1
old_helper stays || old_helper => 0 0 0 0
nothing is gone here || old_helper => 0 0 0 0
";

#[test]
fn negs_near_counts_the_names_a_negation_stands_near() {
    for (left, want) in crate::testutil::case_table(NEAR, 17) {
        let (sentence, names) = left.split_once(" || ").expect("two columns");
        let bound: Vec<(u64, String)> = names
            .split(',')
            .map(|n| (crate::tombstone::names::key(n), n.to_string()))
            .collect();
        let got: Vec<String> = (0..4)
            .map(|reach| negs_near(sentence, &bound, reach).to_string())
            .collect();
        assert_eq!(got.join(" "), want, "case `{left}`");
    }
}
