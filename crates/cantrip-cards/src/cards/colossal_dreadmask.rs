use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_mechanics::statics::{have_trample, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[LIVING_WEAPON, equip(mana("{3}{G}{G}"), "Equip {3}{G}{G}")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<6, 6>, "Equipped creature gets +6/+6."),
        static_ability(Layer::Ability, attached_object, have_trample, "Equipped creature has trample."),
    ],
    ..oracle::COLOSSAL_DREADMASK
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
