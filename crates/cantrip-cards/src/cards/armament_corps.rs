use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::distribute_plus_one_counters,
        "When this creature enters, distribute two +1/+1 counters among one or two target creatures you control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL.between(1, 2)])
    .divide(Divide { total: 2, reads: None })],
    ..oracle::ARMAMENT_CORPS
};
