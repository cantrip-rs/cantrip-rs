use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{5}{R}").and(TAP),
            effects::damage_each_opponent_n::<3>,
            "{5}{R}, {T}: This creature deals 3 damage to each opponent.",
        ),
        ability(cost("{2}{W}").and(TAP), effects::tap_targets, "{2}{W}, {T}: Tap another target creature.")
            .targets(&[targets::OTHER_CREATURE]),
    ],
    ..oracle::LEGION_GUILDMAGE
};
