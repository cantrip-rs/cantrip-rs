use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::plus_one_plus_one_per_enchantment_you_control;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_one_plus_one_per_enchantment_you_control,
        "Equipped creature gets +1/+1 for each enchantment you control.",
    )],
    ..oracle::HELM_OF_THE_GODS
};
