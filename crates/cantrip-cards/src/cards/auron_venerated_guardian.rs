use cantrip_api::*;
use cantrip_mechanics::{exile_target_until_leaves_effect, targets, triggers};
use cantrip_oracle as oracle;

/// "Creature defending player controls with power less than Auron's power" (CR 508.5, 608.2h): strictly less, against Auron's power
/// now or as he last existed on the battlefield, judged as the target is chosen and again on resolution (CR 608.2b).
fn weaker_creature_defending_player_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_defending_player_controls(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).power.is_some_and(|p| p < targets::power_or_last_known(q, asker.source)))
}

/// "Put a +1/+1 counter on it. When you do, ..." (CR 603.12): the reflexive ability triggers only if the counter was put on. Its
/// subject is Auron, the attacker the defending player is read from.
fn put_a_counter_then_reflex(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.obj(item.object).counters(CounterKind::PlusOne);
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    if g.obj(item.object).counters(CounterKind::PlusOne) > before {
        let this = g.card_id(&CARD);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::Object(item.object));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        put_a_counter_then_reflex,
        "Shooting Star \u{2014} Whenever Auron attacks, put a +1/+1 counter on it. When you do, exile target creature defending player controls with power less than Auron's power until Auron leaves the battlefield.",
    )],
    delayed: &[delayed_trigger(
        exile_target_until_leaves_effect,
        "When you do, exile target creature defending player controls with power less than Auron's power until Auron leaves the battlefield.",
    )
    .targets(&[target(weaker_creature_defending_player_controls)])],
    ..oracle::AURON_VENERATED_GUARDIAN
};
