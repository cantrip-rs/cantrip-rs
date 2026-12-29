use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, put a +1/+1 counter on each creature you control with a +1/+1 counter on it." It is an
/// enters-the-battlefield trigger (CR 603.6a). Which creatures have a +1/+1 counter (CR 122.1) is judged as it resolves (CR 608.2h),
/// and the Clone is one of them if something has put one on it by then. Slurrk, All-Ingesting uses the same helper for its death
/// trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::plus_one_counter_on_each_creature_you_control_with_one,
        "When this creature enters, put a +1/+1 counter on each creature you control with a +1/+1 counter on it.",
    )],
    ..oracle::TWISTED_SPIDER_CLONE
};
