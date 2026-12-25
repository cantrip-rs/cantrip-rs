use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_DEALS_DAMAGE_TO_YOU,
        effects::destroy_subject,
        "Whenever a creature deals damage to you, destroy it.",
    )],
    ..oracle::NO_MERCY
};
