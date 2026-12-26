use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control attacks alone, it gains double strike until end of turn" (CR 702.4a, 611.2a): the shared
/// subject grant, on the creature the trigger is about. Battlegrace Angel prints the same shape with lifelink.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::EXALTED,
        triggered(
            triggers::CREATURE_YOU_CONTROL_ATTACKS_ALONE,
            effects::subject_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::DoubleStrike]).0 }>,
            "Whenever a creature you control attacks alone, it gains double strike until end of turn.",
        ),
    ],
    ..oracle::RAFIQ_OF_THE_MANY
};
