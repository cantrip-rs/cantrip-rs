use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::itself_during_your_turn, statics::have_first_strike, "During your turn, this creature has first strike.")],
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_DIES,
        effects::damage_first_target::<1>,
        "Whenever another creature dies, this creature deals 1 damage to target player or planeswalker.",
    )
    .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    ..oracle::SPITEFUL_PRANKSTER
};
