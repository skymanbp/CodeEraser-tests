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
