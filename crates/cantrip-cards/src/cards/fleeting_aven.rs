use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player cycles a card, return this creature to its owner's hand." (CR 702.29d, 603.2): any player's cycling,
/// its controller's or an opponent's. The cycled card has already been discarded when the trigger resolves; the Aven itself
/// returns only from the battlefield (CR 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::A_PLAYER_CYCLES_A_CARD, effects::return_this_to_hand, "Whenever a player cycles a card, return this creature to its owner's hand."),
    ],
    ..oracle::FLEETING_AVEN
};
