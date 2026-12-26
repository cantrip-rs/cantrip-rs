use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(TAP).and(discard_cards(1)), regenerate::target_effect, "{1}, {T}, Discard a card: Regenerate target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::MEDICINE_BAG
};
