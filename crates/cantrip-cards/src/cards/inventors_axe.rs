use cantrip_api::*;
use cantrip_mechanics::attach::{attach_to_target, attached_object, equip_cost};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, statics::plus_pt, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<2>, "When this Equipment enters, you get {E}{E} (two energy counters)."),
        triggered(THIS_ENTERS, attach_to_target, "When this Equipment enters, attach it to target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        equip_cost(Cost::pay_energy(2), "Equip\u{2014}Pay {E}{E}."),
    ],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0."),
    ],
    ..oracle::INVENTORS_AXE
};
