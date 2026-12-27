use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equip_quality};
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::{lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        equip_quality(mana("{1}"), &[target(targets::creature_of_subtype_you_control::<{ lands::sub(Subtype::Human) }>)], "Equip Human {1}"),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<2, 1>, "Equipped creature gets +2/+1.")],
    ..oracle::D_NEDAIN_BLADE
};
