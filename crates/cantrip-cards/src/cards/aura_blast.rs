use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target enchantment. Draw a card." (CR 701.8a, 121.1, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ENCHANTMENT], effects::destroy_first_target_and_draw_a_card),
    ..oracle::AURA_BLAST
};
