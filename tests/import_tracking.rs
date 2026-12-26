#[path = "../src/import/tracking.rs"]
mod tracking;

use tracking::{
    DmaImage,
    ImageQueueTransfer::{self, Acquire, Release},
    Ownership,
};

struct Frame(Option<DmaImage<(), ()>>);

impl Frame {
    fn new() -> Self {
        Self(Some(DmaImage::Imported((), Ownership::Foreign)))
    }

    fn pending() -> Self {
        Self(Some(DmaImage::UnImported(())))
    }

    fn prepare(&mut self, present: bool) -> bool {
        let mut target = present.then_some(());
        self.0 = self
            .0
            .take()
            .and_then(|image| image.prepare(target.as_mut(), Some, |_, _| ()));
        self.0.is_some()
    }

    fn record(&mut self, direction: ImageQueueTransfer, available: bool, success: bool) -> usize {
        let mut recorded = 0;
        let batch = direction.record(self.0.iter_mut(), |_| {
            if available {
                recorded += 1;
            }
            available
        });
        if success {
            batch.complete();
        }
        recorded
    }
}

#[test]
fn live_texture_is_transferred_each_frame_until_retirement() {
    let mut frame = Frame::new();
    for _ in 0..2 {
        assert!(frame.prepare(true));
        assert_eq!(frame.record(Acquire, true, true), 1);
        assert_eq!(frame.record(Release, true, true), 1);
    }
    assert!(!frame.prepare(false));
    assert_eq!(frame.record(Acquire, true, true), 0);
}

#[test]
fn failed_acquire_after_release_has_no_matching_release() {
    let mut frame = Frame::new();
    assert!(frame.prepare(true));
    assert_eq!(frame.record(Acquire, true, true), 1);
    assert_eq!(frame.record(Release, true, true), 1);
    assert_eq!(frame.record(Acquire, true, false), 1);
    assert_eq!(frame.record(Release, true, true), 0);
}

#[test]
fn missing_image_does_not_gain_ownership() {
    let mut frame = Frame::new();
    assert_eq!(frame.record(Acquire, false, true), 0);
    assert_eq!(frame.record(Release, true, true), 0);
}

#[test]
fn failed_release_keeps_local_ownership() {
    let mut frame = Frame::new();
    assert_eq!(frame.record(Acquire, true, true), 1);
    assert_eq!(frame.record(Release, true, false), 1);
    assert_eq!(frame.record(Acquire, true, true), 0);
    assert_eq!(frame.record(Release, true, true), 1);
}

#[test]
fn pending_import_waits_for_the_gpu_image() {
    let mut frame = Frame::pending();
    assert!(frame.prepare(false));
    assert_eq!(frame.record(Acquire, true, true), 0);
    assert!(frame.prepare(true));
    assert_eq!(frame.record(Acquire, true, true), 1);
}
