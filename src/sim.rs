//! The running engine: how revs rise and fall, and where every piston is.

/// Real time is slowed down by this factor on screen. It never changes, so the
/// animation speed is always in proportion to the rpm.
pub const SLOW_MOTION: f64 = 60.0;

/// Idle used by the animation when an engine has no confirmed idle speed.
pub const DEFAULT_IDLE: f64 = 800.0;

/// Highest rpm when neither the redline nor the power peak is confirmed.
pub const DEFAULT_LIMIT: f64 = 7000.0;

/// Crank degrees after which every engine, piston or rotary, is back where it
/// started: three four-stroke cycles, or two full turns of a rotor.
const FULL_CYCLE: f64 = 2160.0;

const RISE_PER_SECOND: f64 = 7000.0;
const FALL_PER_SECOND: f64 = 4200.0;
/// How eagerly the rpm closes in on its target (1/seconds).
const RESPONSE: f64 = 5.0;
/// How long a blip stays at redline before the revs drop, in seconds.
const BLIP_HOLD: f64 = 0.35;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stroke {
    Intake,
    Compression,
    Power,
    Exhaust,
}

/// How the engine makes its four strokes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Pistons. A cylinder fires once every two turns of the crank.
    Piston,
    /// Triangular rotors. A rotor turns at a third of shaft speed, and one of
    /// its three faces fires on every turn of the shaft.
    Rotary,
}

impl Kind {
    /// Shaft degrees between two firings of the same cylinder or rotor.
    fn interval(self) -> f64 {
        match self {
            Kind::Piston => 720.0,
            Kind::Rotary => 360.0,
        }
    }
}

/// Where one cylinder, or one face of a rotor, is in its four-stroke cycle.
#[derive(Debug, Clone, Copy)]
pub struct Cycle {
    pub stroke: Stroke,
    /// Progress through the current stroke, from 0 to 1.
    pub progress: f64,
    /// Shaft degrees since the last firing: up to 720 for a cylinder and 1080
    /// for the face of a rotor.
    pub since_firing: f64,
}

impl Cycle {
    /// A stroke takes 180 degrees with pistons and 270 in a rotary.
    fn at(since_firing: f64, stroke_length: f64) -> Self {
        let deg = since_firing.rem_euclid(4.0 * stroke_length);
        let strokes = deg / stroke_length;
        let stroke = match strokes as u8 {
            0 => Stroke::Power,
            1 => Stroke::Exhaust,
            2 => Stroke::Intake,
            _ => Stroke::Compression,
        };
        Cycle {
            stroke,
            progress: strokes.fract(),
            since_firing: deg,
        }
    }

    /// Piston position: 0 at the top of its travel, 1 at the bottom.
    pub fn piston(&self) -> f64 {
        (1.0 - self.since_firing.to_radians().cos()) / 2.0
    }

    /// True for a short moment after the spark.
    pub fn is_firing(&self) -> bool {
        self.since_firing < 70.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Blip {
    Rising,
    Holding(f64),
}

/// The running state of one engine.
#[derive(Debug, Clone)]
pub struct Sim {
    idle: f64,
    limit: f64,
    rpm: f64,
    target: f64,
    blip: Option<Blip>,
    /// Shaft angle in degrees, from 0 to [`FULL_CYCLE`].
    crank: f64,
    kind: Kind,
    /// Cylinder or rotor numbers in the order they fire.
    order: Vec<u8>,
}

impl Sim {
    pub fn new(kind: Kind, idle: f64, limit: f64, order: Vec<u8>) -> Self {
        Sim {
            idle,
            limit,
            rpm: idle,
            target: idle,
            blip: None,
            crank: 0.0,
            kind,
            order,
        }
    }

    pub fn rpm(&self) -> f64 {
        self.rpm
    }

    pub fn idle(&self) -> f64 {
        self.idle
    }

    /// Changes the lowest and highest rpm.
    pub fn set_range(&mut self, idle: f64, limit: f64) {
        self.idle = idle;
        self.limit = limit;
        self.rpm = self.rpm.clamp(idle, limit);
        self.target = self.target.clamp(idle, limit);
    }

    pub fn limit(&self) -> f64 {
        self.limit
    }

    pub fn at_redline(&self) -> bool {
        self.rpm >= self.limit
    }

    pub fn at_idle(&self) -> bool {
        self.rpm <= self.idle
    }

    /// Raises (or lowers) the rpm the engine settles at.
    pub fn throttle(&mut self, change: f64) {
        self.blip = None;
        self.target = (self.target + change).clamp(self.idle, self.limit);
    }

    /// Revs to the redline, then drops back to where the engine was.
    pub fn blip(&mut self) {
        self.blip = Some(Blip::Rising);
    }

    /// Real combustions per second at the current rpm.
    pub fn combustions_per_second(&self) -> f64 {
        let degrees_per_second = self.rpm / 60.0 * 360.0;
        degrees_per_second / self.firing_gap()
    }

    /// Shaft degrees between one firing and the next.
    fn firing_gap(&self) -> f64 {
        self.kind.interval() / self.order.len() as f64
    }

    /// Moves the engine on by `dt` seconds of the viewer's time.
    pub fn advance(&mut self, dt: f64) {
        let goal = if self.blip.is_some() {
            self.limit
        } else {
            self.target
        };
        let gap = goal - self.rpm;
        let step = (gap * (1.0 - (-RESPONSE * dt).exp()))
            .clamp(-FALL_PER_SECOND * dt, RISE_PER_SECOND * dt);
        self.rpm = if (gap - step).abs() < 8.0 {
            goal
        } else {
            self.rpm + step
        };

        self.blip = match self.blip {
            Some(Blip::Rising) if self.at_redline() => Some(Blip::Holding(BLIP_HOLD)),
            Some(Blip::Holding(left)) if left <= dt => None,
            Some(Blip::Holding(left)) => Some(Blip::Holding(left - dt)),
            other => other,
        };

        let degrees_per_second = self.rpm / 60.0 * 360.0 / SLOW_MOTION;
        self.crank = (self.crank + degrees_per_second * dt).rem_euclid(FULL_CYCLE);
    }

    /// Shaft angle since a cylinder or rotor fired for the first time.
    fn since_first_firing(&self, number: u8) -> f64 {
        let slot = self.order.iter().position(|&n| n == number).unwrap_or(0);
        self.crank - slot as f64 * self.firing_gap()
    }

    /// The cycle of a cylinder, numbered from 1.
    pub fn cylinder(&self, number: u8) -> Cycle {
        Cycle::at(self.since_first_firing(number), 180.0)
    }

    /// The cycle of one of the three faces of a rotor. Faces fire in turn, one
    /// on every turn of the shaft.
    pub fn rotor_face(&self, number: u8, face: u8) -> Cycle {
        let fires_at = f64::from(face) * 360.0;
        Cycle::at(self.since_first_firing(number) - fires_at, 270.0)
    }

    /// The cycle of the face of a rotor that fired last.
    pub fn rotor(&self, number: u8) -> Cycle {
        Cycle::at(self.since_first_firing(number).rem_euclid(360.0), 270.0)
    }

    /// Position in the firing order of the cylinder that fired last.
    pub fn last_fired(&self) -> usize {
        (self.crank / self.firing_gap()) as usize % self.order.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 40.0;

    fn sim() -> Sim {
        Sim::new(Kind::Piston, 650.0, 6800.0, vec![1, 5, 3, 6, 2, 4])
    }

    #[test]
    fn cylinders_fire_in_the_real_order() {
        let mut s = sim();
        s.throttle(10_000.0);
        let mut fired = vec![];
        let mut before: Vec<f64> = (1..=6).map(|c| s.cylinder(c).since_firing).collect();
        for _ in 0..400 {
            s.advance(DT);
            for c in 1..=6u8 {
                let now = s.cylinder(c).since_firing;
                if now < before[c as usize - 1] {
                    fired.push(c);
                }
                before[c as usize - 1] = now;
            }
        }
        assert!(fired.len() > 12);
        // Cylinder 1 has already fired at crank angle zero.
        for (i, c) in fired.iter().enumerate() {
            assert_eq!(*c, [5, 3, 6, 2, 4, 1][i % 6]);
        }
    }

    #[test]
    fn strokes_follow_each_other() {
        use Stroke::*;
        for (deg, stroke) in [
            (0.0, Power),
            (180.0, Exhaust),
            (360.0, Intake),
            (540.0, Compression),
            (719.0, Compression),
            (720.0, Power),
        ] {
            assert_eq!(Cycle::at(deg, 180.0).stroke, stroke, "at {deg}");
        }
    }

    #[test]
    fn piston_is_up_at_firing_and_down_half_a_turn_later() {
        assert!(Cycle::at(0.0, 180.0).piston() < 1e-9);
        assert!((Cycle::at(180.0, 180.0).piston() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn straight_six_pistons_move_in_mirrored_pairs() {
        let mut s = sim();
        for _ in 0..50 {
            s.advance(DT);
            for (a, b) in [(1, 6), (2, 5), (3, 4)] {
                assert!((s.cylinder(a).piston() - s.cylinder(b).piston()).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn boxer_pistons_move_out_together() {
        for order in [vec![1, 3, 2, 4], vec![1, 6, 3, 2, 5, 4]] {
            let pairs = order.len() as u8 / 2;
            let mut s = Sim::new(Kind::Piston, 800.0, 8000.0, order);
            for _ in 0..50 {
                s.advance(DT);
                for right in (0..pairs).map(|i| i * 2 + 1) {
                    let (a, b) = (s.cylinder(right), s.cylinder(right + 1));
                    assert!((a.piston() - b.piston()).abs() < 1e-9);
                }
            }
        }
    }

    #[test]
    fn rotors_fire_once_per_shaft_turn_and_half_a_turn_apart() {
        let mut s = Sim::new(Kind::Rotary, 800.0, 8000.0, vec![1, 2]);
        // 13.3 turns a second from two rotors.
        assert!((s.combustions_per_second() - 800.0 / 60.0 * 2.0).abs() < 1e-9);
        for _ in 0..200 {
            s.advance(DT);
            let gap = s.rotor(1).since_firing - s.rotor(2).since_firing;
            assert!((gap.abs() - 180.0).abs() < 1e-6);
        }
    }

    #[test]
    fn the_three_faces_of_a_rotor_are_a_shaft_turn_apart() {
        let mut s = Sim::new(Kind::Rotary, 800.0, 8000.0, vec![1, 2, 3]);
        for _ in 0..200 {
            s.advance(DT);
            for rotor in 1..=3 {
                let mut faces = [0, 1, 2].map(|f| s.rotor_face(rotor, f).since_firing);
                faces.sort_by(f64::total_cmp);
                assert!((faces[0] - s.rotor(rotor).since_firing).abs() < 1e-6);
                assert!((faces[1] - faces[0] - 360.0).abs() < 1e-6);
                assert!((faces[2] - faces[1] - 360.0).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn combustion_rate_matches_the_maths() {
        let mut s = sim();
        s.throttle(10_000.0);
        for _ in 0..400 {
            s.advance(DT);
        }
        assert_eq!(s.rpm(), 6800.0);
        assert!((s.combustions_per_second() - 340.0).abs() < 1e-9);
    }

    #[test]
    fn blip_reaches_redline_and_returns() {
        let mut s = sim();
        s.throttle(1350.0);
        for _ in 0..200 {
            s.advance(DT);
        }
        s.blip();
        let mut peak: f64 = 0.0;
        for _ in 0..400 {
            s.advance(DT);
            peak = peak.max(s.rpm());
        }
        assert_eq!(peak, 6800.0);
        assert_eq!(s.rpm(), 2000.0);
    }

    #[test]
    fn revs_change_smoothly_and_stay_in_range() {
        let mut s = sim();
        s.blip();
        let mut last = s.rpm();
        for _ in 0..400 {
            s.advance(DT);
            assert!((s.rpm() - last).abs() <= RISE_PER_SECOND * DT + 8.0);
            assert!((650.0..=6800.0).contains(&s.rpm()));
            last = s.rpm();
        }
    }
}
