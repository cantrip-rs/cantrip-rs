use cantrip_api::*;
use cantrip_mechanics::{suspend, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        modal_triggered(
            THIS_ENTERS,
            &suspend::REMOVE_OR_PUT_TWO_TIME_COUNTERS,
            "When this creature enters, choose one \u{2014}\n\u{2022} Remove two time counters from target permanent or suspended card.\n\u{2022} Put two time counters on target permanent with a time counter on it or suspended card.",
        ),
        suspend::ability(mana("{R}"), "Suspend 4\u{2014}{R}"),
    ],
    suspend: Some(SuspendDef { count: 4, cost: mana("{R}") }),
    ..oracle::SHIVAN_SAND_MAGE
};
