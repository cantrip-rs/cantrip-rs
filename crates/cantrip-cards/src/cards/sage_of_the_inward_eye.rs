use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::NONCREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast a noncreature spell, creatures you control gain lifelink until end of turn" (CR 603.2, 611.2c, 702.15):
/// the shared "creatures you control gain" effect, as Deafening Clarion's mode prints it. Flying is on the JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        NONCREATURE_SPELL_YOU_CAST,
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Lifelink]).0 }>,
        "Whenever you cast a noncreature spell, creatures you control gain lifelink until end of turn.",
    )],
    ..oracle::SAGE_OF_THE_INWARD_EYE
};
