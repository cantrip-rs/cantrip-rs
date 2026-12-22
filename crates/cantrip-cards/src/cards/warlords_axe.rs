use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<3, 1>, "Equipped creature gets +3/+1."),
    ],
    abilities: &[
        equip(mana("{4}"), "Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)"),
    ],
    ..oracle::WARLORDS_AXE
};
