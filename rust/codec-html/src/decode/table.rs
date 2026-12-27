use stencila_codec::stencila_schema::{
    Block, Table, TableCell, TableCellType, TableRow, TableRowType,
};
use tl::HTMLTag;

use super::{Decoder, attr};

impl Decoder<'_> {
    pub(super) fn table(&mut self, tag: &HTMLTag) -> Block {
        self.attributes(tag, &["id"]);
        let mut table = Table {
            id: attr(tag, "id"),
            ..Default::default()
        };
        self.rows(tag, None, &mut table);
        Block::Table(table)
    }

    /// Only visit direct children so nested tables stay inside their cells.
    fn rows(&mut self, parent: &HTMLTag, row_type: Option<TableRowType>, table: &mut Table) {
        let parser = self.parser;
        for child in parent
            .children()
            .top()
            .iter()
            .filter_map(|handle| handle.get(parser)?.as_tag())
        {
            let name = child.name().as_utf8_str();
            match name.as_ref() {
                "caption" => {
                    self.attributes(child, &[]);
                    table.caption = Some(self.blocks(child.children().top().as_slice()));
                }
                "thead" | "tfoot" | "tbody" => {
                    self.attributes(child, &[]);
                    let role = match name.as_ref() {
                        "thead" => Some(TableRowType::HeaderRow),
                        "tfoot" => Some(TableRowType::FooterRow),
                        _ => None,
                    };
                    self.rows(child, role, table);
                }
                "tr" => {
                    self.attributes(child, &["id", "data-row-type"]);
                    let declared = attr(child, "data-row-type").and_then(|value| {
                        let role = value.parse::<TableRowType>().ok();
                        if role.is_none() || (row_type.is_some() && role != row_type) {
                            self.losses.add("tr@data-row-type");
                        }
                        role
                    });
                    table.rows.push(TableRow {
                        id: attr(child, "id"),
                        row_type: row_type.or(declared),
                        cells: self.cells(child),
                        ..Default::default()
                    });
                }
                _ => self.losses.add(&name),
            }
        }
    }

    fn cells(&mut self, row: &HTMLTag) -> Vec<TableCell> {
        let parser = self.parser;
        let mut cells = Vec::new();
        for tag in row
            .children()
            .top()
            .iter()
            .filter_map(|handle| handle.get(parser)?.as_tag())
        {
            let name = tag.name().as_utf8_str();
            let cell_type = match name.as_ref() {
                "th" => Some(TableCellType::HeaderCell),
                "td" => None,
                _ => {
                    self.losses.add(&name);
                    continue;
                }
            };
            self.attributes(tag, &["id", "colspan", "rowspan"]);
            let mut cell = TableCell {
                id: attr(tag, "id"),
                cell_type,
                content: self.blocks(tag.children().top().as_slice()),
                ..Default::default()
            };
            let mut span = |key: &'static str| {
                let raw = attr(tag, key)?;
                let value = raw.trim().parse::<i64>().ok().filter(|n| *n > 0);
                if value.is_none() {
                    self.losses.add(format!("{name}@{key}"));
                }
                value
            };
            cell.options.column_span = span("colspan");
            cell.options.row_span = span("rowspan");
            cells.push(cell);
        }
        cells
    }
}
