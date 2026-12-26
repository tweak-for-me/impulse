use super::*;

#[derive(Default)]
struct Draws(RefCell<Vec<(u32, Rect, usize)>>);

impl Layers for Draws {
    fn show(&self, layer: u32, rect: Rect, frame: Texture) {
        self.0.borrow_mut().push((layer, rect, frame.handle));
    }
    fn hide(&self, _: u32) {}
    fn interact(&self, _: u32, _: bool) {}
    fn block(&self, _: bool) {}
    fn cursor(&self, _: u32, _: Cursor) {}
}

impl InGame {
    /// A canvas came or went, without a game.
    pub(in crate::overlay) fn stand_in(&mut self, canvas: Option<(Rc<dyn Layers>, (u32, u32))>, cx: &mut Context<Self>) {
        let (layers, size) = canvas.unzip();
        let veil = |layers| Rc::new(Veil { layers: Rc::downgrade(layers), shots: Cell::new(0), mirrors: RefCell::default() });
        (self.veil, self.ready) = (layers.as_ref().map(veil), layers.is_some());
        (self.layers, self.size) = (layers, size);
        cx.emit(if self.ready { InGameEvent::Canvas(CanvasEvent::Ready) } else { InGameEvent::Gone });
    }
}

#[test]
fn only_current_frames_return_after_the_last_shot_and_acknowledge_once() {
    let draws = Rc::new(Draws::default());
    let layers: Rc<dyn Layers> = draws.clone();
    let veil = Rc::new(Veil { layers: Rc::downgrade(&layers), shots: Cell::new(2), mirrors: RefCell::default() });
    let shots = [Veiled(veil.clone()), Veiled(veil.clone())];
    let old = Mirrored::new(&veil, GLANCE_LAYER, (0, 0), || panic!("retired mirror"));
    let texture = Texture { handle: 1, width: 320, height: 288, adapter: 1, ready: None };
    old.last.set(Some(texture));
    let note = Mirrored::new(&veil, TOASTS_LAYER, (12, 34), || panic!("expired toast"));
    note.last.set(Some(texture));
    let sent = Rc::new(Cell::new(0));
    let first = sent.clone();
    let map = Mirrored::new(&veil, GLANCE_LAYER, (20, 40), move || first.set(first.get() + 1));
    map.last.set(Some(texture));
    map.show();
    let [a, b] = shots;
    drop(a);
    drop(note);
    map.last.set(Some(Texture { handle: 2, ..texture }));
    map.at.set((32, 45));
    assert!(draws.0.borrow().is_empty());
    assert_eq!(sent.get(), 0);
    drop(b);
    old.show();
    assert_eq!(*draws.0.borrow(), [(GLANCE_LAYER, Rect { x: 32, y: 45, width: 320, height: 288 }, 2)]);
    assert_eq!(sent.get(), 1);
    map.show();
    assert_eq!(draws.0.take().len(), 2);
    assert_eq!(sent.get(), 1);

    veil.shots.set(1);
    let shot = Veiled(veil.clone());
    let next = sent.clone();
    let repacked = Mirrored::new(&veil, GLANCE_LAYER, (60, 60), move || next.set(next.get() + 1));
    drop(map);
    drop(shot);
    assert_eq!(draws.0.take(), [(GLANCE_LAYER, Rect { x: 32, y: 45, width: 320, height: 288 }, 2)]);
    assert_eq!(sent.get(), 1);
    repacked.last.set(Some(Texture { handle: 3, ..texture }));
    repacked.show();
    assert_eq!(draws.0.take(), [(GLANCE_LAYER, Rect { x: 60, y: 60, width: 320, height: 288 }, 3)]);
    assert_eq!(sent.get(), 2);
}
