use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When you cast a spell, sacrifice this creature." (CR 603.2): any spell you cast, creature or not, while this is on the
/// battlefield. The trigger goes on the stack above the spell and resolves first (CR 603.3b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_CAST_A_SPELL, effects::sacrifice_self, "When you cast a spell, sacrifice this creature.")],
    ..oracle::ILLUSORY_DEMON
};
