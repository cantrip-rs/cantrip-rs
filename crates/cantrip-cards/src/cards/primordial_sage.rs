use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::CREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell, you may draw a card." (CR 603.2, 121.3).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(CREATURE_SPELL_YOU_CAST, effects::may_draw_a_card, "Whenever you cast a creature spell, you may draw a card.")],
    ..oracle::PRIMORDIAL_SAGE
};
