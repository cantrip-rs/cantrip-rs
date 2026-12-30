use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this Vehicle attacks, it gets +1/+1 and gains trample until end of turn" (CR 611.2): the pump and the trample
/// last until end of turn. Crew 2 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::this_gets_and_gains_trample::<1, 1>,
            "Whenever this Vehicle attacks, it gets +1/+1 and gains trample until end of turn.",
        ),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::RENEGADE_FREIGHTER
};
