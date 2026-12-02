use std::time::Duration;

use super::*;

fn at(start: Instant, ms: u64) -> Instant {
    start + Duration::from_millis(ms)
}

/// Drags `step` every 16 ms for `frames` frames, then lifts `lift_ms` later.
fn flick(step: f32, frames: u64, lift_ms: u64) -> (Inertia, Instant) {
    let (start, id) = (Instant::now(), Id(1));
    let mut inertia = Inertia::default();
    for i in 0..frames {
        inertia.drag(id, step, at(start, i * 16));
    }
    let end = at(start, (frames - 1) * 16 + lift_ms);
    inertia.release(end);
    (inertia, end)
}

#[test]
fn release_speed_comes_from_recent_samples() {
    let (inertia, _) = flick(16.0, 10, 0);
    let Some((_, Glide::Decay { speed })) = inertia.fling else {
        panic!("{:?}", inertia.fling.map(|(_, glide)| glide));
    };
    assert!((speed - 1000.0).abs() < 1.0, "{speed}");
}

#[test]
fn pausing_before_release_does_not_fling() {
    let (inertia, _) = flick(16.0, 10, 60);
    assert!(!inertia.active());
}

#[test]
fn slow_drag_does_not_fling() {
    let (inertia, _) = flick(0.5, 10, 0);
    assert!(!inertia.active());
}

#[test]
fn fling_decelerates_and_stops() {
    let (mut inertia, _) = flick(16.0, 10, 0);
    let (mut total, mut last) = (0.0, f32::MAX);
    let mut frames = 0;
    while let Some((_, delta)) = inertia.step(1.0 / 60.0) {
        assert!(delta > 0.0 && delta <= last);
        (total, last) = (total + delta, delta);
        frames += 1;
    }
    // From 1000 px/s down to 50 px/s takes about 1.5 s and 475 px.
    assert!((440.0..510.0).contains(&total), "{total}");
    assert!((80..100).contains(&frames), "{frames}");
}

/// Runs a glide in 120 Hz frames. Returns the distance, the seconds and the largest step up
/// in speed from one frame to the next after the first.
fn glide(mut glide: Glide) -> (f32, f32, f32) {
    let (mut total, mut frames, mut last, mut rise) = (0.0, 0, f32::MAX, 0.0_f32);
    loop {
        let (delta, more) = glide.step(1.0 / 120.0);
        if frames > 0 {
            rise = rise.max(delta.abs() - last);
        }
        (total, frames, last) = (total + delta, frames + 1, delta.abs());
        if !more {
            return (total, frames as f32 / 120.0, rise);
        }
        assert!(frames < 1000, "the glide never stopped");
    }
}

#[test]
fn an_android_fling_goes_as_far_and_as_long_as_the_platform_scroller() {
    // Distances and durations of `OverScroller` at 160 dpi, computed from its formulas.
    for (speed, distance, seconds) in [
        (1000.0, 194.3, 0.555),
        (2667.0, 1067.1, 1.143),
        (-8000.0, -7186.6, 2.567),
    ] {
        let (total, time, rise) = glide(Glide::new(speed, true));
        assert!((total - distance).abs() < 1.0, "{speed}: {total}");
        assert!((time - seconds).abs() < 0.01, "{speed}: {time}");
        assert!(rise < 1e-3, "{speed}: it sped up by {rise}");
    }
    // The same release glides on for longer the other way, with a long slow end.
    let (total, time, _) = glide(Glide::new(2667.0, false));
    assert!((1290.0..1320.0).contains(&total), "{total}");
    assert!((1.9..2.1).contains(&time), "{time}");
}

#[test]
fn the_spline_runs_from_start_to_end_fast_then_slow() {
    assert!(spline(0.0).abs() < 1e-3 && (spline(1.0) - 1.0).abs() < 1e-3);
    assert!(spline(1.0 / 3.0) > 0.6);
    // It leaves at the release speed: the slope at the start times distance over time.
    let Glide::Spline {
        distance, duration, ..
    } = Glide::new(1000.0, true)
    else {
        panic!();
    };
    let start = spline(0.001) / 0.001 * distance / duration;
    assert!((start - 1000.0).abs() < 20.0, "{start}");
}

#[test]
fn catching_stops_the_fling() {
    let (mut inertia, _) = flick(16.0, 10, 0);
    assert!(inertia.catch());
    assert!(!inertia.active());
    assert!(!inertia.catch());
}
