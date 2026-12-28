use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Destroy up to one target artifact that player controls and put a +1/+1 counter on Wakka." (CR 115.1d, 608.2b): with a
/// target chosen that is illegal as this resolves the whole ability does nothing (the ruling); with none chosen Wakka still
/// gets the counter, if he is still on the battlefield.
fn destroy_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    effects::plus_one_counter_on_this(g, item)
}

/// "If a counter was put on Wakka this turn" (CR 603.4, 122.6): any counter, by anyone, on this object, asked of the turn's
/// history - the negation of "no counters of any kind have been put on it yet". Judged as the ability would trigger and again
/// as it resolves.
fn a_counter_was_put_on_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    !history::first_time_counters_put_on_this_turn(q.history(), asker.source, None)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            destroy_and_grow,
            "Whenever Wakka deals combat damage to a player, destroy up to one target artifact that player controls and put a +1/+1 counter on Wakka.",
        )
        .targets(&[up_to_one(targets::ARTIFACT_THAT_PLAYER_CONTROLS.filter)]),
        triggered(
            triggers::YOUR_END_STEP,
            effects::plus_one_counter_on_each_other_creature_you_control,
            "Blitzball Captain \u{2014} At the beginning of your end step, if a counter was put on Wakka this turn, put a +1/+1 counter on each other creature you control.",
        )
        .condition(a_counter_was_put_on_this_turn),
    ],
    ..oracle::WAKKA_DEVOTED_GUARDIAN
};
