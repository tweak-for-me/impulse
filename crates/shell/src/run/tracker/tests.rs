use model::Point;

use super::*;
use crate::run::tests::Silent;

const CAMERA: Camera = Camera { at: [-865., 455., 5.], forward: [0., 1., 0.], right: [1., 0., 0.], up: 2, near: 0.1 };
const PLAYER: [f64; 3] = [-866., 458., 3.];

fn plane() -> Frame {
    Frame::straight([0, 1, 2], Point { x: 0., y: 0. }, (1., 1.))
}

#[test]
fn a_calibrated_camera_replaces_polling_but_not_explicit_requests() {
    let mut tracker = Tracker::new(Arc::new(Silent));
    let lease = Rc::new(Demand { every: RETRY, frame: Some(plane()), secondary: false });
    tracker.leases.push(Rc::downgrade(&lease));
    assert_eq!(tracker.next(), Some((RETRY, true)));
    tracker.observe_camera(Some(CAMERA));
    assert_eq!(tracker.next(), Some((RETRY, false)));
    assert_eq!(tracker.select(Some(PLAYER)), Some(Sample::camera(CAMERA)));
    let (send, mut pin) = oneshot::channel();
    tracker.waiting.push(Waiting::Pin(send, plane()));
    assert_eq!(tracker.next(), Some((RETRY, true)));
    tracker.deliver(Some(PLAYER));
    let fix = pin.try_recv().unwrap().unwrap();
    assert_eq!((fix.position, fix.camera), (PLAYER, false));
    assert_eq!(tracker.next(), Some((RETRY, false)));
    tracker.prefer_trainer = true;
    assert_eq!(tracker.next(), Some((RETRY, true)));
    assert_eq!(tracker.select(Some(PLAYER)), Some(Sample::trainer(PLAYER)));
    tracker.prefer_trainer = false;
    tracker.observe_camera(None);
    assert_eq!(tracker.next(), Some((RETRY, true)));
    assert_eq!(tracker.select(Some(PLAYER)), Some(Sample::trainer(PLAYER)));
    drop(lease);
    assert_eq!(tracker.next(), None);
}

#[test]
fn bad_preferred_replies_fall_back_without_ending_the_teleport_request() {
    let mut tracker = Tracker::new(Arc::new(Silent));
    tracker.prefer_trainer = true;
    tracker.observe_camera(Some(CAMERA));
    tracker.last = Some(Sample::trainer(PLAYER));
    let (send, mut origin) = oneshot::channel();
    tracker.waiting.push(Waiting::Position(send));
    let (send, mut pin) = oneshot::channel();
    tracker.waiting.push(Waiting::Pin(send, plane()));
    for bad in [Some([-825., -58., 3.5]), Some([4.16e-43, 0., 0.]), None] {
        let reply = tracker.checked(bad);
        assert_eq!(tracker.select(reply), Some(Sample::camera(CAMERA)));
        tracker.deliver(reply);
    }
    assert!(pin.try_recv().unwrap().unwrap().camera);
    tracker.deliver(Some([-866., 458., f64::NAN]));
    assert_eq!(origin.try_recv().unwrap(), None);
    let reply = tracker.checked(Some(PLAYER));
    assert_eq!(tracker.select(reply), Some(Sample::trainer(PLAYER)));
    tracker.deliver(reply);
    assert_eq!(origin.try_recv().unwrap(), Some(PLAYER));
}

#[test]
fn a_camera_cut_does_not_disqualify_a_continuous_preferred_trainer_track() {
    let mut tracker = Tracker::new(Arc::new(Silent));
    tracker.prefer_trainer = true;
    tracker.observe_camera(Some(CAMERA));
    tracker.last = Some(Sample::trainer(PLAYER));
    tracker.observe_camera(Some(Camera { at: [-765., 455., 5.], ..CAMERA }));
    assert_eq!(tracker.checked(Some(PLAYER)), Some(PLAYER));
    assert_eq!(tracker.checked(Some([-825., -58., 3.5])), None);
    tracker.observe_camera(Some(CAMERA));
    assert!(!tracker.detached);
    for step in 1..=10 {
        tracker.observe_camera(Some(Camera { at: [-865. + 10. * step as f32, 455., 5.], ..CAMERA }));
    }
    assert_eq!(tracker.checked(Some(PLAYER)), None, "a stuck trainer is not a camera cut");
}

#[test]
fn a_live_landing_requires_a_complete_latest_trainer_fix() {
    let mut tracker = Tracker::new(Arc::new(Silent));
    tracker.last = Some(Sample::trainer(PLAYER));
    assert_eq!(tracker.current_position(), None);
    tracker.asking = true;
    assert_eq!(tracker.current_position(), Some(PLAYER));
    tracker.last = Some(Sample::camera(CAMERA));
    assert_eq!(tracker.current_position(), None);
    tracker.last = Some(Sample::trainer(PLAYER));
    tracker.failures = 1;
    assert_eq!(tracker.current_position(), None);
    tracker.failures = 0;
    tracker.last = Some(Sample::trainer([1., f64::NAN, 3.]));
    assert_eq!(tracker.current_position(), None);
}

#[test]
fn a_missing_axis_can_be_height_only_on_the_second_plane() {
    let primary = plane();
    let secondary = Frame { axes: [0, 2, 1], ..primary.clone() };
    let raw = [1., f64::NAN, 2.];
    assert_eq!(placed(&primary, raw), None);
    assert_eq!(placed(&secondary, raw), Some(([1., 0., 2.], false)));
}

#[test]
fn a_missing_height_is_zero_and_a_missing_plane_axis_no_fix() {
    let frame = Frame::straight([0, 2, 1], Point { x: 0.5, y: 0.5 }, (1e-4, -1e-4));
    assert_eq!(placed(&frame, [1., f64::NAN, 2.]), Some(([1., 0., 2.], false)));
    assert_eq!(placed(&frame, [1., 5., 2.]), Some(([1., 5., 2.], true)));
    assert_eq!(placed(&frame, [1., 3., f64::NAN]), None);
}
