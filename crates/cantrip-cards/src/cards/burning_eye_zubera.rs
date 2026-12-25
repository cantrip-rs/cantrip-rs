use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        effects::damage_first_target::<3>,
        "When this creature dies, if 4 or more damage was dealt to it this turn, this creature deals 3 damage to any target.",
    )
    .targets(&[targets::ANY])
    .condition(history::this_was_dealt_at_least_this_turn::<4>)],
    ..oracle::BURNING_EYE_ZUBERA
};
