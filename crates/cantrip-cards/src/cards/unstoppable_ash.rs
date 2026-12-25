use cantrip_api::*;
use cantrip_mechanics::{champion, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        champion::A_TREEFOLK_OR_WARRIOR,
        champion::WHEN_THIS_LEAVES,
        triggered(
            when_asked(EventMask::BECAME_BLOCKED, triggers::creature_you_control_becomes_blocked),
            triggers::subject_gets::<0, 5>,
            "Whenever a creature you control becomes blocked, it gets +0/+5 until end of turn.",
        ),
    ],
    ..oracle::UNSTOPPABLE_ASH
};
