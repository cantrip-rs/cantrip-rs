use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::a_nontoken_creature_dies),
        tokens::create_a_decayed_zombie,
        "Whenever one or more nontoken creatures die, create a 2/2 black Zombie creature token with decayed. This ability triggers only once each turn. (A creature with decayed can't block. When it attacks, sacrifice it at end of combat.)",
    )
    .once_per_batch()
    .triggers_each_turn(1)],
    ..oracle::GHOULISH_PROCESSION
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_DECAYED];
