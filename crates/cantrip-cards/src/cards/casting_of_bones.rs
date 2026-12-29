use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ATTACHED_CREATURE_DIES,
        effects::draw_n_then_discard_one_of_them::<3>,
        "When enchanted creature dies, draw three cards, then discard one of them.",
    )],
    ..oracle::CASTING_OF_BONES
};
