use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL.between(0, 2)], delayed::each_target_gains_its_delayed_ability_until_end_of_turn),
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::draw_a_card,
        "Whenever this creature deals combat damage to a player, draw a card.",
    )],
    ..oracle::WARRIORS_LESSON
};
