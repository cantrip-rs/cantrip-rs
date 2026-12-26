use cantrip_api::*;
use cantrip_mechanics::{bloodthirst::bloodthirst, combat, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        bloodthirst::<1>(),
        ability(cost("{2}{R}"), combat::target_creature_cant_block_this_creature_this_turn, "{2}{R}: Target creature can't block this creature this turn.").targets(&[targets::CREATURE]),
        ability(cost("{2}{G}"), effects::target_creature_blocks_this_creature_this_turn_if_able, "{2}{G}: Target creature blocks this creature this turn if able.").targets(&[targets::CREATURE]),
    ],
    ..oracle::BURNING_TREE_BLOODSCALE
};
