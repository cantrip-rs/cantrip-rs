use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::A_CREATURE_IS_DEALT_DAMAGE,
        effects::destroy_subject_no_regen,
        "Whenever a creature is dealt damage, destroy it. It can't be regenerated.",
    )],
    ..oracle::DEATH_PITS_OF_RATH
};
