use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, this creature loses defender until end of turn." (CR 603.2, 611.2a, 702.3b):
/// the shared `effects::this_loses_until_end_of_turn` takes away defender from this creature as the trigger resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        effects::this_loses_until_end_of_turn::<{ Keywords::of(&[Keyword::Defender]).0 }>,
        "Landfall \u{2014} Whenever a land you control enters, this creature loses defender until end of turn.",
    )],
    ..oracle::SHOAL_SERPENT
};
