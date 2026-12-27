use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player or planeswalker, proliferate." One trigger for each player or
/// planeswalker it deals combat damage to (CR 510.2, 603.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_PLANESWALKER,
        effects::proliferate,
        "Whenever this creature deals combat damage to a player or planeswalker, proliferate.",
    )],
    ..oracle::GRATEFUL_APPARITION
};
