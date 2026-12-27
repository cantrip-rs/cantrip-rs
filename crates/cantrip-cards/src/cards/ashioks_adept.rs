use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, each opponent discards a card." (CR 603.2, 601.2c, 701.9a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        effects::each_opponent_discards_a_card,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, each opponent discards a card.",
    )],
    ..oracle::ASHIOKS_ADEPT
};
