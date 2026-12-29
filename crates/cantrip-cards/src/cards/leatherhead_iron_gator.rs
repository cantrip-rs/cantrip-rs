use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::two_plus_one_counters_on_each_creature_you_control,
        "Whenever Leatherhead attacks, put two +1/+1 counters on each creature you control.",
    )],
    ..oracle::LEATHERHEAD_IRON_GATOR
};
