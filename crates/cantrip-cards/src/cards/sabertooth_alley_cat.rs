use cantrip_api::*;
use cantrip_mechanics::combat;
use cantrip_mechanics::statics::{attacks_each_combat_if_able, itself};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}"),
        combat::this_gets_its_block_rule_this_turn,
        "{1}{R}: Creatures without defender can't block this creature this turn.",
    )],
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able.")],
    lasting_block_rules: &[combat::EXCEPT_BY_DEFENDER],
    ..oracle::SABERTOOTH_ALLEY_CAT
};
