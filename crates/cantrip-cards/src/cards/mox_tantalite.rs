use cantrip_api::*;
use cantrip_mechanics::suspend;
use cantrip_oracle as oracle;

/// "{T}: Add one mana of any color." It has no mana cost, so its only cast is suspend 3 for {0} (CR 702.62a), and the free
/// cast at the last upkeep.
pub static CARD: CardDef = CardDef {
    abilities: &[
        suspend::ability(mana("{0}"), "Suspend 3\u{2014}{0}"),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    suspend: Some(SuspendDef { count: 3, cost: mana("{0}") }),
    ..oracle::MOX_TANTALITE
};
