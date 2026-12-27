use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::effects::tap_subject;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::triggers::THIS_BECOMES_ATTACHED_TO_A_CREATURE;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_BECOMES_ATTACHED_TO_A_CREATURE,
            tap_subject,
            "Whenever this Equipment becomes attached to a creature, tap that creature.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<4, 0>, "Equipped creature gets +4/+0.")],
    ..oracle::ENORMOUS_ENERGY_BLADE
};
