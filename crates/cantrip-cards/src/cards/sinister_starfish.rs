use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, |g, item| effects::surveil(g, item, 1), "{T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)"),
    ],
    ..oracle::SINISTER_STARFISH
};
