use py_fastfuzzy_rs::distance::{
    fuzzy_ratio, jaro_winkler_similarity, levenshtein_distance, parallel_fuzzy_search,
};

#[test]
fn integration_unicode_and_ratio_edges() {
    assert_eq!(levenshtein_distance("café", "cafe"), 1);
    assert_eq!(fuzzy_ratio("", ""), 1.0);
    assert_eq!(fuzzy_ratio("abc", "abc"), 1.0);
    assert!((fuzzy_ratio("kitten", "sitting") - (1.0 - 3.0 / 7.0)).abs() < 1e-9);
    assert_eq!(jaro_winkler_similarity("", "abc"), 0.0);
    assert_eq!(jaro_winkler_similarity("", ""), 1.0);
}

#[test]
fn integration_parallel_fuzzy_search_guards_and_ties() {
    let candidates = vec!["beta".to_string(), "alpha".to_string(), "gamma".to_string()];

    assert!(parallel_fuzzy_search("a", &candidates, 0, 0.0).is_empty());
    assert!(parallel_fuzzy_search("a", &candidates, 5, f64::NAN).is_empty());

    let res = parallel_fuzzy_search("z", &candidates, 2, 0.0);
    assert_eq!(res.len(), 2);
    assert_eq!(res[0].candidate, "alpha");
    assert_eq!(res[1].candidate, "beta");
}
