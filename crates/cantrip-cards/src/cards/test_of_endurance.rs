use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// The intervening "if you have 50 or more life" is read as the upkeep begins and again as the ability resolves (CR 603.4).
fn fifty_or_more_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).life >= 50
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        effects::you_win_the_game,
        "At the beginning of your upkeep, if you have 50 or more life, you win the game.",
    )
    .condition(fifty_or_more_life)],
    ..oracle::TEST_OF_ENDURANCE
};
