use cantrip_api::*;
use cantrip_mechanics::attach::{self, attached_object, equip};
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever a creature you control enters, you may attach this Equipment to it" (CR 603.6a, 701.3a): the creature that entered is
/// the trigger's subject, and this Equipment moves to it if the player accepts.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_you_control_enters),
            attach::may_attach_to_it,
            "Whenever a creature you control enters, you may attach this Equipment to it.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1.")],
    ..oracle::SAI_OF_THE_SHINOBI
};
