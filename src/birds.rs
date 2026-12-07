//! Visual-only crossing flocks based on Living Horizon's sky ambience.
const TAU: f64 = std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    Starling,
    Goose,
    Raptor,
    Parrot,
    Pigeon,
    Gull,
    Robin,
    Tit,
    Duck,
}
#[derive(Clone, Copy, Debug)]
pub struct Bird {
    pub id: u64,
    pub variant: u8,
    pub position: [f64; 3],
    pub previous: [f64; 3],
    pub yaw: f32,
    pub span: f32,
    pub wing: f32,
    pub bank: f32,
    pub species: Species,
}
struct Flyer {
    id: u64,
    variant: u8,
    back: f64,
    side: f64,
    rise: f64,
    phase: f64,
    span: f32,
}
struct LeavingBird {
    position: [f64; 3],
    previous: [f64; 3],
    velocity: [f64; 3],
    yaw: f32,
}
struct Departure {
    age: u32,
    birds: Vec<LeavingBird>,
}
struct Flock {
    species: Species,
    center: [f64; 3],
    velocity: [f64; 2],
    yaw: f32,
    age: u32,
    life: u32,
    birds: Vec<Flyer>,
    departure: Option<Departure>,
}
struct ThermalBird {
    position: [f64;3], previous: [f64;3], yaw: f32, bank: f32,
    radius: f64, speed: f64, angle: f64, rise: f64, phase: f64, turn: f64, span: f32,
}
struct Thermal {
    center: [f64;3], wind: [f64;2], age: u32, stay: u32,
    birds: Vec<ThermalBird>, departure: Option<Departure>,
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
#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub density: f64,
    pub distance: f64,
    pub height: f64,
    pub size: f64,
    pub flocks: bool,
    pub geese: bool,
    pub raptors: bool,
    pub bats: bool,
    pub parrots: bool,
    pub pigeons: bool,
    pub gulls: bool,
    pub robins: bool,
    pub tits: bool,
    pub ducks: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            density: 100.,
            distance: 800.,
            height: 30.,
            size: 1.,
            flocks: true,
            geese: true,
            raptors: true,
            bats: true,
            parrots: true,
            pigeons: true,
            gulls: true,
            robins: true,
            tits: true,
            ducks: true,
        }
    }
}
/// A world-scoped ambience. All figures remain outside the game's entity lists.
pub struct Sky {
    random: Random,
    cooldown: [u32; 3],
    flocks: Vec<Flock>,
    thermals: Vec<Thermal>,
    raptor_cooldown: u32,
    viewer: [f64; 3],
    eye_height: f64,
    options: Options,
}
impl Sky {
    pub fn new(seed: u64) -> Self {
        let mut random = Random(seed);
        let cooldown = [random.integer(500), random.integer(1400), random.integer(2400)];
        let raptor_cooldown = random.integer(900);
        Self {
            random,
            cooldown,
            flocks: Vec::new(),
            thermals: Vec::new(),
            raptor_cooldown,
            viewer: [0.0; 3],
            eye_height: 1.62,
            options: Options::default(),
        }
    }
    pub fn configure(&mut self, options: Options) {
        self.options = options;
    }
    pub fn clear(&mut self) {
        self.flocks.clear();
        self.thermals.clear();
    }
    pub fn tick(
        &mut self,
        viewer: [f64; 3],
        eye_height: f64,
        sea: f64,
        day: bool,
        raining: bool,
        reach: f64,
    ) {
        self.viewer = viewer;
        self.eye_height = eye_height.max(0.0);
        let reach = reach.max(100.0);
        for f in &mut self.flocks {
            f.age += 1;
            if let Some(departure) = &mut f.departure {
                departure.age += 1;
                for bird in &mut departure.birds {
                    bird.previous = bird.position;
                    bird.velocity[0] *= 1.02;
                    bird.velocity[2] *= 1.02;
                    for i in 0..3 {
                        bird.position[i] += bird.velocity[i];
                    }
                }
                continue;
            }
            f.center[0] += f.velocity[0];
            f.center[2] += f.velocity[1];
            if f.age >= f.life || (raining && f.age > 200) || match f.species { Species::Starling => !self.options.flocks, Species::Goose => !self.options.geese, Species::Raptor => !self.options.raptors, Species::Parrot => !self.options.parrots, Species::Pigeon => !self.options.pigeons, Species::Gull => !self.options.gulls, Species::Robin => !self.options.robins, Species::Tit => !self.options.tits, Species::Duck => !self.options.ducks } {
                let positions: Vec<_> = f
                    .birds
                    .iter()
                    .map(|bird| flight_position(f, bird))
                    .collect();
                let n = positions.len() as f64;
                let cx = positions.iter().map(|p| p[0]).sum::<f64>() / n;
                let cz = positions.iter().map(|p| p[2]).sum::<f64>() / n;
                let birds = positions
                    .into_iter()
                    .map(|position| {
                        let dx = position[0] - cx;
                        let dz = position[2] - cz;
                        let angle = if dx.hypot(dz) < 0.5 {
                            self.random.unit() * TAU
                        } else {
                            dx.atan2(dz) + self.random.gaussian() * 0.8
                        };
                        let speed = 0.18 + self.random.unit() * 0.12;
                        let (sin, cos) = angle.sin_cos();
                        let velocity = [sin * speed, 0.06 + self.random.unit() * 0.08, cos * speed];
                        let yaw = (-velocity[0]).atan2(velocity[2]).to_degrees() as f32;
                        LeavingBird {
                            position,
                            previous: position,
                            velocity,
                            yaw,
                        }
                    })
                    .collect();
                f.departure = Some(Departure { age: 0, birds });
            }
        }
        self.flocks
            .retain(|f| f.departure.as_ref().is_none_or(|d| d.age < 120));
        for thermal in &mut self.thermals {
            thermal.age += 1;
            if let Some(departure)=&mut thermal.departure {
                departure.age+=1;
                for bird in &mut departure.birds { bird.previous=bird.position; bird.velocity[0]*=1.02; bird.velocity[2]*=1.02; for i in 0..3 { bird.position[i]+=bird.velocity[i]; } }
                continue;
            }
            thermal.center[0]+=thermal.wind[0]; thermal.center[2]+=thermal.wind[1];
            let leaving=thermal.age>thermal.stay; let mut any_near=false;
            for b in &mut thermal.birds {
                b.previous=b.position;
                if !leaving {
                    b.angle+=b.turn*b.speed/b.radius;
                    b.position=[thermal.center[0]+b.angle.cos()*b.radius,thermal.center[1]+b.rise+4.*((f64::from(thermal.age)+b.phase)*0.01).sin(),thermal.center[2]+b.angle.sin()*b.radius];
                    let tx=-b.angle.sin()*b.turn; let tz=b.angle.cos()*b.turn; b.yaw=(-tx).atan2(tz).to_degrees() as f32; b.bank=(b.turn*24.) as f32;
                } else {
                    let yaw=f64::from(b.yaw).to_radians(); b.position[0]-=yaw.sin()*b.speed; b.position[2]+=yaw.cos()*b.speed; b.position[1]+=0.02; b.bank=0.;
                }
                any_near |= (b.position[0]-viewer[0]).hypot(b.position[2]-viewer[2]) < reach*1.3;
            }
            if !self.options.raptors || (raining && thermal.age>200) || (leaving && !any_near) {
                let birds=thermal.birds.iter().map(|b| {
                    let angle=self.random.unit()*TAU; let speed=0.18+self.random.unit()*0.12;
                    let velocity=[angle.sin()*speed,0.06+self.random.unit()*0.08,angle.cos()*speed];
                    LeavingBird {position:b.position,previous:b.previous,velocity,yaw:(-velocity[0]).atan2(velocity[2]).to_degrees() as f32}
                }).collect();
                thermal.departure=Some(Departure{age:0,birds});
            }
        }
        self.thermals.retain(|f| f.departure.as_ref().is_none_or(|d| d.age<120));
        self.raptor_cooldown=self.raptor_cooldown.saturating_sub(1);
        if self.raptor_cooldown==0 {
            let density=self.options.density/100.; let pace=if density<=0. {900} else {(900./density).max(40.) as u32};
            self.raptor_cooldown=pace/2+self.random.integer(pace);
            let limit=(2.*density).round() as usize;
            if day && !raining && self.options.raptors && self.thermals.iter().filter(|t|t.departure.is_none()).count()<limit {
                let r=&mut self.random; let bearing=r.unit()*TAU; let distance=60.+r.unit()*(reach*0.85-60.);
                let center=[viewer[0]-bearing.sin()*distance,viewer[1].max(sea)+self.options.height.max(0.)+5.+r.unit()*80.,viewer[2]+bearing.cos()*distance];
                let angle=r.unit()*TAU; let wind=[-angle.sin()*0.015,angle.cos()*0.015]; let stay=2400+r.integer(3600);
                let count=1+r.integer(4); let direction=if r.integer(2)==0 {1.} else {-1.}; let mut birds=Vec::new();
                for _ in 0..count {
                    let radius=12.+r.unit()*28.; let speed=(6.+r.unit()*3.)/20.; let angle=r.unit()*TAU; let rise=r.gaussian()*6.; let phase=r.unit()*100.;
                    let turn=if r.integer(5)==0 {-direction} else {direction}; let span=((1.8+r.unit()*0.8)*self.options.size.max(1.)) as f32;
                    let position=[center[0]+angle.cos()*radius,center[1]+rise+4.*(phase*0.01).sin(),center[2]+angle.sin()*radius];
                    let yaw=(-(-angle.sin()*turn)).atan2(angle.cos()*turn).to_degrees() as f32;
                    birds.push(ThermalBird{position,previous:position,yaw,bank:(turn*24.) as f32,radius,speed,angle,rise,phase,turn,span});
                }
                self.thermals.push(Thermal {center,wind,age:0,stay,birds,departure:None});
            }
        }
        for (i, species) in [Species::Starling, Species::Goose, Species::Parrot].into_iter().enumerate() {
            self.cooldown[i] = self.cooldown[i].saturating_sub(1);
            if self.cooldown[i] != 0 {
                continue;
            }
            let (limit, pace) = if species == Species::Goose {
                (1, 1400)
            } else if species == Species::Parrot {
                (1, 2400)
            } else {
                (2, 500)
            };
            let density = self.options.density / 100.0;
            let every = if density <= 0.0 {
                pace
            } else {
                ((pace as f64 / density).max(40.0)) as u32
            };
            self.cooldown[i] = every / 2 + self.random.integer(every);
            let limit = (limit as f64 * density).round() as usize;
            if !day
                || raining
                || match species { Species::Starling => !self.options.flocks, Species::Goose => !self.options.geese, Species::Raptor => !self.options.raptors, Species::Parrot => !self.options.parrots, Species::Pigeon => !self.options.pigeons, Species::Gull => !self.options.gulls, Species::Robin => !self.options.robins, Species::Tit => !self.options.tits, Species::Duck => !self.options.ducks }
                || self
                    .flocks
                    .iter()
                    .filter(|f| f.species == species && f.departure.is_none())
                    .count()
                    >= limit
            {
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
                    + self.options.height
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
            let span = span * self.options.size;
            let variant = if species == Species::Parrot && r.integer(4) == 0 { r.integer(5) as u8 } else { 4 };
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
                    id: r.next(),
                    variant,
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
                departure: None,
            });
        }
    }
    pub fn birds(&self) -> impl Iterator<Item = Bird> + '_ {
        let flocks = self.flocks.iter().flat_map(move |f| {
            f.birds.iter().enumerate().map(move |(i, b)| {
                let t = f64::from(f.age);
                let glide = f.departure.is_none()
                    && (f.species == Species::Starling || f.species == Species::Parrot)
                    && ((f.age + (b.phase * 40.0) as u32) / 30) % 3 == 2;
                let wing = if glide {
                    8.0
                } else {
                    5.0 + (t * if f.species == Species::Goose {
                        0.32
                    } else {
                        0.8
                    } + b.phase)
                        .sin() as f32
                        * 38.0
                };
                let (position, previous, yaw, scale) = match &f.departure {
                    Some(d) => (
                        d.birds[i].position,
                        d.birds[i].previous,
                        d.birds[i].yaw,
                        if d.age < 40 {
                            1.0
                        } else {
                            (1.0 - (d.age - 40) as f32 / 80.0).max(0.0)
                        },
                    ),
                    None => (
                        flight_position(f, b),
                        previous_flight_position(f, b),
                        f.yaw,
                        1.0,
                    ),
                };
                Bird {
                    id: b.id, variant: b.variant,
                    position: keep_clear(position, self.viewer, self.eye_height),
                    previous: keep_clear(previous, self.viewer, self.eye_height),
                    yaw,
                    span: if f.species == Species::Parrot { self.options.size.max(1.) as f32 * scale } else { b.span * scale },
                    wing,
                    bank: 0.,
                    species: f.species,
                }
            })
        });
        let thermals = self.thermals.iter().flat_map(move |t| t.birds.iter().enumerate().map(move |(i,b)| {
            let (position,previous,yaw,bank,scale)=match &t.departure {
                Some(d)=>(d.birds[i].position,d.birds[i].previous,d.birds[i].yaw,0.,if d.age<40 {1.} else {(1.-(d.age-40) as f32/80.).max(0.)}),
                None=>(b.position,b.previous,b.yaw,b.bank,1.),
            };
            let glide=(t.age+(b.phase as u32)*7)%220>35;
            Bird { id: 0, variant: 0, position:keep_clear(position,self.viewer,self.eye_height),previous:keep_clear(previous,self.viewer,self.eye_height),yaw,bank,span:b.span*scale,wing:if glide {8.} else {5.+(f64::from(t.age)*0.28+b.phase).sin() as f32*38.},species:Species::Raptor }
        }));
        flocks.chain(thermals)
    }
}
fn flight_position(f: &Flock, b: &Flyer) -> [f64; 3] {
    let (s, c) = f64::from(f.yaw).to_radians().sin_cos();
    [
        f.center[0] + s * b.back + c * b.side,
        f.center[1] + b.rise + 0.4 * (f64::from(f.age) * 0.07 + b.phase).sin(),
        f.center[2] - c * b.back + s * b.side,
    ]
}

fn previous_flight_position(f: &Flock, b: &Flyer) -> [f64; 3] {
    if f.age == 0 {
        return flight_position(f, b);
    }
    let mut p = flight_position(f, b);
    p[0] -= f.velocity[0];
    p[2] -= f.velocity[1];
    p[1] = f.center[1] + b.rise + 0.4 * (f64::from(f.age - 1) * 0.07 + b.phase).sin();
    p
}
/// Keep a flying figure at least four blocks from the player's body.
pub fn keep_clear(position: [f64; 3], viewer: [f64; 3], eye_height: f64) -> [f64; 3] {
    let body_y = position[1].clamp(viewer[1], viewer[1] + eye_height);
    let dx = position[0] - viewer[0];
    let dy = position[1] - body_y;
    let dz = position[2] - viewer[2];
    let distance = (dx * dx + dy * dy + dz * dz).sqrt();
    if distance >= 4.0 {
        return position;
    }
    if distance < 1e-3 {
        return [viewer[0], body_y + 4.0, viewer[2]];
    }
    let scale = 4.0 / distance;
    [
        viewer[0] + dx * scale,
        body_y + dy * scale,
        viewer[2] + dz * scale,
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn species_switches_stop_new_groups_and_scatter_existing_ones() {
        let mut sky=Sky::new(17); sky.cooldown=[1,1,2400]; sky.raptor_cooldown=1;
        sky.tick([0.,64.,0.],1.62,63.,true,false,300.);
        assert_eq!(sky.flocks.len(),2); assert_eq!(sky.thermals.len(),1);
        sky.configure(Options { raptors:false, ..Options::default() });
        sky.tick([0.,64.,0.],1.62,63.,true,false,300.);
        assert!(sky.thermals.iter().all(|t|t.departure.is_some()));
        assert!(sky.flocks.iter().all(|f|f.departure.is_none()));
        for _ in 0..120 { sky.tick([0.,64.,0.],1.62,63.,true,false,300.); }
        assert!(sky.thermals.is_empty());
        sky.configure(Options { flocks:false, geese:false, raptors:false, ..Options::default() });
        sky.tick([0.,64.,0.],1.62,63.,true,false,300.);
        assert!(sky.flocks.iter().all(|f|f.departure.is_some()));
        for _ in 0..120 { sky.tick([0.,64.,0.],1.62,63.,true,false,300.); }
        assert_eq!(sky.birds().count(),0);
    }
    #[test]
    fn raptors_circle_with_bounded_population_and_depart_in_rain() {
        let mut sky=Sky::new(17); sky.raptor_cooldown=1;
        sky.tick([0.,64.,0.],1.62,63.,true,false,300.);
        assert_eq!(sky.thermals.len(),1); assert!((1..=4).contains(&sky.thermals[0].birds.len()));
        let before=sky.thermals[0].birds[0].position;
        for _ in 0..210 { sky.tick([0.,64.,0.],1.62,63.,true,false,300.); }
        let after=sky.thermals[0].birds[0].position; assert_ne!(before,after);
        assert!(sky.birds().any(|b|b.species==Species::Raptor && b.bank.abs()==24.));
        sky.tick([0.,64.,0.],1.62,63.,true,true,300.); assert!(sky.thermals[0].departure.is_some());
        for _ in 0..120 { sky.tick([0.,64.,0.],1.62,63.,true,true,300.); }
        assert!(sky.thermals.is_empty());
    }
    #[test]
    fn flocks_are_bounded_and_do_not_spawn_in_bad_weather() {
        let mut sky = Sky::new(1);
        for _ in 0..3000 {
            sky.tick([0., 80., 0.], 1.62, 63., true, true, 800.);
        }
        assert_eq!(sky.birds().count(), 0);
        for _ in 0..3000 {
            sky.tick([0., 80., 0.], 1.62, 63., true, false, 800.);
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
    fn parrots_spawn_as_one_flock_and_scatter_when_disabled() {
        let mut sky=Sky::new(21); sky.cooldown=[500,1400,1];
        sky.tick([0.,80.,0.],1.62,63.,true,false,300.);
        let flock=sky.flocks.iter().find(|f| f.species==Species::Parrot).unwrap();
        assert!((3..=14).contains(&flock.birds.len()));
        assert!(flock.birds.iter().all(|b| b.variant==flock.birds[0].variant));
        assert!(sky.birds().any(|b|b.species==Species::Parrot));
        sky.configure(Options { parrots:false, ..Options::default() });
        sky.tick([0.,80.,0.],1.62,63.,true,false,300.);
        assert!(sky.flocks.iter().find(|f|f.species==Species::Parrot).unwrap().departure.is_some());
        for _ in 0..120 { sky.tick([0.,80.,0.],1.62,63.,true,false,300.); }
        assert!(!sky.flocks.iter().any(|f|f.species==Species::Parrot));
    }
    #[test]
    fn density_zero_prevents_new_flocks() {
        let mut sky = Sky::new(1);
        sky.configure(Options {
            density: 0.,
            ..Options::default()
        });
        for _ in 0..4000 {
            sky.tick([0., 80., 0.], 1.62, 63., true, false, 800.);
        }
        assert_eq!(sky.birds().count(), 0);
    }
    #[test]
    fn height_and_size_apply_to_new_flocks() {
        let mut sky = Sky::new(1);
        sky.configure(Options {
            height: 200.,
            size: 6.,
            ..Options::default()
        });
        while sky.flocks.is_empty() {
            sky.tick([0., 80., 0.], 1.62, 63., true, false, 800.);
        }
        let flock = &sky.flocks[0];
        assert!(flock.center[1] >= 280.);
        assert!(flock.birds.iter().all(|b| b.span >= 2.7));
    }
    #[test]
    fn clearance_respects_body_and_eye_height() {
        assert_eq!(
            keep_clear([10., 70., 0.], [0., 64., 0.], 1.62),
            [10., 70., 0.]
        );
        assert_eq!(
            keep_clear([1., 65., 0.], [0., 64., 0.], 1.62),
            [4., 65., 0.]
        );
        assert_eq!(
            keep_clear([0., 65., 0.], [0., 64., 0.], 1.62),
            [0., 69., 0.]
        );
        assert_eq!(
            keep_clear([0., 68., 0.], [0., 64., 0.], 1.62),
            [0., 69.62, 0.]
        );
    }
    #[test]
    fn flight_exposes_previous_tick_for_render_interpolation() {
        let mut sky = Sky::new(5);
        for _ in 0..1500 {
            sky.tick([0., 80., 0.], 1.62, 63., true, false, 200.);
        }
        let before = sky.birds().next().unwrap();
        sky.tick([0., 80., 0.], 1.62, 63., true, false, 200.);
        let after = sky.birds().next().unwrap();
        for i in 0..3 {
            assert!((before.position[i] - after.previous[i]).abs() < 1e-9);
        }
    }
    #[test]
    fn rain_scatters_then_shrinks_birds_without_abrupt_removal() {
        let mut sky = Sky::new(1);
        while !sky.flocks.iter().any(|f| f.age > 200) {
            sky.tick([0., 80., 0.], 1.62, 63., true, false, 800.);
        }
        sky.flocks.retain(|f| f.age > 200);
        let before: Vec<_> = sky.birds().collect();
        sky.tick([0., 80., 0.], 1.62, 63., true, true, 800.);
        let start: Vec<_> = sky.birds().collect();
        assert_eq!(before.len(), start.len());
        assert!(sky.flocks.iter().all(|f| f.departure.is_some()));
        for _ in 0..80 {
            sky.tick([0., 80., 0.], 1.62, 63., true, true, 800.);
        }
        let fading: Vec<_> = sky.birds().collect();
        assert_eq!(start.len(), fading.len());
        assert!(
            fading
                .iter()
                .zip(&start)
                .all(|(a, b)| a.span < b.span && a.position != b.position)
        );
        for _ in 0..40 {
            sky.tick([0., 80., 0.], 1.62, 63., true, true, 800.);
        }
        assert_eq!(sky.birds().count(), 0);
    }
    #[test]
    fn night_does_not_remove_existing_clear_weather_flocks() {
        let mut sky = Sky::new(1);
        while !sky.flocks.iter().any(|f| f.age > 200) {
            sky.tick([0., 80., 0.], 1.62, 63., true, false, 800.);
        }
        sky.tick([0., 80., 0.], 1.62, 63., false, false, 800.);
        assert!(sky.flocks.iter().all(|f| f.departure.is_none()));
    }
    #[test]
    fn birds_move_and_remain_finite() {
        let mut sky = Sky::new(5);
        for _ in 0..1500 {
            sky.tick([0., 80., 0.], 1.62, 63., true, false, 200.);
        }
        let before = sky.birds().next().unwrap();
        sky.tick([0., 80., 0.], 1.62, 63., true, false, 200.);
        let after = sky.birds().next().unwrap();
        assert_ne!(before.position, after.position);
        assert!(after.position.iter().all(|n| n.is_finite()));
    }
}
