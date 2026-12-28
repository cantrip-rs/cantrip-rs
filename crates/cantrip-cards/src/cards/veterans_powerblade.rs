use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equip_quality};
use cantrip_mechanics::{lands, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Equip Soldier {W}" (CR 702.6a): a Soldier creature you control, "Soldier" read through this card's words (CR 612.2).
        equip_quality(mana("{W}"), &[target(targets::creature_of_subtype_you_control::<{ lands::sub(Subtype::Soldier) }>)], "Equip Soldier {W}"),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 0>, "Equipped creature gets +2/+0.")],
    ..oracle::VETERANS_POWERBLADE
};
