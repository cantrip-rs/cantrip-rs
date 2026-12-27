use cantrip_api::*;
use cantrip_mechanics::{effects, targets, you_have_threshold};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{R}").and(TAP),
            effects::damage_first_target::<1>,
            "{1}{R}, {T}: This creature deals 1 damage to any target.",
        )
        .targets(&[targets::ANY]),
        ability(
            cost("{2}{R}").and(TAP),
            effects::damage_first_target::<2>,
            "Threshold \u{2014} {2}{R}, {T}: This creature deals 2 damage to any target. Activate only if there are seven or more cards in your graveyard.",
        )
        .targets(&[targets::ANY])
        .condition(you_have_threshold),
    ],
    ..oracle::CHAINFLINGER
};
