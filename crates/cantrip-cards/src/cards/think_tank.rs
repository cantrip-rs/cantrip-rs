use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, |g, item| effects::surveil(g, item, 1), "At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)"),
    ],
    ..oracle::THINK_TANK
};
