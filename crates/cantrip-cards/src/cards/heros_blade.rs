use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, may_attach_to_it};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::LEGENDARY_CREATURE_YOU_CONTROL_ENTERS,
            may_attach_to_it,
            "Whenever a legendary creature you control enters, you may attach this Equipment to it.",
        ),
        equip(mana("{4}"), "Equip {4}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, cantrip_mechanics::statics::plus_pt::<3, 2>, "Equipped creature gets +3/+2.")],
    ..oracle::HEROS_BLADE
};
