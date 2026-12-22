use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{U}"), |g, item| effects::surveil(g, item, 1), "{2}{U}: Surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)"),
    ],
    ..oracle::RUMMAGING_WIZARD
};
