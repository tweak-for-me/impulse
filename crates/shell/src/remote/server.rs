//! The server's life: up while the panel is on, on the address it belongs on, with a pairing code that renews.

use std::{net::Ipv4Addr, sync::Arc, time::Instant};

use client::{
    api::link,
    remote::{CODE_LIFE, Pairing},
};
use gpui_kit::{Context, SharedString, Task};
use qrcodegen::{QrCode, QrCodeEcc};

use super::{
    On, Remote, State,
    access::Access,
    map,
    publish::{Dirty, Shown},
};

impl Remote {
    pub(super) fn start(&mut self, cx: &mut Context<Self>) {
        let (server, views, asks) = link();
        let (address, serving) = match (self.serve.bind)(server, self.chosen) {
            Ok(serving) => serving,
            Err(e) => {
                log::warn!("remote: no server: {e}");
                self.state = State::Failed;
                return cx.notify();
            }
        };
        log::info!("remote: serving on {address}");
        self.state = State::On(Box::new(On {
            link: format!("http://{address}").into(),
            address,
            access: Access::default(),
            views,
            pairing: Pairing::default(),
            invite: SharedString::default(),
            qr: None,
            shown: Shown::default(),
            map: map::Sharing::default(),
            dirty: Dirty::default(),
            _serving: cx.background_executor().spawn(serving),
            _asks: cx.spawn(async move |remote, cx| Self::answers(remote, asks, cx).await),
            _renew: Task::ready(()),
        }));
        self.renew(cx);
        self.touch(Dirty::ALL, cx);
        self.check_firewall(cx);
        cx.notify();
    }

    /// Dropping the server closes every connection.
    pub(super) fn stop(&mut self, cx: &mut Context<Self>) {
        if let State::On(on) = &self.state {
            on.views.shutdown();
            self.release_map(cx);
        }
        self.state = State::Off;
        cx.notify();
    }

    /// Starts again when the server is off its target or failed. A phone pairs again on the new address: its cookie is
    /// the old one's. One on the same address keeps it: the old listener is dropped later, and holds its port till then.
    /// `left`: the address the user just stopped choosing, never served on after that.
    pub(super) fn follow(&mut self, left: Option<Ipv4Addr>, cx: &mut Context<Self>) {
        let moved = match &self.state {
            State::Off => return,
            State::Failed => true,
            State::On(on) => match self.target() {
                Some(ip) => on.address.ip() != ip,
                None => left.is_some_and(|ip| on.address.ip() == ip),
            },
        };
        if moved {
            self.stop(cx);
            self.start(cx);
        }
    }

    /// Where the server belongs, as last listed: the chosen address while this PC has it, else the route's.
    fn target(&self) -> Option<Ipv4Addr> {
        let has = |ip: &Ipv4Addr| self.networks.iter().any(|network| network.ip == *ip);
        self.chosen.filter(has).or_else(|| self.networks.iter().find(|network| network.routed).map(|network| network.ip))
    }

    /// A new code once the last one is used or old.
    pub(super) fn renew(&mut self, cx: &mut Context<Self>) {
        let State::On(on) = &mut self.state else { return };
        // In the fragment, the code never reaches a request line: the page reads it and clears it.
        on.invite = format!("{}/#{}", on.link, on.pairing.code(Instant::now())).into();
        on.qr = QrCode::encode_text(&on.invite, QrCodeEcc::Medium).ok().map(Arc::new);
        on._renew = cx.spawn(async move |remote, cx| {
            cx.background_executor().timer(CODE_LIFE).await;
            remote.update(cx, |remote, cx| remote.renew(cx)).ok();
        });
        cx.notify();
    }

    pub fn failed(&self) -> bool {
        matches!(self.state, State::Failed)
    }

    /// The server's link and the pairing URL's QR code, while it listens.
    pub fn link(&self) -> Option<(SharedString, Option<Arc<QrCode>>)> {
        let State::On(on) = &self.state else { return None };
        Some((on.link.clone(), on.qr.clone()))
    }

    /// The pairing URL with its current code, for another device's browser.
    pub fn invite(&self) -> Option<SharedString> {
        let State::On(on) = &self.state else { return None };
        Some(on.invite.clone())
    }
}
