use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(TAP).and(discard_cards(1)),
        regenerate::target_effect,
        "{G}, {T}, Discard a card: Regenerate target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::RUSHWOOD_HERBALIST
};
