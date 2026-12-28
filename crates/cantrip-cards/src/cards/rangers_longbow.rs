use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_reach, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, attached_object, have_reach, "Equipped creature gets +2/+1 and has reach."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 1>, "Equipped creature gets +2/+1 and has reach.").continues(),
    ],
    abilities: &[equip(mana("{3}"), "Equip {3}")],
    ..oracle::RANGERS_LONGBOW
};
