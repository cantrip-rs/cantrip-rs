use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::delayed;
use cantrip_mechanics::statics::{have_infect, plus_pt};
use cantrip_mechanics::triggers::THIS_BECOMES_UNATTACHED;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_BECOMES_UNATTACHED, delayed::sacrifice_subject, "Whenever this Equipment becomes unattached from a permanent, sacrifice that permanent."),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_infect, "Equipped creature gets +2/+2 and has infect."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2 and has infect.").continues(),
    ],
    ..oracle::GRAFTED_EXOSKELETON
};
