use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{G}"), effects::target_creature_blocks_this_creature_this_turn_if_able, "{G}: Target creature blocks this creature this turn if able.")
        .targets(&[targets::CREATURE])],
    ..oracle::RAMPANT_ELEPHANT
};
