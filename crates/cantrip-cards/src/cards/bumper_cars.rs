use cantrip_api::*;
use cantrip_mechanics::{attractions, combat, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(combat::target_creature_must_be_blocked_this_turn, "Visit — Target creature must be blocked this turn if able.")
        .targets(&[targets::CREATURE])],
    lasting_rules: &[combat::MUST_BE_BLOCKED_THIS_TURN],
    ..oracle::BUMPER_CARS
};
