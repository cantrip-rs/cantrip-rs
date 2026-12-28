use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures you control gain intimidate until end of turn" (CR 611.2c, 702.13): the creatures its controller controls as it
/// resolves, and none that enters later.
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[],
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Intimidate]).0 }>,
    ),
    ..oracle::HIDEOUS_VISAGE
};
