use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::for_mirrodin;
use cantrip_mechanics::statics::{have_vigilance, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        for_mirrodin::TRIGGER,
        equip(mana("{3}{W}"), "Equip {3}{W}"),
    ],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 1>, "Equipped creature gets +2/+1."),
        static_ability(Layer::Ability, attached_object, have_vigilance, "Equipped creature has vigilance."),
    ],
    ..oracle::MIRRAN_BARDICHE
};

pub static EXTRA: &[&CardDef] = &[&for_mirrodin::REBEL];
