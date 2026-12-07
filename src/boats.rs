//! Living Horizon's stable wire numbers for boats and rafts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kind {
    pub wood: &'static str,
    pub chest: bool,
}
const WOODS: [&str; 10] = [
    "oak", "spruce", "birch", "jungle", "acacia", "cherry", "dark_oak", "pale_oak", "mangrove",
    "bamboo",
];
impl Kind {
    /// Numbers 32–51 are appended after the living-mob kinds in MobKinds.
    pub fn from_wire(n: i16) -> Option<Self> {
        let i = usize::try_from(n.checked_sub(32)?).ok()?;
        let wood = *WOODS.get(i % 10)?;
        (i < 20).then_some(Self {
            wood,
            chest: i >= 10,
        })
    }
    pub fn entity_id(self) -> String {
        let suffix = if self.wood == "bamboo" {
            "raft"
        } else {
            "boat"
        };
        let chest = if self.chest { "chest_" } else { "" };
        format!("minecraft:{}_{chest}{suffix}", self.wood)
    }
    pub fn from_entity_id(id: &str) -> Option<Self> {
        (32..52)
            .filter_map(Self::from_wire)
            .find(|kind| kind.entity_id() == id)
    }
}
/// Record a rider's actual seat in mount-local coordinates, including either boat seat.
pub fn seat_offset(rider: [f64; 3], mount: [f64; 3], yaw: f32) -> [f64; 3] {
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    let dx = rider[0] - mount[0];
    let dz = rider[2] - mount[2];
    [
        dx * cos + dz * sin,
        rider[1] - mount[1],
        -dx * sin + dz * cos,
    ]
}

/// Recover the mount position from a rider's feet and the mount-local seat offset.
pub fn mount_position(rider: [f64; 3], seat: [f64; 3], yaw: f32) -> [f64; 3] {
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    let x = seat[0] * cos - seat[2] * sin;
    let z = seat[2] * cos + seat[0] * sin;
    [rider[0] - x, rider[1] - seat[1], rider[2] - z]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn observed_seats_round_trip_for_both_sides_and_headings() {
        let mount = [12.5, 65.25, -9.5];
        for yaw in [0., 37., 90., 180., -120.] {
            for rider in [[12.2, 65.9, -9.4], [12.8, 65.9, -9.6]] {
                let offset = seat_offset(rider, mount, yaw);
                let restored = mount_position(rider, offset, yaw);
                for axis in 0..3 {
                    assert!((restored[axis] - mount[axis]).abs() < 1e-10);
                }
            }
        }
    }
    #[test]
    fn mount_position_uses_the_rotated_seat() {
        assert_eq!(
            mount_position([10., 20., 30.], [1., 2., 3.], 0.),
            [9., 18., 27.]
        );
        let p = mount_position([10., 20., 30.], [1., 2., 3.], 90.);
        assert!((p[0] - 13.).abs() < 1e-10);
        assert!((p[1] - 18.).abs() < 1e-10);
        assert!((p[2] - 29.).abs() < 1e-10);
    }
    #[test]
    fn wire_numbers_and_saved_ids_are_stable() {
        assert_eq!(
            Kind::from_wire(32).unwrap().entity_id(),
            "minecraft:oak_boat"
        );
        assert_eq!(
            Kind::from_wire(41).unwrap().entity_id(),
            "minecraft:bamboo_raft"
        );
        assert_eq!(
            Kind::from_wire(42).unwrap().entity_id(),
            "minecraft:oak_chest_boat"
        );
        assert_eq!(
            Kind::from_wire(51).unwrap().entity_id(),
            "minecraft:bamboo_chest_raft"
        );
        for n in 32..52 {
            let k = Kind::from_wire(n).unwrap();
            assert_eq!(Kind::from_entity_id(&k.entity_id()), Some(k));
        }
        assert!(Kind::from_wire(31).is_none());
        assert!(Kind::from_wire(52).is_none());
        assert!(Kind::from_entity_id("minecraft:stone_boat").is_none());
    }
}
