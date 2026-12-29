use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Stowage \u{2014} Whenever this Vehicle attacks, put two +1/+1 counters on another target attacking creature" (CR 603.2, 122.1).
/// Crew 2 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::put_counters_on_target::<{ CounterKind::PlusOne as usize }, 2>,
            "Stowage \u{2014} Whenever this Vehicle attacks, put two +1/+1 counters on another target attacking creature.",
        )
        .targets(&[targets::ANOTHER_ATTACKING_CREATURE]),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::GOLIATH_TRUCK
};
