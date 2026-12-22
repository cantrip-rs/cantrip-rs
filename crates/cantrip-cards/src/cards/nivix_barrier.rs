use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_creature_gets::<-4, 0>,
        "When this creature enters, target attacking creature gets -4/-0 until end of turn.",
    )
    .targets(&[targets::ATTACKING_CREATURE])],
    ..oracle::NIVIX_BARRIER
};
