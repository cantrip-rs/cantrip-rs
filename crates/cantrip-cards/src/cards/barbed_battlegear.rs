use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<4, -1>, "Equipped creature gets +4/-1."),
    ],
    abilities: &[
        equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::BARBED_BATTLEGEAR
};
