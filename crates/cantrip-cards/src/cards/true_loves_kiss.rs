use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target artifact or enchantment. Draw a card." (CR 406.2, 121.1)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], effects::exile_first_target_then_draw_a_card),
    ..oracle::TRUE_LOVES_KISS
};
