use cantrip_api::*;
use cantrip_mechanics::{effects, evolve, targets};
use cantrip_oracle as oracle;

/// "Target creature with power less than or equal to the number of +1/+1 counters removed this way" (CR 107.3a, 115.1): the number is
/// announced before the target is chosen (CR 601.2b-c) and read again as the ability resolves (CR 608.2b).
fn power_within_counters_removed(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let within = |id: ObjectId| q.announced_x().is_none_or(|removed| q.chars(id).power.is_some_and(|power| power <= removed as i32));
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if within(id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        evolve::EVOLVE,
        ability(
            TAP.and(remove_one_or_more_counters(CounterKind::PlusOne)),
            effects::gain_control_of_target,
            "{T}, Remove one or more +1/+1 counters from this creature: Gain control of target creature with power less than or equal to the number of +1/+1 counters removed this way.",
        )
        .targets(&[target(power_within_counters_removed)])
        .targets_after_x(),
    ],
    ..oracle::SIMIC_MANIPULATOR
};
