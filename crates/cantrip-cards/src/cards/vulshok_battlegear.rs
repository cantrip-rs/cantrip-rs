use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<3, 3>, "Equipped creature gets +3/+3."),
    ],
    abilities: &[
        equip(mana("{3}"), "Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)"),
    ],
    ..oracle::VULSHOK_BATTLEGEAR
};
