use cantrip_api::*;
use cantrip_mechanics::attach::{attach_to_target, attached_object, equip};
use cantrip_mechanics::statics::{have_vigilance_and_trample, plus_pt};
use cantrip_mechanics::{targets, triggers::ATTACHED_CREATURE_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ATTACHED_CREATURE_DIES,
            attach_to_target,
            "Whenever equipped creature dies, attach this Equipment to target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_vigilance_and_trample, "Equipped creature gets +3/+0 and has vigilance and trample."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<3, 0>, "Equipped creature gets +3/+0 and has vigilance and trample.")
            .continues(),
    ],
    ..oracle::FOREBEARS_BLADE
};
