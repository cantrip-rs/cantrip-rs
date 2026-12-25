use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{R}, {T}"),
            effects::first_target_cant_block_this_turn,
            "{R}, {T}: Target creature can't block this turn.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            cost("{G}, {T}"),
            effects::target_creature_blocks_this_turn_if_able,
            "{G}, {T}: Target creature blocks this turn if able.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::NACATL_HUNT_PRIDE
};
