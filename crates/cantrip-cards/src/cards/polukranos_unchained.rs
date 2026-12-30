use cantrip_api::*;
use cantrip_mechanics::{escape, fight, prevention, targets};
use cantrip_oracle as oracle;

/// "Polukranos enters with six +1/+1 counters on it. It escapes with twelve +1/+1 counters on it instead." (CR 614.1c,
/// 702.138b): twelve if it escaped, else six.
fn six_counters_or_twelve_if_escaped(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let counters = if escape::escaped(g, entering.object) { 12 } else { 6 };
    entering.counters[CounterKind::PlusOne as usize] += counters;
    Ok(())
}

/// "If damage would be dealt to Polukranos while it has a +1/+1 counter on it" (CR 615.1): damage of an amount above zero to
/// it, while it has a +1/+1 counter on it.
fn damage_to_it_while_it_has_a_counter(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Object(id) if id == asker.source) && d.amount > 0 && q.obj(asker.source).counters(CounterKind::PlusOne) > 0
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{B}{G}"), fight::this_fights_first_target, "{1}{B}{G}: Polukranos fights another target creature.")
        .targets(&[targets::OTHER_CREATURE])],
    preventions: &[PreventionDef {
        hint: "prevents the damage, and removes that many +1/+1 counters",
        applies: damage_to_it_while_it_has_a_counter,
        amount: PreventionAmount::All,
        then: Some(prevention::remove_that_many_plus_one_counters_from_this),
    }],
    ways: &[escape::way(mana("{4}{B}{G}"), 6, "Escape—{4}{B}{G}, Exile six other cards from your graveyard")],
    enters: Some(six_counters_or_twelve_if_escaped),
    ..oracle::POLUKRANOS_UNCHAINED
};
