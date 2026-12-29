use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::distribute_plus_one_counters,
        "When this creature enters, distribute three +1/+1 counters among one, two, or three target creatures.",
    )
    .targets(&[targets::CREATURE.between(1, 3)])
    .divide(Divide { total: 3, reads: None })],
    ..oracle::WURMSKIN_FORGER
};
