use cantrip_api::*;
use cantrip_mechanics::{exchange, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature with power less than or equal to that creature's power an opponent controls", "that creature" being the first target.
fn opponents_creature_of_no_greater_power(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_AN_OPPONENT_CONTROLS.filter)(q, asker, t)
        && matches!((t, q.chosen_targets().first()), (Target::Object(theirs), Some(&Target::Object(yours))) if q.chars(theirs).power <= q.chars(yours).power)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exchange::may_exchange_control_of_two_targets,
        "When this creature enters, you may exchange control of target creature you control and target creature with power less than or equal to that creature's power an opponent controls.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL, target(opponents_creature_of_no_greater_power)])],
    ..oracle::SPAWNBROKER
};
