use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Exile target enchantment. (CR 701.13a, 608.2b)
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{3}"), "Cycling {3} ({3}, Discard this card: Draw a card.)")],
    spell: spell(&[targets::ENCHANTMENT], effects::exile_first_target),
    ..oracle::WIPE_CLEAN
};
