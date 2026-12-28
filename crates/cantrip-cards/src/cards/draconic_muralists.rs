use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        library::may_search_for_a_dragon_card_to_hand,
        "When this creature dies, you may search your library for a Dragon card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::DRACONIC_MURALISTS
};
