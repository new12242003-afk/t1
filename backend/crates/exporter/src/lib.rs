//! Writes one table of text as an Excel, Word or PDF file.
//!
//! Everything is text: no cell can become a formula, whatever it starts with.

mod docx;
mod pdf;
mod xlsx;

/// A titled table. Every row has one cell per column.
#[derive(Debug, Clone, Default)]
pub struct Report {
    pub title: String,
    /// Lines under the title, such as the filters used and who made the file.
    pub details: Vec<String>,
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone)]
pub struct Column {
    pub label: String,
    /// Share of the table width, relative to the other columns.
    pub weight: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Xlsx,
    Docx,
    Pdf,
}

#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("cannot write the workbook")]
    Xlsx(#[from] rust_xlsxwriter::XlsxError),
    #[error("cannot package the document")]
    Zip(#[from] zip::result::ZipError),
    #[error("cannot write the document")]
    Io(#[from] std::io::Error),
    #[error("cannot write the PDF: {0}")]
    Pdf(String),
}

/// Writes `report` in the given format.
///
/// # Errors
/// Returns an error when the file cannot be assembled.
pub fn write(report: &Report, format: Format) -> Result<Vec<u8>, ExportError> {
    match format {
        Format::Xlsx => xlsx::write(report),
        Format::Docx => docx::write(report),
        Format::Pdf => pdf::write(report),
    }
}

/// Width of each column when the table is `total` wide.
fn column_widths(report: &Report, total: f32) -> Vec<f32> {
    let sum: f32 = report.columns.iter().map(|column| column.weight).sum();
    report.columns.iter().map(|column| total * column.weight / sum).collect()
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Read};

    use super::*;

    pub(crate) fn sample(rows: usize) -> Report {
        Report {
            title: "รายชื่อบุคลากร".to_owned(),
            details: vec!["โรงพยาบาลตัวอย่าง".to_owned(), "จำนวนทั้งหมด".to_owned()],
            columns: [("รหัส", 1.0), ("ชื่อ-นามสกุล", 2.0), ("หน่วยงาน", 3.0)]
                .map(|(label, weight)| Column { label: label.to_owned(), weight })
                .to_vec(),
            rows: (1..=rows)
                .map(|n| vec![format!("EX{n:05}"), "น้ำทิพย์ ตัวอย่างรักษ์".to_owned(), "กลุ่มงานการพยาบาลผู้ป่วยอุบัติเหตุและฉุกเฉิน".to_owned()])
                .collect(),
        }
    }

    fn unzip(bytes: Vec<u8>, name: &str) -> String {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut text = String::new();
        archive.by_name(name).unwrap().read_to_string(&mut text).unwrap();
        text
    }

    #[test]
    fn formulas_stay_text_in_excel() {
        let mut report = sample(1);
        report.rows[0][1] = "=HYPERLINK(\"http://evil.example\")".to_owned();
        let bytes = write(&report, Format::Xlsx).unwrap();
        let sheet = unzip(bytes.clone(), "xl/worksheets/sheet1.xml");
        assert!(!sheet.contains("<f>"), "a cell became a formula");
        assert!(unzip(bytes, "xl/sharedStrings.xml").contains("=HYPERLINK"));
    }

    #[test]
    fn word_escapes_markup_and_drops_control_characters() {
        let mut report = sample(1);
        report.rows[0][1] = "<w:p>&\u{0}\u{b}\"ก\"".to_owned();
        let xml = unzip(write(&report, Format::Docx).unwrap(), "word/document.xml");
        assert!(xml.contains("&lt;w:p&gt;&amp;&quot;ก&quot;"), "unexpected text in {xml}");
        assert!(xml.contains("<w:tblHeader/>"), "the header must repeat on every page");
    }

    #[test]
    fn empty_reports_are_valid_in_every_format() {
        for format in [Format::Xlsx, Format::Docx, Format::Pdf] {
            assert!(!write(&sample(0), format).unwrap().is_empty(), "{format:?}");
        }
    }
}
