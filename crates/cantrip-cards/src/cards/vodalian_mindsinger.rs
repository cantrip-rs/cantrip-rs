use cantrip_api::*;
use cantrip_mechanics::{effects, kicker as kicked, targets, triggers};
use cantrip_oracle as oracle;

/// "This creature enters with two +1/+1 counters on it for each time it was kicked" (CR 702.33d, 614.1c): two for one kicker, four for
/// both. One put onto the battlefield without being cast was never kicked.
fn two_counters_for_each_kick(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[CounterKind::PlusOne as usize] += 2 * g.obj(entering.object).kicked as i32;
    Ok(())
}

/// "Target creature with power less than this creature's power" (CR 115.1, 208.1, 608.2b): strictly less, as the target is chosen and
/// again as the ability resolves, against this creature's last known power if it has left (CR 608.2h).
fn creature_with_lesser_power(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).power.is_some_and(|power| power < targets::power_or_last_known(q, asker.source)))
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{1}{R}")),
    optional_cost: Some(kicked::and_or(cost("{1}{G}"))),
    labels: &["Cast without its {1}{G} kicker", "Kicker {1}{G}: enters with two more +1/+1 counters"],
    enters: Some(two_counters_for_each_kick),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_control_of_target_while_you_control_source,
        "When this creature enters, gain control of target creature with power less than this creature's power for as long as you control this creature.",
    )
    .targets(&[target(creature_with_lesser_power)])],
    ..oracle::VODALIAN_MINDSINGER
};
