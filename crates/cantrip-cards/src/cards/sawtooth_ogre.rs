use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Deal 1 damage to that creature at end of combat" (CR 603.7c): sets up the card's delayed ability 0 about the creature the trigger
    // is about, so the damage is dealt at the end of combat.
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::blocks_or_becomes_blocked),
        |g, item| {
            delayed::at_end_of_combat(g, item, 0, item.subject);
            Ok(())
        },
        "Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to that creature at end of combat.",
    )],
    delayed: &[delayed_trigger(
        effects::damage_that_creature::<1>,
        "This creature deals 1 damage to that creature at end of combat.",
    )],
    ..oracle::SAWTOOTH_OGRE
};
