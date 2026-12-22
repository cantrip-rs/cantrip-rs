use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::attach::LIVING_WEAPON;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        LIVING_WEAPON,
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1."),
    ],
    ..oracle::FLAYER_HUSK
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
