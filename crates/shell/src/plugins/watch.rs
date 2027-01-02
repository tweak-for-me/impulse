use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use anyhow::Context as _;
use blocking::unblock;
use client::plugins::{
    Plugins as Client,
    draft::{Draft, Reload},
};
use futures::{StreamExt, channel::mpsc};
use gpui_kit::{AsyncApp, Context};
use model::{Failure, SourceId};
use notify::{Config, EventKindMask, RecommendedWatcher, RecursiveMode, Watcher};

use super::{Card, Plugins};

const SETTLE: Duration = Duration::from_millis(250);

pub(super) struct Watch {
    pub id: SourceId,
    native: Option<RecommendedWatcher>,
    stopped: Arc<AtomicBool>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Release);
        let native = self.native.take();
        unblock(move || drop(native)).detach();
    }
}

pub(super) struct Start {
    watch: Watch,
    events: mpsc::Receiver<()>,
    draft: Draft,
}

// One sender reserves one slot. A burst during a reload owes exactly one more inspection.
fn changes() -> (impl FnMut(notify::Result<notify::Event>) + Send, mpsc::Receiver<()>) {
    let (mut tx, rx) = mpsc::channel(0);
    let send = move |event: notify::Result<notify::Event>| {
        if event.is_err() {
            tx.close_channel();
        } else {
            let _ = tx.try_send(());
        }
    };
    (send, rx)
}

async fn settled(events: &mut mpsc::Receiver<()>, cx: &AsyncApp) -> bool {
    if events.next().await.is_none() {
        return false;
    }
    loop {
        cx.background_executor().timer(SETTLE).await;
        match events.try_recv() {
            Ok(()) => {}
            Err(mpsc::TryRecvError::Empty) => return true,
            Err(mpsc::TryRecvError::Closed) => return false,
        }
    }
}

fn config() -> Config {
    Config::default().with_follow_symlinks(false).with_event_kinds(EventKindMask::CORE | EventKindMask::ACCESS_CLOSE)
}

impl Start {
    pub fn install(plugins: &Client, card: Card) -> Result<Self, Failure> {
        let (send, events) = changes();
        let mut native = RecommendedWatcher::new(send, config()).context("cannot start the draft watcher")?;
        // Subscribe before installing so a save during the first activation is not lost.
        native.watch(&card.path, RecursiveMode::Recursive).context("cannot watch the draft folder")?;
        let watch = Watch { id: card.approval.id.clone(), native: Some(native), stopped: Arc::default() };
        let draft = plugins.install_draft(card.path, card.approval)?;
        Ok(Self { watch, events, draft })
    }

    pub fn listen(self, plugins: Arc<Client>, cx: &mut Context<Plugins>) -> Watch {
        let Self { watch, mut events, mut draft } = self;
        let stopped = watch.stopped.clone();
        cx.spawn(async move |_, cx| {
            while settled(&mut events, cx).await {
                let (owner, flag) = (plugins.clone(), stopped.clone());
                let (next, result) = unblock(move || {
                    let result = owner.reload_draft(&mut draft, &flag);
                    (draft, result)
                })
                .await;
                draft = next;
                match result {
                    Reload::Failed | Reload::Unchanged | Reload::Installed => {}
                    Reload::Review | Reload::Stopped => return,
                }
            }
            if !stopped.load(Ordering::Acquire) {
                plugins.lose_watched();
            }
        })
        .detach();
        watch
    }
}

#[cfg(test)]
mod tests {
    use notify::{Event, EventKind};

    use super::*;

    #[test]
    fn a_native_watcher_reports_an_editor_replacing_a_draft() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("main.js");
        std::fs::write(&path, "before").unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let mut watcher = RecommendedWatcher::new(tx, config()).unwrap();
        watcher.watch(dir.path(), RecursiveMode::Recursive).unwrap();
        std::fs::write(&path, "after").unwrap();
        let event = rx.recv_timeout(Duration::from_secs(5)).unwrap().unwrap();
        assert!(event.paths.iter().any(|p| p.file_name() == path.file_name()));
    }

    #[test]
    fn a_burst_leaves_one_pending_save_and_a_watcher_fault_closes_the_stream() {
        let (mut send, mut events) = changes();
        for _ in 0..2 {
            for _ in 0..10_000 {
                send(Ok(Event::new(EventKind::Any)));
            }
            assert_eq!(events.try_recv(), Ok(()));
            assert_eq!(events.try_recv(), Err(mpsc::TryRecvError::Empty));
        }
        send(Err(notify::Error::generic("watch stopped")));
        send(Ok(Event::new(EventKind::Any)));
        assert_eq!(events.try_recv(), Err(mpsc::TryRecvError::Closed));
    }
}
