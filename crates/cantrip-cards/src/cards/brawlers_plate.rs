use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_trample, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{4}"), "Equip {4}")],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_trample, "Equipped creature gets +2/+2 and has trample."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2 and has trample.").continues(),
    ],
    ..oracle::BRAWLERS_PLATE
};
