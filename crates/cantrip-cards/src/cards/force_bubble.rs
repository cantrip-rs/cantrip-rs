use cantrip_api::*;
use cantrip_mechanics::replacements::damage_is_not_dealt;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If damage would be dealt to you" (CR 614.1a): damage of any source, combat or not, dealt to the enchantment's controller.
fn dealt_to_you(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.target == Target::Player(asker.controller))
}

/// "... put that many depletion counters on this enchantment": as many as the damage would have dealt, every part of it at once
/// (CR 614.6, 122.1). The `then` of the replacement, told the damage as it was before it was replaced.
fn put_that_many_depletion_counters_on_this(_: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    let count = damage.iter().map(|r| if let Proposal::Damage(d) = r.before { d.amount } else { 0 }).sum();
    vec![Together::PutCounters { on: asker.source, kind: CounterKind::Depletion, count }]
}

/// "When there are four or more depletion counters on this enchantment, sacrifice it" (CR 603.8): a state trigger, true as soon
/// as there are four, read from the game state as the trigger is checked.
fn four_or_more_depletion_counters_on_this(q: &dyn Query, asker: &Asker) -> bool {
    q.state().obj(asker.source).counters(CounterKind::Depletion) >= 4
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        dealt_to_you,
        damage_is_not_dealt,
        "damage dealt to you is replaced by depletion counters on this enchantment",
    )
    .then(put_that_many_depletion_counters_on_this)],
    abilities: &[
        state_triggered(
            four_or_more_depletion_counters_on_this,
            effects::sacrifice_self,
            "When there are four or more depletion counters on this enchantment, sacrifice it.",
        ),
        triggered(
            triggers::EACH_END_STEP,
            effects::remove_all_counters_of_kind_from_this::<{ CounterKind::Depletion as usize }>,
            "At the beginning of each end step, remove all depletion counters from this enchantment.",
        ),
    ],
    ..oracle::FORCE_BUBBLE
};
