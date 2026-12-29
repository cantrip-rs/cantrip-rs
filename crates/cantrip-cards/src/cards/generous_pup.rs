use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more +1/+1 counters are put on this creature, put a +1/+1 counter on each other creature you control. This
/// ability triggers only once each turn." (CR 122.6, 603.2c): one trigger per event however many counters, one counter each on
/// the others as it resolves (the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::PLUS_ONE_COUNTERS_PUT_ON_THIS,
        effects::plus_one_counter_on_each_other_creature_you_control,
        "Whenever one or more +1/+1 counters are put on this creature, put a +1/+1 counter on each other creature you control. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::GENEROUS_PUP
};
