use cantrip_api::*;
use cantrip_mechanics::{combat, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, combat::reveal_creature_onto_battlefield_attacking, "Whenever Raph & Mikey attack, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield tapped and attacking and the rest on the bottom of your library in a random order.")],
    ..oracle::RAPH_MIKEY_TROUBLEMAKERS
};
