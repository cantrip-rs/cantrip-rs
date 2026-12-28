use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LEGENDARY_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast a legendary spell, draw a card." A spell of any type with the supertype legendary (CR 205.4a); a land is
/// never cast (CR 305.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(LEGENDARY_SPELL_YOU_CAST, effects::draw_a_card, "Whenever you cast a legendary spell, draw a card.")],
    ..oracle::REKI_THE_HISTORY_OF_KAMIGAWA
};
