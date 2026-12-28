use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equip_quality};
use cantrip_mechanics::{lands, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Equip Hero" (CR 702.6a): a Hero creature you control, "Hero" read through this card's words (CR 612.2).
        equip_quality(mana("{3}"), &[target(targets::creature_of_subtype_you_control::<{ lands::sub(Subtype::Hero) }>)], "Equip Hero {3}"),
        equip(mana("{6}"), "Equip {6}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_flying, "Equipped creature has base power and toughness 9/9 and has flying."),
        // The base power and toughness are set in layer 7b (CR 613.4b), so any +X/+X still applies on top.
        static_ability(Layer::PtSet, attached_object, statics::base_pt::<9, 9>, "Equipped creature has base power and toughness 9/9 and has flying.").continues(),
    ],
    ..oracle::HULKBUSTER_ARMOR
};
