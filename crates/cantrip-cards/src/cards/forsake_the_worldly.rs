use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Exile target artifact or enchantment. (CR 701.13a, 608.2b)
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], effects::exile_first_target),
    ..oracle::FORSAKE_THE_WORLDLY
};
