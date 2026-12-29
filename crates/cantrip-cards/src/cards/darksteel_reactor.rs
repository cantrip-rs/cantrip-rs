use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this artifact has twenty or more charge counters on it": a state trigger (CR 603.8), with no intervening "if".
fn twenty_or_more_charge_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::Charge) >= 20
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Charge as usize }>,
            "At the beginning of your upkeep, you may put a charge counter on this artifact.",
        ),
        state_triggered(twenty_or_more_charge_counters, effects::you_win_the_game, "When this artifact has twenty or more charge counters on it, you win the game."),
    ],
    ..oracle::DARKSTEEL_REACTOR
};
