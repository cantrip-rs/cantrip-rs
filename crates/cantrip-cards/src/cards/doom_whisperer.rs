use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Pay 2 life: Surveil 2" (CR 701.25a): the life is the cost, paid before the surveil.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        life(2),
        |g, item| effects::surveil(g, item, 2),
        "Pay 2 life: Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)",
    )],
    ..oracle::DOOM_WHISPERER
};
