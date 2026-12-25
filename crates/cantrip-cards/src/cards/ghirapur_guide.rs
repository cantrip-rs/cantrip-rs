use cantrip_api::*;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{G}"),
        combat::target_creature_gets_its_block_rule_this_turn,
        "{2}{G}: Target creature you control can't be blocked by creatures with power 2 or less this turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    lasting_block_rules: &[combat::NO_POWER_TWO_OR_LESS_BLOCKERS],
    ..oracle::GHIRAPUR_GUIDE
};
