use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 1>, "Equipped creature gets +2/+1."),
    ],
    abilities: &[
        equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::TRUSTY_MACHETE
};
