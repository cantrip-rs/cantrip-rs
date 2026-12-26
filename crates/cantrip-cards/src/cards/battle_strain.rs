use cantrip_api::*;
use cantrip_mechanics::{effects::ping_subject_controller, triggers::a_creature_blocks};
use cantrip_oracle as oracle;

// Same text as Heat of Battle: the blocker is the subject, so the ping reaches its controller (CR 603.2, 120.3).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, a_creature_blocks),
        ping_subject_controller::<1>,
        "Whenever a creature blocks, this enchantment deals 1 damage to that creature's controller.",
    )],
    ..oracle::BATTLE_STRAIN
};
