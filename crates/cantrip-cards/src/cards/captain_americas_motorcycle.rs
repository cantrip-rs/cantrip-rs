use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this Vehicle enters, target creature or Vehicle gets +2/+0 until end of turn" (CR 603.6a, 611.2). Flash is the printed
/// keyword. Crew 1 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::target_creature_gets::<2, 0>,
            "When this Vehicle enters, target creature or Vehicle gets +2/+0 until end of turn.",
        )
        .targets(&[targets::CREATURE_OR_VEHICLE]),
        crew(1, "Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::CAPTAIN_AMERICAS_MOTORCYCLE
};
