use std::sync::Arc;

use futures::future::BoxFuture;
use model::{Failure, Session};

use super::Attached;

pub(super) struct Silent;

impl Session for Silent {
    fn set<'a>(&'a self, _: &'a str, _: f64) -> BoxFuture<'a, Result<(), Failure>> {
        unreachable!()
    }
    fn stop(&self) -> BoxFuture<'_, Result<(), Failure>> {
        unreachable!()
    }
    fn position(&self) -> BoxFuture<'_, Result<[f64; 3], Failure>> {
        unreachable!()
    }
    fn teleport<'a>(&'a self, _: [f64; 3], _: &'a (dyn Fn() -> bool + Sync)) -> BoxFuture<'a, Result<(), Failure>> {
        unreachable!()
    }
}

#[test]
fn both_boards_and_back_share_one_pending_teleport() {
    let board = Attached { session: Arc::new(Silent), tracker: None, teleport: true, moves: Default::default() };
    let live = board.clone();
    let permit = board.begin_teleport().unwrap();
    assert!(live.teleporting());
    assert!(live.begin_teleport().is_none());
    drop(permit);
    assert!(live.begin_teleport().is_some());
}
