use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, remove an omen counter from this enchantment. If there are no omen counters on this
/// enchantment, the player with the highest life total wins the game. If two or more players are tied for highest life total,
/// the game is a draw." (CR 104.2b, 104.4c): the counter comes off first, then the omen counters
/// left are counted; another kind of counter on it is no omen counter.
/// Among the players still in the game, the one with the most life wins, and a tie for the most is a draw (`has_most_life` judges
/// both: a player who has left is not "the player with the highest life total").
fn remove_an_omen_then_highest_life_wins_or_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::remove_a_counter_from_this::<{ CounterKind::Omen as usize }>(g, item)?;
    if g.obj(item.object).counters(CounterKind::Omen) > 0 {
        return Ok(());
    }
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let leaders: Vec<PlayerId> = players.into_iter().filter(|&p| triggers::has_most_life(g, p)).collect();
    match leaders.as_slice() {
        [winner] => g.win_game(*winner),
        [_, _, ..] => g.draw_game(),
        [] => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        remove_an_omen_then_highest_life_wins_or_draws,
        "At the beginning of your upkeep, remove an omen counter from this enchantment. If there are no omen counters on this enchantment, the player with the highest life total wins the game. If two or more players are tied for highest life total, the game is a draw.",
    )],
    // "This enchantment enters with seven omen counters on it." (CR 614.1c, 122.6).
    enters: Some(effects::enters_with_counters::<{ CounterKind::Omen as usize }, 7>),
    ..oracle::CELESTIAL_CONVERGENCE
};
