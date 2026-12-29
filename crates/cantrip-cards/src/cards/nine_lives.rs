use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If a source would deal damage to you" (CR 615.1): any source, whoever controls it, combat damage or not.
fn damage_to_you(_: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    d.target == Target::Player(asker.controller)
}

/// "... and put an incarnation counter on this enchantment" (CR 615.5): one for each source that would deal damage at the same time
/// (the rulings), each of which is one `Replaced`.
fn an_incarnation_counter_for_each_source(_: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    vec![Together::PutCounters { on: asker.source, kind: CounterKind::Incarnation, count: damage.len() as u32 }]
}

/// "When there are nine or more incarnation counters on this enchantment" (CR 603.8): a state trigger, true of this enchantment.
fn nine_or_more_incarnation_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::Incarnation) >= 9
}

/// "... exile it." (CR 701.13a): only the enchantment that triggered it is exiled.
fn exile_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.exile_all(&[item.object]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        state_triggered(
            nine_or_more_incarnation_counters,
            exile_it,
            "When there are nine or more incarnation counters on this enchantment, exile it.",
        ),
        triggered(triggers::THIS_LEAVES, effects::you_lose_the_game, "When this enchantment leaves the battlefield, you lose the game."),
    ],
    preventions: &[PreventionDef {
        hint: "prevents the damage, and puts an incarnation counter on this enchantment",
        applies: damage_to_you,
        amount: PreventionAmount::AllOfEachSource,
        then: Some(an_incarnation_counter_for_each_source),
    }],
    ..oracle::NINE_LIVES
};
