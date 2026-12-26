use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "if there are 100 or more tower counters on this enchantment": the intervening "if" of the upkeep trigger, read as it would
/// trigger and again as it resolves (CR 603.4).
fn one_hundred_tower_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.state().obj(asker.source).counters(CounterKind::Tower) >= 100
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{X}"), effects::x_counters_on_self::<{ CounterKind::Tower as usize }>, "{X}: Put X tower counters on this enchantment."),
        triggered(
            triggers::YOUR_UPKEEP,
            effects::you_win_the_game,
            "At the beginning of your upkeep, if there are 100 or more tower counters on this enchantment, you win the game.",
        )
        .condition(one_hundred_tower_counters),
    ],
    ..oracle::HELIX_PINNACLE
};
