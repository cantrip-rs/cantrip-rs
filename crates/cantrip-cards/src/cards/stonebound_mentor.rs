use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more cards leave your graveyard, scry 1": one trigger for the cards that left together (CR 603.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CARDS_LEAVE_YOUR_GRAVEYARD,
        effects::scry_one,
        "Whenever one or more cards leave your graveyard, scry 1.",
    )
    .once_per_batch()],
    ..oracle::STONEBOUND_MENTOR
};
