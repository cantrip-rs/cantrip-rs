use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}"),
            effects::target_creature_blocks_this_creature_this_turn_if_able,
            "{1}: Target artifact creature blocks this creature this turn if able.",
        )
        .targets(&[targets::ARTIFACT_CREATURE]),
        ability(
            cost("{1}"),
            combat::target_creature_cant_block_this_creature_this_turn,
            "{1}: Target artifact creature can't block this creature this turn.",
        )
        .targets(&[targets::ARTIFACT_CREATURE]),
    ],
    ..oracle::AURIOK_SIEGE_SLED
};
