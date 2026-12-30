use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Rapid-fire Battle Cannon \u{2014} When this Vehicle enters, it deals 4 damage to each opponent" (CR 603.6a, 120.3): each
/// opponent takes 4 damage. Crew 1 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::damage_each_opponent_n::<4>,
            "Rapid-fire Battle Cannon \u{2014} When this Vehicle enters, it deals 4 damage to each opponent.",
        ),
        crew(1, "Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::KNIGHT_PALADIN
};
