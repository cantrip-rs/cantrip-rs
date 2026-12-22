use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_mechanics::statics::{have_vigilance_and_lifelink, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        LIVING_WEAPON,
        equip(mana("{5}"), "Equip {5}"),
    ],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1."),
        static_ability(Layer::Ability, attached_object, have_vigilance_and_lifelink, "Equipped creature has vigilance and lifelink."),
    ],
    ..oracle::BATTERBONE
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
