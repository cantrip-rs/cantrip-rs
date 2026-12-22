use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_mechanics::statics::{have_flying, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[LIVING_WEAPON, equip(mana("{6}"), "Equip {6}")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2."),
        static_ability(Layer::Ability, attached_object, have_flying, "Equipped creature has flying."),
    ],
    ..oracle::SKINWING
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
