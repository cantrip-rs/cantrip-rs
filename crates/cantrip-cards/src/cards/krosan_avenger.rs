use cantrip_api::*;
use cantrip_mechanics::{regenerate, you_have_threshold};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{G}"), regenerate::this_effect, "Threshold \u{2014} {1}{G}: Regenerate this creature. Activate only if there are seven or more cards in your graveyard.")
        .condition(you_have_threshold)],
    ..oracle::KROSAN_AVENGER
};
