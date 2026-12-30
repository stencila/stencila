//! Property-based tests of roundtrip dump/load of nodes to/from Automerge store

#![allow(unused_imports)]

use pretty_assertions::assert_eq;
use proptest::{
    prelude::{ProptestConfig, proptest},
    test_runner::TestCaseError,
};
use stencila_codec_automerge_trait::{AutomergeDoc, FromAutomerge, ToAutomerge};
use stencila_schema::Article;

#[cfg(any(
    feature = "proptest-min",
    feature = "proptest-low",
    feature = "proptest-high",
    feature = "proptest-max"
))]
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn article(node: Article) {
        let mut store = AutomergeDoc::default();
        node.dump(&mut store).map_err(|error| TestCaseError::fail(error.to_string()))?;
        let roundtrip = Article::load(&store).map_err(|error| TestCaseError::fail(error.to_string()))?;

        assert_eq!(roundtrip, node);
    }
}
