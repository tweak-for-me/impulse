use model::looks::{Code, Number, Shaders};

use super::*;

struct Compiler;

impl Shaders for Compiler {
    fn body(&self, text: &str) -> Result<model::looks::BodyCode, String> {
        let bytes = self.compile(text, true)?.pixel;
        Ok(model::looks::BodyCode { key: [0; 32], bytes })
    }

    fn compile(&self, text: &str, placed: bool) -> Result<Code, String> {
        assert!(placed);
        match text {
            "good" => Ok(Code { vertex: Arc::from([1]), pixel: Arc::from([2]) }),
            _ => Err("line 2: expected a vector".into()),
        }
    }
}

fn theme() -> (Fixture, PathBuf) {
    let mut fixture = Fixture::new();
    fixture.store = fixture.store.with_shaders(Arc::new(Compiler));
    let pick = fixture.root.join("theme");
    fs::create_dir_all(pick.join("assets")).unwrap();
    let manifest = json!({
        "api":sdk::API, "id":"rain", "name":"Rain", "version":"1.0.0", "locales":["en"],
        "settings":[{"id":"speed","kind":"number","min":0,"max":10,"step":1,"default":4,"label":"speed"},
            {"id":"on","kind":"switch","default":true,"label":"on"}],
        "looks":[{"id":"rain", "title":"Rain", "layers":[
            {"at":"behind", "shader":"assets/a.wgsl", "count":8, "numbers":[1.5,"speed","on"]}
        ]}]
    });
    fs::write(pick.join("manifest.json"), manifest.to_string()).unwrap();
    (fixture, pick)
}

#[test]
fn a_broken_layer_is_refused_with_its_own_file_line_and_context() {
    let (fixture, pick) = theme();
    assert!(fixture.store.inspect(&pick).unwrap_err().failure.detail.contains("assets/a.wgsl"));
    fs::write(pick.join("assets/a.wgsl"), b"one\ntwo\n\xff").unwrap();
    let refusal = fixture.store.inspect(&pick).unwrap_err();
    assert!(refusal.failure.detail.contains("assets/a.wgsl: line 3: expected UTF-8"));
    assert_eq!(refusal.mistakes[0].at, Some((3, 1)));
    fs::write(pick.join("assets/a.wgsl"), "one\ntwo\nthree").unwrap();
    let refusal = fixture.store.inspect(&pick).unwrap_err();
    assert_eq!(refusal.failure.kind, FailureKind::Refused);
    let mistake = &refusal.mistakes[0];
    assert_eq!((mistake.file.as_str(), mistake.at), ("assets/a.wgsl", Some((2, 1))));
    assert_eq!(mistake.around[1].1, "two");
    assert_eq!(mistake.what, Wrong::Said("expected a vector".into()));
}

#[test]
fn only_approved_text_reaches_the_compiler_and_each_activation_resolves_settings() {
    let (fixture, pick) = theme();
    fs::write(pick.join("assets/a.wgsl"), "good").unwrap();
    let store = &fixture.store;
    let approval = store.inspect(&pick).unwrap();
    assert_eq!(approval.page.looks[0].changes.effects, ["behind"]);
    store.install(&pick, &approval, &PluginOrigin::default(), None).unwrap();
    let active = || store.open(&approval.id).unwrap().active;
    let numbers = || active().looks[0].layers[0].numbers.clone();
    assert_eq!(numbers(), [1.5, 4., 1.].map(Number::Constant));
    store.set_value(&approval.id, "speed", Value::Number(7.)).unwrap();
    store.set_value(&approval.id, "on", Value::Switch(false)).unwrap();
    assert_eq!(numbers(), [1.5, 7., 0.].map(Number::Constant));
    let opened = active();
    let load = || opened.look_source.as_ref().unwrap().code("assets/a.wgsl", true);
    assert!(load().is_ok());
    fs::write(store.list()[0].folder.join("assets/a.wgsl"), "changed").unwrap();
    assert!(format!("{:#}", load().unwrap_err()).contains("changed"));
}

#[test]
fn a_layer_cannot_take_another_plugins_file_or_setting_or_unbounded_draws() {
    let (fixture, pick) = theme();
    let path = pick.join("manifest.json");
    let valid: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    fs::write(pick.join("assets/a.wgsl"), "good").unwrap();
    for (field, bad) in [
        ("at", json!("other")),
        ("shader", json!("../assets/a.wgsl")),
        ("shader", json!("assets/icon.png")),
        ("numbers", json!(["missing"])),
        ("numbers", json!(vec![1.; 17])),
        ("count", json!(1025)),
        ("count", json!(0)),
    ] {
        let mut manifest = valid.clone();
        manifest["looks"][0]["layers"][0][field] = bad;
        fs::write(&path, manifest.to_string()).unwrap();
        assert!(fixture.store.inspect(&pick).is_err(), "{field}");
    }
}

#[test]
fn a_style_inspects_each_approved_file_and_uses_live_numbers() {
    let (fixture, pick) = theme();
    let path = pick.join("manifest.json");
    let mut manifest: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    manifest.as_object_mut().unwrap().remove("looks");
    manifest["styles"] = json!([{"id":"stones","title":"Stones",
        "body":{"shader":"assets/body.wgsl","size":[0.4,1.2],"numbers":["speed","on",0.5]},
        "marks":{"aimed":"assets/lantern.svg"}}]);
    let store = &fixture.store;
    for (name, bad) in [("size", json!([0, 2])), ("size", json!([1, 20])), ("shader", json!("../body.wgsl")), ("numbers", json!(["other"]))]
    {
        let mut broken = manifest.clone();
        broken["styles"][0]["body"][name] = bad;
        fs::write(&path, broken.to_string()).unwrap();
        assert!(store.inspect(&pick).unwrap_err().failure.detail.contains("styles"));
    }
    fs::write(&path, manifest.to_string()).unwrap();
    let svg = "assets/lantern.svg";
    let body = "assets/body.wgsl";
    fs::write(pick.join(body), "one\ntwo").unwrap();
    let refusal = store.inspect(&pick).unwrap_err();
    assert_eq!((refusal.mistakes[0].file.as_str(), refusal.mistakes[0].at), (body, Some((2, 1))));
    fs::write(pick.join(body), "good").unwrap();
    let mark = |shape: &str| {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-12 -24 24 24" data-icon="-7 -20 14">
        {shape}</svg>"#
        )
    };
    fs::write(pick.join(svg), mark("<image/>")).unwrap();
    let refusal = store.inspect(&pick).unwrap_err();
    assert_eq!((refusal.mistakes[0].file.as_str(), refusal.mistakes[0].at), (svg, Some((2, 1))));
    fs::write(pick.join(svg), mark("<circle cy='-12' r='10' fill='{fill}'/>")).unwrap();
    let approval = store.inspect(&pick).unwrap();
    store.install(&pick, &approval, &PluginOrigin::default(), None).unwrap();
    store.set_value(&approval.id, "speed", Value::Number(8.)).unwrap();
    let active = store.open(&approval.id).unwrap().active;
    let load = || active.look_source.as_ref().unwrap().art(&active.styles[0]);
    let art = load().unwrap();
    assert_eq!(art.marks.map(|m| m.is_some()), [false, false, true]);
    assert_eq!(&art.body.unwrap().1.numbers[..3], &[8., 1., 0.5]);
    fs::write(store.list()[0].folder.join(svg), "changed").unwrap();
    assert!(format!("{:#}", load().unwrap_err()).contains("changed"));
}
