use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature attacks you or a planeswalker you control, that creature's controller loses 1 life." Each attacking
/// creature is its own trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::creature_attacks_you_or_a_planeswalker_you_control),
        effects::subjects_controller_loses_life::<1>,
        "Whenever a creature attacks you or a planeswalker you control, that creature's controller loses 1 life.",
    )],
    ..oracle::BLOOD_RECKONING
};
