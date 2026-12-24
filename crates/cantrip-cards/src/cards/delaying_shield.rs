use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_oracle as oracle;

const PAY_TO_AVOID_LOSING_LIFE: Question = Question::new("LoseLife", "pay {cost} to avoid losing 1 life?", "", "Pay {cost}", "Don't pay");

/// "If damage would be dealt to you" (CR 614.1a): damage of any source, combat or not, that would be dealt to the controller.
/// Damage to a creature or a planeswalker they control is not damage to them.
fn dealt_to_you(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.target == Target::Player(asker.controller))
}

/// The damage is not dealt at all (CR 614.6): no damage, no lifelink, no damage trigger. It is replaced, not prevented, so it stays
/// replaced when it could not be prevented (the ruling of 2004-10-04).
fn damage_is_not_dealt(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.amount = 0;
    }
}

/// "... put that many delay counters on this enchantment instead": as many delay counters on this enchantment as the damage was,
/// all of the damage dealt to you at one time, from however many sources, put at once (CR 614.1a, 122.1). Counters on the
/// enchantment, not on the player.
fn put_that_many_delay_counters_on_this(_: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    let count = damage.iter().map(|r| if let Proposal::Damage(d) = r.before { d.amount } else { 0 }).sum();
    vec![Together::PutCounters { on: asker.source, kind: CounterKind::Delay, count }]
}

/// "At the beginning of your upkeep, remove all delay counters from this enchantment. For each delay counter removed this way, you
/// lose 1 life unless you pay {1}{W}" (CR 503.1a, 122.1, 118.12a, 119.3): the controller removes every delay counter, then decides
/// for each one removed whether to pay {1}{W}; each unpaid one costs 1 life. Asked once per counter (no bulk answer), and if the
/// controller can't pay, the life is lost. Nothing is removed, and so
/// nothing is lost, when there are none or the enchantment has left the battlefield.
fn remove_all_delay_counters_and_lose_1_life_unless_paid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let there = g.state().obj(item.object).counters(CounterKind::Delay);
    let removed = g.remove_counters(item.object, CounterKind::Delay, there);
    for _ in 0..removed {
        if !g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{W}"), &PAY_TO_AVOID_LOSING_LIFE)? {
            g.lose_life(item.controller, 1);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        remove_all_delay_counters_and_lose_1_life_unless_paid,
        "At the beginning of your upkeep, remove all delay counters from this enchantment. For each delay counter removed this way, you lose 1 life unless you pay {1}{W}.",
    )],
    replacements: &[replacement(
        ReplacementKind::Damage,
        dealt_to_you,
        damage_is_not_dealt,
        "puts that many delay counters on this enchantment instead",
    )
    .then(put_that_many_delay_counters_on_this)],
    ..oracle::DELAYING_SHIELD
};
