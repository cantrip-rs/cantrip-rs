use cantrip_api::*;
use cantrip_mechanics::{effects, targets, TAP_AN_UNTAPPED_CREATURE};
use cantrip_oracle as oracle;

/// "Tap an untapped creature you control: Target player mills a card." (CR 118.3, 602.2, 115.1, 701.17a): the cost taps an untapped
/// creature its controller controls (not the Koto itself, which is not a creature).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP_AN_UNTAPPED_CREATURE, effects::target_player_mills::<1>,
        "Tap an untapped creature you control: Target player mills a card.").targets(&[targets::PLAYER])],
    ..oracle::HAIR_STRUNG_KOTO
};
