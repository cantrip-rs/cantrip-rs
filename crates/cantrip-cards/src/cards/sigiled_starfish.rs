use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::scry_one, "{T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)")],
    ..oracle::SIGILED_STARFISH
};
