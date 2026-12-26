use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Flying is a core keyword. "Heroic" (CR 603.2, 601.2c): "Whenever you cast a spell that targets this creature, scry 1."
/// (CR 701.22a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        effects::scry_one,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, scry 1.",
    )],
    ..oracle::CHORUS_OF_THE_TIDES
};
