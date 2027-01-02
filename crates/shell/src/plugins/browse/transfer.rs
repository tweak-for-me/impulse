use client::plugins::{Address, Problem, Step};
use futures::StreamExt;
use gpui_kit::{
    App, Context, Div, SharedString, Task, Window,
    component::{h_flex, v_flex},
    prelude::*,
};
use i18n::Arg;
use model::SourceId;
use tweak_ui::{
    Role, tokens,
    widgets::{Press, Size, Variant, button, hint, progress},
};

use super::{super::approval::Picked, Browse, list::count};
use crate::ui::{
    dialog::Kept,
    key::*,
    text::{sized, t, tf},
};

pub(super) struct Download {
    pub id: SourceId,
    done: u64,
    total: Option<u64>,
    _task: Task<()>,
}
impl Download {
    pub fn fraction(&self) -> Option<f32> {
        self.total.filter(|n| *n != 0).map(|n| (self.done as f32 / n as f32).min(1.))
    }
    pub fn label(&self, cx: &App) -> SharedString {
        self.fraction().map(|f| count(PLUGINS_PERCENT, (f * 100.).round() as usize, cx)).unwrap_or_else(|| sized(cx, self.done))
    }
    pub fn bar(&self, primary: &gpui_kit::FocusHandle, cx: &Context<Browse>) -> Div {
        let tk = tokens(cx);
        let done = sized(cx, self.done);
        let label = self
            .total
            .map(|n| tf(cx, PLUGINS_DOWNLOAD_PROGRESS, &[("done", Arg::Str(&done)), ("size", Arg::Str(&sized(cx, n)))]))
            .unwrap_or(done);
        let fraction = self.fraction();
        let cancel = button("stop-download", t(cx, CANCEL), Variant::Outline, Role::Neutral, Size::Sm, cx).track_focus(primary).on_press(
            cx.listener(|v, _, _, cx| {
                v.transfer = None;
                cx.notify();
            }),
        );
        v_flex().w(tk.px(210.)).gap(tk.u(1.5)).child(h_flex().justify_between().child(hint(label, cx)).child(cancel)).child(
            progress("download", t(cx, PLUGINS_PROGRESS), fraction.unwrap_or_default())
                .thin()
                .when(fraction.is_none(), |bar| bar.indeterminate()),
        )
    }
}

impl Browse {
    pub(super) fn download(&mut self, address: Address, repo: String, version: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected.clone() else { return };
        if self.transfer.is_some() || !self.dialog.is_open(cx) {
            return;
        }
        let client = self.plugins.read(cx).client().clone();
        let mut steps = client.download(address, id.clone(), version.and_then(model::market::version));
        self.problem = None;
        let task = cx.spawn_in(window, async move |view, cx| {
            while let Some(step) = steps.next().await {
                let progress = matches!(step, Step::Downloading { .. });
                if view
                    .update_in(cx, |v, window, cx| {
                        let Some(d) = &mut v.transfer else { return };
                        match step {
                            Step::Downloading { done, total } => {
                                d.done = done;
                                d.total = total;
                            }
                            Step::Ready(package) => {
                                if v.dialog.is_open(cx) {
                                    v.plugins.update(cx, |p, cx| p.review(Picked::Download(package, repo.clone()), window, cx));
                                } else {
                                    blocking::unblock(move || drop(package)).detach();
                                }
                            }
                            Step::Failed(problem) => v.problem = Some((d.id.clone(), problem)),
                        }
                        if !progress {
                            v.transfer = None;
                        }
                        cx.notify();
                    })
                    .is_err()
                    || !progress
                {
                    break;
                }
            }
        });
        self.transfer = Some(Download { id, done: 0, total: None, _task: task });
        cx.notify();
    }
    pub(super) fn failure(&self, id: &SourceId) -> Option<&Problem> {
        self.problem.as_ref().filter(|(plugin, _)| plugin == id).map(|(_, problem)| problem)
    }
}
