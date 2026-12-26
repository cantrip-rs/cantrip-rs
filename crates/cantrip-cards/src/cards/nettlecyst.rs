use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        LIVING_WEAPON,
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, statics::plus_one_plus_one_per_artifact_and_or_enchantment_you_control, "Equipped creature gets +1/+1 for each artifact and/or enchantment you control.")],
    ..oracle::NETTLECYST
};


pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
