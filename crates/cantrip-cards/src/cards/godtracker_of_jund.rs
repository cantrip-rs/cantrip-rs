use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with power 5 or greater enters, you may put a +1/+1 counter on this creature." It is a trigger on
/// entering (CR 603.6a) for a creature you control with power 5 or more, read as it enters. The counter is optional, chosen as the
/// ability resolves (CR 608.2d), so declining leaves Godtracker as it was. Counters are CR 122.1.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::creature_you_control_with_power_at_least_enters::<5>),
        effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
        "Whenever a creature you control with power 5 or greater enters, you may put a +1/+1 counter on this creature.",
    )],
    ..oracle::GODTRACKER_OF_JUND
};
