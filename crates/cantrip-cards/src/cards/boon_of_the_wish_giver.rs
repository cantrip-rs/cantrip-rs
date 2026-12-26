use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Draw four cards. (CR 121.1)
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{1}"), "Cycling {1} ({1}, Discard this card: Draw a card.)")],
    spell: spell(&[], |g, item| effects::draw(g, item, 4)),
    ..oracle::BOON_OF_THE_WISH_GIVER
};
