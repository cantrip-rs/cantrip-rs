use cantrip_api::*;
use cantrip_mechanics::{library, morph, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{6}{R}{R}")), "Morph {6}{R}{R}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        library::may_search_for_a_dragon_card_to_hand,
        "When this creature is turned face up, you may search your library for a Dragon card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::IMPERIAL_HELLKITE
};
