use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, each player discards a card." (CR 701.9, 101.4): the players choose in turn order from the
/// active player and the cards are discarded together.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_UPKEEP, effects::each_player_discards_a_card, "At the beginning of your upkeep, each player discards a card.")],
    ..oracle::CUNNING_LETHEMANCER
};
