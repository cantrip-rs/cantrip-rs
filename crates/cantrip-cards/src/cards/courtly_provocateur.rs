use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, combat::target_creature_attacks_this_turn_if_able, "{T}: Target creature attacks this turn if able.")
            .targets(&[targets::CREATURE]),
        ability(TAP, effects::target_creature_blocks_this_turn_if_able, "{T}: Target creature blocks this turn if able.")
            .targets(&[targets::CREATURE]),
    ],
    lasting_rules: &[combat::MUST_ATTACK_THIS_TURN],
    ..oracle::COURTLY_PROVOCATEUR
};
