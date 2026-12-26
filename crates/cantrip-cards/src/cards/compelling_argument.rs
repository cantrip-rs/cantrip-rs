use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

/// Target player mills five cards. (CR 701.17a)
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{U}"), "Cycling {U} ({U}, Discard this card: Draw a card.)")],
    spell: spell(&[targets::PLAYER], |g, item| library::each_target_player_mills(g, item, 5)),
    ..oracle::COMPELLING_ARGUMENT
};
