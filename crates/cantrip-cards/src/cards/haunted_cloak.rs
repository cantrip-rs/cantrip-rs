use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::have_vigilance_trample_and_haste;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        have_vigilance_trample_and_haste,
        "Equipped creature has vigilance, trample, and haste.",
    )],
    ..oracle::HAUNTED_CLOAK
};
