use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, you gain 2 life." (CR 603.2, 601.2c, 119.3).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        effects::gain_life_amount::<2>,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, you gain 2 life.",
    )],
    ..oracle::SETESSAN_BATTLE_PRIEST
};
