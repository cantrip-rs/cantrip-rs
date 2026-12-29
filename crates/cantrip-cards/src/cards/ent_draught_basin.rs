use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with power X" (CR 107.3a, 115.1): judged against the X announced for the ability, so the target is chosen after X
/// (`targets_after_x`), and again as the ability resolves (CR 608.2b), when a creature whose power has changed is no longer a legal target.
fn creature_with_power_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.announced_x().is_none_or(|x| q.chars(id).power.is_some_and(|power| i64::from(power) == i64::from(x))))
}

const TARGET: TargetSpec = target(creature_with_power_x);

/// "{X}, {T}: Put a +1/+1 counter on target creature with power X. Activate only as a sorcery." (CR 602.5d, 107.3a, 601.2b-c).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}").and(TAP), effects::plus_one_counter_on_target, "{X}, {T}: Put a +1/+1 counter on target creature with power X. Activate only as a sorcery.")
        .targets(&[TARGET])
        .targets_after_x()
        .sorcery_speed()],
    ..oracle::ENT_DRAUGHT_BASIN
};
