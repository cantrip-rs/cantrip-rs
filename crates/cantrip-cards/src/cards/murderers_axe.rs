use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip_cost};
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip_cost(discard_cards(1), "Equip\u{2014}Discard a card.")],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2.")],
    ..oracle::MURDERERS_AXE
};
