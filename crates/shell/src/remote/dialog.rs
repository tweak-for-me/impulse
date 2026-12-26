//! The REMOTE PANEL dialog: the server on or off, its network, address and pairing QR code, the Android app, the paired
//! devices, what to check.

use std::{iter, net::Ipv4Addr, sync::Arc};

use client::remote::{Device, Network};
use firewall::Reach;
use gpui_kit::{
    App, Bounds, ClipboardItem, Context, Div, Entity, IntoElement, Render, SharedString, Task, Window,
    base::Align,
    black, canvas,
    component::{h_flex, v_flex},
    div, fill, point,
    prelude::*,
    px, size, white,
};
use i18n::{Arg, Key};
use qrcodegen::QrCode;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        DialogHandle, Dropdown, MenuEvent, Press, Size, Variant, WithTip, button, callout, hint, icon, icon_button, name, pressable,
        scroll_area, switch, text,
    },
};

use super::{Remote, access};
use crate::{
    about::Link,
    settings::{Settings, label, row},
    ui::{
        assets::Icon,
        dialog::{Kept, listed, show},
        flash::flash,
        key, redraw_on,
        select::select_face,
        text::{t, tf},
    },
};

/// A QR module's side, and the light border around the code, in modules.
const MODULE: f32 = 4.;
const QUIET: i32 = 4;

/// What keeps a phone out most often, in the order to check it.
const TIPS: [Key; 4] = [key::REMOTE_TIP_NETWORK, key::REMOTE_TIP_FIREWALL, key::REMOTE_TIP_ISOLATION, key::REMOTE_TIP_TAILSCALE];

pub struct RemoteView {
    remote: Entity<Remote>,
    settings: Entity<Settings>,
    dialog: Option<DialogHandle>,
    // The address was just copied; dropping it hides the confirmation.
    copied: Option<Task<()>>,
    /// The network's menu is open.
    menu: bool,
}

impl RemoteView {
    pub fn new(remote: Entity<Remote>, settings: Entity<Settings>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        redraw_on(&[&remote, &settings], cx);
        // Back from Windows' settings, the network may be Private now, or another one.
        cx.observe_window_activation(window, |view, window, cx| {
            if window.is_window_active() && view.dialog.is_open(cx) {
                view.check(cx);
            }
        })
        .detach();
        Self { remote, settings, dialog: None, copied: None, menu: false }
    }

    fn check(&self, cx: &mut Context<Self>) {
        self.remote.update(cx, |remote, cx| {
            remote.check_firewall(cx);
            remote.list_networks(cx);
        });
    }

    pub fn serving(&self, cx: &App) -> bool {
        self.remote.read(cx).link().is_some()
    }

    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_open(cx) {
            return;
        }
        self.check(cx);
        self.dialog = show(listed(key::REMOTE, 560., cx.entity(), cx), window, cx);
    }

    /// The network the server listens on, when there is one to choose: an address chosen before, or one the route
    /// does not take.
    fn network(&self, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let (networks, chosen) = (self.remote.read(cx).networks(), self.settings.read(cx).prefs().remote_address);
        if chosen.is_none() && networks.iter().all(|network| network.routed) {
            return None;
        }
        let named = |network: &Network| {
            let address = network.ip.to_string();
            tf(cx, key::REMOTE_NETWORK_ADAPTER, &[("adapter", Arg::Str(&network.adapter)), ("address", Arg::Str(&address))])
        };
        let auto = match networks.iter().find(|network| network.routed) {
            Some(routed) => tf(cx, key::REMOTE_NETWORK_AUTO_ON, &[("network", Arg::Str(&named(routed)))]),
            None => t(cx, key::REMOTE_NETWORK_AUTO),
        };
        // One this PC lost stays listed, as chosen: the server takes the route's until it is back.
        let lost = chosen.filter(|ip| networks.iter().all(|network| network.ip != *ip));
        let options = iter::once((None, auto))
            .chain(networks.iter().map(|network| (Some(network.ip), named(network))))
            .chain(lost.map(|ip| (Some(ip), SharedString::from(ip.to_string()))));
        let (ips, labels): (Vec<Option<Ipv4Addr>>, Vec<SharedString>) = options.unzip();
        let at = ips.iter().position(|ip| *ip == chosen).unwrap_or(0);
        let (settings, view) = (self.settings.clone(), cx.weak_entity());
        let on_event = move |event, _: &mut Window, cx: &mut App| {
            if let MenuEvent::Pick(at) = event {
                settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.remote_address = ips[at], cx));
            }
            _ = view.update(cx, |view, cx| {
                view.menu = matches!(event, MenuEvent::Open(true));
                cx.notify();
            });
        };
        // The chosen one gone, say where the server is now; an empty list may be the first scan still running.
        let serving = self.remote.read(cx).link().is_some();
        let hint = match (lost.filter(|_| !networks.is_empty()), networks.iter().find(|network| network.routed)) {
            (Some(_), Some(routed)) if serving => tf(cx, key::REMOTE_NETWORK_LOST_ON, &[("network", Arg::Str(&named(routed)))]),
            (Some(_), _) => t(cx, key::REMOTE_NETWORK_LOST),
            (None, _) => t(cx, key::REMOTE_NETWORK_HINT),
        };
        let name = t(cx, key::REMOTE_NETWORK);
        let select = Dropdown::new(|label| select_face("remote-network", label, cx).w(px(240.)), name.clone(), labels, at, on_event);
        Some(row(name, hint, cx).child(select.align(Align::End).open(self.menu)))
    }

    /// Whether a phone may see the map's photos.
    fn map_media(&self, cx: &Context<Self>) -> Div {
        let (name, on) = (t(cx, key::REMOTE_MAP_MEDIA), self.settings.read(cx).prefs().remote_map_media);
        let toggle = switch("remote-map-media", name.clone(), on, cx).on_press(cx.listener(move |view, _, _, cx| {
            view.settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.remote_map_media = !on, cx));
        }));
        row(name, t(cx, key::REMOTE_MAP_MEDIA_HINT), cx).child(toggle)
    }

    /// The address with its copy button, and the QR code that pairs.
    fn pairing(&self, link: SharedString, qr: Option<Arc<QrCode>>, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        // The tip stays the same: only the glyph confirms.
        let glyph = match self.copied {
            Some(_) => icon(Icon::Check.path(), 14., tk.color.accent.ink),
            None => icon(Icon::Copy.path(), 14., tk.color.text_3),
        };
        let copier = icon_button("remote-copy", t(cx, key::REMOTE_COPY_LINK), glyph, 28., cx)
            .border_1()
            .border_color(tk.color.stroke_2)
            .on_press(cx.listener(move |view, _, _, cx| {
                let Some(invite) = view.remote.read(cx).invite() else { return };
                cx.write_to_clipboard(ClipboardItem::new_string(invite.to_string()));
                view.copied = Some(flash(cx, |view: &mut Self| view.copied = None));
            }))
            .tipped();
        ruled(h_flex(), cx).gap(tk.u(4.5)).children(qr.map(code)).child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(tk.u(3.))
                .child(label(t(cx, key::REMOTE_ADDRESS), t(cx, key::REMOTE_ADDRESS_HINT), cx))
                .child(h_flex().gap(tk.u(2.5)).child(text(Text::Code, link, cx).min_w_0().text_color(tk.color.text_1)).child(copier)),
        )
    }

    fn device(&self, device: &Device, cx: &Context<Self>) -> Div {
        let id = device.id;
        let who = match device.name.is_empty() {
            true => t(cx, key::REMOTE_UNKNOWN_DEVICE),
            false => device.name.clone().into(),
        };
        let number = ("number", Arg::Num(f64::from(id)));
        let how = match device.client.as_str() {
            "" => tf(cx, key::REMOTE_DEVICE, &[number]),
            client => tf(cx, key::REMOTE_DEVICE_VIA, &[("client", Arg::Str(client)), number]),
        };
        let revoke = button(("revoke", id as usize), t(cx, key::REMOTE_REVOKE), Variant::Outline, Role::Neutral, Size::Sm, cx)
            .on_press(cx.listener(move |view, _, _, cx| view.remote.update(cx, |remote, cx| remote.revoke(id, cx))));
        row(who, how, cx).child(revoke)
    }

    /// What keeps phones out, with the way to let them in; nothing while they reach the server.
    fn firewall(&self, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let (remote, tk) = (self.remote.read(cx), tokens(cx));
        let reach = remote.reach().filter(|reach| *reach != Reach::Open)?;
        let (title, body, action) = match reach {
            Reach::Public => (key::REMOTE_PUBLIC, key::REMOTE_PUBLIC_BODY, key::REMOTE_NETWORK_SETTINGS),
            _ if remote.allowing() => (key::REMOTE_BLOCKED, key::REMOTE_BLOCKED_BODY, key::REMOTE_ALLOWING),
            _ => (key::REMOTE_BLOCKED, key::REMOTE_BLOCKED_BODY, key::REMOTE_ALLOW),
        };
        let press = button("remote-firewall", t(cx, action), Variant::Solid, Role::Accent, Size::Sm, cx).on_press(cx.listener(
            move |view, _, _, cx| match reach {
                Reach::Public => access::open_network_settings(),
                _ => view.remote.update(cx, |remote, cx| remote.allow_firewall(cx)),
            },
        ));
        let failed = remote.allow_failed().then(|| text(Text::Meta, t(cx, key::REMOTE_ALLOW_FAILED), cx).text_color(tk.color.warning.ink));
        let callout = callout(Role::Warning, t(cx, title)).description(t(cx, body)).glyph(Icon::Shield.path());
        let actions = h_flex().gap(tk.u(3.)).items_center().child(press).children(failed);
        Some(ruled(v_flex(), cx).gap(tk.u(2.5)).child(callout).child(actions))
    }

    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.dialog.close(window, cx);
    }
}

impl Render for RemoteView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (remote, on, tk) = (self.remote.read(cx), self.settings.read(cx).prefs().remote, tokens(cx));
        let note = |key: Key, tone, pad: f32| text(Text::Meta, t(cx, key), cx).py(tk.u(pad)).text_color(tone);
        let switch = switch("remote-switch", t(cx, key::REMOTE_SWITCH), on, cx).on_press(
            cx.listener(move |view, _, _, cx| view.settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.remote = !on, cx))),
        );
        let body = v_flex()
            .px(tk.u(4.5))
            .py(tk.u(2.5))
            .child(row(t(cx, key::REMOTE_SWITCH), t(cx, key::REMOTE_HINT), cx).child(switch))
            .when(on, |body| body.child(self.map_media(cx)).children(self.network(cx)))
            .children(remote.link().map(|(link, qr)| self.pairing(link, qr, cx)))
            .children(self.firewall(cx))
            .when(remote.failed(), |body| body.child(note(key::REMOTE_FAILED, tk.color.warning.ink, 2.5)))
            .when(!remote.devices().iter().any(|device| device.in_app()), |body| body.child(app(cx)))
            .when(on, |body| body.child(tips(cx)))
            .child(row(t(cx, key::REMOTE_DEVICES), t(cx, key::REMOTE_DEVICES_HINT), cx))
            .children(remote.devices().iter().map(|device| self.device(device, cx)))
            .when(remote.devices().is_empty(), |body| body.child(note(key::REMOTE_NO_DEVICES, tk.color.text_3, 2.5)))
            .child(note(key::REMOTE_TRUST, tk.color.warning.ink, 3.5));
        scroll_area("remote-page").child(body)
    }
}

/// A block of the dialog, ruled off from the next.
fn ruled(block: Div, cx: &App) -> Div {
    let tk = tokens(cx);
    block.py(tk.u(3.5)).border_b_1().border_color(tk.color.stroke_1)
}

fn tips(cx: &App) -> Div {
    let tk = tokens(cx);
    let tips = TIPS.map(|tip| {
        h_flex()
            .items_start()
            .gap(tk.u(2.5))
            .child(div().size(px(4.)).flex_none().mt(px(6.)).bg(tk.color.accent.base))
            .child(hint(t(cx, tip), cx).flex_1().min_w_0())
    });
    ruled(v_flex(), cx).gap(tk.u(2.)).child(name(t(cx, key::REMOTE_TIPS), cx)).children(tips)
}

/// Where to get the Android app, offered until one is paired.
fn app(cx: &App) -> Div {
    let caption = t(cx, key::REMOTE_APP_GET);
    let get = pressable("remote-app", caption.clone(), Variant::Solid, Role::Accent, Size::Sm, cx)
        .on_press(|_, _, cx| Link::Android.open(cx))
        .child(caption)
        .child(icon(Icon::External.path(), 12., tokens(cx).color.accent.fg));
    let callout =
        callout(Role::Accent, t(cx, key::REMOTE_APP)).description(t(cx, key::REMOTE_APP_BODY)).glyph(Icon::Phone.path()).action(get);
    ruled(div(), cx).child(callout)
}

/// Dark modules on a light square (some phone cameras read no inverted code), painted: one quad each.
fn code(qr: Arc<QrCode>) -> impl IntoElement {
    let side = (qr.size() + 2 * QUIET) as f32 * MODULE;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            window.paint_quad(fill(bounds, white()));
            for (x, y) in (0..qr.size()).flat_map(|y| (0..qr.size()).map(move |x| (x, y))).filter(|&(x, y)| qr.get_module(x, y)) {
                let at = point(bounds.left() + px((x + QUIET) as f32 * MODULE), bounds.top() + px((y + QUIET) as f32 * MODULE));
                window.paint_quad(fill(Bounds::new(at, size(px(MODULE), px(MODULE))), black()));
            }
        },
    )
    .size(px(side))
    .flex_none()
}
