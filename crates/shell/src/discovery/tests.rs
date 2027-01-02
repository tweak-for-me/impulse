use super::*;

#[test]
fn only_a_unique_table_intake_is_offered() {
    let kind = |id: &str, ext: &str| {
        let kind = ImportKind {
            name: model::Text::Plain(id.to_owned()),
            extensions: vec![ext.into()],
            engine: model::EngineId::new(id).unwrap(),
            about: None,
            off: None,
        };
        (SourceId::new(id).unwrap(), kind)
    };
    let mut kinds = vec![kind("other", "bin")];
    assert!(destination(&kinds).is_none());
    kinds.push(kind("first", "CT"));
    assert_eq!(destination(&kinds), Some(&kinds[1].0));
    kinds.push(kind("second", "ct"));
    assert!(destination(&kinds).is_none());
}
