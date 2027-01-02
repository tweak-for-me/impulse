use std::{cell::RefCell, rc::Rc};

use chrono::NaiveDate;
use client::{
    looks,
    storage::{Paths, Stored},
};
use gpui_kit::{AnyWindowHandle, AppContext, FocusHandle, IntoElement, Keystroke, Render, TestAppContext, div, prelude::*, px, size};
use tweak_ui::widgets::{bind_keys, navigable};

use super::*;

struct Page(Toasts, FocusHandle);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        navigable(div().size_full()).track_focus(&self.1).child(self.0.clone())
    }
}

#[test]
fn closing_during_a_trial_and_escape_restore_the_saved_look_only_keep_replaces_it() {
    let mut cx = TestAppContext::single();
    let temp = tempfile::tempdir().unwrap();
    let file = Paths::new(temp.path()).theme();
    let mut theme = Theme::open(Stored::load(file.clone()), NaiveDate::from_ymd_opt(2027, 6, 1).unwrap());
    let patch = |color: &str| model::looks::Look {
        id: color.into(),
        patch: serde_json::from_value(serde_json::json!({"accent":color})).unwrap(),
        ..Default::default()
    };
    theme.plugins = vec![patch("#2277CC"), patch("#FF3399")];
    theme.file.edit(|f| f.extension = Some("#2277CC".into()));
    let original = theme.on_screen();
    let theme = Rc::new(RefCell::new(theme));
    cx.update(|cx| {
        gpui_kit::init(cx);
        bind_keys(cx);
        let shared = theme.clone();
        look::open(cx, None, None, move |json, cx| super::super::changed(&shared, &json, cx));
    });
    let window: AnyWindowHandle = cx
        .open_window(size(px(900.), px(620.)), |window, cx| {
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            Page(Toasts::new(window, cx), focus)
        })
        .into();
    let start = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, window, cx| {
            let back = theme.clone();
            let ask = toast("Trying").bar(38.).action("Back", move |_, cx| back.borrow_mut().decide(false, cx)).action("Keep", |_, _| {});
            let bar = Toasts::of(window, cx).unwrap().push(ask, cx);
            let mut showing = theme.borrow_mut();
            showing.trial = Some(Trial { id: "#FF3399".into(), bar });
            look::switch(cx, showing.on_screen());
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| window.draw(cx).clear(cx)).unwrap();
    };
    start(&mut cx);
    assert_ne!(theme.borrow().on_screen(), original);
    cx.update(|cx| super::super::changed(&theme, r#"{"text":18}"#, cx));
    assert_eq!(Stored::<looks::Theme>::load(file.clone()).extension.as_deref(), Some("#2277CC"));
    cx.update_window(window, |_, w, cx| w.dispatch_keystroke(Keystroke::parse("escape").unwrap(), cx)).unwrap();
    cx.run_until_parked();
    assert!(theme.borrow().trial.is_none());
    assert_eq!(theme.borrow().on_screen(), original);
    start(&mut cx);
    cx.update(|cx| {
        let mut theme = theme.borrow_mut();
        let mut looks = theme.plugins.clone();
        looks[1].patch.insert("text".into(), 15.into());
        theme.take(looks.clone(), cx);
        assert!(theme.trial.is_some() && theme.on_screen()["text"] == 15, "its author saved it again");
        looks.pop();
        theme.take(looks, cx);
        assert!(theme.trial.is_none() && theme.on_screen() == original, "it is gone");
        theme.plugins.push(patch("#FF3399"));
    });
    start(&mut cx);
    cx.update(|cx| {
        look::tweak(cx, |knobs| knobs.text = 17.);
        theme.borrow_mut().decide(true, cx);
    });
    let saved = Stored::<looks::Theme>::load(file);
    assert_eq!(saved.extension.as_deref(), Some("#FF3399"));
    let edits = saved.patch(Some("#FF3399")).unwrap();
    assert_eq!(edits["text"].as_f64(), Some(17.));
    assert!(!edits.contains_key("accent"));
}
