use std::sync::LazyLock;

use typst::diag::{FileError, FileResult, SourceResult, Warned};
use typst::foundations::{Bytes, Datetime, Dict, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;

#[cfg(test)]
mod tests;

const FONTS: [&[u8]; 3] = [
    include_bytes!("../../fonts/DejaVuSansCondensed.ttf"),
    include_bytes!("../../fonts/DejaVuSansCondensed-Bold.ttf"),
    include_bytes!("../../fonts/DejaVuSansCondensed-Oblique.ttf"),
];
macro_rules! templates {
    ($($path:literal),+ $(,)?) => {
        [$(($path, include_str!(concat!("../../templates", $path)))),+]
    };
}

const TEMPLATES: &[(&str, &str)] = &templates![
    "/main.typ",
    "/mpdf.typ",
    "/blank.typ",
    "/credit-note/footer.typ",
    "/credit-note/header.typ",
    "/credit-note/parts.typ",
    "/credit-note/template-1.typ",
    "/credit-note/template-2.typ",
    "/credit-note/template-3.typ",
    "/debit-note/footer.typ",
    "/debit-note/header.typ",
    "/debit-note/parts.typ",
    "/debit-note/template-2.typ",
    "/debit-note/template-3.typ",
    "/debit-note/template-4.typ",
    "/debit-note/template.typ",
    "/event/footer.typ",
    "/event/header.typ",
    "/event/template.typ",
    "/invoice/footer-1.typ",
    "/invoice/footer-4.typ",
    "/invoice/footer-8.typ",
    "/invoice/footer.typ",
    "/invoice/header-1.typ",
    "/invoice/header-2.typ",
    "/invoice/header-5.typ",
    "/invoice/header-8.typ",
    "/invoice/header.typ",
    "/invoice/parts.typ",
    "/invoice/template-1.typ",
    "/invoice/template-2.typ",
    "/invoice/template-3.typ",
    "/invoice/template-4.typ",
    "/invoice/template-5.typ",
    "/invoice/template-6.typ",
    "/invoice/template-7.typ",
    "/invoice/template-8.typ",
    "/invoice/template.typ",
    "/payroll/footer.typ",
    "/payroll/header.typ",
    "/payroll/template.typ",
    "/point-of-sale/ticket.typ",
    "/support-credit-note/footer.typ",
    "/support-credit-note/header.typ",
    "/support-credit-note/parts.typ",
    "/support-credit-note/template-2.typ",
    "/support-credit-note/template-3.typ",
    "/support-credit-note/template.typ",
    "/support/footer-5.typ",
    "/support/footer.typ",
    "/support/header-5.typ",
    "/support/header.typ",
    "/support/parts.typ",
    "/support/template-2.typ",
    "/support/template-3.typ",
    "/support/template-4.typ",
    "/support/template-5.typ",
    "/support/template.typ",
];

struct Typefaces {
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
}

static TYPEFACES: LazyLock<Typefaces> = LazyLock::new(|| {
    let fonts: Vec<Font> = FONTS
        .into_iter()
        .flat_map(|data| Font::iter(Bytes::new(data)))
        .collect();
    Typefaces {
        book: LazyHash::new(FontBook::from_fonts(&fonts)),
        fonts,
    }
});

static SOURCES: LazyLock<Vec<Source>> = LazyLock::new(|| {
    TEMPLATES
        .iter()
        .map(|&(path, text)| Source::new(file_id(path), text.to_owned()))
        .collect()
});

fn file_id(path: &str) -> FileId {
    RootedPath::new(
        VirtualRoot::Project,
        VirtualPath::new(path).expect("template paths are absolute"),
    )
    .intern()
}

struct Typesetting {
    library: LazyHash<Library>,
    main: FileId,
}

impl World for Typesetting {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &TYPEFACES.book
    }

    fn main(&self) -> FileId {
        self.main
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        SOURCES
            .iter()
            .find(|source| source.id() == id)
            .cloned()
            .ok_or_else(|| FileError::NotFound(id.vpath().get_with_slash().into()))
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.source(id)
            .map(|source| Bytes::from_string(source.text().to_owned()))
    }

    fn font(&self, index: usize) -> Option<Font> {
        TYPEFACES.fonts.get(index).cloned()
    }

    fn today(&self, _: Option<Duration>) -> Option<Datetime> {
        None
    }
}

pub(crate) fn compile(inputs: Dict) -> Warned<SourceResult<PagedDocument>> {
    let world = Typesetting {
        library: LazyHash::new(Library::builder().with_inputs(inputs).build()),
        main: file_id(TEMPLATES[0].0),
    };
    typst::compile::<PagedDocument>(&world)
}

pub fn typeset(inputs: Dict) -> SourceResult<Vec<u8>> {
    typst_pdf::pdf(&compile(inputs).output?, &PdfOptions::default())
}
