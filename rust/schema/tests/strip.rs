use stencila_schema::{Article, Block, Paragraph, StripScope, StripTargets, strip};

#[test]
fn qualified_properties_use_the_owner_of_flattened_fields() {
    let mut article = Article {
        id: Some("article".into()),
        content: vec![Block::Paragraph(Paragraph {
            id: Some("paragraph".into()),
            ..Default::default()
        })],
        ..Default::default()
    };
    article.options.description = Some("description".into());
    article.options.name = Some("name".into());
    strip(
        &mut article,
        StripTargets::new(
            vec![StripScope::Authors],
            vec![],
            vec![
                "Article.description".into(),
                "Paragraph.id".into(),
                "name".into(),
            ],
        ),
    );
    assert!(article.options.description.is_none());
    assert!(article.options.name.is_none());
    assert_eq!(article.id.as_deref(), Some("article"));
    assert!(matches!(&article.content[..], [Block::Paragraph(p)] if p.id.is_none()));
}

#[test]
fn scopes_include_nested_options_and_refresh_between_calls() -> eyre::Result<()> {
    use stencila_schema::{CodeChunk, Node, StripNode, Timestamp};

    let mut chunk = CodeChunk::new("1 + 1".into());
    chunk.programming_language = Some("python".into());
    chunk.options.execution_count = Some(3);
    chunk.options.execution_ended = Some(Timestamp::default());
    chunk.outputs = Some(vec![Node::Integer(2)]);
    let mut article = Article::new(vec![Block::CodeChunk(chunk)]);
    let mut targets = StripTargets::scopes(vec![StripScope::Timestamps, StripScope::Output]);
    article.strip(&targets);
    let [Block::CodeChunk(chunk)] = article.content.as_slice() else {
        eyre::bail!("expected one code chunk");
    };
    assert!(chunk.options.execution_ended.is_none());
    assert_eq!(chunk.options.execution_count, Some(3));
    assert!(chunk.outputs.is_none());
    assert_eq!(chunk.code, "1 + 1");

    targets.scopes = vec![StripScope::Code, StripScope::Execution];
    article.strip(&targets);
    assert!(
        matches!(article.content.as_slice(), [Block::CodeChunk(chunk)] if
        chunk.code.is_empty() && chunk.programming_language.is_none() && chunk.options.execution_count.is_none())
    );
    Ok(())
}

#[test]
fn leaf_vectors_still_filter_types() {
    let mut article = Article::default();
    article.options.alternate_names = Some(vec!["keep".into(), "remove".into()]);
    strip(
        &mut article,
        StripTargets::new(vec![], vec!["remove".into()], vec![]),
    );
    assert_eq!(article.options.alternate_names, Some(vec!["keep".into()]));
}

#[test]
fn custom_strip_implementations_receive_original_targets() {
    use stencila_schema::StripNode;

    struct Custom(bool);
    impl StripNode for Custom {
        fn strip(&mut self, targets: &StripTargets) -> &mut Self {
            self.0 = targets.scopes.contains(&StripScope::Metadata);
            self
        }
    }
    let mut nested = Some(Box::new(Custom(false)));
    strip(&mut nested, StripTargets::scope(StripScope::Metadata));
    assert!(nested.is_some_and(|item| item.0));
}

#[test]
fn shared_options_use_the_containing_node_for_qualified_names() -> eyre::Result<()> {
    use stencila_schema::{Claim, Evidence, EvidenceOptions};

    let mut claim = Claim::default();
    claim.options.description = Some("claim".into());
    let mut evidence = Evidence {
        options: Box::new(EvidenceOptions {
            description: Some("evidence".into()),
            r#abstract: Some(vec![Block::Claim(claim)]),
            ..Default::default()
        }),
        ..Default::default()
    };
    strip(
        &mut evidence,
        StripTargets::new(vec![], vec![], vec!["Claim.description".into()]),
    );
    assert_eq!(evidence.options.description.as_deref(), Some("evidence"));
    let Some([Block::Claim(claim)]) = evidence.options.r#abstract.as_deref() else {
        eyre::bail!("expected the nested claim");
    };
    assert!(claim.options.description.is_none());
    strip(
        &mut evidence,
        StripTargets::new(vec![], vec![], vec!["Evidence.description".into()]),
    );
    assert!(evidence.options.description.is_none());
    Ok(())
}
