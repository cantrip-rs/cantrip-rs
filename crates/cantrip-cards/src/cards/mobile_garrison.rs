use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this Vehicle attacks, untap another target artifact or creature you control" (CR 603.2, 701.26). Crew 2 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::untap_targets,
            "Whenever this Vehicle attacks, untap another target artifact or creature you control.",
        )
        .targets(&[targets::ANOTHER_ARTIFACT_OR_CREATURE_YOU_CONTROL]),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::MOBILE_GARRISON
};
