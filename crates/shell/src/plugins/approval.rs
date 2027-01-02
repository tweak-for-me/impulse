use std::{cell::Cell, path::PathBuf, rc::Rc, sync::Arc};

use blocking::unblock;
use client::plugins::Package;
use gpui_kit::{
    App, Context, Image, ImageFormat, ImageSource, IntoElement, SharedString, Window,
    component::{h_flex, v_flex},
    prelude::*,
};
use i18n::Arg;
use model::{Approval, SourceId};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{DialogCard, DialogHandle, Press, Size, Variant, button, callout, dialog, dialog_card, hint, picture, text},
};

use super::{
    Origin, Plugins,
    access::{self, Scope},
    watch,
};
use crate::ui::{
    assets::Icon,
    dialog::Kept,
    input::{Pick, ask_paths},
    key::*,
    text::{sized, t, tf},
};

pub(super) struct Card {
    pub path: PathBuf,
    pub approval: Approval,
    pub from: Origin,
}

pub(super) struct Install {
    pub id: SourceId,
    pub local: bool,
    pub from: Option<String>,
}
impl gpui_kit::EventEmitter<Install> for Plugins {}

pub(super) enum Picked {
    Local(Box<Card>),
    Download(Box<Package>, String),
}

impl Picked {
    fn approval(&self) -> &Approval {
        match self {
            Self::Local(c) => &c.approval,
            Self::Download(p, _) => &p.approval,
        }
    }
}

struct Review {
    picked: Cell<Option<Picked>>,
    approval: Approval,
    sub: SharedString,
    spoken: SharedString,
    reads: String,
    folder: Option<SharedString>,
    picture: Option<ImageSource>,
    changes: Option<SharedString>,
    title: SharedString,
    scope: Scope,
}

impl Drop for Review {
    fn drop(&mut self) {
        if let Some(picked @ Picked::Download(..)) = self.picked.take() {
            unblock(move || drop(picked)).detach();
        }
    }
}

pub(super) fn art(bytes: &[u8]) -> Option<ImageSource> {
    let format = match image::guess_format(bytes) {
        Ok(image::ImageFormat::Png) => ImageFormat::Png,
        Ok(image::ImageFormat::Jpeg) => ImageFormat::Jpeg,
        Ok(image::ImageFormat::WebP) => ImageFormat::Webp,
        Err(_) => ImageFormat::Svg,
        _ => return None,
    };
    Some(Arc::new(Image::from_bytes(format, bytes.to_vec())).into())
}

impl Review {
    fn new(picked: Picked, cx: &App) -> Self {
        let approval = picked.approval().clone();
        let (folder, repo): (Option<SharedString>, SharedString) = match &picked {
            Picked::Local(c) => {
                ((c.from == Origin::Watch).then(|| c.path.to_string_lossy().replace(model::unseen, "").into()), t(cx, PLUGINS_LOCAL))
            }
            Picked::Download(_, repo) => (None, repo.clone().into()),
        };
        let name = ("name", Arg::Str(&approval.name));
        let title = if folder.is_some() {
            tf(cx, PLUGINS_WATCH_TITLE, &[name])
        } else if approval.replaces.is_some() {
            tf(cx, PLUGINS_UPDATE_TITLE, &[name])
        } else {
            tf(cx, PLUGINS_APPROVE_TITLE, &[name, ("version", Arg::Str(&approval.version))])
        };
        let picture = approval.page.icon.as_deref().and_then(art);
        let scope = Scope::of(&approval.access, &approval.parts, cx);
        let changes = approval.replaces.as_ref().and_then(|old| {
            let all = client::plugins::changes(approval.page.changelog.as_deref()?);
            let newer = client::plugins::between(&all, &old.version, &approval.version);
            (!newer.is_empty()).then(|| {
                SharedString::from(
                    newer.iter().map(|change| format!("### {}\n\n{}", change.version, change.text)).collect::<Vec<_>>().join("\n\n"),
                )
            })
        });
        let old = approval.replaces.as_ref().filter(|_| folder.is_none());
        let author = approval.about.author.as_deref().map(SharedString::from).unwrap_or_else(|| t(cx, PLUGINS_NO_AUTHOR));
        let size = sized(cx, approval.size);
        let mut args = vec![("author", Arg::Str(&author)), ("repo", Arg::Str(&repo)), ("size", Arg::Str(&size))];
        if let Some(old) = old {
            args.extend([("old", Arg::Str(&old.version)), ("new", Arg::Str(&approval.version))]);
        }
        let sub = tf(cx, if old.is_some() { PLUGINS_UPDATE_SUB } else { PLUGINS_APPROVE_SUB }, &args);
        // The kit's plain text has no accessibility node. Read the actual grants at the decision.
        let mut spoken = format!("{sub} ");
        if let Some(path) = &folder {
            spoken.push_str(&format!("{}. {path}. {}. ", t(cx, PLUGINS_WATCH_WARNING), approval.digest));
        }
        spoken.push_str(&scope.spoken(&approval.parts, cx));
        let reads = access::subjects(&approval, cx);
        Self { picked: Cell::new(Some(picked)), approval, sub, spoken: spoken.into(), reads, folder, picture, title, scope, changes }
    }

    fn draw(&self, handle: &DialogHandle, approve: impl Fn(&mut Window, &mut App) + 'static, busy: bool, cx: &App) -> DialogCard {
        let (a, tk) = (&self.approval, tokens(cx));
        let old = a.replaces.as_ref().filter(|_| self.folder.is_none());
        let heading = h_flex().items_start().gap(tk.u(3.5)).child(picture(a.name.clone(), self.picture.clone()).decoration()).child(
            v_flex().flex_1().min_w_0().gap(tk.u(0.5)).child(text(Text::Title, self.title.clone(), cx)).child(hint(self.sub.clone(), cx)),
        );
        let mut body = dialog_card().w(tk.px(if old.is_some() { 680. } else { 560. })).p(tk.u(5.5)).max_h_full().child(heading);
        if let Some(folder) = &self.folder {
            let field = |label, value| {
                h_flex()
                    .items_start()
                    .gap(tk.u(2.))
                    .child(text(Text::Eyebrow, t(cx, label), cx).w(tk.px(76.)))
                    .child(text(Text::Code, value, cx).flex_1().min_w_0())
            };
            body = body
                .child(
                    callout(Role::Warning, t(cx, PLUGINS_WATCH_WARNING)).glyph(Icon::Warn.path()).description(t(cx, PLUGINS_WATCH_PRIVATE)),
                )
                .child(field(PLUGINS_PATH, folder.clone()))
                .child(field(PLUGINS_DIGEST, a.digest.clone().into()));
        }
        if self.folder.is_none() || self.scope.sends() {
            body = body.child(self.scope.warning(&self.reads, old.is_some_and(|o| o.widens()), cx));
        }
        let details = if let Some(old) = old {
            let changes = self.changes.as_ref().map(|log| {
                access::grouped(t(cx, PLUGINS_WHAT_CHANGED), cx).flex_1().min_w_0().child(tweak_ui::widgets::strict_markdown(
                    "review-changes",
                    log.clone(),
                    |_| None,
                    cx,
                ))
            });
            h_flex().items_start().gap(tk.u(5.)).child(access::changes(&old.access, &old.parts, true, cx)).children(changes)
        } else {
            self.scope.columns(a, cx)
        };
        let (cancel, action, foot) = if let Some(old) = old {
            let args = [("version", Arg::Str(&old.version))];
            (tf(cx, PLUGINS_UPDATE_KEEP, &args), PLUGINS_UPDATE_APPROVE, tf(cx, PLUGINS_UPDATE_FOOT, &args))
        } else if self.folder.is_some() {
            (t(cx, PLUGINS_CANCEL), PLUGINS_WATCH_APPROVE, t(cx, PLUGINS_WATCH_FOOT))
        } else {
            (
                t(cx, PLUGINS_CANCEL),
                PLUGINS_APPROVE,
                t(cx, if self.scope.sends() && !self.scope.search_only { PLUGINS_TRUST_SITE } else { PLUGINS_TRUST }),
            )
        };
        let close = handle.clone();
        body.child(details.border_t_1().border_color(tk.color.stroke_1).pt(tk.u(3.))).actions([
            hint(foot, cx).flex_1().min_w_0().into_any_element(),
            button("plugin-cancel", cancel, Variant::Outline, Role::Neutral, Size::Md, cx)
                .on_press(move |_, window, cx| close.close(window, cx))
                .into_any_element(),
            button("plugin-approve", t(cx, action), Variant::Solid, Role::Accent, Size::Md, cx)
                .aria_description(self.spoken.clone())
                .on_press_unless(busy, move |_, window, cx| approve(window, cx))
                .into_any_element(),
        ])
    }
}

impl Plugins {
    pub(crate) fn dropped(&mut self, path: PathBuf, zip: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.inspect(if zip { Origin::Zip } else { Origin::Folder }, path, window, cx);
    }

    pub(super) fn pick(&mut self, from: Origin, window: &mut Window, cx: &mut Context<Self>) {
        let (pick, prompt) = if from == Origin::Zip { (Pick::File, PLUGINS_PICK_ZIP) } else { (Pick::Folder, PLUGINS_PICK_FOLDER) };
        let picked = ask_paths(pick, prompt, None, cx);
        cx.spawn_in(window, async move |this, cx| {
            let Some(path) = picked.await.pop() else { return };
            _ = this.update_in(cx, |this, window, cx| this.inspect(from, path, window, cx));
        })
        .detach();
    }

    pub(super) fn inspect(&mut self, from: Origin, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy || self.approval.is_open(cx) || (from == Origin::Watch && (self.plugins.safe_mode() || self.watch.is_some())) {
            return;
        }
        self.pick_id += 1;
        let (pick, client) = (self.pick_id, self.plugins.clone());
        cx.spawn_in(window, async move |this, cx| {
            let current = client.here().version.to_string();
            let result = unblock(move || {
                client.inspect(&path).map(|approval| {
                    let listed = from != Origin::Watch && client.catalog().find(&approval.id).is_some();
                    (Box::new(Card { path, approval, from }), listed)
                })
            })
            .await;
            _ = this.update_in(cx, |this, window, cx| {
                if pick != this.pick_id {
                    return;
                }
                match result {
                    Ok((card, _)) if from == Origin::Watch => this.review(Picked::Local(card), window, cx),
                    Ok((card, listed)) => this.local_offer(card, listed, window, cx),
                    Err(problem) => {
                        let (title, detail) = super::problem::explain(&problem, &current, cx);
                        this.inspect_error(title, detail, window, cx);
                    }
                }
            });
        })
        .detach();
    }

    pub(super) fn review(&mut self, picked: Picked, window: &mut Window, cx: &mut Context<Self>) {
        let review = Rc::new(Review::new(picked, cx));
        if self.approval.is_open(cx) {
            return;
        }
        self.pick_id += 1;
        self.failure = None;
        let owner = cx.entity();
        let prompt = dialog(review.title.clone(), move |handle, _, cx| {
            let busy = owner.read(cx).busy;
            let (owner, reviewed, close) = (owner.clone(), review.clone(), handle.clone());
            review.draw(
                handle,
                move |window, cx| {
                    if !close.is_top(cx) || owner.read(cx).busy {
                        return;
                    }
                    let Some(picked) = reviewed.picked.take() else { return };
                    close.close(window, cx);
                    owner.update(cx, |owner, cx| owner.approve(picked, window, cx));
                },
                busy,
                cx,
            )
        });
        self.approval = crate::ui::dialog::open(prompt, window, cx);
    }

    fn approve(&mut self, picked: Picked, window: &mut Window, cx: &mut Context<Self>) {
        let id = picked.approval().id.clone();
        let watching = matches!(&picked,Picked::Local(card) if card.from==Origin::Watch);
        let local = matches!(picked, Picked::Local(_)) && !watching;
        if local {
            self.browser.close(window, cx);
        }
        let install = (!watching).then(|| Install { id, local, from: picked.approval().replaces.as_ref().map(|p| p.version.clone()) });
        self.execute(
            install,
            move |plugins| {
                match picked {
                    Picked::Local(card) if card.from == Origin::Watch => return watch::Start::install(plugins, *card).map(Some),
                    Picked::Local(card) => plugins.install(&card.path, &card.approval),
                    Picked::Download(package, _) => plugins.install_package(&package),
                }
                .map_err(model::Failure::from)?;
                Ok(None)
            },
            cx,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use model::{
        PluginPage, Replaced,
        market::{Access, Part},
    };

    fn update() -> Picked {
        let mut access = Access::default();
        access.permissions.push(model::automation::READ_GAME.into());
        access.hosts.push("sync.example".into());
        let old = Replaced { version: "1.0.0".into(), access: access.since(&Access::default()), parts: Part::since(&[], &[]) };
        let changelog = "## 1.3.0\nfuture\n## 1.2.0\nnew\n## 1.1.0\nfix\n## 1.0.0\nold";
        let page = PluginPage { changelog: Some(changelog.into()), ..Default::default() };
        let approval = Approval {
            id: SourceId::plugin("timer").unwrap(),
            name: "Timer".into(),
            version: "1.2.0".into(),
            about: Default::default(),
            needs: Default::default(),
            access,
            parts: vec![],
            replaces: Some(old),
            page: Arc::new(page),
            notes: vec![],
            size: 42,
            digest: "abcd".into(),
        };
        Picked::Local(Box::new(Card { approval, path: "timer.zip".into(), from: Origin::Zip }))
    }

    #[test]
    fn approval_exposes_the_grants_to_a_screen_reader_and_requires_an_explicit_press() {
        use super::super::navigation;
        use gpui_kit::{AppContext, Keystroke, VisualTestContext};

        let (mut cx, window) = navigation::test_window();
        VisualTestContext::from_window(window, &cx).simulate_accessibility_activation();
        let approved = Rc::new(Cell::new(false));
        cx.update_window(window, |_, w, cx| {
            let card = Review::new(update(), cx);
            let done = approved.clone();
            let prompt = dialog(card.title.clone(), move |handle, _, cx| {
                let done = done.clone();
                card.draw(handle, move |_, _| done.set(true), false, cx)
            });
            crate::ui::dialog::open(prompt, w, cx).unwrap();
        })
        .unwrap();
        let draw = |cx: &mut gpui_kit::TestAppContext| {
            cx.run_until_parked();
            cx.update_window(window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
        };
        draw(&mut cx);
        let tree = cx.update_window(window, |_, w, _| w.debug_a11y_tree_json().unwrap()).unwrap();
        let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
        let action =
            tree["nodes"].as_object().unwrap().values().map(|node| &node["aria"]).find(|n| n["label"] == "Approve and update").unwrap();
        let words = action["description"].as_str().unwrap();
        assert!(words.contains("Which game is open") && words.contains("sync.example"));
        for key in ["enter", "tab", "tab", "enter"] {
            assert!(!approved.get());
            cx.update_window(window, |_, w, cx| {
                let keystroke = Keystroke::parse(key).unwrap();
                w.dispatch_keystroke(keystroke.clone(), cx);
                w.dispatch_event(gpui_kit::PlatformInput::KeyUp(gpui_kit::KeyUpEvent { keystroke }), cx);
            })
            .unwrap();
            draw(&mut cx);
        }
        assert!(approved.get());
    }

    #[test]
    fn the_file_review_uses_the_inspected_access_and_only_the_versions_being_installed() {
        gpui_kit::TestAppContext::single().update(|cx| {
            cx.set_global(crate::ui::text::Texts::new(i18n::Language::english(), &[], &[]));
            let review = Review::new(update(), cx);
            assert!(review.scope.sends());
            assert_eq!(review.reads, "the open game");
            assert_eq!(review.changes.as_deref(), Some("### 1.2.0\n\nnew\n\n### 1.1.0\n\nfix"));
            assert_eq!(review.picked.take().unwrap().approval().digest, "abcd");
            assert!(review.picked.take().is_none());
        });
    }
}
