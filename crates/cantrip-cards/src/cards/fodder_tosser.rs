use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP.and(discard_cards(1)), effects::damage_first_target::<2>, "{T}, Discard a card: This artifact deals 2 damage to target player or planeswalker.")
        .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    ..oracle::FODDER_TOSSER
};
