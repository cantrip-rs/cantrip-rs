use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Each player loses 1 life. Put a +1/+1 counter on this creature for each 1 life lost this way." (CR 119.3, 101.4, 608.2c):
/// all lose at once, you too; the counters are for the life actually lost.
fn each_player_loses_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let losses: Vec<(PlayerId, i32)> = g.state().apnap().map(|player| (player, 1)).collect();
    let lost = g.lose_life_together(&losses);
    g.end_sentence();
    g.add_counters(item.object, CounterKind::PlusOne, lost);
    Ok(())
}

/// "Whenever a player loses the game" (CR 104.3, 603.2): any player, however they lose.
fn a_player_loses_the_game(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    matches!(event, Event::GameLost { .. }).then_some(()).and(Fired::PLAIN)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            each_player_loses_1_life,
            "At the beginning of your upkeep, each player loses 1 life. Put a +1/+1 counter on this creature for each 1 life lost this way.",
        ),
        triggered(
            when(EventMask::GAME_OVER, a_player_loses_the_game),
            effects::counters_on_self::<{ CounterKind::PlusOne as usize }, 5>,
            "Whenever a player loses the game, put five +1/+1 counters on this creature.",
        ),
    ],
    ..oracle::BLOOD_TYRANT
};
