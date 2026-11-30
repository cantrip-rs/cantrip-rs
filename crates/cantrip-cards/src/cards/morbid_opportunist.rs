use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more other creatures die, draw a card. This ability triggers only once each turn." Any creature but this
/// one put into a graveyard from the battlefield, whoever controlled it (CR 700.4); one trigger for the creatures that die
/// together (CR 603.2c); this creature dying with them still sees them die (CR 603.10a); and the engine counts its
/// triggerings each turn, this object's own.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, triggers::another_creature_dies),
        |g, item| effects::draw(g, item, 1),
        "Whenever one or more other creatures die, draw a card. This ability triggers only once each turn.",
    )
    .once_per_batch()
    .triggers_each_turn(1)],
    ..oracle::MORBID_OPPORTUNIST
};
