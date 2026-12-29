use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equip_quality};
use cantrip_mechanics::statics::{have_vigilance_and_trample, plus_pt};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Equip creature token" (CR 702.6a): a creature token you control, the token-ness of the target read from the object (CR 111.1).
        equip_quality(mana("{1}"), &[targets::CREATURE_TOKEN_YOU_CONTROL], "Equip creature token {1}"),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_vigilance_and_trample, "Equipped creature gets +1/+1 and has vigilance and trample."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1 and has vigilance and trample.").continues(),
    ],
    ..oracle::TEAM_PENNANT
};
