use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::attach::equip;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attached_object, cantrip_mechanics::statics::plus_pt::<4, 0>, "Equipped creature gets +4/+0."),
    ],
    abilities: &[
        equip(mana("{5}"), "Equip {5} ({5}: Attach to target creature you control. Equip only as a sorcery.)"),
    ],
    ..oracle::GREATAXE
};
