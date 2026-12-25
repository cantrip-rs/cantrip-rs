use cantrip_api::*;
use cantrip_mechanics::{outside, select};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| outside::may_reveal_card_into_hand_and_exile_this(g, item, select::CREATURE_OR_LAND_CARD)),
    ..oracle::LIVING_WISH
};
