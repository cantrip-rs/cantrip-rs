use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this Vehicle attacks, put a +1/+1 counter on it" (CR 603.2, 122.1): trample comes from the printed keyword.
/// Crew 1 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, effects::plus_one_counter_on_this, "Whenever this Vehicle attacks, put a +1/+1 counter on it."),
        crew(1, "Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::UNTETHERED_EXPRESS
};
