use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_hexproof, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{3}"), "Equip {3}")],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_hexproof, "Equipped creature gets +1/+2 and has hexproof."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 2>, "Equipped creature gets +1/+2 and has hexproof.").continues(),
    ],
    ..oracle::MASK_OF_AVACYN
};
