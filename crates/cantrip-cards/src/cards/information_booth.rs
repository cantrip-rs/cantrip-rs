use cantrip_api::*;
use cantrip_mechanics::{attractions, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(effects::draw_a_card, "Visit — Draw a card.")],
    ..oracle::INFORMATION_BOOTH
};
