use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each player's upkeep, that player discards a card." (CR 503.1a, 701.9a): every player's upkeep is its own
/// trigger, and the player it is about (the active player, `triggers::EACH_PLAYERS_UPKEEP`) chooses and discards the card.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        effects::that_player_discards_a_card,
        "At the beginning of each player's upkeep, that player discards a card.",
    )],
    ..oracle::NECROGEN_MISTS
};
