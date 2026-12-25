use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_you_control,
        statics::plus_pt::<1, 1>,
        "Other creatures you control get +1/+1.",
    )],
    abilities: &[triggered(
        triggers::YOU_ATTACK,
        |g, item| effects::draw(g, item, 1),
        "Whenever you attack, draw a card.",
    )],
    ..oracle::BARD_HEIR_OF_GIRION
};
