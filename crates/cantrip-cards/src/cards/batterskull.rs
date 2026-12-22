use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{have_vigilance_and_lifelink, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        LIVING_WEAPON,
        equip(mana("{5}"), "Equip {5}"),
        // It may be activated at any time (CR 602.1); returning it to hand is its only effect (CR 400.7).
        ability(cost("{3}"), effects::return_this_to_hand, "{3}: Return this Equipment to its owner's hand."),
    ],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<4, 4>, "Equipped creature gets +4/+4."),
        static_ability(Layer::Ability, attached_object, have_vigilance_and_lifelink, "Equipped creature has vigilance and lifelink."),
    ],
    ..oracle::BATTERSKULL
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
