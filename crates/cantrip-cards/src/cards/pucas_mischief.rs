use cantrip_api::*;
use cantrip_mechanics::{exchange, targets, triggers};
use cantrip_oracle as oracle;

/// "Target nonland permanent an opponent controls with equal or lesser mana value" than the first target's (CR 202.3).
fn opponents_nonland_permanent_of_no_greater_mana_value(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS.filter)(q, asker, t)
        && matches!((t, q.chosen_targets().first()), (Target::Object(theirs), Some(&Target::Object(yours))) if q.mana_value(theirs) <= q.mana_value(yours))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        exchange::may_exchange_control_of_two_targets,
        "At the beginning of your upkeep, you may exchange control of target nonland permanent you control and target nonland permanent an opponent controls with equal or lesser mana value.",
    )
    .targets(&[targets::NONLAND_PERMANENT_YOU_CONTROL, target(opponents_nonland_permanent_of_no_greater_mana_value)])],
    ..oracle::PUCAS_MISCHIEF
};
