use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, may_attach_to_it};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_you_control_with_mana_value_at_least::<5>),
            may_attach_to_it,
            "Whenever a creature you control with mana value 5 or greater enters, you may attach this Equipment to it.",
        ),
        equip(mana("{5}"), "Equip {5}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, cantrip_mechanics::statics::plus_pt::<4, 4>, "Equipped creature gets +4/+4.")],
    ..oracle::DOC_OCKS_TENTACLES
};
