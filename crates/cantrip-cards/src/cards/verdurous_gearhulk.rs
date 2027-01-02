use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, distribute four +1/+1 counters among any number of target creatures you control" (CR 601.2d,
/// 122.1): any number of targets, each takes at least one counter (as Picnic Ruiner's Stolen Goodies, of three).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::distribute_plus_one_counters,
        "When this creature enters, distribute four +1/+1 counters among any number of target creatures you control.",
    )
    .targets(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::CREATURE_YOU_CONTROL }])
    .divide(Divide { total: 4, reads: None })],
    ..oracle::VERDUROUS_GEARHULK
};
