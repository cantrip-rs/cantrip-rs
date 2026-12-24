use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Each player with exactly 13 life loses the game, then each player gains 1 life", or "... loses 1 life" with `CHANGE` -1
/// (CR 104.3e, 119.3, 608.2c). The life totals are looked at once, as the ability resolves, so all who have 13 lose together: if that is
/// every player, the game is a draw (CR 104.4a), and one who can't lose the game doesn't (Platinum Angel). Then those still in the game gain or lose their 1 life at the same time.
fn those_at_thirteen_lose_then_each_players_life_changes<const CHANGE: i32>(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let at_thirteen: Vec<PlayerId> = g.state().apnap().filter(|&player| g.state().player(player).life == 13).collect();
    g.lose_game_together(&at_thirteen);
    let changes: Vec<Together> = g.state().apnap().map(|player| Together::Life { player, amount: CHANGE }).collect();
    g.together(&changes);
    Ok(())
}

/// "Choose one" as the ability goes on the stack (CR 603.3c, 700.2b). Either mode may be chosen though no player has 13 life.
static GAIN_OR_LOSE: ModalDef = modes(&[
    mode(those_at_thirteen_lose_then_each_players_life_changes::<1>, "Each player with exactly 13 life loses the game, then each player gains 1 life."),
    mode(those_at_thirteen_lose_then_each_players_life_changes::<-1>, "Each player with exactly 13 life loses the game, then each player loses 1 life."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::YOUR_UPKEEP,
        &GAIN_OR_LOSE,
        "At the beginning of your upkeep, choose one \u{2014} \u{2022} Each player with exactly 13 life loses the game, then each player gains 1 life. \u{2022} Each player with exactly 13 life loses the game, then each player loses 1 life.",
    )],
    ..oracle::TRISKAIDEKAPHOBIA
};
