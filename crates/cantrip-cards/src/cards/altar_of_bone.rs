use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], library::search_for_a_creature_card_to_hand),
    // Sacrifice exactly one creature as an additional cost (CR 118.8, 601.2h).
    additional_cost: Some(sacrifice(1, targets::filters::creature)),
    ..oracle::ALTAR_OF_BONE
};
