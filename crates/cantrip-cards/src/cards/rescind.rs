use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Return target permanent to its owner's hand. (CR 400.3, 608.2b)
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    spell: spell(&[targets::PERMANENT], effects::return_first_target_to_hand),
    ..oracle::RESCIND
};
