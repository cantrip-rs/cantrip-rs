use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Enchantment: "Whenever an opponent discards a card, that player loses 2 life" (CR 119.3): `effects::that_player_loses_life`
/// of 2 for the opponent who discarded (`triggers::AN_OPPONENT_DISCARDS_ABOUT_THE_PLAYER`), once per card discarded (cleanup-step discards too).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::AN_OPPONENT_DISCARDS_ABOUT_THE_PLAYER,
        effects::that_player_loses_life::<2>,
        "Whenever an opponent discards a card, that player loses 2 life.",
    )],
    ..oracle::LILIANAS_CARESS
};
