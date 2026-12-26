use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Exile target card from a graveyard. (CR 701.13a, 115.1)
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{B}"), "Cycling {B} ({B}, Discard this card: Draw a card.)")],
    spell: spell(&[targets::CARD_IN_A_GRAVEYARD], effects::exile_first_target),
    ..oracle::FADE_FROM_MEMORY
};
