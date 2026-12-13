use super::*;

fn typesetting() -> Typesetting {
    Typesetting {
        library: LazyHash::new(Library::default()),
        main: file_id(TEMPLATES[0].0),
    }
}

#[test]
fn every_embedded_template_is_served_as_source_and_file() {
    let world = typesetting();
    for (path, text) in TEMPLATES {
        let id = file_id(path);
        assert_eq!(world.source(id).expect("source").text(), *text);
        assert_eq!(world.file(id).expect("file").as_slice(), text.as_bytes());
    }
    assert_eq!(world.main(), file_id("/main.typ"));
}

#[test]
fn unknown_files_are_not_found() {
    let world = typesetting();
    let error = world
        .file(file_id("/unknown.typ"))
        .expect_err("not embedded");
    assert_eq!(error, FileError::NotFound("/unknown.typ".into()));
}

#[test]
fn the_world_offers_the_embedded_dejavu_faces_and_no_clock() {
    let world = typesetting();
    let families: Vec<String> = (0..FONTS.len())
        .map(|index| world.font(index).expect("font").info().family.clone())
        .collect();
    assert_eq!(families, ["DejaVu Sans"; 3]);
    assert!(world.font(FONTS.len()).is_none());
    assert_eq!(world.book().families().count(), 1);
    assert!(world.today(None).is_none());
    assert!(world.library().global.scope().get("text").is_some());
}

#[test]
fn compilation_errors_are_reported() {
    let errors = typeset(Dict::new()).expect_err("the view is missing");
    assert!(
        errors
            .iter()
            .any(|diagnostic| diagnostic.message.contains("view"))
    );
}
