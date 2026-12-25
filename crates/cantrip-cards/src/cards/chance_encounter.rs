use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "if this enchantment has ten or more luck counters on it": an intervening "if", read as the upkeep begins and again as the
/// ability resolves (CR 603.4).
fn ten_luck(q: &dyn Query, asker: &Asker) -> bool {
    q.state().obj(asker.source).counters(CounterKind::Luck) >= 10
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(when_asked(EventMask::COIN_FLIPPED, triggers::you_win_a_flip), effects::counters_on_self::<{ CounterKind::Luck as usize }, 1>,
            "Whenever you win a coin flip, put a luck counter on this enchantment."),
        triggered(
            triggers::YOUR_UPKEEP,
            effects::you_win_the_game,
            "At the beginning of your upkeep, if this enchantment has ten or more luck counters on it, you win the game.",
        )
        .condition(ten_luck),
    ],
    ..oracle::CHANCE_ENCOUNTER
};
