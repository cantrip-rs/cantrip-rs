use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Target player shuffles up to four target cards from their graveyard into their library" (CR 701.24a, 115.1): the shared
/// effect (`library::target_player_shuffles_chosen_graveyard_cards`). Stream of Consciousness is the same call.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER, target(targets::card_in_their_graveyard).between(0, 4)], library::target_player_shuffles_chosen_graveyard_cards),
    ..oracle::DWELL_ON_THE_PAST
};
