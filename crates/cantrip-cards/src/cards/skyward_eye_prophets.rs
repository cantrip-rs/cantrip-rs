use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        library::reveal_top_land_onto_battlefield_else_hand,
        "{T}: Reveal the top card of your library. If it's a land card, put it onto the battlefield. Otherwise, put it into your hand.",
    )],
    ..oracle::SKYWARD_EYE_PROPHETS
};
