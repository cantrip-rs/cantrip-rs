use cantrip_api::*;
use cantrip_mechanics::{devoid, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        mana_ability(TAP, add_n(Mana::C, 2), "{T}: Add {C}{C}."),
        ability(cost("{3}{C}").and(TAP), effects::draw_a_card, "{3}{C}, {T}: Draw a card."),
    ],
    ..oracle::SNAPPING_VOIDCRAW
};
