use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_first_strike, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, attached_object, have_first_strike, "Equipped creature gets +1/+0 and has first strike."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Equipped creature gets +1/+0 and has first strike.").continues(),
    ],
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    ..oracle::VIRIDIAN_CLAW
};
