//! Smooth the server's intermittent distant-player positions.
#[derive(Clone, Debug)]
pub struct Motion {
    pub position: [f64; 3],
    pub previous: [f64; 3],
    target: [f64; 3],
    direct: bool,
    velocity: [f64; 2],
    pub body_yaw: f32,
    pub head_yaw: f32,
    pub pitch: f32,
    target_pitch: f32,
    pub gliding: bool,
}
impl Motion {
    pub fn new(position: [f64; 3], yaw: f32, pitch: f32, gliding: bool) -> Self {
        Self {
            position,
            previous: position,
            target: position,
            direct: false,
            velocity: [0., 0.],
            body_yaw: yaw,
            head_yaw: yaw,
            pitch: if gliding { pitch } else { 0. },
            target_pitch: pitch,
            gliding,
        }
    }
    pub fn report(&mut self, position: [f64; 3], yaw: f32, pitch: f32, gliding: bool) {
        self.target = position;
        self.direct = false;
        self.head_yaw = yaw;
        self.target_pitch = pitch;
        self.gliding = gliding;
    }
    /// Follow a validated local step exactly; frames still interpolate between ticks.
    pub fn local_step(&mut self, position: [f64; 3], yaw: f32) {
        self.report(position, yaw, 0., false);
        self.direct = true;
    }
    /// Reset a visual copy without interpolating from its previous position.
    pub fn snap(&mut self, position: [f64; 3]) {
        self.position = position;
        self.previous = position;
        self.target = position;
        self.velocity = [0., 0.];
        self.direct = false;
    }
    /// A 0.2-second exponential follow; moves over 64 blocks are teleports.
    pub fn tick(&mut self) -> f32 {
        self.previous = self.position;
        let dx = self.target[0] - self.position[0];
        let dz = self.target[2] - self.position[2];
        if dx.hypot(dz) > 64.0 {
            self.position = self.target;
            self.previous = self.target;
            self.velocity = [0., 0.];
        } else {
            let k = if self.direct {
                1.0
            } else {
                1.0 - (-0.25f64).exp()
            };
            for i in 0..3 {
                self.position[i] += (self.target[i] - self.position[i]) * k;
            }
            for (i, axis) in [0, 2].into_iter().enumerate() {
                self.velocity[i] +=
                    (self.position[axis] - self.previous[axis] - self.velocity[i]) * 0.2;
            }
        }
        self.direct = false;
        let speed = self.velocity[0].hypot(self.velocity[1]);
        self.body_yaw = if speed > 0.03 {
            (-self.velocity[0]).atan2(self.velocity[1]).to_degrees() as f32
        } else {
            self.head_yaw
        };
        if self.gliding {
            self.pitch += (self.target_pitch - self.pitch) * (1.0 - (-0.25f32).exp());
        } else {
            self.pitch = 0.;
        }
        if speed > 0.03 && !self.gliding {
            (speed * 4.).min(1.) as f32
        } else {
            0.
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_steps_move_exactly_and_keep_previous_frame() {
        let mut p = Motion::new([0., 64., 0.], 0., 0., false);
        p.local_step([0.11, 64., 0.], 90.);
        p.tick();
        assert_eq!(p.previous, [0., 64., 0.]);
        assert_eq!(p.position, [0.11, 64., 0.]);
        p.report([1., 64., 0.], 90., 0., false);
        p.tick();
        assert!(p.position[0] > 0.11 && p.position[0] < 1.);
    }

    #[test]
    fn smooths_reports_and_animates_motion() {
        let mut p = Motion::new([0., 64., 0.], 0., 0., false);
        p.report([4., 64., 0.], 90., 0., false);
        let walk = p.tick();
        assert!(p.position[0] > 0. && p.position[0] < 4.);
        assert_eq!(p.previous[0], 0.);
        assert!(walk > 0.);
        assert!(p.body_yaw < 0.);
        for _ in 0..100 {
            p.tick();
        }
        assert!((p.position[0] - 4.).abs() < 1e-6);
        assert_eq!(p.body_yaw, 90.);
    }
    #[test]
    fn teleports_without_a_long_slide_and_gliding_stops_the_walk() {
        let mut p = Motion::new([0., 64., 0.], 0., 0., false);
        p.report([100., 70., 0.], 20., 35., true);
        assert_eq!(p.tick(), 0.);
        assert_eq!(p.position, [100., 70., 0.]);
        assert_eq!(p.previous, p.position);
        assert!(p.pitch > 0. && p.pitch < 35.);
        p.report([101., 70., 0.], 20., 35., true);
        assert_eq!(p.tick(), 0.);
        p.report([101., 70., 0.], 20., 0., false);
        p.tick();
        assert_eq!(p.pitch, 0.);
    }
}
