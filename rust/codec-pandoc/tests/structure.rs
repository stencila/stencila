use pandoc_types::definition::{self as pandoc};
use stencila_codec::{
    EncodeOptions,
    eyre::{Result, bail},
    stencila_format::Format,
    stencila_schema::{
        Block, CodeChunk, IfBlock, IfBlockClause, ListItem, Node, NodeSet, NodeUrl, SectionType,
        get,
        shortcuts::{art, p, t, tbl, td, th, tr, ul},
    },
};
use stencila_codec_pandoc::{root_from_pandoc, root_to_pandoc};

#[test]
fn nested_chunk_link_resolves_in_original_article() -> Result<()> {
    let chunk = CodeChunk {
        code: "x".into(),
        outputs: Some(vec![Node::Integer(42)]),
        ..Default::default()
    };
    let mut cell = td([]);
    cell.content = vec![Block::CodeChunk(chunk.clone())];
    let active = IfBlockClause {
        is_active: Some(true),
        content: vec![ul([ListItem::new(vec![tbl([tr([td([t("A")]), cell])])])])],
        ..Default::default()
    };
    let node = art([Block::IfBlock(IfBlock::new(vec![
        IfBlockClause::default(),
        active,
    ]))]);
    let (doc, _) = root_to_pandoc(
        &node,
        Format::Odt,
        &Some(EncodeOptions {
            render: Some(true),
            reproducible: Some(true),
            ..Default::default()
        }),
    )?;
    let [pandoc::Block::Div(_, blocks)] = doc.blocks.as_slice() else {
        bail!("Missing conditional")
    };
    let [_, pandoc::Block::BulletList(items), _] = blocks.as_slice() else {
        bail!("Missing list between conditional markers")
    };
    let [pandoc::Block::Table(table)] = items[0].as_slice() else {
        bail!("Missing table")
    };
    let [pandoc::Block::Para(inlines)] = table.bodies[0].body[0].cells[1].content.as_slice() else {
        bail!("Missing chunk paragraph")
    };
    let [pandoc::Inline::Link(_, _, target)] = inlines.as_slice() else {
        bail!("Missing chunk link")
    };
    let url: NodeUrl = target.url.parse()?;
    let Some(path) = url.path else {
        bail!("Missing cache path")
    };
    let NodeSet::One(restored) = get(&node, path)? else {
        bail!("Expected a single node")
    };
    assert_eq!(restored, Node::CodeChunk(chunk));
    Ok(())
}

#[test]
fn appendix_containers_retain_content_and_empty_markers_remain_breaks() -> Result<()> {
    let doc = pandoc::Pandoc {
        meta: Default::default(),
        blocks: vec![
            pandoc::Block::Div(
                pandoc::Attr {
                    classes: vec!["appendix-break".into()],
                    ..Default::default()
                },
                vec![],
            ),
            pandoc::Block::Div(
                pandoc::Attr {
                    identifier: "data".into(),
                    classes: vec!["appendix".into()],
                    ..Default::default()
                },
                vec![pandoc::Block::Para(vec![pandoc::Inline::Str(
                    "Material".into(),
                )])],
            ),
        ],
    };
    let (node, _) = root_from_pandoc(doc, Format::Pandoc, &None)?;
    let Node::Article(article) = &node else {
        bail!("Expected article")
    };
    let [Block::AppendixBreak(_), Block::Section(section)] = article.content.as_slice() else {
        bail!("Expected an appendix break and a populated section")
    };
    assert_eq!(section.section_type, Some(SectionType::Appendix));
    assert_eq!(section.id.as_deref(), Some("data"));
    assert_eq!(section.content, [p([t("Material")])]);
    let (doc, _) = root_to_pandoc(&node, Format::Pandoc, &None)?;
    assert_eq!(root_from_pandoc(doc, Format::Pandoc, &None)?.0, node);
    Ok(())
}

#[test]
fn merged_cells_use_logical_columns_and_preserve_row_headers() -> Result<()> {
    let mut wide = td([t("A")]);
    wide.options.column_span = Some(2);
    let mut header = th([t("Header")]);
    header.options.row_span = Some(2);
    let mut data = td([t("C")]);
    data.options.row_span = Some(2);
    let node = art([
        tbl([tr([wide.clone(), td([t("B")])])]),
        tbl([tr([th([t("One")]), data]), tr([th([t("Two")])])]),
        tbl([tr([header, wide.clone()]), tr([wide])]),
    ]);
    let (doc, _) = root_to_pandoc(&node, Format::Pandoc, &None)?;
    let [
        pandoc::Block::Table(plain),
        pandoc::Block::Table(tall_data),
        pandoc::Block::Table(headed),
    ] = doc.blocks.as_slice()
    else {
        bail!("Expected three tables")
    };
    assert_eq!(plain.colspecs.len(), 3);
    assert_eq!(plain.bodies[0].row_head_columns, 0);
    assert_eq!(tall_data.bodies[0].row_head_columns, 1);
    assert_eq!(headed.colspecs.len(), 3);
    assert_eq!(headed.bodies[0].row_head_columns, 1);
    assert_eq!(root_from_pandoc(doc, Format::Pandoc, &None)?.0, node);
    Ok(())
}
