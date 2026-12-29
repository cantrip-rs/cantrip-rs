use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}, Sacrifice another artifact or creature: Put a +1/+1 counter on this Vehicle" (CR 602.2, 701.21a, 122.1). Menace is the
/// printed keyword. Crew 1 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}").and(sacrifice(1, targets::filters::another_creature_or_artifact)),
            effects::plus_one_counter_on_this,
            "{1}, Sacrifice another artifact or creature: Put a +1/+1 counter on this Vehicle.",
        ),
        crew(1, "Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::DREADMOBILE
};
