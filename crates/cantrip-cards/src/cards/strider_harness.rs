use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_haste, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, attached_object, have_haste, "Equipped creature gets +1/+1 and has haste."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1 and has haste.").continues(),
    ],
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    ..oracle::STRIDER_HARNESS
};
