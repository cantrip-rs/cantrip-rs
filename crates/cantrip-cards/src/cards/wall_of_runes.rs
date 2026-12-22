use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::scry(g, item, 1), "When this creature enters, scry 1. (Look at the top card of your library. You may put that card on the bottom.)"),
    ],
    ..oracle::WALL_OF_RUNES
};
