use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{3}{B}").and(TAP),
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Swampwalk]).0 }>,
            "{3}{B}, {T}: Target creature gains swampwalk until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        ability(cost("{1}{B}"), regenerate::this_effect, "{1}{B}: Regenerate this creature."),
    ],
    ..oracle::RESTLESS_BONES
};
