use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_flying_and_haste, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_flying_and_haste, "Equipped creature gets +1/+1 and has flying and haste."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1 and has flying and haste.").continues(),
    ],
    ..oracle::EXPERIMENTAL_ARMOR
};
