use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Trample is a core keyword. "Whenever you cast a spell that targets this creature, draw a card." (CR 603.2, 601.2c, 121.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        |g, item| effects::draw(g, item, 1),
        "Whenever you cast a spell that targets this creature, draw a card.",
    )],
    ..oracle::GNARLBACK_RHINO
};
