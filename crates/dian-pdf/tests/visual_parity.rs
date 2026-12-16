use std::fs;
use std::path::{Path, PathBuf};

use dian_pdf::printable_document::PrintableDocument;
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings, render};

const DOTS_PER_INCH: f32 = 40.0;
const CODE_DOTS_PER_INCH: f32 = 400.0;
const POINTS_PER_INCH: f32 = 72.0;
const INK: f64 = 0.5;
const MAXIMUM_PAGES: usize = 9;
const MAXIMUM_UNMATCHED_INK: f64 = 0.15;

struct Raster {
    width: usize,
    height: usize,
    gray: Vec<f64>,
}

fn reference(path: &Path) -> Raster {
    let mut decoder = png::Decoder::new(std::io::BufReader::new(
        fs::File::open(path).expect("reference png"),
    ));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().expect("png header");
    let mut buffer = vec![0; reader.output_buffer_size().expect("png size")];
    let frame = reader.next_frame(&mut buffer).expect("png frame");
    let channels = frame.color_type.samples();
    let gray = buffer[..frame.buffer_size()]
        .chunks(channels)
        .map(|pixel| f64::from(pixel[0]) / 255.0)
        .collect();
    Raster {
        width: frame.width as usize,
        height: frame.height as usize,
        gray,
    }
}

fn rendered<T>(pdf: Vec<u8>, dots_per_inch: f32, each: impl Fn(Raster) -> T) -> Vec<T> {
    let pdf = Pdf::new(pdf).expect("parsable pdf");
    let cache = RenderCache::new();
    let scale = dots_per_inch / POINTS_PER_INCH;
    let settings = PixmapSettings {
        x_scale: scale,
        y_scale: scale,
        bg_color: WHITE,
    };
    pdf.pages()
        .iter()
        .map(|page| {
            let pixmap = render(
                page,
                &cache,
                &InterpreterSettings::default(),
                &RenderSettings {
                    hinting: false,
                    ..RenderSettings::default()
                },
                &settings,
            );
            let gray = pixmap
                .data_as_u8_slice()
                .chunks(4)
                .map(|pixel| {
                    (0.3 * f64::from(pixel[0])
                        + 0.59 * f64::from(pixel[1])
                        + 0.11 * f64::from(pixel[2]))
                        / 255.0
                })
                .collect();
            each(Raster {
                width: usize::from(pixmap.width()),
                height: usize::from(pixmap.height()),
                gray,
            })
        })
        .collect()
}

fn inked(raster: &Raster, row: usize, column: usize) -> bool {
    row < raster.height && column < raster.width && raster.gray[row * raster.width + column] < INK
}

fn unmatched_ink(from: &Raster, to: &Raster) -> f64 {
    let mut ink = 0_u32;
    let mut unmatched = 0_u32;
    for row in 0..from.height {
        for column in 0..from.width {
            if inked(from, row, column) {
                ink += 1;
                let near = (row.saturating_sub(1)..=row + 1).any(|other_row| {
                    (column.saturating_sub(1)..=column + 1)
                        .any(|other_column| inked(to, other_row, other_column))
                });
                unmatched += u32::from(!near);
            }
        }
    }
    f64::from(unmatched) / f64::from(ink.max(1))
}

fn difference(expected: &Raster, actual: &Raster) -> f64 {
    f64::midpoint(
        unmatched_ink(expected, actual),
        unmatched_ink(actual, expected),
    )
}

fn cases() -> Vec<PathBuf> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/oracle");
    let mut cases: Vec<PathBuf> = fs::read_dir(directory)
        .expect("oracle fixtures")
        .map(|entry| entry.expect("fixture").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    cases.sort();
    cases
}

fn document(case: &Path) -> PrintableDocument {
    let mut document: PrintableDocument =
        serde_json::from_str(&fs::read_to_string(case).expect("case")).expect("document");
    document.logo = fs::read(case.with_extension("logo.jpg")).ok();
    document
}

fn decoded(raster: &Raster) -> Vec<String> {
    let mut prepared =
        rqrr::PreparedImage::prepare_from_greyscale(raster.width, raster.height, |column, row| {
            if inked(raster, row, column) {
                0
            } else {
                u8::MAX
            }
        });
    prepared
        .detect_grids()
        .iter()
        .filter_map(|grid| grid.decode().ok())
        .map(|(_, text)| text)
        .collect()
}

#[test]
fn every_template_matches_the_pdf_rendered_by_apidian() {
    let cases = cases();
    assert_ne!(cases, Vec::<PathBuf>::new());
    let mut mismatches = Vec::new();
    for case in cases {
        let pages = rendered(
            dian_pdf::render(&document(&case)).expect("rendered pdf"),
            DOTS_PER_INCH,
            |raster| raster,
        );
        let name = case
            .file_stem()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        let references: Vec<Raster> = (1..=MAXIMUM_PAGES)
            .map(|page| case.with_file_name(format!("{name}-{page}.png")))
            .take_while(|path| path.exists())
            .map(|path| reference(&path))
            .collect();
        if pages.len() != references.len() {
            mismatches.push(format!(
                "{name}: {} pages instead of {}",
                pages.len(),
                references.len()
            ));
        }
        for (page, (expected, actual)) in references.iter().zip(&pages).enumerate() {
            let difference = difference(expected, actual);
            println!("{name} page {}: unmatched ink {difference:.4}", page + 1);
            if difference >= MAXIMUM_UNMATCHED_INK {
                mismatches.push(format!(
                    "{name} page {}: unmatched ink {difference:.4}",
                    page + 1
                ));
            }
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:#?}");
}

#[test]
fn every_quick_response_code_decodes_to_the_text_of_its_document() {
    for case in cases() {
        let document = document(&case);
        let texts = rendered(
            dian_pdf::render(&document).expect("rendered pdf"),
            CODE_DOTS_PER_INCH,
            |raster| decoded(&raster),
        )
        .concat();
        assert!(
            !texts.is_empty() && texts.iter().all(|text| *text == document.qr_text),
            "{}: {texts:?}",
            case.display()
        );
    }
}
