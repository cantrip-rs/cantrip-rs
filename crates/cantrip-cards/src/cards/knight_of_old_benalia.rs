use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        suspend::ability(mana("{W}"), "Suspend 5\u{2014}{W}"),
        triggered(
            triggers::THIS_ENTERS,
            effects::other_creatures_you_control_get::<1, 1>,
            "When this creature enters, other creatures you control get +1/+1 until end of turn.",
        ),
    ],
    suspend: Some(SuspendDef { count: 5, cost: mana("{W}") }),
    ..oracle::KNIGHT_OF_OLD_BENALIA
};
