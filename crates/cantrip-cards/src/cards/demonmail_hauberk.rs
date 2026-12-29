use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip_cost};
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip_cost(sacrifice(1, targets::filters::creature), "Equip\u{2014}Sacrifice a creature.")],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<4, 2>, "Equipped creature gets +4/+2.")],
    ..oracle::DEMONMAIL_HAUBERK
};
