use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, put a +1/+1 counter on each creature you control with a +1/+1 counter on it." (CR 603.6a, 608.2h):
/// the creatures that have one as the ability resolves, all at once.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::plus_one_counter_on_each_creature_you_control_with_one,
        "When this creature enters, put a +1/+1 counter on each creature you control with a +1/+1 counter on it.",
    )],
    ..oracle::PATRON_OF_THE_VALIANT
};
