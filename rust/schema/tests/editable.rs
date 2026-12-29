use eyre::Result;
use proptest::prelude::*;
use stencila_schema::{CodeChunk, Text, merge};

#[test]
fn legacy_text() -> Result<()> {
    let text: Text = serde_json::from_str(
        r#"{"type":"Text","value":{"string":"Hi","authorship":[[1,0,0,2]]}}"#,
    )?;
    assert_eq!(serde_json::to_value(text)?["value"], "Hi");
    let chunk: CodeChunk =
        serde_json::from_str(r#"{"type":"CodeChunk","code":{"string":"π"},"provenance":[]}"#)?;
    assert_eq!(serde_json::to_value(chunk)?["code"], "π");
    Ok(())
}

proptest! {
    #[test]
    fn unicode_edits(old in "\\PC*", first in "\\PC*", second in "\\PC*") {
        let mut text = Text::from(old);
        for value in [first, second] {
            merge(&mut text, &Text::from(&value), None, None).map_err(|err| TestCaseError::fail(err.to_string()))?;
            prop_assert_eq!(&text.value, &value);
        }
    }
}
