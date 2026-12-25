use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP.and(discard_cards(1)), effects::tap_targets, "{T}, Discard a card: Tap target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::STERN_CONSTABLE
};
