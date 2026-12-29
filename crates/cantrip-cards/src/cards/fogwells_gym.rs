use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "{T}: Add {R}. This land deals 1 damage to you." "{2}{R}, {T}, Discard a card: Draw a card."
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::R).by(mana::add_and_hurt::<{ Mana::R as u8 }, 1, 1>), "{T}: Add {R}. This land deals 1 damage to you."),
        ability(cost("{2}{R}").and(TAP).and(discard_cards(1)), effects::draw_a_card, "{2}{R}, {T}, Discard a card: Draw a card."),
    ],
    ..oracle::FOGWELLS_GYM
};
