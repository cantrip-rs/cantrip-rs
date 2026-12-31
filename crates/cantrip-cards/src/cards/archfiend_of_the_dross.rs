use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, remove an oil counter from this creature. Then if it has no oil counters on it, you lose the
/// game." (CR 122.1, 104.3e, 608.2h): the counters are read after the removal, so none to remove loses too. A creature no longer
/// on the battlefield has none removed and is read as it last existed there (the ruling).
fn remove_oil_then_maybe_lose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.remove_counters(item.object, CounterKind::Oil, 1);
    g.end_sentence();
    if g.obj(item.object).counters(CounterKind::Oil) <= 0 {
        g.lose_game(item.controller);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Oil as usize }, 4>),
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            remove_oil_then_maybe_lose,
            "At the beginning of your upkeep, remove an oil counter from this creature. Then if it has no oil counters on it, you lose the game.",
        ),
        triggered(
            triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES,
            effects::that_player_loses_life::<2>,
            "Whenever a creature an opponent controls dies, its controller loses 2 life.",
        ),
    ],
    ..oracle::ARCHFIEND_OF_THE_DROSS
};
