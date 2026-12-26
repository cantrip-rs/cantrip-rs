use cantrip_api::*;
use cantrip_mechanics::{morph, suspend, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{U}")), "Morph {U}")],
    abilities: &[modal_triggered(
        triggers::THIS_TURNED_FACE_UP,
        &suspend::REMOVE_OR_PUT_TWO_TIME_COUNTERS,
        "When this creature is turned face up, choose one \u{2014}\n\u{2022} Remove two time counters from target permanent or suspended card.\n\u{2022} Put two time counters on target permanent with a time counter on it or suspended card.",
    )],
    ..oracle::TIMEBENDER
};
