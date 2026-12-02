//! Inertial scrolling after a touch drag.

use crate::platform::Instant;

use crate::Id;

/// Fraction of the speed kept per millisecond, as in a scroll view on iOS.
const DECELERATION: f32 = 0.998;
/// Android's fling, from `OverScroller` in AOSP, with lengths in logical pixels (160 an inch):
/// the scroll friction times gravity, inches in a meter, pixels in an inch and 0.84.
const FRICTION: f32 = 0.015 * 9.80665 * 39.37 * 160.0 * 0.84;
/// `ln(0.78) / ln(0.9)`.
const SPLINE_RATE: f32 = 2.358_201_8;
/// Where the two parts of the spline meet, and the tension on each side.
const INFLEXION: f32 = 0.35;
const START_TENSION: f32 = 0.5;
const END_TENSION: f32 = 1.0;
/// Window for estimating the release speed, in seconds.
const HORIZON: f32 = 0.1;
/// Resting this long before lifting (seconds) cancels the fling.
const STOPPED: f32 = 0.04;
/// Logical pixels per second; slower flings neither start nor continue.
const MIN_SPEED: f32 = 50.0;
/// Logical pixels per second.
const MAX_SPEED: f32 = 8000.0;
const SAMPLES: usize = 8;

/// Samples are (time, total distance).
struct Drag {
    id: Id,
    samples: [(Instant, f32); SAMPLES],
    count: usize,
    total: f32,
}

/// How a fling slows down. Each platform's lists glide in their own way, and a list that
/// glides in another way feels wrong there.
#[derive(Debug, Clone, Copy)]
enum Glide {
    /// The speed decays by [`DECELERATION`] until it falls below [`MIN_SPEED`].
    Decay { speed: f32 },
    /// Android: the distance and the time are fixed by the release speed, and the position
    /// follows a spline between them.
    Spline {
        distance: f32,
        duration: f32,
        elapsed: f32,
        done: f32,
    },
}

impl Glide {
    /// The glide after a release at `speed` logical pixels per second.
    fn new(speed: f32, android: bool) -> Glide {
        if !android {
            return Glide::Decay { speed };
        }
        let l = (INFLEXION * speed.abs() / FRICTION).ln();
        Glide::Spline {
            distance: speed.signum() * FRICTION * (SPLINE_RATE / (SPLINE_RATE - 1.0) * l).exp(),
            duration: (l / (SPLINE_RATE - 1.0)).exp(),
            elapsed: 0.0,
            done: 0.0,
        }
    }

    /// Advances `dt` seconds. Returns the distance covered and whether the glide goes on.
    fn step(&mut self, dt: f32) -> (f32, bool) {
        match self {
            Glide::Decay { speed } => {
                let delta = *speed * dt;
                *speed *= DECELERATION.powf(dt * 1000.0);
                (delta, speed.abs() >= MIN_SPEED)
            }
            Glide::Spline {
                distance,
                duration,
                elapsed,
                done,
            } => {
                *elapsed += dt;
                let part = (*elapsed / *duration).min(1.0);
                let at = *distance * spline(part);
                let delta = at - *done;
                *done = at;
                (delta, part < 1.0)
            }
        }
    }
}

/// Returns the share of the distance covered after the share `t` of the time, both 0 to 1:
/// fast at first, slow at the end.
fn spline(t: f32) -> f32 {
    let (p1, p2) = (
        START_TENSION * INFLEXION,
        1.0 - END_TENSION * (1.0 - INFLEXION),
    );
    // The curve gives time and distance by a parameter: find the parameter of time `t`.
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..24 {
        let x = (low + high) / 2.0;
        let time = 3.0 * x * (1.0 - x) * ((1.0 - x) * p1 + x * p2) + x * x * x;
        if time > t {
            high = x;
        } else {
            low = x;
        }
    }
    let x = (low + high) / 2.0;
    3.0 * x * (1.0 - x) * ((1.0 - x) * START_TENSION + x) + x * x * x
}

#[derive(Default)]
pub(crate) struct Inertia {
    drag: Option<Drag>,
    fling: Option<(Id, Glide)>,
}

impl Inertia {
    /// Records a drag of `delta` and stops any fling.
    pub(crate) fn drag(&mut self, id: Id, delta: f32, now: Instant) {
        self.fling = None;
        let drag = match &mut self.drag {
            Some(drag) if drag.id == id => drag,
            slot => slot.insert(Drag {
                id,
                samples: [(now, 0.0); SAMPLES],
                count: 0,
                total: 0.0,
            }),
        };
        drag.total += delta;
        drag.samples[drag.count % SAMPLES] = (now, drag.total);
        drag.count += 1;
    }

    /// Starts a fling if the release speed reaches [`MIN_SPEED`].
    pub(crate) fn release(&mut self, now: Instant) {
        let Some(drag) = self.drag.take() else { return };
        let speed = speed(&drag, now);
        if speed.abs() >= MIN_SPEED {
            let speed = speed.clamp(-MAX_SPEED, MAX_SPEED);
            self.fling = Some((drag.id, Glide::new(speed, cfg!(target_os = "android"))));
        }
    }

    /// Stops on a new press. `true` means it stopped a fling, so the press is not a click.
    pub(crate) fn catch(&mut self) -> bool {
        self.drag = None;
        self.fling.take().is_some()
    }

    /// Stops the fling of `id`, which hit its edge or is gone.
    pub(crate) fn stop(&mut self, id: Id) {
        if self.fling.is_some_and(|(f, _)| f == id) {
            self.fling = None;
        }
    }

    pub(crate) fn active(&self) -> bool {
        self.fling.is_some()
    }

    pub(crate) fn dragging(&self) -> Option<Id> {
        self.drag.as_ref().map(|d| d.id)
    }

    pub(crate) fn target(&self) -> Option<Id> {
        let fling = self.fling.map(|(id, _)| id);
        fling.or(self.drag.as_ref().map(|d| d.id))
    }

    /// Advances `dt` seconds and returns the flinging area and its scroll distance.
    pub(crate) fn step(&mut self, dt: f32) -> Option<(Id, f32)> {
        let (id, glide) = self.fling.as_mut()?;
        let id = *id;
        let (delta, more) = glide.step(dt);
        if !more {
            self.fling = None;
        }
        Some((id, delta))
    }
}

/// Distance over time within [`HORIZON`]; 0 if the finger had stopped.
fn speed(drag: &Drag, now: Instant) -> f32 {
    let n = drag.count.min(SAMPLES);
    if n < 2 {
        return 0.0;
    }
    let newest = drag.samples[(drag.count - 1) % SAMPLES];
    if now.saturating_duration_since(newest.0).as_secs_f32() > STOPPED {
        return 0.0;
    }
    let oldest = (1..n)
        .rev()
        .map(|back| drag.samples[(drag.count - 1 - back) % SAMPLES])
        .find(|s| now.saturating_duration_since(s.0).as_secs_f32() <= HORIZON);
    let Some(oldest) = oldest else { return 0.0 };
    let elapsed = newest.0.saturating_duration_since(oldest.0).as_secs_f32();
    if elapsed <= 0.0 {
        return 0.0;
    }
    (newest.1 - oldest.1) / elapsed
}

#[cfg(test)]
mod tests;
