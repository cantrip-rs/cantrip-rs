use cantrip_api::*;
use cantrip_mechanics::{enduring, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
            triggers::subject_gets_and_gains_haste::<2, 0>,
            "Whenever another creature you control enters, it gets +2/+0 and gains haste until end of turn.",
        ),
        triggered(when(EventMask::ZONE_CHANGE, enduring::dies_as_a_creature), enduring::return_as_enchantment, "When Enduring Courage dies, if it was a creature, return it to the battlefield under its owner's control. It's an enchantment. (It's not a creature.)"),
    ],
    ..oracle::ENDURING_COURAGE
};
