use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control attacks alone, it gains lifelink until end of turn" (CR 702.15a, 611.2a): the shared
/// subject grant, on the creature the trigger is about. Rafiq of the Many prints the same shape with double strike.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::EXALTED,
        triggered(
            triggers::CREATURE_YOU_CONTROL_ATTACKS_ALONE,
            effects::subject_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Lifelink]).0 }>,
            "Whenever a creature you control attacks alone, it gains lifelink until end of turn.",
        ),
    ],
    ..oracle::BATTLEGRACE_ANGEL
};
