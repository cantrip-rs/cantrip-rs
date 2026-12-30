use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You can't win the game" (CR 104.2b): a win rule that holds for the controller alone, so the controller does not win.
fn you_cant_win_the_game(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player == asker.controller
}

/// "Your opponents can't lose the game" (CR 104.3): a loss rule that holds for every opponent, so they stay in the game at 0 or less life.
fn your_opponents_cant_lose_the_game(_: &dyn Query, asker: &Asker, player: PlayerId, _: LossReason) -> bool {
    player != asker.controller
}

pub static CARD: CardDef = CardDef {
    win_rules: &[you_cant_win_the_game],
    loss_rules: &[your_opponents_cant_lose_the_game],
    ..oracle::ABYSSAL_PERSECUTOR
};
