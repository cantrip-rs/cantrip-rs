use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, each player mills a card." (CR 510.2, 603.2, 101.4, 701.17a): every
/// player in the game, the damaged player and the controller included, mills together as one instruction.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::each_player_mills::<1>,
        "Whenever this creature deals combat damage to a player, each player mills a card. (Each player puts the top card of their library into their graveyard.)",
    )],
    ..oracle::EYE_COLLECTOR
};
