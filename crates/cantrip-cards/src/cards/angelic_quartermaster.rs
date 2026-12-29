use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, put a +1/+1 counter on each of up to two other target creatures." The targets are any other
/// creatures, whoever controls them (CR 115.1, 601.2c), and the Quartermaster itself is never one of them. A target that is
/// gone when the ability resolves gets nothing (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::plus_one_counter_on_each_target,
        "When this creature enters, put a +1/+1 counter on each of up to two other target creatures.",
    )
    .targets(&[targets::OTHER_CREATURE.between(0, 2)])],
    ..oracle::ANGELIC_QUARTERMASTER
};
