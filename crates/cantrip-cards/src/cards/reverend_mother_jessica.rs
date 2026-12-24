use cantrip_api::*;
use cantrip_mechanics::targets::{self, filters};
use cantrip_mechanics::{goad, triggers};
use cantrip_oracle as oracle;

/// The slot for one opponent of "for each opponent, tap up to one target creature that player controls with lesser power" (CR
/// 601.2c, 115.1): a creature that opponent controls with power less than this creature's power as the ability resolves (the
/// comparison Mentor makes, `targets::power_or_last_known`, CR 113.7a).
fn creature_the_slots_opponent_controls_with_lesser_power(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    targets::controlled_by_slot_opponent(q, id)
        && filters::creature(q, asker, id)
        && q.chars(id).power.is_some_and(|p| p < targets::power_or_last_known(q, asker.source))
}

const FOR_EACH_OPPONENT: TargetSpec = target(creature_the_slots_opponent_controls_with_lesser_power)
    .between(0, TargetSpec::EACH_OPPONENT)
    .labelled("Creature {player} controls with lesser power than Reverend Mother Jessica");

pub static CARD: CardDef = CardDef {
    // "Prowess, prowess": each instance triggers separately (CR 702.108b).
    abilities: &[
        triggers::PROWESS,
        triggers::PROWESS,
        triggered(
            triggers::THIS_ATTACKS,
            goad::tap_and_goad_targets,
            "Whenever Reverend Mother Jessica attacks, for each opponent, tap up to one target creature that player controls with lesser power and goad it. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)",
        )
        .targets(&[FOR_EACH_OPPONENT]),
    ],
    ..oracle::REVEREND_MOTHER_JESSICA
};
