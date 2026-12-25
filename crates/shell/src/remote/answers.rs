//! What a phone asks through the server, answered from the owners' state.

use std::{borrow::Cow, iter, time::Instant};

use client::{
    api::{Ask, coalesce},
    media,
};
use futures::{FutureExt, Stream, StreamExt, channel::oneshot};
use gpui_kit::{App, AppContext as _, AsyncApp, Context, WeakEntity};
use model::{Image, Kind};

use super::{Remote, State, publish::Dirty};
use crate::ui::fonts::{Fonts, Source};

impl Remote {
    pub(super) async fn answers(remote: WeakEntity<Self>, mut asks: impl Stream<Item = Ask> + Unpin, cx: &mut AsyncApp) {
        while let Some(ask) = asks.next().await {
            let mut burst = vec![ask];
            burst.extend(iter::from_fn(|| asks.next().now_or_never().flatten()));
            let Ok(kept) = remote.read_with(cx, |remote, cx| remote.kept(burst, cx)) else { return };
            // One update each: the views a command changes go out before the next is checked.
            for ask in kept {
                if remote.update(cx, |remote, cx| remote.answer(ask, cx)).is_err() {
                    return;
                }
            }
        }
    }

    /// The asks of a `burst` to answer: of a slider's values only the newest.
    fn kept(&self, mut burst: Vec<Ask>, cx: &App) -> Vec<Ask> {
        // Filter revoked devices before coalescing so an unpaired Set cannot hide a paired one.
        burst.retain(|ask| !matches!(ask, Ask::Command { device, .. } if !self.devices.has(*device)));
        coalesce(burst, |sheet, at| self.cheat(sheet, at, cx).is_ok_and(|(_, _, row)| row.kind == Kind::Slider))
    }

    fn answer(&mut self, ask: Ask, cx: &mut Context<Self>) {
        match ask {
            Ask::Pair { code, user_agent, reply } => drop(reply.send(self.pair(&code, &user_agent, cx))),
            Ask::Device { token, reply } => drop(reply.send(self.devices.find(&token))),
            Ask::Command { device, command } => self.command(device, command, cx),
            Ask::Demand => self.touch(Dirty::MAP | Dirty::RUN, cx),
            Ask::MapRead { device, scene, resource, reply } => self.map_read(device, scene, resource, reply, cx),
            Ask::Screen { watch, scene, command } => self.screen_command(watch, scene, command, cx),
            Ask::MapAction { watch, scene, request, pin, action } => self.map_action(watch, scene, request, pin, action, cx),
            Ask::Font { device, id, reply } => self.font(device, id, reply, cx),
            Ask::Art { game, reply } => {
                let (pictures, url) = (self.pictures.clone(), self.art(game, cx));
                // From the cache only: the panel shows no art rather than download it.
                let read = blocking::unblock(move || media::panel::art(&pictures, &url?));
                cx.background_spawn(async move { drop(reply.send(read.await)) }).detach();
            }
        }
    }

    /// The token of a device that came with the right code.
    fn pair(&mut self, code: &str, user_agent: &str, cx: &mut Context<Self>) -> Option<String> {
        let State::On(on) = &mut self.state else { return None };
        let accepted = on.pairing.redeem(code, Instant::now());
        log::info!("remote: pairing {}", if accepted { "accepted" } else { "refused" });
        if !accepted {
            return None;
        }
        let token = self.devices.edit(|devices| devices.add(user_agent));
        self.renew(cx);
        Some(token)
    }

    /// A face of the current theme, still that once its file is read.
    fn font(&self, device: u32, id: u32, reply: oneshot::Sender<Option<Cow<'static, [u8]>>>, cx: &mut Context<Self>) {
        let offered = move |remote: &Self| remote.devices.has(device) && matches!(&remote.state, State::On(on) if on.shown.offers_font(id));
        match cx.global::<Fonts>().source(id).filter(|_| offered(self)) {
            None => drop(reply.send(None)),
            Some(Source::Bundled(bytes)) => drop(reply.send(Some(Cow::Borrowed(bytes)))),
            Some(Source::Local(file)) => cx
                .spawn(async move |remote, cx| {
                    let bytes = blocking::unblock(move || file.read()).await;
                    let _ = remote.update(cx, |remote, _| drop(reply.send(bytes.filter(|_| offered(remote)).map(Cow::Owned))));
                })
                .detach(),
        }
    }

    fn art(&self, handle: u32, cx: &App) -> Option<Image> {
        self.library.read(cx).game(self.handles.game(handle)?)?.thumbnail.clone()
    }
}
