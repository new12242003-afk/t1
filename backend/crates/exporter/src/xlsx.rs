use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook};

use crate::{ExportError, Report, column_widths};

/// Installed with Windows and macOS, and has Thai glyphs.
const FONT: &str = "Tahoma";
/// Sum of the column widths, in Excel's character units.
const TOTAL_WIDTH: f32 = 160.0;

pub(crate) fn write(report: &Report) -> Result<Vec<u8>, ExportError> {
    let base = Format::new().set_font_name(FONT).set_font_size(10);
    let title = base.clone().set_bold().set_font_size(14);
    let bordered = base.clone().set_border(FormatBorder::Thin).set_border_color(Color::RGB(0xCBD5E1));
    let header = bordered.clone().set_bold().set_font_color(Color::White).set_background_color(Color::RGB(0x1E40AF));
    let cell = bordered.set_text_wrap().set_align(FormatAlign::Top);

    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.set_name("Export")?;
    sheet.write_string_with_format(0, 0, &report.title, &title)?;
    let mut row = 1;
    for line in &report.details {
        sheet.write_string_with_format(row, 0, line, &base)?;
        row += 1;
    }

    let header_row = row + 1;
    for ((index, column), width) in (0_u16..).zip(&report.columns).zip(column_widths(report, TOTAL_WIDTH)) {
        sheet.write_string_with_format(header_row, index, &column.label, &header)?;
        sheet.set_column_width(index, width)?;
    }
    row = header_row;
    for values in &report.rows {
        row += 1;
        for (index, value) in (0_u16..).zip(values) {
            // Always as a string, so text such as "=1+1" never becomes a formula.
            sheet.write_string_with_format(row, index, value, &cell)?;
        }
    }

    let last_column = u16::try_from(report.columns.len().saturating_sub(1)).unwrap_or(u16::MAX);
    sheet.autofilter(header_row, 0, row.max(header_row + 1), last_column)?;
    sheet.set_freeze_panes(header_row + 1, 0)?;
    sheet.set_repeat_rows(header_row, header_row)?;
    sheet.set_landscape();
    // 9 is A4 in Excel's list of paper sizes.
    sheet.set_paper_size(9);
    sheet.set_print_fit_to_pages(1, 0);
    Ok(workbook.save_to_buffer()?)
}
