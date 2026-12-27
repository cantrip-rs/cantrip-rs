use cantrip_api::*;
use cantrip_mechanics::attach::{attach_to_target_and_untap_it, attached_object, equip};
use cantrip_mechanics::statics::{have_reach, plus_pt};
use cantrip_mechanics::{targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            attach_to_target_and_untap_it,
            "When this Equipment enters, attach it to target creature you control. Untap that creature.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_reach, "Equipped creature gets +1/+2 and has reach."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 2>, "Equipped creature gets +1/+2 and has reach.").continues(),
    ],
    ..oracle::GALADHRIM_BOW
};
