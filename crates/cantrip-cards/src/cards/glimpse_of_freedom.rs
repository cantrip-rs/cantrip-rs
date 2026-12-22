use cantrip_api::*;
use cantrip_mechanics::{effects, escape};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| effects::draw(g, item, 1)),
    ways: &[escape::way(mana("{2}{U}"), 5, "Escape—{2}{U}, Exile five other cards from your graveyard")],
    ..oracle::GLIMPSE_OF_FREEDOM
};
