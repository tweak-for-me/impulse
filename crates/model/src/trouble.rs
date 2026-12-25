//! Known causes of failures that the user fixes on their PC: told to them as each first shows, wherever it shows,
//! work that fails quietly too.

use std::sync::{
    LazyLock,
    atomic::{AtomicU32, Ordering},
};

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use parking_lot::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// A firewall or antivirus keeps the app off the internet.
    NetworkBlocked,
}

// Its sender, and its receiver until the listener takes it.
type Channel = (UnboundedSender<Trouble>, Mutex<Option<UnboundedReceiver<Trouble>>>);

static TOLD: AtomicU32 = AtomicU32::new(0);
static HEARD: LazyLock<Channel> = LazyLock::new(|| {
    let (tell, heard) = unbounded();
    (tell, Mutex::new(Some(heard)))
});

/// Tells the UI of `trouble`, once per run of the app.
pub fn report(trouble: Trouble) {
    let bit = 1 << trouble as u32;
    if TOLD.fetch_or(bit, Ordering::Relaxed) & bit == 0 {
        let _ = HEARD.0.unbounded_send(trouble);
    }
}

/// The troubles reported, the first ones too; only the first call gets them.
pub fn heard() -> Option<UnboundedReceiver<Trouble>> {
    HEARD.1.lock().take()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trouble_is_heard_once_however_often_reported() {
        report(Trouble::NetworkBlocked);
        report(Trouble::NetworkBlocked);
        let mut troubles = heard().unwrap();
        assert_eq!(troubles.try_recv().ok(), Some(Trouble::NetworkBlocked));
        assert!(troubles.try_recv().is_err());
        assert!(heard().is_none(), "one listener");
    }
}
