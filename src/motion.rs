use crate::pet::style::Stance;
use crate::window::Point;

pub fn drop_y(origin: i32, floor: i32, elapsed: f64, dpi: f64) -> i32 {
    floor.min(origin.saturating_add((980. * dpi * elapsed.powi(2)).round() as i32))
}
pub fn chase(x: i32, target: i32, width: i32, dt: f64, dpi: f64) -> i32 {
    let gap = target - x;
    let step = (dt * 240. * dpi).round() as i32;
    x + gap.signum() * (gap.abs() - width / 4).clamp(0, step)
}

// A short rest interleaves with roaming. Only prolonged inactivity leads to
// a nap. The next cycle starts independently of timer frequency.
pub fn rest(seconds: f64, bottom: bool) -> (Option<Stance>, bool) {
    let age = seconds % 150.;
    if age >= 90. {
        (Some(Stance::Lie), age >= 110.)
    } else if age >= 68. || (bottom && (5.0..25.).contains(&age)) {
        (Some(Stance::Sit), false)
    } else {
        (None, false)
    }
}

// Keep the centre of the feet fixed across fractional DPI and zoom changes.
pub fn resized_origin((x, y): Point, dpi: f64, old: f64, new: f64) -> Point {
    let shift =
        |length: f64| (length * dpi * old).round() as i32 - (length * dpi * new).round() as i32;
    (x.saturating_add(shift(180.)), y.saturating_add(shift(560.)))
}

pub struct Walk {
    start: f64,
    last: f64,
    direction: f64,
    remainder: f64,
}

impl Default for Walk {
    fn default() -> Self {
        Self {
            start: 30.,
            last: 0.,
            direction: -1.,
            remainder: 0.,
        }
    }
}

impl Walk {
    pub fn direction(&self) -> i8 {
        self.direction as i8
    }
    pub fn defer(&mut self, now: f64) {
        self.start = now + 30.;
        self.remainder = 0.;
    }

    pub fn active(&mut self, now: f64, allowed: bool, random: impl FnOnce() -> usize) -> bool {
        if !allowed || now < self.start {
            self.last = now;
            self.start = self.start.max(now);
            self.remainder = 0.;
            return false;
        }
        if now - self.last > 1. {
            self.start = now;
            self.last = now;
        }
        if now - self.start >= 3.5 {
            self.start = now + 5. + (random() % 7) as f64;
            return false;
        }
        true
    }

    pub fn step(&mut self, now: f64, dpi: f64, x: i32, left: i32, right: i32) -> i32 {
        let elapsed = (now - self.last).clamp(0., 0.1);
        self.last = now;
        if left >= right {
            return x;
        }
        if x <= left {
            self.direction = 1.;
        } else if x >= right {
            self.direction = -1.;
        }
        let distance = self.remainder + elapsed * 60. * dpi;
        self.remainder = distance.fract();
        let next = x + (distance.trunc() * self.direction) as i32;
        next.clamp(left.min(x), right.max(x))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rest_schedule_and_wake() {
        assert_eq!(rest(7., true), (Some(Stance::Sit), false));
        assert_eq!(rest(7., false), (None, false));
        assert_eq!(rest(70., false), (Some(Stance::Sit), false));
        assert_eq!(rest(95., false), (Some(Stance::Lie), false));
        assert_eq!(rest(120., true), (Some(Stance::Lie), true));
        assert_eq!(rest(150., true), (None, false));
    }
    #[test]
    fn fall_stops_at_floor_and_chase_leaves_room_for_cursor() {
        assert_eq!(drop_y(-250, 400, 0., 2.), -250);
        assert_eq!(drop_y(-250, 400, 0.5, 2.), 240);
        assert_eq!(drop_y(-250, 400, 1., 2.), 400);
        assert_eq!(chase(-900, -930, 360, 0.1, 1.), -900);
        assert_eq!(chase(-900, -1000, 360, 0.1, 1.), -910);
        assert_eq!(chase(-900, 0, 360, 0.1, 1.5), -864);
    }
    #[test]
    fn zoom_round_trip_on_secondary_monitor() {
        let origin = (-1024, -320);
        let next = resized_origin(origin, 1.25, 1., 1.1);
        assert_eq!(next, (-1047, -390));
        assert_eq!(resized_origin(next, 1.25, 1.1, 1.), origin);
    }

    #[test]
    fn speed_is_independent_of_frame_rate() {
        for fps in [20, 40, 60] {
            let mut walk = Walk::default();
            let mut x = 200;
            for i in 0..=fps {
                let t = 30. + i as f64 / fps as f64;
                assert!(walk.active(t, true, || 0));
                x = walk.step(t, 1.25, x, 0, 400);
            }
            assert!((125..=126).contains(&x));
        }
    }

    #[test]
    fn turns_at_edge_and_does_not_jump_after_suspend() {
        let mut walk = Walk::default();
        assert!(!walk.active(29., true, || 0));
        assert!(walk.active(90., true, || 0));
        assert_eq!(walk.step(90., 1., 1, 0, 400), 1);
        assert_eq!(walk.step(90.1, 1., 1, 0, 400), 0);
        assert!(walk.step(90.2, 1., 0, 0, 400) > 0);
        walk.defer(91.);
        assert!(!walk.active(120., true, || 0));
    }
}
