use cantrip_api::*;
use cantrip_mechanics::suspend;
use cantrip_oracle as oracle;

/// "{T}: Add {C}{C}." It has no mana cost, so its only cast is suspend 3 for {1} (CR 702.62a), and the free cast at the last
/// upkeep.
pub static CARD: CardDef = CardDef {
    abilities: &[
        suspend::ability(mana("{1}"), "Suspend 3\u{2014}{1}"),
        mana_ability(TAP, add_n(Mana::C, 2), "{T}: Add {C}{C}."),
    ],
    suspend: Some(SuspendDef { count: 3, cost: mana("{1}") }),
    ..oracle::SOL_TALISMAN
};
