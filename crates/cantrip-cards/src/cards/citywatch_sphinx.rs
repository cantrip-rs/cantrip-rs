use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, surveil 2" (CR 701.25a, 603.10a): as it last was on the battlefield.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        |g, item| effects::surveil(g, item, 2),
        "When this creature dies, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)",
    )],
    ..oracle::CITYWATCH_SPHINX
};
