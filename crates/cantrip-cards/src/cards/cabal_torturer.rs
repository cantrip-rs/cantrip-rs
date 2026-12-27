use cantrip_api::*;
use cantrip_mechanics::{effects, targets, you_have_threshold};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{B}").and(TAP),
            effects::target_creature_gets::<-1, -1>,
            "{B}, {T}: Target creature gets -1/-1 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            cost("{3}{B}{B}").and(TAP),
            effects::target_creature_gets::<-2, -2>,
            "Threshold \u{2014} {3}{B}{B}, {T}: Target creature gets -2/-2 until end of turn. Activate only if there are seven or more cards in your graveyard.",
        )
        .targets(&[targets::CREATURE])
        .condition(you_have_threshold),
    ],
    ..oracle::CABAL_TORTURER
};
