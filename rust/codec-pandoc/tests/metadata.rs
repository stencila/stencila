use std::collections::HashMap;

use pandoc_types::definition::{Inline as PandocInline, MetaValue, Pandoc};
use stencila_codec::{
    Codec, CodecAvailability,
    eyre::{Result, bail},
    stencila_format::Format,
    stencila_schema::{
        Article, Block, Heading, Inline, Link, Node,
        shortcuts::{art, em, lnk, p, qb, t},
    },
};
use stencila_codec_pandoc::{
    PandocCodec, pandoc_availability, pandoc_to_format, root_from_pandoc, root_to_pandoc,
};

#[tokio::test]
async fn author_list_and_full_abstract_survive_json_round_trip() -> Result<()> {
    let node = Node::Article(Article {
        authors: Some(vec!["Ada Lovelace".parse()?, "Jane Doe".parse()?]),
        r#abstract: Some(vec![p([t("First")]), qb([p([em([t("Second")])])])]),
        content: vec![p([t("Body")])],
        ..Default::default()
    });
    let (json, info) = PandocCodec.to_string(&node, None).await?;
    assert!(info.losses.is_empty());
    let (decoded, info) = PandocCodec.from_str(&json, None).await?;
    assert!(info.losses.is_empty());
    assert_eq!(decoded, node);
    Ok(())
}

#[test]
fn import_inline_author_and_string_metadata() -> Result<()> {
    let doc = Pandoc {
        meta: HashMap::from([
            (
                "author".into(),
                MetaValue::MetaInlines(vec![
                    PandocInline::Str("Jane".into()),
                    PandocInline::Space,
                    PandocInline::Str("Doe".into()),
                ]),
            ),
            ("title".into(), MetaValue::MetaString("Title".into())),
            ("abstract".into(), MetaValue::MetaString("Summary".into())),
        ]),
        blocks: vec![],
    };
    let (Node::Article(article), _) = root_from_pandoc(doc, Format::Pandoc, &None)? else {
        bail!("Missing article")
    };
    assert_eq!(article.authors, Some(vec!["Jane Doe".parse()?]));
    assert_eq!(article.title, Some(vec![t("Title")]));
    assert_eq!(article.r#abstract, Some(vec![p([t("Summary")])]));
    Ok(())
}

#[test]
fn mixed_author_metadata_keeps_names_and_reports_unmapped_fields() -> Result<()> {
    let authors = MetaValue::MetaList(vec![
        MetaValue::MetaMap(HashMap::from([
            ("name".into(), MetaValue::MetaString("Ada Lovelace".into())),
            (
                "affiliation".into(),
                MetaValue::MetaString("Institute".into()),
            ),
        ])),
        MetaValue::MetaBlocks(vec![pandoc_types::definition::Block::Para(vec![
            PandocInline::Str("Jane Doe".into()),
        ])]),
    ]);
    let doc = Pandoc {
        meta: HashMap::from([("author".into(), authors)]),
        blocks: vec![],
    };
    let (Node::Article(article), info) = root_from_pandoc(doc, Format::Pandoc, &None)? else {
        bail!("Missing article")
    };
    assert_eq!(
        article.authors,
        Some(vec!["Ada Lovelace".parse()?, "Jane Doe".parse()?])
    );
    assert_eq!(serde_json::to_value(info.losses)?["Article.authors"], 1);
    Ok(())
}

fn heading(id: &str) -> Block {
    Block::Heading(Heading {
        id: Some(id.into()),
        level: 1,
        content: vec![t("Results")],
        ..Default::default()
    })
}

fn reference(id: &str, label_only: bool) -> Inline {
    Inline::Link(Link {
        target: format!("#{id}"),
        label_only: Some(label_only),
        ..Default::default()
    })
}

#[tokio::test]
async fn latex_labels_match_forward_references_and_ordinary_links() -> Result<()> {
    if !matches!(pandoc_availability(), CodecAvailability::Available) {
        return Ok(());
    }
    let id = "sec:résumé";
    let node = art([
        p([
            reference(id, true),
            t(" "),
            reference(id, false),
            t(" "),
            lnk([t("details")], format!("#{id}")),
        ]),
        heading(id),
        heading("sec:ruxe9sumuxe9"),
        p([reference("eq:a/b", true)]),
    ]);
    for format in [Format::Latex, Format::Tex] {
        let (doc, _) = root_to_pandoc(&node, format, &None)?;
        let latex = pandoc_to_format(&doc, None, "latex", &None).await?;
        let Some((_, rest)) = latex.split_once(r"\label{") else {
            bail!("Missing label")
        };
        let Some((label, _)) = rest.split_once('}') else {
            bail!("Incomplete label")
        };
        assert_ne!(label, "sec:ruxe9sumuxe9");
        assert!(latex.contains(r"\label{sec:ruxe9sumuxe9}"));
        assert!(latex.contains(&format!(r"\ref{{{label}}}")));
        assert!(latex.contains(&format!(r"\autoref{{{label}}}")));
        assert!(latex.contains(&format!(r"\hyperref[{label}]{{details}}")));
        assert!(latex.contains(r"\ref{eq:a/b}"));
    }
    Ok(())
}
