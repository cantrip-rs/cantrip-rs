use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this Vehicle attacks, it deals 1 damage to any target" (CR 603.2, 120.3): the target is chosen as the ability goes on
/// the stack, any creature, player, planeswalker or battle. Crew 3 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::damage_first_target::<1>,
            "Whenever this Vehicle attacks, it deals 1 damage to any target.",
        )
        .targets(&[targets::ANY]),
        crew(3, "Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::BALLISTA_CHARGER
};
