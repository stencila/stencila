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
