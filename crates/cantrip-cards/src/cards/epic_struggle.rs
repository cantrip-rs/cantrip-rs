use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "If you control twenty or more creatures" (CR 603.4): asked as the upkeep begins and again as the ability resolves.
fn twenty_or_more_creatures(q: &dyn Query, asker: &Asker) -> bool {
    creatures_you_control(q, asker.controller) >= 20
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        effects::you_win_the_game,
        "At the beginning of your upkeep, if you control twenty or more creatures, you win the game.",
    )
    .condition(twenty_or_more_creatures)],
    ..oracle::EPIC_STRUGGLE
};
