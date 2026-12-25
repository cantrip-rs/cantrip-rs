use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{W}").and(TAP), effects::tap_targets, "{1}{W}, {T}: Tap target creature with power 4 or greater.")
            .targets(&[targets::CREATURE_WITH_POWER_4_OR_GREATER]),
        ability(
            cost("{4}{B}").and(TAP),
            effects::damage_first_target::<2>,
            "{4}{B}, {T}: This creature deals 2 damage to target opponent or planeswalker.",
        )
        .targets(&[targets::OPPONENT_OR_PLANESWALKER]),
    ],
    ..oracle::SYNDICATE_GUILDMAGE
};
