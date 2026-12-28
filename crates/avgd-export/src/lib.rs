//! Export writers: CSV, TXT, JSON, XLSX, XML. Clipboard and print are handled client-side.

use rust_xlsxwriter::{Color, Format, FormatBorder, Workbook};
use serde_json::{Map, Value};

pub struct Table<'a> {
    pub labels: &'a [String],
    pub rows: &'a [Vec<String>],
}

fn csv_escape(value: &str, sep: char) -> String {
    if value.contains(sep) || value.contains('"') || value.contains('\n') || value.contains('\r') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

/// RFC 4180 CSV with UTF-8 BOM and CRLF; separator is configurable (`;` for Ukrainian Excel).
pub fn to_csv(table: &Table, sep: char) -> Vec<u8> {
    let mut out = String::new();
    let mut line = table.labels.iter().map(|l| csv_escape(l, sep)).collect::<Vec<_>>().join(&sep.to_string());
    out.push_str(&line);
    out.push_str("\r\n");
    for row in table.rows {
        line = row.iter().map(|v| csv_escape(v, sep)).collect::<Vec<_>>().join(&sep.to_string());
        out.push_str(&line);
        out.push_str("\r\n");
    }
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(out.as_bytes());
    bytes
}

fn char_len(s: &str) -> usize {
    s.chars().count()
}

/// Plain text with aligned columns.
pub fn to_txt(table: &Table) -> Vec<u8> {
    let ncols = table.labels.len();
    let mut widths: Vec<usize> = table.labels.iter().map(|l| char_len(l)).collect();
    for row in table.rows {
        for (i, cell) in row.iter().enumerate() {
            if i < ncols {
                widths[i] = widths[i].max(char_len(cell).min(80));
            }
        }
    }
    let fmt_row = |cells: &[String]| -> String {
        let mut line = String::new();
        for i in 0..ncols {
            let cell = cells.get(i).map(|s| s.as_str()).unwrap_or("");
            let truncated: String = cell.chars().take(80).collect();
            line.push_str(&truncated);
            if i + 1 < ncols {
                let pad = widths[i].saturating_sub(char_len(&truncated)) + 2;
                line.push_str(&" ".repeat(pad));
            }
        }
        line.trim_end().to_string()
    };
    let mut out = String::new();
    out.push_str(&fmt_row(table.labels));
    out.push_str("\r\n");
    let sep_line: String = widths
        .iter()
        .enumerate()
        .map(|(i, w)| "-".repeat(*w) + if i + 1 < ncols { "--" } else { "" })
        .collect();
    out.push_str(&sep_line);
    out.push_str("\r\n");
    for row in table.rows {
        out.push_str(&fmt_row(row));
        out.push_str("\r\n");
    }
    out.into_bytes()
}

/// JSON array of objects keyed by column label (column order preserved).
pub fn to_json(table: &Table) -> Vec<u8> {
    let mut arr: Vec<Value> = Vec::with_capacity(table.rows.len());
    for row in table.rows {
        let mut obj = Map::new();
        for (i, label) in table.labels.iter().enumerate() {
            obj.insert(label.clone(), Value::String(row.get(i).cloned().unwrap_or_default()));
        }
        arr.push(Value::Object(obj));
    }
    serde_json::to_vec_pretty(&arr).unwrap_or_else(|_| b"[]".to_vec())
}

/// XLSX: bold header, frozen header row, autofilter, auto column widths,
/// every cell written as text (keeps leading zeros in ІПН/phones intact).
pub fn to_xlsx(table: &Table) -> Result<Vec<u8>, String> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    let header_fmt = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0xEEF0F3))
        .set_border_bottom(FormatBorder::Thin)
        .set_align(rust_xlsxwriter::FormatAlign::Left);
    let ncols = table.labels.len();

    for (c, label) in table.labels.iter().enumerate() {
        sheet.write_string_with_format(0, c as u16, label, &header_fmt).map_err(|e| e.to_string())?;
    }
    for (r, row) in table.rows.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            if c < ncols {
                sheet.write_string((r + 1) as u32, c as u16, cell).map_err(|e| e.to_string())?;
            }
        }
    }

    for c in 0..ncols {
        let mut width = char_len(&table.labels[c]).max(8);
        for row in table.rows {
            if let Some(cell) = row.get(c) {
                width = width.max(char_len(cell).min(60));
            }
        }
        sheet.set_column_width(c as u16, (width + 2).min(62) as f64).map_err(|e| e.to_string())?;
    }

    let _ = sheet.set_freeze_panes(1, 0);
    let last_row = table.rows.len() as u32;
    if ncols > 0 && last_row > 0 {
        let _ = sheet.autofilter(0, 0, last_row, (ncols - 1) as u16);
    }
    workbook.save_to_buffer().map_err(|e| e.to_string())
}

fn xml_char_ok(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r') || (c >= ' ' && c != '\u{FFFE}' && c != '\u{FFFF}')
}

fn xml_escape_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if !xml_char_ok(ch) {
            continue;
        }
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

fn xml_escape_attr(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if !xml_char_ok(ch) {
            continue;
        }
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Compact tabular XML (UTF-8, no BOM):
/// `<export columns="N" rows="M"><columns><column index="1" label="…"/>…</columns>`
/// `<records><record><cell>…</cell>…</record></records></export>`.
pub fn to_xml(table: &Table) -> Vec<u8> {
    let ncols = table.labels.len();
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str(&format!("<export columns=\"{ncols}\" rows=\"{}\">", table.rows.len()));
    out.push_str("<columns>");
    for (i, label) in table.labels.iter().enumerate() {
        out.push_str(&format!("<column index=\"{}\" label=\"{}\"/>", i + 1, xml_escape_attr(label)));
    }
    out.push_str("</columns><records>");
    for row in table.rows {
        out.push_str("<record>");
        for c in 0..ncols {
            let cell = row.get(c).map(String::as_str).unwrap_or("");
            if cell.is_empty() {
                out.push_str("<cell/>");
            } else {
                out.push_str("<cell>");
                out.push_str(&xml_escape_text(cell));
                out.push_str("</cell>");
            }
        }
        out.push_str("</record>");
    }
    out.push_str("</records></export>");
    out.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t() -> (Vec<String>, Vec<Vec<String>>) {
        (
            vec!["ПІБ".into(), "ІПН".into()],
            vec![vec!["Іваненко Іван, \"Іванович\"".into(), "0123456789".into()], vec!["Петренко".into(), "".into()]],
        )
    }

    #[test]
    fn csv_quotes_and_bom() {
        let (labels, rows) = t();
        let bytes = to_csv(&Table { labels: &labels, rows: &rows }, ';');
        assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF]);
        let s = String::from_utf8(bytes[3..].to_vec()).unwrap();
        assert!(s.contains("\"Іваненко Іван, \"\"Іванович\"\"\";0123456789\r\n"));
    }

    #[test]
    fn json_and_txt() {
        let (labels, rows) = t();
        let table = Table { labels: &labels, rows: &rows };
        let j: Value = serde_json::from_slice(&to_json(&table)).unwrap();
        assert_eq!(j[0]["ІПН"], "0123456789");
        let txt = String::from_utf8(to_txt(&table)).unwrap();
        assert!(txt.starts_with("ПІБ"));
    }

    #[test]
    fn xlsx_is_zip() {
        let (labels, rows) = t();
        let bytes = to_xlsx(&Table { labels: &labels, rows: &rows }).unwrap();
        assert_eq!(&bytes[..2], b"PK");
    }

    #[test]
    fn xml_is_tabular_and_escaped() {
        let labels = vec!["ПІБ".to_string(), "Примітка <a&b>".to_string()];
        let rows = vec![
            vec!["Іваненко & \"Син\" <тест>".to_string(), "".to_string()],
            vec!["Петренко\u{0007}\u{0001}".to_string(), "ok'apos".to_string()],
        ];
        let bytes = to_xml(&Table { labels: &labels, rows: &rows });
        assert_ne!(&bytes[..3], &[0xEF, 0xBB, 0xBF], "XML has no BOM");
        let s = String::from_utf8(bytes).unwrap();
        assert!(s.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
        assert!(s.contains("<export columns=\"2\" rows=\"2\">"));
        assert!(s.contains("<column index=\"1\" label=\"ПІБ\"/>"));
        assert!(s.contains("<column index=\"2\" label=\"Примітка &lt;a&amp;b&gt;\"/>"));
        assert!(s.contains("<record><cell>Іваненко &amp; \"Син\" &lt;тест&gt;</cell><cell/></record>"));
        assert!(s.contains("<record><cell>Петренко</cell><cell>ok'apos</cell></record>"), "control chars are stripped");
        assert!(s.ends_with("</records></export>"));
    }
}
