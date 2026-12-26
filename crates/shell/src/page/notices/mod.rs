//! The startup notices, each its own dialog waiting behind those before it (`ahead`), and what waits for them all.

mod code;
mod hosted;
mod import;
mod overlay_toast;
mod setup;
mod sign_in_toast;
mod signed_out;
mod trouble;
mod update;

use gpui_kit::{App, Entity, Window, prelude::*};

use self::{
    code::CodeNotice, hosted::HostedGame, import::ImportDialog, overlay_toast::OverlayToast, setup::SetupNotice, update::UpdateNotice,
};
pub(super) use self::{
    sign_in_toast::{SignInToast, ToSource},
    signed_out::SignedOut,
    update::{Opened, Settled},
};
use super::owners::Owners;
use crate::run::Hosted;

pub(super) struct Notices {
    pub setup: Entity<SetupNotice>,
    pub signed_out: Entity<SignedOut>,
    pub sign_in: Entity<SignInToast>,
    pub update: Entity<UpdateNotice>,
    pub code: Entity<CodeNotice>,
    _hosted: Option<Entity<HostedGame>>,
    _import: Entity<ImportDialog>,
    _overlay: Entity<OverlayToast>,
}

impl Notices {
    pub fn new(owners: &Owners, hosted: Option<Hosted>, window: &mut Window, cx: &mut App) -> Self {
        let Owners { registry, settings, agreements, library, account, trainers, runs, updates, .. } = owners;
        let first_start = settings.read(cx).first_start();
        let setup = cx.new(|cx| SetupNotice::new(owners.setup.clone(), agreements.clone(), first_start, window, cx));
        let signed_out =
            cx.new(|cx| SignedOut::new(account.clone(), setup.clone(), registry.clone(), hosted.is_some() && !first_start, window, cx));
        let sign_in = cx.new(|cx| SignInToast::new(owners, signed_out.clone(), window, cx));
        let overlay = cx.new(|cx| OverlayToast::new(&owners.overlay_dll, signed_out.clone(), window, cx));
        let import = cx.new(|cx| ImportDialog::new(library.clone(), trainers.clone(), setup.clone(), window, cx));
        let hosted = hosted.map(|game| cx.new(|cx| HostedGame::new(game, signed_out.clone(), account.clone(), runs.clone(), cx)));
        let update = cx.new(|cx| UpdateNotice::new(updates.clone(), signed_out.clone(), window, cx));
        trouble::listen(window, cx);
        let code = cx.new(|cx| CodeNotice::new(library.clone(), runs.clone(), window, cx));
        Self { setup, signed_out, sign_in, update, code, _hosted: hosted, _import: import, _overlay: overlay }
    }
}
