use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_trample, plus_pt};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggers::CASCADE, equip(mana("{4}"), "Equip {4}")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<4, 0>, "Equipped creature gets +4/+0."),
        static_ability(Layer::Ability, attached_object, have_trample, "Equipped creature has trample."),
    ],
    ..oracle::METEORIC_MACE
};
