use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Draw two cards. (CR 121.1)
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{U}"), "Cycling {U} ({U}, Discard this card: Draw a card.)")],
    spell: spell(&[], |g, item| effects::draw(g, item, 2)),
    ..oracle::HIEROGLYPHIC_ILLUMINATION
};
