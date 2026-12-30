use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "When this creature dies, you draw a card and you lose 1 life." (CR 603.6c, 121.1, 119.3): the dies trigger looks back at
    // the creature as it last existed on the battlefield; the draw and the life loss are the controller's.
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::draw_a_card_and_lose_1_life,
        "When this creature dies, you draw a card and you lose 1 life.",
    )],
    ..oracle::NOVICE_OCCULTIST
};
