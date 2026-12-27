use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets, untapped_white_creature_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::exile_first_target),
    ways: &[flashback::way(cost("{5}{W}"), "Flashback {5}{W}")],
    // "As an additional cost to cast this spell, tap three untapped white creatures you control.": the flashback pays it too (CR 702.34a).
    additional_cost: Some(Cost::tap_untapped(3, untapped_white_creature_you_control)),
    ..oracle::GAZE_OF_JUSTICE
};
