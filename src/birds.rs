//! Visual-only crossing flocks based on Living Horizon's sky ambience.
const TAU: f64 = std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    Starling,
    Goose,
}
#[derive(Clone, Copy, Debug)]
pub struct Bird {
    pub position: [f64; 3],
    pub yaw: f32,
    pub span: f32,
    pub wing: f32,
    pub species: Species,
}
struct Flyer {
    back: f64,
    side: f64,
    rise: f64,
    phase: f64,
    span: f32,
}
struct Flock {
    species: Species,
    center: [f64; 3],
    velocity: [f64; 2],
    yaw: f32,
    age: u32,
    life: u32,
    birds: Vec<Flyer>,
}
struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / ((1u64 << 53) as f64)
    }
    fn integer(&mut self, n: u32) -> u32 {
        (self.next() % u64::from(n)) as u32
    }
    fn gaussian(&mut self) -> f64 {
        (-2.0 * (1.0 - self.unit()).ln()).sqrt() * (TAU * self.unit()).cos()
    }
}
/// A world-scoped ambience. All figures remain outside the game's entity lists.
pub struct Sky {
    random: Random,
    cooldown: [u32; 2],
    flocks: Vec<Flock>,
}
impl Sky {
    pub fn new(seed: u64) -> Self {
        let mut random = Random(seed);
        let cooldown = [random.integer(500), random.integer(1400)];
        Self {
            random,
            cooldown,
            flocks: Vec::new(),
        }
    }
    pub fn tick(&mut self, viewer: [f64; 3], sea: f64, clear_day: bool, reach: f64) {
        let reach = reach.max(100.0);
        for f in &mut self.flocks {
            f.age += 1;
            f.center[0] += f.velocity[0];
            f.center[2] += f.velocity[1];
        }
        self.flocks
            .retain(|f| f.age < f.life && (clear_day || f.age <= 200));
        for (i, species) in [Species::Starling, Species::Goose].into_iter().enumerate() {
            self.cooldown[i] = self.cooldown[i].saturating_sub(1);
            if self.cooldown[i] != 0 {
                continue;
            }
            let (limit, pace) = if species == Species::Goose {
                (1, 1400)
            } else {
                (2, 500)
            };
            self.cooldown[i] = pace / 2 + self.random.integer(pace);
            if !clear_day || self.flocks.iter().filter(|f| f.species == species).count() >= limit {
                continue;
            }
            let r = &mut self.random;
            let heading = r.unit() * TAU;
            let (sin, cos) = heading.sin_cos();
            let (dx, dz) = (-sin, cos);
            let near = 40.0 + r.unit() * (reach * 0.8 - 40.0);
            let side = if r.integer(2) == 0 { near } else { -near };
            let half = reach * 1.15;
            let speed = if species == Species::Goose {
                (11.0 + r.unit() * 4.0) / 20.0
            } else {
                (8.0 + r.unit() * 5.0) / 20.0
            };
            let center = [
                viewer[0] + dz * side - dx * half,
                viewer[1].max(sea)
                    + 30.0
                    + r.unit()
                        * if species == Species::Goose {
                            110.0
                        } else {
                            70.0
                        },
                viewer[2] - dx * side - dz * half,
            ];
            let count = if species == Species::Goose {
                5 + r.integer(9)
            } else {
                3 + r.integer(12)
            };
            let span = if species == Species::Goose {
                1.6 + r.unit() * 0.5
            } else {
                0.5 + r.unit() * 0.6
            };
            let mut birds = Vec::with_capacity(count as usize);
            for i in 0..count {
                let (back, side, rise) = if species == Species::Goose {
                    let rank = ((i + 1) / 2) as f64;
                    (
                        rank * span * 1.3,
                        if i == 0 {
                            0.0
                        } else {
                            (if i % 2 == 0 { 1.0 } else { -1.0 }) * rank * span * 1.1
                        },
                        r.unit() * 0.6,
                    )
                } else {
                    (
                        r.gaussian() * span * 4.0,
                        r.gaussian() * span * 4.0,
                        r.gaussian() * span * 2.0,
                    )
                };
                birds.push(Flyer {
                    back,
                    side,
                    rise,
                    phase: r.unit() * TAU,
                    span: (span * (0.9 + r.unit() * 0.2)) as f32,
                });
            }
            self.flocks.push(Flock {
                species,
                center,
                velocity: [dx * speed, dz * speed],
                yaw: heading.to_degrees() as f32,
                age: 0,
                life: (2.0 * half / speed) as u32,
                birds,
            });
        }
    }
    pub fn birds(&self) -> impl Iterator<Item = Bird> + '_ {
        self.flocks.iter().flat_map(|f| {
            f.birds.iter().map(move |b| {
                let (s, c) = f64::from(f.yaw).to_radians().sin_cos();
                let t = f64::from(f.age);
                let glide = f.species == Species::Starling
                    && ((f.age + (b.phase * 40.0) as u32) / 30) % 3 == 2;
                let wing = if glide {
                    0.0
                } else {
                    (t * if f.species == Species::Goose {
                        0.32
                    } else {
                        0.8
                    } + b.phase)
                        .sin() as f32
                        * 35.0
                };
                Bird {
                    position: [
                        f.center[0] + s * b.back + c * b.side,
                        f.center[1] + b.rise + 0.4 * (t * 0.07 + b.phase).sin(),
                        f.center[2] - c * b.back + s * b.side,
                    ],
                    yaw: f.yaw,
                    span: b.span,
                    wing,
                    species: f.species,
                }
            })
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flocks_are_bounded_and_do_not_spawn_in_bad_weather() {
        let mut sky = Sky::new(1);
        for _ in 0..3000 {
            sky.tick([0., 80., 0.], 63., false, 800.);
        }
        assert_eq!(sky.birds().count(), 0);
        for _ in 0..3000 {
            sky.tick([0., 80., 0.], 63., true, 800.);
        }
        assert!(
            sky.flocks
                .iter()
                .filter(|f| f.species == Species::Starling)
                .count()
                <= 2
        );
        assert!(
            sky.flocks
                .iter()
                .filter(|f| f.species == Species::Goose)
                .count()
                <= 1
        );
        assert!(sky.birds().count() > 0);
    }
    #[test]
    fn birds_move_and_remain_finite() {
        let mut sky = Sky::new(5);
        for _ in 0..1500 {
            sky.tick([0., 80., 0.], 63., true, 200.);
        }
        let before = sky.birds().next().unwrap();
        sky.tick([0., 80., 0.], 63., true, 200.);
        let after = sky.birds().next().unwrap();
        assert_ne!(before.position, after.position);
        assert!(after.position.iter().all(|n| n.is_finite()));
    }
}
