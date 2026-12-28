use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{self, plus_pt};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{R}").and(SACRIFICE_THIS), effects::damage_first_target::<3>, "{2}{R}, Sacrifice this Equipment: It deals 3 damage to any target.")
            .targets(&[targets::ANY]),
        equip(mana("{1}"), "Equip {1}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_trample, "Equipped creature gets +1/+0 and has trample."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Equipped creature gets +1/+0 and has trample.").continues(),
    ],
    ..oracle::LIGHTNING_SPEAR
};
