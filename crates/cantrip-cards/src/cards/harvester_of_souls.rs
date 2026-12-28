use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

// Deathtouch is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_nontoken_creature_dies),
        effects::may_draw_a_card,
        "Whenever another nontoken creature dies, you may draw a card.",
    )],
    ..oracle::HARVESTER_OF_SOULS
};
