use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_mechanics::statics::{have_haste, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[LIVING_WEAPON, equip(mana("{2}"), "Equip {2}")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<3, 1>, "Equipped creature gets +3/+1."),
        static_ability(Layer::Ability, attached_object, have_haste, "Equipped creature has haste."),
    ],
    ..oracle::NECROPOUNCER
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
