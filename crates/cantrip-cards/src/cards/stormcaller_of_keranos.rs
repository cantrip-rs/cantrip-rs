use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{U}"), effects::scry_one, "{1}{U}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)")],
    ..oracle::STORMCALLER_OF_KERANOS
};
