use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_mechanics::statics::{have_reach, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[LIVING_WEAPON, equip(mana("{4}"), "Equip {4}")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 4>, "Equipped creature gets +2/+4."),
        static_ability(Layer::Ability, attached_object, have_reach, "Equipped creature has reach."),
    ],
    ..oracle::STRANDWALKER
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
