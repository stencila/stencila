use std::{any::type_name_of_val, str::FromStr};

use pandoc_types::definition::{self as pandoc};

use stencila_codec::{stencila_format::Format, stencila_schema::*};
use stencila_codec_png::to_png_data_uri;
use stencila_codec_text_trait::to_text;

use crate::{
    inlines::{
        image_to_pandoc, inline_to_pandoc, inlines_from_pandoc, inlines_to_pandoc,
        merge_adjacent_replacement_suggestions, string_from_pandoc_inlines,
    },
    shared::{
        PandocDecodeContext, PandocEncodeContext, append_suggestion_attrs, attrs_attributes,
        attrs_classes, attrs_empty, get_attr,
    },
};

pub(super) fn blocks_to_pandoc(
    property: NodeProperty,
    blocks: &[Block],
    context: &mut PandocEncodeContext,
) -> Vec<pandoc::Block> {
    context.within_property(property, |context| {
        blocks
            .iter()
            .enumerate()
            .flat_map(|(index, block)| {
                context.within_index(index, |context| block_to_pandoc(block, context))
            })
            .collect()
    })
}

pub(super) fn blocks_from_pandoc(
    blocks: Vec<pandoc::Block>,
    context: &mut PandocDecodeContext,
) -> Vec<Block> {
    blocks
        .into_iter()
        .map(|block| block_from_pandoc(block, context))
        .collect()
}

pub fn block_to_pandoc(block: &Block, context: &mut PandocEncodeContext) -> Vec<pandoc::Block> {
    if let Block::SuggestionBlock(block) = block {
        return suggestion_block_to_pandoc(block, context);
    }

    let block = match block {
        // Structure
        Block::Heading(para) => heading_to_pandoc(para, context),
        Block::Paragraph(para) => paragraph_to_pandoc(para, context),
        Block::Section(section) => section_to_pandoc(section, context),
        Block::ThematicBreak(..) => pandoc::Block::HorizontalRule,

        // Lists
        Block::List(list) => list_to_pandoc(list, context),

        // Tables and Figures
        Block::Table(table) => table_to_pandoc(table, context),
        Block::Figure(figure) => figure_to_pandoc(figure, context),

        // Media
        Block::AudioObject(..) | Block::ImageObject(..) | Block::VideoObject(..) => {
            media_block_to_pandoc(block.clone().into(), context)
        }

        // Code and math
        Block::CodeBlock(block) => code_block_to_pandoc(block, context),
        Block::CodeChunk(chunk) => return code_chunk_to_pandoc(chunk, context),
        Block::MathBlock(block) => math_block_to_pandoc(block, context),

        // Other
        Block::Admonition(block) => admonition_to_pandoc(block, context),
        Block::AppendixBreak(block) => appendix_break_to_pandoc(block, context),
        Block::Claim(block) => claim_to_pandoc(block, context),
        Block::CallBlock(block) => call_block_to_pandoc(block, context),
        Block::IfBlock(block) => if_block_to_pandoc(block, context),
        Block::IncludeBlock(block) => include_block_to_pandoc(block, context),
        Block::Excerpt(block) => excerpt_to_pandoc(block, context),
        Block::ForBlock(block) => for_block_to_pandoc(block, context),
        Block::QuoteBlock(block) => quote_block_to_pandoc(block, context),
        Block::RawBlock(block) => raw_block_to_pandoc(block, context),
        Block::StyledBlock(block) => styled_block_to_pandoc(block, context),

        // Block types currently ignored create an empty div and record loss
        // TODO: implement these
        _ => {
            context.losses.add(block.node_type().to_string());
            pandoc::Block::Div(attrs_empty(), Vec::new())
        }
    };
    vec![block]
}

#[rustfmt::skip]
pub fn block_from_pandoc(block: pandoc::Block, context: &mut PandocDecodeContext) -> Block {
    if let Some(block) = math_block_from_pandoc(&block, context) {
        return block
    }

    match block {
        // Structure
        pandoc::Block::Header(level, attrs, inlines) => heading_from_pandoc(level, attrs, inlines, context),
        pandoc::Block::Para(inlines) | pandoc::Block::Plain(inlines) => paragraph_from_pandoc(inlines, context),
        pandoc::Block::HorizontalRule => Block::ThematicBreak(ThematicBreak::new()),

        // Lists
        pandoc::Block::BulletList(items) => list_from_pandoc(ListOrder::Unordered, items, context),
        pandoc::Block::OrderedList(_list_attrs, items) => list_from_pandoc(ListOrder::Ascending, items, context),

        // Tables and Figures
        pandoc::Block::Table(table) => table_from_pandoc(table, context),
        pandoc::Block::Figure(attrs, caption, content) => figure_from_pandoc(attrs, caption, content, context),

        // Code
        pandoc::Block::CodeBlock(attrs, code) => code_block_from_pandoc(attrs, code, context),

        // Other
        pandoc::Block::BlockQuote(blocks) => quote_block_from_pandoc(blocks, context),
        pandoc::Block::RawBlock(format, string) => raw_block_from_pandoc(format, string, context), 
        pandoc::Block::Div(attrs, blocks) => div_from_pandoc(attrs, blocks, context),
        
        // Block types currently ignored create an empty section and record loss
        // TODO: implement these
        pandoc::Block::DefinitionList(..)
        | pandoc::Block::LineBlock(..)
        | pandoc::Block::Null => {
            context.losses.add(type_name_of_val(&block));
            Block::Section(Section::default())
        }
    }
}

fn heading_to_pandoc(heading: &Heading, context: &mut PandocEncodeContext) -> pandoc::Block {
    let mut inlines = inlines_to_pandoc(NodeProperty::Content, &heading.content, context);

    if context.render
        && (matches!(heading.label_type, Some(LabelType::AppendixLabel)) || heading.label.is_some())
    {
        let mut prefix = if matches!(heading.label_type, Some(LabelType::AppendixLabel)) {
            "Appendix ".into()
        } else {
            String::new()
        };

        if let Some(label) = &heading.label {
            prefix.push_str(label);
            prefix.push(' ');
        }

        inlines.insert(0, context.output_span(pandoc::Inline::Str(prefix)));
    }

    let mut attrs = attrs_empty();
    if matches!(context.format, Format::Latex | Format::Tex)
        && let Some(id) = &heading.id
    {
        attrs.identifier = context.latex_labels.get(id).unwrap_or(id).clone();
    }
    pandoc::Block::Header(heading.level as i32, attrs, inlines)
}

fn heading_from_pandoc(
    level: i32,
    attrs: pandoc::Attr,
    mut inlines: Vec<pandoc::Inline>,
    context: &mut PandocDecodeContext,
) -> Block {
    // ODT provides no reliable marker distinguishing a rendered label
    // from an authored heading such as "Appendix A".
    if context.format == Format::Docx {
        // For DOCX, strip the appendix label that may have been
        // added during rendering. We can not rely on the custom-style=Output still
        // being on the label so we need to do this (including Strong etc if output was highlighted)...
        if let Some(pandoc::Inline::Str(first)) = inlines.first() {
            if first == "Appendix" {
                inlines.remove(0);
                if matches!(inlines.first(), Some(pandoc::Inline::Space)) {
                    inlines.remove(0);
                }
                if let Some(pandoc::Inline::Str(next)) = inlines.first()
                    && next.len() == 1
                {
                    inlines.remove(0);
                }
                if matches!(inlines.first(), Some(pandoc::Inline::Space)) {
                    inlines.remove(0);
                }
            }
        } else if let Some(
            pandoc::Inline::Emph(inners)
            | pandoc::Inline::Strong(inners)
            | pandoc::Inline::Underline(inners),
        ) = inlines.first_mut()
        {
            if let Some(pandoc::Inline::Str(first)) = inners.first()
                && first == "Appendix"
            {
                inners.remove(0);
                if matches!(inners.first(), Some(pandoc::Inline::Space)) {
                    inners.remove(0);
                }
                if let Some(pandoc::Inline::Str(next)) = inners.first()
                    && next.len() == 1
                {
                    inners.remove(0);
                }
                if matches!(inners.first(), Some(pandoc::Inline::Space)) {
                    inners.remove(0);
                }
            }
            if inners.is_empty() {
                inlines.remove(0);
            }
            while matches!(inlines.first(), Some(pandoc::Inline::Space)) {
                inlines.remove(0);
            }
        }
    }

    let mut heading = Heading::new(level as i64, inlines_from_pandoc(inlines, context));
    if matches!(context.format, Format::Latex | Format::Tex) && !attrs.identifier.is_empty() {
        heading.id = Some(attrs.identifier);
    }
    Block::Heading(heading)
}

fn paragraph_to_pandoc(para: &Paragraph, context: &mut PandocEncodeContext) -> pandoc::Block {
    let inlines = inlines_to_pandoc(NodeProperty::Content, &para.content, context);

    // Do the equivalent of Pandoc's `implicit_figures` default extension https://pandoc.org/MANUAL.html#extension-implicit_figures
    if let (true, Some(pandoc::Inline::Image(_, caption, _))) =
        (inlines.len() == 1, inlines.first())
        && !caption.is_empty()
    {
        return pandoc::Block::Figure(
            attrs_empty(),
            pandoc::Caption {
                short: None,
                long: vec![pandoc::Block::Plain(caption.clone())],
            },
            vec![pandoc::Block::Plain(inlines)],
        );
    }

    if context.paragraph_to_plain {
        pandoc::Block::Plain(inlines)
    } else {
        pandoc::Block::Para(inlines)
    }
}

fn paragraph_from_pandoc(inlines: Vec<pandoc::Inline>, context: &mut PandocDecodeContext) -> Block {
    let mut inlines = inlines_from_pandoc(inlines, context);
    merge_adjacent_replacement_suggestions(&mut inlines);

    // If the paragraph only has a single inline media object, unwrap it into a
    // block level media object. This is consistent with Markdown codec and elsewhere.
    if let (1, Some(Inline::ImageObject(..) | Inline::AudioObject(..) | Inline::VideoObject(..))) =
        (inlines.len(), inlines.first())
    {
        match inlines.swap_remove(0) {
            Inline::AudioObject(obj) => Block::AudioObject(obj),
            Inline::ImageObject(obj) => Block::ImageObject(obj),
            Inline::VideoObject(obj) => Block::VideoObject(obj),
            inline => Block::Paragraph(Paragraph::new(vec![inline])),
        }
    }
    // If the paragraph only has a single suggestion inline, promote it to a
    // suggestion block wrapping a paragraph with the suggestion's content.
    else if let (1, Some(Inline::SuggestionInline(..))) = (inlines.len(), inlines.first()) {
        match inlines.swap_remove(0) {
            Inline::SuggestionInline(suggestion) => {
                // Pandoc currently emits insertions/deletions rather than replacements,
                // so `original` is normally `None` here. Preserve it defensively in case
                // replacement-style inline suggestions are introduced in future.
                let original = suggestion
                    .original
                    .map(|original| vec![Block::Paragraph(Paragraph::new(original))]);

                Block::SuggestionBlock(SuggestionBlock {
                    suggestion_type: suggestion.suggestion_type,
                    suggestion_status: suggestion.suggestion_status,
                    authors: suggestion.authors,
                    date_published: suggestion.date_published,
                    content: vec![Block::Paragraph(Paragraph::new(suggestion.content))],
                    original,
                    ..Default::default()
                })
            }
            inline => Block::Paragraph(Paragraph::new(vec![inline])),
        }
    } else {
        Block::Paragraph(Paragraph::new(inlines))
    }
}

fn section_to_pandoc(section: &Section, context: &mut PandocEncodeContext) -> pandoc::Block {
    let section_type = match &section.section_type {
        Some(section_type) => section_type.to_string().to_lowercase(),
        None => "".to_string(),
    };
    let class = ["section-", &section_type].concat();

    // Handle reproducible rendering for Iteration sections
    if context.render
        && context.reproducible
        && matches!(section.section_type, Some(SectionType::Iteration))
    {
        let number = match context.node_path.back() {
            Some(NodeSlot::Index(index)) => format!(" #{}", index + 1),
            _ => String::new(),
        };

        let mut blocks = Vec::new();

        blocks.push(pandoc::Block::Para(vec![context.reproducible_link(
            NodeType::Section,
            section,
            Some(NodePosition::Begin),
            pandoc::Inline::Str(format!("[Begin Iteration{number}]")),
        )]));

        blocks.append(&mut blocks_to_pandoc(
            NodeProperty::Content,
            &section.content,
            context,
        ));

        blocks.push(pandoc::Block::Para(vec![context.reproducible_link(
            NodeType::Section,
            section,
            Some(NodePosition::End),
            pandoc::Inline::Str(format!("[End Iteration{number}]")),
        )]));

        return pandoc::Block::Div(attrs_empty(), blocks);
    }

    let attrs = pandoc::Attr {
        identifier: section.id.clone().unwrap_or_default(),
        classes: vec![class],
        ..attrs_empty()
    };
    pandoc::Block::Div(
        attrs,
        blocks_to_pandoc(NodeProperty::Content, &section.content, context),
    )
}

fn list_to_pandoc(list: &List, context: &mut PandocEncodeContext) -> pandoc::Block {
    let items = list
        .items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            context.within_item(NodeProperty::Items, index, |context| {
                blocks_to_pandoc(NodeProperty::Content, &item.content, context)
            })
        })
        .collect();

    match &list.order {
        ListOrder::Ascending => pandoc::Block::OrderedList(
            pandoc::ListAttributes {
                start_number: 1,
                style: pandoc::ListNumberStyle::Decimal,
                delim: pandoc::ListNumberDelim::DefaultDelim,
            },
            items,
        ),
        _ => pandoc::Block::BulletList(items),
    }
}

fn list_from_pandoc(
    order: ListOrder,
    items: Vec<Vec<pandoc::Block>>,
    context: &mut PandocDecodeContext,
) -> Block {
    Block::List(List::new(
        items
            .into_iter()
            .map(|blocks| ListItem::new(blocks_from_pandoc(blocks, context)))
            .collect(),
        order,
    ))
}

/// Columns occupied by cells that started in a previous row.
/// Each entry stores the remaining row count and the cell width.
#[derive(Default)]
struct RowSpans(Vec<(i32, i32)>);

impl RowSpans {
    fn next_row(&mut self) -> i32 {
        let mut width: i32 = 0;
        self.0.retain_mut(|(remaining, columns)| {
            width = width.saturating_add(*columns);
            *remaining -= 1;
            *remaining > 0
        });
        width
    }

    fn record(&mut self, cell: &pandoc::Cell) {
        if cell.row_span > 1 {
            self.0.push((cell.row_span - 1, cell.col_span.max(1)));
        }
    }
}

fn table_to_pandoc(table: &Table, context: &mut PandocEncodeContext) -> pandoc::Block {
    let attrs = if let Some(label) = &table.label {
        attrs_attributes(vec![("label".into(), label.into())])
    } else {
        attrs_empty()
    };

    let caption = table
        .caption
        .as_ref()
        .map(|caption| blocks_to_pandoc(NodeProperty::Caption, caption, context))
        .unwrap_or_default();

    let mut head = vec![];
    let mut body = vec![];
    let mut foot = vec![];
    let mut cols = 0;
    let mut row_head_columns = None;
    let mut spans = RowSpans::default();
    let mut header_spans = RowSpans::default();
    let mut previous_type = None;
    for (index, row) in table.rows.iter().enumerate() {
        let row_type = row.row_type.unwrap_or_default();
        if previous_type != Some(row_type) {
            // Row spans cannot cross the head, body or foot boundary.
            spans = RowSpans::default();
            header_spans = RowSpans::default();
            previous_type = Some(row_type);
        }
        let cells = context.within_item(NodeProperty::Rows, index, |context| {
            row.cells
                .iter()
                .enumerate()
                .map(|(index, cell)| {
                    context.within_item(NodeProperty::Cells, index, |context| {
                        table_cell_to_pandoc(cell, context)
                    })
                })
                .collect::<Vec<_>>()
        });
        let mut width = spans.next_row();
        let mut headers = header_spans.next_row();
        for cell in &cells {
            width += cell.col_span;
            spans.record(cell);
        }
        for (_, cell) in row
            .cells
            .iter()
            .zip(&cells)
            .take_while(|(source, _)| source.cell_type == Some(TableCellType::HeaderCell))
        {
            headers += cell.col_span;
            header_spans.record(cell);
        }
        cols = cols.max(width);
        let row = pandoc::Row {
            attr: attrs_empty(),
            cells,
        };
        match row_type {
            TableRowType::HeaderRow => head.push(row),
            TableRowType::FooterRow => foot.push(row),
            TableRowType::BodyRow => {
                // Pandoc uses one header width for the entire body. Avoid
                // forcing a boundary through a merged cell in another row.
                if row_head_columns.is_some_and(|count| count != headers) {
                    context.losses.add("TableCell.cellType");
                    row_head_columns = Some(0);
                } else {
                    row_head_columns = Some(headers);
                }
                body.push(row);
            }
        }
    }

    let colspecs = vec![pandoc::ColSpec::default(); cols as usize];

    pandoc::Block::Table(pandoc::Table {
        attr: attrs,
        caption: pandoc::Caption {
            short: None,
            long: caption,
        },
        colspecs,
        head: pandoc::TableHead {
            attr: attrs_empty(),
            rows: head,
        },
        bodies: vec![pandoc::TableBody {
            attr: attrs_empty(),
            row_head_columns: row_head_columns.unwrap_or_default(),
            head: vec![],
            body,
        }],
        foot: pandoc::TableFoot {
            attr: attrs_empty(),
            rows: foot,
        },
    })
}

fn table_cell_to_pandoc(cell: &TableCell, context: &mut PandocEncodeContext) -> pandoc::Cell {
    let align = match cell.options.horizontal_alignment {
        Some(HorizontalAlignment::AlignLeft) => pandoc::Alignment::AlignLeft,
        Some(HorizontalAlignment::AlignCenter) => pandoc::Alignment::AlignCenter,
        Some(HorizontalAlignment::AlignRight) => pandoc::Alignment::AlignRight,
        _ => pandoc::Alignment::AlignDefault,
    };

    // Apply the TableCell schema bounds before allocating column specs.
    let row_span = cell.options.row_span.unwrap_or(1).clamp(1, 65534) as i32;
    let col_span = cell.options.column_span.unwrap_or(1).clamp(1, 1000) as i32;

    let content = blocks_to_pandoc(NodeProperty::Content, &cell.content, context);

    pandoc::Cell {
        attr: attrs_empty(),
        align,
        row_span,
        col_span,
        content,
    }
}

fn table_from_pandoc(table: pandoc::Table, context: &mut PandocDecodeContext) -> Block {
    let label = get_attr(&table.attr, "label");
    let label_automatically = label.is_some().then_some(false);

    let id = (!table.attr.identifier.is_empty()).then_some(table.attr.identifier);

    // Remove any leading table label, semicolon and space. These can be added
    // by software such as Word or Libre Office when editing DOCX or ODT but
    // Stencila treats "Table X" as being separate to the caption itself.
    let mut caption = table.caption.long;
    if let Some(pandoc::Block::Para(para)) = caption.first_mut() {
        if let Some(pandoc::Inline::Str(str)) = para.first()
            && str.starts_with("Table")
            && str.ends_with(":")
        {
            para.remove(0);
        }
        if let Some(pandoc::Inline::Str(str)) = para.first()
            && str == ":"
        {
            para.remove(0);
        }
        if matches!(para.first(), Some(pandoc::Inline::Space)) {
            para.remove(0);
        }
    }

    let caption = blocks_from_pandoc(caption, context);
    let caption = (!caption.is_empty()).then_some(caption);

    let mut rows =
        table_rows_from_pandoc(table.head.rows, Some(TableRowType::HeaderRow), 0, context);
    for body in table.bodies {
        rows.extend(table_rows_from_pandoc(
            body.head,
            Some(TableRowType::HeaderRow),
            0,
            context,
        ));
        rows.extend(table_rows_from_pandoc(
            body.body,
            None,
            body.row_head_columns,
            context,
        ));
    }
    rows.extend(table_rows_from_pandoc(
        table.foot.rows,
        Some(TableRowType::FooterRow),
        0,
        context,
    ));

    Block::Table(Table {
        id,
        label,
        label_automatically,
        caption,
        rows,
        ..Default::default()
    })
}

fn table_rows_from_pandoc(
    rows: Vec<pandoc::Row>,
    row_type: Option<TableRowType>,
    row_head_columns: i32,
    context: &mut PandocDecodeContext,
) -> Vec<TableRow> {
    let mut header_spans = RowSpans::default();
    rows.into_iter()
        .map(|row| {
            let mut headers = header_spans.next_row();
            let cells = row
                .cells
                .into_iter()
                .map(|cell| {
                    let cell_type = if row_type == Some(TableRowType::HeaderRow)
                        || headers < row_head_columns
                    {
                        headers = headers.saturating_add(cell.col_span.max(1));
                        header_spans.record(&cell);
                        Some(TableCellType::HeaderCell)
                    } else {
                        None
                    };
                    table_cell_from_pandoc(cell, cell_type, context)
                })
                .collect();
            TableRow {
                cells,
                row_type,
                ..Default::default()
            }
        })
        .collect()
}

fn table_cell_from_pandoc(
    cell: pandoc::Cell,
    cell_type: Option<TableCellType>,
    context: &mut PandocDecodeContext,
) -> TableCell {
    let content = blocks_from_pandoc(cell.content, context);

    let horizontal_alignment = match cell.align {
        pandoc::Alignment::AlignLeft => Some(HorizontalAlignment::AlignLeft),
        pandoc::Alignment::AlignCenter => Some(HorizontalAlignment::AlignCenter),
        pandoc::Alignment::AlignRight => Some(HorizontalAlignment::AlignRight),
        _ => None,
    };

    let row_span = match cell.row_span {
        1 => None,
        value => Some(value as i64),
    };
    let column_span = match cell.col_span {
        1 => None,
        value => Some(value as i64),
    };

    TableCell {
        content,
        cell_type,
        options: Box::new(TableCellOptions {
            row_span,
            column_span,
            horizontal_alignment,
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn figure_to_pandoc(figure: &Figure, context: &mut PandocEncodeContext) -> pandoc::Block {
    let mut attributes = Vec::new();

    if let Some(label) = &figure.label {
        attributes.push(("label".into(), label.into()));
    }

    if let Some(layout) = &figure.options.layout {
        attributes.push(("layout".into(), layout.into()));
    }

    let attrs = if attributes.is_empty() {
        attrs_empty()
    } else {
        attrs_attributes(attributes)
    };

    let prev_paragraph_to_plain = context.paragraph_to_plain;
    context.paragraph_to_plain = true;

    let caption = figure
        .caption
        .as_ref()
        .map(|blocks| blocks_to_pandoc(NodeProperty::Caption, blocks, context))
        .unwrap_or_default();

    let blocks = blocks_to_pandoc(NodeProperty::Content, &figure.content, context);

    context.paragraph_to_plain = prev_paragraph_to_plain;

    pandoc::Block::Figure(
        attrs,
        pandoc::Caption {
            short: None,
            long: caption,
        },
        blocks,
    )
}

fn figure_from_pandoc(
    attrs: pandoc::Attr,
    caption: pandoc::Caption,
    content: Vec<pandoc::Block>,
    context: &mut PandocDecodeContext,
) -> Block {
    let label = get_attr(&attrs, "label");
    let label_automatically = label.is_some().then_some(false);

    let layout = get_attr(&attrs, "layout");

    let id = (!attrs.identifier.is_empty()).then_some(attrs.identifier);

    let caption = (!caption.long.is_empty()).then(|| blocks_from_pandoc(caption.long, context));

    let content = blocks_from_pandoc(content, context);

    Block::Figure(Figure {
        id,
        label,
        label_automatically,
        caption,
        content,
        options: Box::new(FigureOptions {
            layout,
            ..Default::default()
        }),
        ..Default::default()
    })
}

fn media_block_to_pandoc(media_inline: Inline, context: &mut PandocEncodeContext) -> pandoc::Block {
    pandoc::Block::Para(vec![inline_to_pandoc(&media_inline, context)])
}

fn code_block_to_pandoc(
    code_block: &CodeBlock,
    context: &mut PandocEncodeContext,
) -> pandoc::Block {
    if context.is_docx_flavor() && context.reproducible {
        // For round-tripping of code blocks (esp. the language of the code) it is necessary to snapshot the code.
        // It is not possible to use begin and end position markers and have Pandoc encode the code
        // (with nice syntax highlighting) because when decoding indentation is ignored which breaks
        // languages such as Python (i.e. there is no reliable way to provide editing of code in DOCX
        // so we represent it as a non-editable static image)
        let image = node_to_pandoc_image(&Node::CodeBlock(code_block.clone()), context);

        let link = context.reproducible_link(NodeType::CodeBlock, code_block, None, image);

        pandoc::Block::Para(vec![link])
    } else {
        let classes = code_block
            .programming_language
            .as_ref()
            .map_or(Vec::new(), |lang| vec![lang.to_string()]);

        let attrs = pandoc::Attr {
            classes,
            ..Default::default()
        };

        pandoc::Block::CodeBlock(attrs, code_block.code.to_string())
    }
}

fn code_block_from_pandoc(
    attrs: pandoc::Attr,
    code: String,
    _context: &mut PandocDecodeContext,
) -> Block {
    let mut programming_language = attrs.classes.first().cloned();

    let is_executable = attrs.classes.iter().any(|class| class == "exec")
        || attrs.attributes.iter().any(|(name, ..)| name == "exec");

    if is_executable {
        if programming_language.as_deref() == Some("exec") {
            programming_language = None;
        }

        let is_echoed = attrs.attributes.iter().find_map(|(name, value)| {
            (name == "echo")
                .then_some(["true", "yes", "1"].contains(&value.to_lowercase().as_str()))
        });

        let is_hidden = attrs.attributes.iter().find_map(|(name, value)| {
            (name == "hide")
                .then_some(["true", "yes", "1"].contains(&value.to_lowercase().as_str()))
        });

        let execution_mode = attrs
            .classes
            .iter()
            .find_map(|class| ExecutionMode::from_str(class).ok())
            .or_else(|| {
                attrs
                    .attributes
                    .iter()
                    .find_map(|(name, ..)| ExecutionMode::from_str(name).ok())
            });

        let execution_bounds = attrs
            .classes
            .iter()
            .find_map(|class| ExecutionBounds::from_str(class).ok())
            .or_else(|| {
                attrs
                    .attributes
                    .iter()
                    .find_map(|(name, ..)| ExecutionBounds::from_str(name).ok())
            });

        let label_type =
            get_attr(&attrs, "label-type").and_then(|value| LabelType::from_str(&value).ok());
        let label = get_attr(&attrs, "label");
        let label_automatically = label.is_some().then_some(false);
        let caption = get_attr(&attrs, "caption").map(|caption| {
            vec![Block::Paragraph(Paragraph::new(vec![Inline::Text(
                caption.into(),
            )]))]
        });

        return Block::CodeChunk(CodeChunk {
            programming_language,
            is_echoed,
            is_hidden,
            execution_mode,
            execution_bounds,
            label_type,
            label,
            label_automatically,
            caption,
            code: code.into(),
            ..Default::default()
        });
    }

    Block::CodeBlock(CodeBlock {
        programming_language,
        code: code.into(),
        ..Default::default()
    })
}

fn render_code_chunk(chunk: &CodeChunk, context: &mut PandocEncodeContext) -> Vec<pandoc::Block> {
    let outputs = chunk
        .outputs
        .as_deref()
        .filter(|_| chunk.is_hidden != Some(true))
        .unwrap_or_default();
    let echoed = chunk.is_echoed == Some(true);
    let source_attrs = || attrs_classes(chunk.programming_language.iter().cloned().collect());

    if !context.reproducible {
        let mut blocks = Vec::new();
        if echoed {
            blocks.push(pandoc::Block::CodeBlock(
                source_attrs(),
                chunk.code.to_string(),
            ));
        }
        blocks.extend(outputs.iter().map(|output| {
            let inline = chunk_output_to_pandoc(output, context);
            pandoc::Block::Para(vec![context.output_span(inline)])
        }));
        return blocks;
    }

    // Reconstitution replaces a single paragraph with the cached chunk.
    // Keep the echoed source and all visible outputs inside the same link.
    let mut inlines = Vec::new();
    if echoed {
        for line in chunk.code.split('\n') {
            if !inlines.is_empty() {
                inlines.push(pandoc::Inline::LineBreak);
            }
            inlines.push(pandoc::Inline::Code(source_attrs(), line.into()));
        }
    }
    for output in outputs {
        if !inlines.is_empty() {
            inlines.push(pandoc::Inline::LineBreak);
        }
        inlines.push(chunk_output_to_pandoc(output, context));
    }
    let content = match inlines.len() {
        0 => pandoc::Inline::Str("[Code Chunk]".into()),
        1 => inlines.swap_remove(0),
        _ => pandoc::Inline::Span(attrs_empty(), inlines),
    };
    let link = context.reproducible_link(NodeType::CodeChunk, chunk, None, content);
    vec![pandoc::Block::Para(vec![link])]
}

fn code_chunk_to_pandoc(
    chunk: &CodeChunk,
    context: &mut PandocEncodeContext,
) -> Vec<pandoc::Block> {
    if context.render {
        return render_code_chunk(chunk, context);
    }

    if context.format == Format::Docx {
        return Vec::new();
    }

    let mut classes = chunk
        .programming_language
        .as_ref()
        .map_or(Vec::new(), |lang| vec![lang.to_string()]);
    if context.format == Format::Odt {
        // ODT can display the source but cannot preserve execution semantics.
        context.losses.add("CodeChunk");
        return vec![pandoc::Block::CodeBlock(
            attrs_classes(classes),
            chunk.code.to_string(),
        )];
    }
    classes.push("exec".into());
    if let Some(mode) = &chunk.execution_mode {
        classes.push(mode.to_string().to_lowercase())
    }

    if let Some(bounds) = chunk.execution_bounds {
        classes.push(bounds.to_string().to_lowercase());
    }

    let mut attributes = Vec::new();
    if let Some(echo) = chunk.is_echoed {
        attributes.push(("echo".into(), echo.to_string()));
    }
    if let Some(hide) = chunk.is_hidden {
        attributes.push(("hide".into(), hide.to_string()));
    }
    if let Some(label_type) = &chunk.label_type {
        attributes.push(("label-type".into(), label_type.to_string()));
    }
    if let Some(label) = &chunk.label {
        attributes.push(("label".into(), label.into()));
    }
    if let Some(caption) = &chunk.caption {
        attributes.push(("caption".into(), to_text(caption).trim().into()));
    }

    let attrs = pandoc::Attr {
        classes,
        attributes,
        ..Default::default()
    };
    vec![pandoc::Block::CodeBlock(attrs, chunk.code.to_string())]
}

fn chunk_output_to_pandoc(output: &Node, context: &mut PandocEncodeContext) -> pandoc::Inline {
    match output {
        Node::ImageObject(image) => {
            // Only use image_to_pandoc if the image has a "image/..."
            // media type or a content url with an image media type. For
            // other images (e.g. plotly, html map) use
            // `to_png_data_uri` to create an image object

            let has_image_media_type = image
                .media_type
                .as_ref()
                .is_some_and(|media_type| media_type.starts_with("image/"));

            let has_image_content_url = {
                let url_lower = image.content_url.to_lowercase();
                url_lower.contains("data:image/")
                    || url_lower.ends_with(".png")
                    || url_lower.ends_with(".jpg")
                    || url_lower.ends_with(".jpeg")
                    || url_lower.ends_with(".gif")
                    || url_lower.ends_with(".webp")
                    || url_lower.ends_with(".svg")
            };

            if has_image_media_type || has_image_content_url {
                image_to_pandoc(image, context)
            } else {
                node_to_pandoc_image(output, context)
            }
        }
        Node::String(_)
        | Node::Integer(_)
        | Node::UnsignedInteger(_)
        | Node::Number(_)
        | Node::Boolean(_)
            if context.format == Format::Odt =>
        {
            pandoc::Inline::Str(to_text(output))
        }
        _ => node_to_pandoc_image(output, context),
    }
}

/// Convert a Stencila node to a [`pandoc::Inline::Image`]
fn node_to_pandoc_image(node: &Node, context: &mut PandocEncodeContext) -> pandoc::Inline {
    match to_png_data_uri(node) {
        Ok(data_uri) => {
            let image = ImageObject {
                content_url: data_uri,
                media_type: Some("image/png".to_string()),
                ..Default::default()
            };
            image_to_pandoc(&image, context)
        }
        Err(error) => {
            tracing::error!("While encoding node to data URI: {error}");
            pandoc::Inline::Str(to_text(node))
        }
    }
}

fn math_block_to_pandoc(
    math_block: &MathBlock,
    context: &mut PandocEncodeContext,
) -> pandoc::Block {
    if let Some(lang) = &math_block.math_language
        && lang != "tex"
    {
        context.losses.add("MathBlock.mathLanguage");
    }

    pandoc::Block::Para(vec![pandoc::Inline::Math(
        pandoc::MathType::DisplayMath,
        math_block.code.to_string(),
    )])
}

fn math_block_from_pandoc(
    block: &pandoc::Block,
    _context: &mut PandocDecodeContext,
) -> Option<Block> {
    if let pandoc::Block::Para(inlines) = block
        && let (1, Some(pandoc::Inline::Math(pandoc::MathType::DisplayMath, code))) =
            (inlines.len(), inlines.first())
    {
        return Some(Block::MathBlock(MathBlock {
            code: code.into(),
            math_language: Some("tex".to_string()),
            ..Default::default()
        }));
    }

    None
}

fn claim_to_pandoc(claim: &Claim, context: &mut PandocEncodeContext) -> pandoc::Block {
    let class = claim
        .claim_type
        .map(|claim_type| ["claim-", &claim_type.to_string().to_lowercase()].concat())
        .unwrap_or_else(|| "claim".to_string());

    let mut attributes = Vec::new();
    if let Some(label) = &claim.label {
        attributes.push(("label".into(), label.clone()));
    }

    let attrs = pandoc::Attr {
        classes: vec![class],
        attributes,
        ..attrs_empty()
    };

    pandoc::Block::Div(
        attrs,
        blocks_to_pandoc(NodeProperty::Content, &claim.content, context),
    )
}

fn call_block_to_pandoc(block: &CallBlock, context: &mut PandocEncodeContext) -> pandoc::Block {
    let mut attributes = vec![("source".into(), block.source.clone())];
    let classes = vec!["call".into()];
    if let Some(media) = &block.media_type {
        attributes.push(("media".into(), media.to_string().clone()));
    }
    if let Some(select) = &block.select {
        attributes.push(("select".into(), select.to_string().clone()))
    }
    if let Some(mode) = &block.execution_mode {
        let mode = mode.to_string();
        attributes.push(("mode".into(), mode))
    }
    let arguments = &block.arguments;
    for argument in arguments {
        let name = &argument.name;
        let name = name.to_string();
        let code = &argument.code;
        let code = code.to_string();
        attributes.push((["arg-", &name].concat(), code));
    }

    let attrs = pandoc::Attr {
        classes,
        attributes,
        ..attrs_empty()
    };
    let content = &block.content.clone().unwrap_or_default();

    pandoc::Block::Div(
        attrs,
        blocks_to_pandoc(NodeProperty::Content, content, context),
    )
}

fn call_block_from_pandoc(
    attrs: pandoc::Attr,
    mut blocks: Vec<pandoc::Block>,
    context: &mut PandocDecodeContext,
) -> Block {
    let mut source = attrs
        .attributes
        .iter()
        .find_map(|(name, value)| (name == "source").then_some(value.clone()));
    if source.is_none()
        && context.format == Format::Latex
        && !blocks.is_empty()
        && let Some(pandoc::Block::Para(inlines)) = blocks.get_mut(0)
    {
        if let Some(pandoc::Inline::Span(..)) = inlines.first()
            && let pandoc::Inline::Span(.., inlines) = inlines.remove(0)
        {
            source = Some(string_from_pandoc_inlines(inlines))
        }
        if let Some(pandoc::Inline::SoftBreak) = inlines.first() {
            inlines.remove(0);
        }
    }
    let source = source.unwrap_or_default();

    let mut arguments = Vec::new();
    let mut select = None;
    let mut media_type = None;
    let mut execution_mode = None;
    for (name, value) in attrs.attributes {
        if name == "select" {
            select = Some(value);
        } else if name == "media" {
            media_type = Some(value);
        } else if name == "mode" {
            execution_mode = ExecutionMode::from_str(&value).ok();
        } else if let Some(name) = name.strip_prefix("arg-") {
            arguments.push(CallArgument {
                name: name.to_string(),
                code: value.into(),
                ..Default::default()
            })
        }
    }

    let content = blocks_from_pandoc(blocks, context);
    let content = (!content.is_empty()).then_some(content);

    Block::CallBlock(CallBlock {
        execution_mode,
        source,
        media_type,
        select,
        content,
        arguments,
        ..Default::default()
    })
}

fn admonition_to_pandoc(admon: &Admonition, context: &mut PandocEncodeContext) -> pandoc::Block {
    let class = [
        "callout-",
        &admon.admonition_type.to_string().to_lowercase(),
    ]
    .concat();

    let mut attributes = Vec::new();
    if let Some(title) = &admon.title {
        attributes.push(("title".into(), to_text(title)));
    }
    if let Some(is_folded) = &admon.is_folded {
        attributes.push(("collapse".into(), is_folded.to_string()));
    }

    let attrs = pandoc::Attr {
        classes: vec![class],
        attributes,
        ..attrs_empty()
    };

    pandoc::Block::Div(
        attrs,
        blocks_to_pandoc(NodeProperty::Content, &admon.content, context),
    )
}

fn appendix_break_to_pandoc(
    _appendix: &AppendixBreak,
    context: &mut PandocEncodeContext,
) -> pandoc::Block {
    pandoc::Block::Div(
        attrs_classes(vec!["appendix-break".into()]),
        blocks_to_pandoc(NodeProperty::Content, &[], context),
    )
}

fn appendix_from_pandoc(
    attrs: pandoc::Attr,
    blocks: Vec<pandoc::Block>,
    context: &mut PandocDecodeContext,
) -> Block {
    if blocks.is_empty() {
        return Block::AppendixBreak(AppendixBreak::default());
    }
    Block::Section(Section {
        id: (!attrs.identifier.is_empty()).then_some(attrs.identifier),
        section_type: Some(SectionType::Appendix),
        content: blocks_from_pandoc(blocks, context),
        ..Default::default()
    })
}

fn if_block_to_pandoc(block: &IfBlock, context: &mut PandocEncodeContext) -> pandoc::Block {
    if context.render {
        // In render mode, only render the active clause's content
        if let Some((index, active_clause)) = block
            .clauses
            .iter()
            .enumerate()
            .find(|(_, clause)| clause.is_active == Some(true))
        {
            let mut blocks = Vec::new();

            if context.reproducible {
                blocks.push(pandoc::Block::Para(vec![context.reproducible_link(
                    NodeType::IfBlock,
                    block,
                    Some(NodePosition::Begin),
                    pandoc::Inline::Str("[Begin If Block]".to_string()),
                )]));
            }

            blocks.extend(
                context.within_item(NodeProperty::Clauses, index, |context| {
                    blocks_to_pandoc(NodeProperty::Content, &active_clause.content, context)
                }),
            );

            if context.reproducible {
                blocks.push(pandoc::Block::Para(vec![context.reproducible_link(
                    NodeType::IfBlock,
                    block,
                    Some(NodePosition::End),
                    pandoc::Inline::Str("[End If Block]".to_string()),
                )]));
            }

            return pandoc::Block::Div(attrs_empty(), blocks);
        } else {
            // No active clause, return empty div or a placeholder
            return if context.reproducible {
                pandoc::Block::Para(vec![context.reproducible_link(
                    NodeType::IfBlock,
                    block,
                    None,
                    pandoc::Inline::Str("[If Block: no active clause]".to_string()),
                )])
            } else {
                pandoc::Block::Div(attrs_empty(), Vec::new())
            };
        }
    }

    // Non-render mode: encode all clauses with metadata
    let attrs = pandoc::Attr {
        classes: vec!["if".into()],
        ..attrs_empty()
    };

    let clauses = block
        .clauses
        .iter()
        .enumerate()
        .map(|(index, clause)| {
            context.within_item(NodeProperty::Clauses, index, |context| {
                let mut attributes = vec![("code".into(), clause.code.to_string())];
                if let Some(lang) = &clause.programming_language {
                    attributes.push(("lang".into(), lang.clone()));
                }

                let attrs = pandoc::Attr {
                    classes: vec!["if-clause".into()],
                    attributes,
                    ..attrs_empty()
                };

                pandoc::Block::Div(
                    attrs,
                    blocks_to_pandoc(NodeProperty::Content, &clause.content, context),
                )
            })
        })
        .collect();

    pandoc::Block::Div(attrs, clauses)
}

fn if_block_from_pandoc(
    attrs: pandoc::Attr,
    blocks: Vec<pandoc::Block>,
    context: &mut PandocDecodeContext,
) -> Block {
    // Iterate over children and determine if each is an `IfBlockClause`
    let mut clauses = Vec::new();
    for block in blocks.iter() {
        if let pandoc::Block::Div(attrs, blocks) = block
            && attrs.classes.iter().any(|class| {
                class == "if-clause" || class == "if" || class == "elif" || class == "else"
            })
        {
            let clause = if_block_clause_from_pandoc(attrs.clone(), blocks.clone(), context);
            clauses.push(clause);
        }
    }

    if clauses.is_empty() {
        let clause = if_block_clause_from_pandoc(attrs, blocks, context);

        Block::IfBlock(IfBlock {
            clauses: vec![clause],
            ..Default::default()
        })
    } else {
        Block::IfBlock(IfBlock {
            clauses,
            ..Default::default()
        })
    }
}

fn if_block_clause_from_pandoc(
    attrs: pandoc::Attr,
    mut blocks: Vec<pandoc::Block>,
    context: &mut PandocDecodeContext,
) -> IfBlockClause {
    let mut code = None;
    let mut lang = None;
    for (name, value) in attrs.attributes {
        if name == "code" {
            code = Some(value);
        } else if name == "lang" {
            lang = Some(value);
        }
    }

    if code.is_none()
        && context.format == Format::Latex
        && !blocks.is_empty()
        && let Some(pandoc::Block::Para(inlines)) = blocks.get_mut(0)
    {
        if let Some(pandoc::Inline::Span(..)) = inlines.first()
            && let pandoc::Inline::Span(.., inlines) = inlines.remove(0)
        {
            code = Some(string_from_pandoc_inlines(inlines))
        }
        if let Some(pandoc::Inline::SoftBreak) = inlines.first() {
            inlines.remove(0);
        }
    }
    let code = code.unwrap_or_default().into();

    let content = blocks_from_pandoc(blocks, context);

    IfBlockClause {
        code,
        content,
        programming_language: lang,
        ..Default::default()
    }
}

fn include_block_to_pandoc(
    block: &IncludeBlock,
    context: &mut PandocEncodeContext,
) -> pandoc::Block {
    if context.render {
        let source = &block.source;

        if let Some(content) = &block.content {
            let mut blocks = Vec::new();

            if context.reproducible {
                blocks.push(pandoc::Block::Para(vec![context.reproducible_link(
                    NodeType::IncludeBlock,
                    block,
                    Some(NodePosition::Begin),
                    pandoc::Inline::Str(format!("[Begin {source}]")),
                )]));
            }

            blocks.append(&mut blocks_to_pandoc(
                NodeProperty::Content,
                content,
                context,
            ));

            if context.reproducible {
                blocks.push(pandoc::Block::Para(vec![context.reproducible_link(
                    NodeType::IncludeBlock,
                    block,
                    Some(NodePosition::End),
                    pandoc::Inline::Str(format!("[End {source}]")),
                )]));
            }

            return pandoc::Block::Div(attrs_empty(), blocks);
        } else {
            return pandoc::Block::Para(vec![context.reproducible_link(
                NodeType::IncludeBlock,
                block,
                None,
                pandoc::Inline::Str(format!("[Include {source}]")),
            )]);
        }
    }

    // If LaTeX, encode as an input command
    if matches!(context.format, Format::Latex | Format::Rnw) {
        return pandoc::Block::RawBlock(
            pandoc::Format("latex".into()),
            ["\\input{", block.source.trim_end_matches(".tex"), "}"].concat(),
        );
    }

    // Otherwise encode as a div with class "include"
    let mut attributes = vec![("source".into(), block.source.clone())];
    if let Some(media) = &block.media_type {
        attributes.push(("media".into(), media.to_string().clone()));
    }
    if let Some(select) = &block.select {
        attributes.push(("select".into(), select.to_string().clone()))
    }
    if let Some(mode) = &block.execution_mode {
        let mode = mode.to_string().to_lowercase();
        attributes.push(("mode".into(), mode))
    }

    let attrs = pandoc::Attr {
        classes: vec!["include".into()],
        attributes,
        ..attrs_empty()
    };
    let content = &block.content.clone().unwrap_or_default();

    pandoc::Block::Div(
        attrs,
        blocks_to_pandoc(NodeProperty::Content, content, context),
    )
}

fn include_block_from_pandoc(
    attrs: pandoc::Attr,
    mut blocks: Vec<pandoc::Block>,
    context: &mut PandocDecodeContext,
) -> Block {
    let mut source = attrs
        .attributes
        .iter()
        .find_map(|(name, value)| (name == "source").then_some(value.clone()));
    if source.is_none()
        && context.format == Format::Latex
        && !blocks.is_empty()
        && let Some(pandoc::Block::Para(inlines)) = blocks.get_mut(0)
    {
        if let Some(pandoc::Inline::Span(..)) = inlines.first()
            && let pandoc::Inline::Span(.., inlines) = inlines.remove(0)
        {
            source = Some(string_from_pandoc_inlines(inlines))
        }
        if let Some(pandoc::Inline::SoftBreak) = inlines.first() {
            inlines.remove(0);
        }
    }
    let mut source = source.unwrap_or_default();

    let mut select = None;
    let mut media_type = None;
    let mut execution_mode = None;
    for (name, value) in attrs.attributes {
        if name == "select" {
            select = Some(value);
        } else if name == "media" {
            media_type = Some(value);
        } else if name == "mode" {
            execution_mode = ExecutionMode::from_str(&value).ok();
        }
    }

    let content = if source.is_empty() && matches!(context.format, Format::Latex) {
        // Content is the path of the source
        source = blocks
            .pop()
            .map(|node| match node {
                pandoc::Block::Para(inlines) => string_from_pandoc_inlines(inlines),
                _ => String::new(),
            })
            .unwrap_or_default();
        None
    } else {
        let content = blocks_from_pandoc(blocks, context);
        (!content.is_empty()).then_some(content)
    };

    Block::IncludeBlock(IncludeBlock {
        execution_mode,
        source,
        media_type,
        select,
        content,
        ..Default::default()
    })
}

fn excerpt_to_pandoc(block: &Excerpt, context: &mut PandocEncodeContext) -> pandoc::Block {
    let attrs = pandoc::Attr {
        classes: vec!["excerpt".into()],
        // TODO: encode source to attributes or some other how
        ..attrs_empty()
    };

    pandoc::Block::Div(
        attrs,
        blocks_to_pandoc(NodeProperty::Content, &block.content, context),
    )
}

fn for_block_to_pandoc(block: &ForBlock, context: &mut PandocEncodeContext) -> pandoc::Block {
    if context.render {
        let mut blocks = Vec::new();

        if context.reproducible {
            blocks.push(pandoc::Block::Para(vec![context.reproducible_link(
                NodeType::ForBlock,
                block,
                Some(NodePosition::Begin),
                pandoc::Inline::Str("[Begin For Block]".to_string()),
            )]));

            // Include content before iterations so that it can be edited
            blocks.append(&mut blocks_to_pandoc(
                NodeProperty::Content,
                &block.content,
                context,
            ));
        }

        // Include all iterations
        if let Some(iterations) = &block.iterations {
            blocks.append(&mut blocks_to_pandoc(
                NodeProperty::Iterations,
                iterations,
                context,
            ));
        }

        if context.reproducible {
            blocks.push(pandoc::Block::Para(vec![context.reproducible_link(
                NodeType::ForBlock,
                block,
                Some(NodePosition::End),
                pandoc::Inline::Str("[End For Block]".to_string()),
            )]));
        }

        return pandoc::Block::Div(attrs_empty(), blocks);
    }

    // Non-render mode: encode with metadata
    let mut attributes = vec![
        ("variable".into(), block.variable.clone()),
        ("code".into(), block.code.to_string()),
    ];
    if let Some(lang) = &block.programming_language {
        attributes.push(("lang".into(), lang.clone()));
    }

    let attrs = pandoc::Attr {
        classes: vec!["for".into()],
        attributes,
        ..attrs_empty()
    };

    pandoc::Block::Div(
        attrs,
        blocks_to_pandoc(NodeProperty::Content, &block.content, context),
    )
}

fn for_block_from_pandoc(
    attrs: pandoc::Attr,
    mut blocks: Vec<pandoc::Block>,
    context: &mut PandocDecodeContext,
) -> Block {
    let mut variable = attrs
        .attributes
        .iter()
        .find_map(|(name, value)| (name == "variable").then_some(value.clone()));

    let mut code = attrs
        .attributes
        .iter()
        .find_map(|(name, value)| (name == "code").then_some(value.clone()));

    // If variable and code are none, then likely this is from LaTeX and so try getting them
    // from the first two spans of the first paragraph (the LaTex environment args that Pandoc
    // does not handle)
    if variable.is_none()
        && code.is_none()
        && context.format == Format::Latex
        && let Some(pandoc::Block::Para(inlines)) = blocks.get_mut(0)
    {
        if let Some(pandoc::Inline::Span(..)) = inlines.first()
            && let pandoc::Inline::Span(.., inlines) = inlines.remove(0)
        {
            variable = Some(string_from_pandoc_inlines(inlines));
        }
        if let Some(pandoc::Inline::Span(..)) = inlines.first()
            && let pandoc::Inline::Span(.., inlines) = inlines.remove(0)
        {
            code = Some(string_from_pandoc_inlines(inlines));
        }
        if let Some(pandoc::Inline::SoftBreak) = inlines.first() {
            inlines.remove(0);
        }
    }

    // If still none, then just make them empty strings
    let variable = variable.unwrap_or_default();
    let code = code.unwrap_or_default().into();

    let programming_language = attrs
        .attributes
        .into_iter()
        .find_map(|(name, value)| (name == "lang").then_some(value));

    let content = blocks_from_pandoc(blocks, context);

    Block::ForBlock(ForBlock {
        variable,
        code,
        programming_language,
        content,
        ..Default::default()
    })
}

fn quote_block_to_pandoc(block: &QuoteBlock, context: &mut PandocEncodeContext) -> pandoc::Block {
    if block.source.is_some() {
        context.losses.add("QuoteBlock.source");
    }

    pandoc::Block::BlockQuote(blocks_to_pandoc(
        NodeProperty::Content,
        &block.content,
        context,
    ))
}

fn quote_block_from_pandoc(blocks: Vec<pandoc::Block>, context: &mut PandocDecodeContext) -> Block {
    Block::QuoteBlock(QuoteBlock::new(blocks_from_pandoc(blocks, context)))
}

fn raw_block_to_pandoc(block: &RawBlock, _context: &mut PandocEncodeContext) -> pandoc::Block {
    pandoc::Block::RawBlock(
        pandoc::Format(block.format.clone()),
        block.content.to_string(),
    )
}

fn raw_block_from_pandoc(
    format: pandoc::Format,
    code: String,
    _context: &mut PandocDecodeContext,
) -> Block {
    Block::RawBlock(RawBlock::new(format.0, code.into()))
}

fn styled_block_to_pandoc(block: &StyledBlock, context: &mut PandocEncodeContext) -> pandoc::Block {
    if block.style_language.is_some() {
        context.losses.add("StyledBlock.styleLanguage");
    }

    let classes = block.code.split(' ').map(String::from).collect();

    pandoc::Block::Div(
        attrs_classes(classes),
        blocks_to_pandoc(NodeProperty::Content, &block.content, context),
    )
}

fn div_from_pandoc(
    attrs: pandoc::Attr,
    blocks: Vec<pandoc::Block>,
    context: &mut PandocDecodeContext,
) -> Block {
    let classes = &attrs.classes;

    if classes
        .iter()
        .any(|class| class == "appendix" || class == "appendix-break")
    {
        return appendix_from_pandoc(attrs, blocks, context);
    };

    if classes.iter().any(|class| class == "include") {
        return include_block_from_pandoc(attrs, blocks, context);
    };

    if classes.iter().any(|class| class == "call") {
        return call_block_from_pandoc(attrs, blocks, context);
    };

    if classes
        .iter()
        .any(|class| class == "if" || class == "if-block" || class == "ifblock")
    {
        return if_block_from_pandoc(attrs, blocks, context);
    };

    if classes.iter().any(|class| class == "for") {
        return for_block_from_pandoc(attrs, blocks, context);
    };

    let content = blocks_from_pandoc(blocks, context);

    if let Some(admon_type) = attrs
        .classes
        .iter()
        .find_map(|class| class.strip_prefix("callout-"))
        && let Ok(admonition_type) = AdmonitionType::from_str(admon_type)
    {
        let title = attrs
            .attributes
            .iter()
            .find_map(|(name, value)| (name == "title").then_some(value))
            .map(|title| vec![Inline::Text(Text::from(title))]);

        let is_folded = attrs
            .attributes
            .iter()
            .find_map(|(name, value)| (name == "collapse").then_some(value))
            .and_then(|is_folded| match is_folded.to_lowercase().as_str() {
                "true" | "yes" => Some(true),
                "false" | "no" => Some(false),
                _ => None,
            });

        return Block::Admonition(Admonition {
            admonition_type,
            title,
            is_folded,
            content,
            ..Default::default()
        });
    };

    if let Some(claim_type) = attrs.classes.iter().find_map(|class| {
        if class == "claim" {
            Some(None)
        } else {
            class
                .strip_prefix("claim-")
                .and_then(|claim_type| ClaimType::from_str(claim_type).ok().map(Some))
        }
    }) {
        let label = attrs
            .attributes
            .into_iter()
            .find_map(|(name, value)| (name == "label").then_some(value));

        return Block::Claim(Claim {
            claim_type,
            label,
            content,
            ..Default::default()
        });
    };

    if let Some(section_type) = attrs
        .classes
        .iter()
        .find_map(|class| class.strip_prefix("section-"))
    {
        let section_type = SectionType::from_str(section_type).ok();
        return Block::Section(Section {
            id: (!attrs.identifier.is_empty()).then_some(attrs.identifier),
            section_type,
            content,
            ..Default::default()
        });
    }

    Block::StyledBlock(StyledBlock::new(attrs.classes.join(" ").into(), content))
}

/// Translate a `SuggestionBlock` to a vector of Pandoc blocks
///
/// This is the inverse of the wrapping that occurs in `paragraph_from_pandoc`
/// above: it converts blocks into inlines and then wraps them in a
/// `SuggestionInline` in a paragraph.
fn suggestion_block_to_pandoc(
    suggestion: &SuggestionBlock,
    context: &mut PandocEncodeContext,
) -> Vec<pandoc::Block> {
    let mut attrs = attrs_empty();
    append_suggestion_attrs(&mut attrs, &suggestion.authors, &suggestion.date_published);

    match suggestion.suggestion_type {
        // Split replacements into deletions and insertions
        Some(SuggestionType::Replace) => {
            let mut deletions = suggestion_block_to_pandoc(
                &SuggestionBlock {
                    suggestion_type: Some(SuggestionType::Delete),
                    content: suggestion.original.clone().unwrap_or_default(),
                    ..suggestion.clone()
                },
                context,
            );
            let mut insertions = suggestion_block_to_pandoc(
                &SuggestionBlock {
                    suggestion_type: Some(SuggestionType::Insert),
                    ..suggestion.clone()
                },
                context,
            );

            deletions.append(&mut insertions);
            deletions
        }

        // Other suggestions can simply be wrapped
        _ => suggestion
            .content
            .iter()
            .map(|block| {
                let suggestion_inline = Inline::SuggestionInline(SuggestionInline {
                    suggestion_type: suggestion.suggestion_type,
                    suggestion_status: suggestion.suggestion_status,
                    authors: suggestion.authors.clone(),
                    date_published: suggestion.date_published.clone(),
                    content: block.clone().into(),
                    ..Default::default()
                });
                let inlines =
                    inlines_to_pandoc(NodeProperty::Content, &[suggestion_inline], context);
                pandoc::Block::Para(inlines)
            })
            .collect(),
    }
}
