use cantrip_api::*;
use cantrip_mechanics::{delayed, morph, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a creature, destroy that creature at end of combat" (CR 510.2, 511.2).
/// Morph {1}{G}{G} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{G}{G}")), "Morph {1}{G}{G}")],
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
        delayed::destroy_that_creature_at_end_of_combat,
        "Whenever this creature deals combat damage to a creature, destroy that creature at end of combat.",
    )],
    delayed: &[delayed::DESTROY_THAT_CREATURE_AT_END_OF_COMBAT],
    ..oracle::SERPENTINE_BASILISK
};
