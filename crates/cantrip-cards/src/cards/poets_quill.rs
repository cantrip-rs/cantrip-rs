use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::learn;
use cantrip_mechanics::statics::{have_lifelink, plus_pt};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, learn::learn, "When this Equipment enters, learn."),
        equip(mana("{1}{B}"), "Equip {1}{B}"),
    ],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1 and has lifelink."),
        static_ability(Layer::Ability, attached_object, have_lifelink, "Equipped creature gets +1/+1 and has lifelink."),
    ],
    ..oracle::POETS_QUILL
};
