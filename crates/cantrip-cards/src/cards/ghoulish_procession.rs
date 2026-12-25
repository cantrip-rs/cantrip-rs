use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 2/2 black Zombie creature token with decayed (CR 111.4, 702.147a): `tokens::ZOMBIE` with that keyword. Ghoulish Procession
/// makes it.
pub static ZOMBIE_DECAYED: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Decayed]),
    text: "Decayed (This creature can't block. When it attacks, sacrifice it at end of combat.)",
    ..tokens::ZOMBIE
};

/// "Create a 2/2 black Zombie creature token with decayed." (CR 111.1)
fn create_a_decayed_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ZOMBIE_DECAYED, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::a_nontoken_creature_dies),
        create_a_decayed_zombie,
        "Whenever one or more nontoken creatures die, create a 2/2 black Zombie creature token with decayed. This ability triggers only once each turn. (A creature with decayed can't block. When it attacks, sacrifice it at end of combat.)",
    )
    .once_per_batch()
    .triggers_each_turn(1)],
    ..oracle::GHOULISH_PROCESSION
};

pub static EXTRA: &[&CardDef] = &[&ZOMBIE_DECAYED];
