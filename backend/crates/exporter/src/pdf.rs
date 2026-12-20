use icu_segmenter::{LineSegmenter, LineSegmenterBorrowed, options::LineBreakOptions};
use krilla::{
    Document,
    color::rgb,
    geom::{PathBuilder, Point, Rect},
    metadata::Metadata,
    page::PageSettings,
    paint::Fill,
    surface::Surface,
    text::{Font, GlyphId, KrillaGlyph},
};
use rustybuzz::{Face, UnicodeBuffer};

use crate::{ExportError, Report, column_widths};

/// Sarabun, SIL Open Font License 1.1 (assets/OFL.txt).
static REGULAR: &[u8] = include_bytes!("../assets/Sarabun-Regular.ttf");
static BOLD: &[u8] = include_bytes!("../assets/Sarabun-Bold.ttf");

// A4 landscape, in points.
const PAGE_WIDTH: f32 = 841.89;
const PAGE_HEIGHT: f32 = 595.28;
const MARGIN: f32 = 36.0;
const TABLE_WIDTH: f32 = PAGE_WIDTH - 2.0 * MARGIN;
const FOOTER_HEIGHT: f32 = 20.0;

const TITLE_SIZE: f32 = 16.0;
const TEXT_SIZE: f32 = 9.5;
/// Thai stacks vowels and tone marks above and below the line, so lines need more room than Latin text.
const LINE_HEIGHT: f32 = 14.0;
const BASELINE: f32 = 10.5;
const CELL_PADDING: f32 = 4.0;

/// Red, green and blue.
type Rgb = [u8; 3];

const INK: Rgb = [15, 23, 42];
const MUTED: Rgb = [71, 85, 105];
const HEADER: Rgb = [30, 64, 175];
const WHITE: Rgb = [255, 255, 255];
const STRIPE: Rgb = [241, 245, 249];
const RULE: Rgb = [203, 213, 225];

pub(crate) fn write(report: &Report) -> Result<Vec<u8>, ExportError> {
    let regular = Typeface::load(REGULAR)?;
    let bold = Typeface::load(BOLD)?;
    let words = LineSegmenter::new_dictionary(LineBreakOptions::default());
    let widths = column_widths(report, TABLE_WIDTH);
    let table = Table {
        header: Row::layout(report.columns.iter().map(|column| column.label.as_str()), &widths, &bold, words),
        rows: report.rows.iter().map(|row| Row::layout(row.iter().map(String::as_str), &widths, &regular, words)).collect(),
        widths,
    };
    let first_page_top = MARGIN + 26.0 + LINE_HEIGHT * report.details.len() as f32 + 8.0;
    let pages = table.paginate(first_page_top);

    let mut document = Document::new();
    document.set_metadata(Metadata::new().title(report.title.clone()).language("th".to_owned()));
    for (index, rows) in pages.iter().enumerate() {
        let settings = PageSettings::from_wh(PAGE_WIDTH, PAGE_HEIGHT).ok_or_else(|| ExportError::Pdf("invalid page size".to_owned()))?;
        let mut page = document.start_page_with(settings);
        let mut surface = page.surface();
        let mut top = MARGIN;
        if index == 0 {
            bold.draw(&mut surface, &bold.shape(&report.title), MARGIN, top + TITLE_SIZE, TITLE_SIZE, INK);
            top += 26.0;
            for line in &report.details {
                regular.draw(&mut surface, &regular.shape(line), MARGIN, top + BASELINE, TEXT_SIZE, MUTED);
                top += LINE_HEIGHT;
            }
            top += 8.0;
        }

        fill_rect(&mut surface, MARGIN, top, TABLE_WIDTH, table.header.height, HEADER);
        table.draw_row(&mut surface, &table.header, top, &bold, WHITE);
        top += table.header.height;
        for (offset, row) in table.rows[rows.clone()].iter().enumerate() {
            if offset % 2 == 1 {
                fill_rect(&mut surface, MARGIN, top, TABLE_WIDTH, row.height, STRIPE);
            }
            table.draw_row(&mut surface, row, top, &regular, INK);
            top += row.height;
            fill_rect(&mut surface, MARGIN, top - 0.5, TABLE_WIDTH, 0.5, RULE);
        }

        let number = regular.shape(&format!("หน้า {} / {}", index + 1, pages.len()));
        let left = PAGE_WIDTH - MARGIN - number.width * TEXT_SIZE;
        regular.draw(&mut surface, &number, left, PAGE_HEIGHT - MARGIN, TEXT_SIZE, MUTED);
        surface.finish();
        page.finish();
    }
    document.finish().map_err(|error| ExportError::Pdf(format!("{error:?}")))
}

struct Table {
    header: Row,
    rows: Vec<Row>,
    widths: Vec<f32>,
}

impl Table {
    /// Splits the rows into pages. There is always at least one page.
    fn paginate(&self, first_page_top: f32) -> Vec<std::ops::Range<usize>> {
        let bottom = PAGE_HEIGHT - MARGIN - FOOTER_HEIGHT;
        let mut pages = Vec::new();
        let mut start = 0;
        let mut top = first_page_top + self.header.height;
        for (index, row) in self.rows.iter().enumerate() {
            if top + row.height > bottom && index > start {
                pages.push(start..index);
                start = index;
                top = MARGIN + self.header.height;
            }
            top += row.height;
        }
        pages.push(start..self.rows.len());
        pages
    }

    fn draw_row(&self, surface: &mut Surface<'_>, row: &Row, top: f32, typeface: &Typeface<'_>, color: Rgb) {
        let mut left = MARGIN;
        for (lines, width) in row.cells.iter().zip(&self.widths) {
            let mut baseline = top + CELL_PADDING + BASELINE;
            for line in lines {
                typeface.draw(surface, line, left + CELL_PADDING, baseline, TEXT_SIZE, color);
                baseline += LINE_HEIGHT;
            }
            left += width;
        }
    }
}

struct Row {
    cells: Vec<Vec<Line>>,
    height: f32,
}

impl Row {
    fn layout<'t>(cells: impl Iterator<Item = &'t str>, widths: &[f32], typeface: &Typeface<'_>, words: LineSegmenterBorrowed<'_>) -> Self {
        let cells: Vec<Vec<Line>> =
            cells.zip(widths).map(|(text, width)| typeface.wrap(text, (width - 2.0 * CELL_PADDING) / TEXT_SIZE, words)).collect();
        let lines = cells.iter().map(Vec::len).max().unwrap_or(1).max(1);
        Self { cells, height: lines as f32 * LINE_HEIGHT + 2.0 * CELL_PADDING }
    }
}

/// Text ready to draw. Widths are in ems, so they hold for any font size.
struct Line {
    text: String,
    glyphs: Vec<KrillaGlyph>,
    width: f32,
}

struct Typeface<'f> {
    face: Face<'f>,
    font: Font,
    units_per_em: f32,
}

impl Typeface<'static> {
    fn load(data: &'static [u8]) -> Result<Self, ExportError> {
        let unreadable = || ExportError::Pdf("the embedded font cannot be read".to_owned());
        let face = Face::from_slice(data, 0).ok_or_else(unreadable)?;
        let font = Font::new(data.into(), 0).ok_or_else(unreadable)?;
        let units_per_em = face.units_per_em() as f32;
        Ok(Self { face, font, units_per_em })
    }
}

impl Typeface<'_> {
    /// Places the glyphs of one line, including Thai marks above and below the letters.
    fn shape(&self, text: &str) -> Line {
        let mut buffer = UnicodeBuffer::new();
        buffer.push_str(text);
        buffer.guess_segment_properties();
        let shaped = rustybuzz::shape(&self.face, &[], buffer);
        let clusters: Vec<usize> = shaped.glyph_infos().iter().map(|info| info.cluster as usize).collect();
        let em = |units: i32| units as f32 / self.units_per_em;
        let glyphs: Vec<KrillaGlyph> = shaped
            .glyph_infos()
            .iter()
            .zip(shaped.glyph_positions())
            .enumerate()
            .map(|(index, (info, position))| {
                let start = clusters[index];
                let end = clusters[index..].iter().copied().find(|&next| next > start).unwrap_or(text.len());
                KrillaGlyph {
                    glyph_id: GlyphId::new(info.glyph_id),
                    text_range: start..end,
                    x_advance: em(position.x_advance),
                    x_offset: em(position.x_offset),
                    y_offset: em(position.y_offset),
                    y_advance: em(position.y_advance),
                    location: None,
                }
            })
            .collect();
        let width = glyphs.iter().map(|glyph| glyph.x_advance).sum();
        Line { text: text.to_owned(), glyphs, width }
    }

    /// Breaks text into lines of at most `max_width` ems, between words where possible.
    fn wrap(&self, text: &str, max_width: f32, words: LineSegmenterBorrowed<'_>) -> Vec<Line> {
        let mut lines = Vec::new();
        let mut rest = text.trim();
        while !rest.is_empty() {
            let line = self.shape(rest);
            if line.width <= max_width {
                lines.push(line);
                break;
            }
            let fitting = longest_prefix(&line, max_width);
            // A single word wider than the column is cut between characters.
            let cut =
                words.segment_str(rest).take_while(|&offset| offset <= fitting).last().filter(|&offset| offset > 0).unwrap_or(fitting);
            let (head, tail) = rest.split_at(cut);
            lines.push(self.shape(head.trim_end()));
            rest = tail.trim_start();
        }
        lines
    }

    fn draw(&self, surface: &mut Surface<'_>, line: &Line, left: f32, baseline: f32, size: f32, color: Rgb) {
        set_color(surface, color);
        surface.draw_glyphs(Point::from_xy(left, baseline), &line.glyphs, self.font.clone(), &line.text, size, false);
    }
}

/// Byte length of the longest part that fits, cut only where a character starts. Never zero.
fn longest_prefix(line: &Line, max_width: f32) -> usize {
    let mut width = 0.0;
    let mut end = 0;
    for glyph in &line.glyphs {
        width += glyph.x_advance;
        if width > max_width && end > 0 {
            break;
        }
        end = glyph.text_range.end;
    }
    end
}

fn set_color(surface: &mut Surface<'_>, [red, green, blue]: Rgb) {
    surface.set_fill(Some(Fill { paint: rgb::Color::new(red, green, blue).into(), ..Fill::default() }));
}

fn fill_rect(surface: &mut Surface<'_>, left: f32, top: f32, width: f32, height: f32, color: Rgb) {
    let Some(rect) = Rect::from_xywh(left, top, width, height) else { return };
    let mut builder = PathBuilder::new();
    builder.push_rect(rect);
    if let Some(path) = builder.finish() {
        set_color(surface, color);
        surface.draw_path(&path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::sample;

    /// Thai vowels and tone marks that sit on the letter before them.
    fn is_combining(character: char) -> bool {
        matches!(character, '\u{E31}' | '\u{E34}'..='\u{E3A}' | '\u{E47}'..='\u{E4E}')
    }

    #[test]
    fn wrapped_lines_fit_and_lose_no_text() {
        let typeface = Typeface::load(REGULAR).unwrap();
        let words = LineSegmenter::new_dictionary(LineBreakOptions::default());
        for text in ["กลุ่มงานการพยาบาลผู้ป่วยอุบัติเหตุและฉุกเฉิน", "หอผู้ป่วยหนัก อายุรกรรม", "staff0001-with-a-long-name@hospital.example", "น้ำ"]
        {
            for max_width in [4.0, 9.0, 20.0] {
                let lines = typeface.wrap(text, max_width, words);
                assert!(lines.iter().all(|line| line.width <= max_width), "{text} is wider than {max_width}");
                let joined: String = lines.iter().map(|line| line.text.as_str()).collect();
                assert_eq!(joined.replace(' ', ""), text.replace(' ', ""), "width {max_width}");
                assert!(lines.iter().all(|line| !line.text.starts_with(is_combining)), "a line of {text} starts with a combining mark");
            }
        }
    }

    #[test]
    fn breaks_thai_between_words() {
        let typeface = Typeface::load(REGULAR).unwrap();
        let words = LineSegmenter::new_dictionary(LineBreakOptions::default());
        let lines = typeface.wrap("หอผู้ป่วยหนักอายุรกรรม", 6.0, words);
        let lines: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
        let boundaries: Vec<usize> = words.segment_str("หอผู้ป่วยหนักอายุรกรรม").collect();
        assert!(lines.len() > 1 && boundaries.contains(&lines[0].len()), "got {lines:?}");
    }

    #[test]
    fn every_row_is_on_exactly_one_page() {
        let report = sample(120);
        let typeface = Typeface::load(REGULAR).unwrap();
        let words = LineSegmenter::new_dictionary(LineBreakOptions::default());
        let widths = column_widths(&report, TABLE_WIDTH);
        let layout = |row: &Vec<String>| Row::layout(row.iter().map(String::as_str), &widths, &typeface, words);
        let table = Table { header: layout(&report.rows[0]), rows: report.rows.iter().map(layout).collect(), widths: widths.clone() };
        let pages = table.paginate(100.0);
        assert!(pages.len() > 1);
        assert_eq!(pages.iter().flat_map(Clone::clone).collect::<Vec<_>>(), (0..120).collect::<Vec<_>>());
    }
}
