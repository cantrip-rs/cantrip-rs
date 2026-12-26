use cantrip_api::*;
use cantrip_mechanics::{exile_subject_until_leaves, history, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_DEALS_COMBAT_DAMAGE_TO_YOU,
        exile_subject_until_leaves,
        "Whenever a creature deals combat damage to you, if Hixus entered this turn, exile that creature until Hixus leaves the battlefield. (That creature returns under its owner's control.)",
    )
    .condition(|q, asker| history::entered_this_turn(q.history(), asker.source))],
    ..oracle::HIXUS_PRISON_WARDEN
};
