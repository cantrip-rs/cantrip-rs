use cantrip_api::*;
use cantrip_mechanics::{rampage, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_BLOCKED, triggers::creature_you_control_becomes_blocked),
        rampage::becomes_blocked_gets_for_each_blocker::<3, 3>,
        "Whenever a creature you control becomes blocked, it gets +3/+3 until end of turn for each creature blocking it.",
    )],
    ..oracle::GENERAL_MARHAULT_ELSDRAGON
};
