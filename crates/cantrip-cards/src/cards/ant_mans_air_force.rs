use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::target_creature_gets::<-1, 0>,
        "Whenever this creature attacks, up to one target creature gets -1/-0 until end of turn.",
    )
    .targets(&[up_to_one(targets::CREATURE.filter)])],
    ..oracle::ANT_MANS_AIR_FORCE
};
