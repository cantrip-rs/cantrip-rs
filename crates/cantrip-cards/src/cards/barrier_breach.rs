use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Exile up to three target enchantments. (CR 701.13a, 608.2b)
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    spell: spell(&[targets::ENCHANTMENT.between(0, 3)], effects::exile_targets),
    ..oracle::BARRIER_BREACH
};
