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
#[cfg(test)]
mod tests {
    use super::*;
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
