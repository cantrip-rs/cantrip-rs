use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you gain life, untap this creature" (CR 603.2, 701.26b): the trigger's ability untaps its source as it resolves.
pub static CARD: CardDef = CardDef {
    // "This creature doesn't untap during your untap step." (CR 502.3)
    keywords: Keywords::of(&[Keyword::DoesNotUntap]),
    abilities: &[triggered(triggers::YOU_GAIN_LIFE, effects::untap_self, "Whenever you gain life, untap this creature.")],
    ..oracle::FAMISHED_PALADIN
};
