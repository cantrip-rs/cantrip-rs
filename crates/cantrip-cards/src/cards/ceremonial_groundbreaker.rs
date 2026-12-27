use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equip_quality};
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{have_trample, plus_pt};
use cantrip_mechanics::targets::creature_of_subtype_you_control;
use cantrip_oracle as oracle;

/// Equipment. "Equipped creature gets +2/+1 and has trample." Trample is a Layer::Ability static on the attached creature; the
/// +2/+1 is a PtModify static that follows it. "Equip Citizen {1}" (CR 702.6c) targets only a Citizen you control; "Equip {3}"
/// (CR 702.6a) targets any creature you control.
pub static CARD: CardDef = CardDef {
    abilities: &[
        equip_quality(mana("{1}"), &[target(creature_of_subtype_you_control::<{ lands::sub(Subtype::Citizen) }>)], "Equip Citizen {1}"),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_trample, "Equipped creature gets +2/+1 and has trample."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 1>, "Equipped creature gets +2/+1 and has trample.").continues(),
    ],
    ..oracle::CEREMONIAL_GROUNDBREAKER
};
