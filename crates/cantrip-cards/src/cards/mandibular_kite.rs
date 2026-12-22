use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_mechanics::statics::{have_flying, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[LIVING_WEAPON, equip(mana("{3}{W}"), "Equip {3}{W}")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1."),
        static_ability(Layer::Ability, attached_object, have_flying, "Equipped creature has flying."),
    ],
    ..oracle::MANDIBULAR_KITE
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
