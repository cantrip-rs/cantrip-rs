use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, if you have 40 or more life, you win the game." The intervening "if" is read as the
/// upkeep begins and again as the ability resolves (CR 603.4), so a life total dropped in response stops the win.
fn forty_or_more_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).life >= 40
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        effects::you_win_the_game,
        "At the beginning of your upkeep, if you have 40 or more life, you win the game.",
    )
    .condition(forty_or_more_life)],
    ..oracle::FELIDAR_SOVEREIGN
};
