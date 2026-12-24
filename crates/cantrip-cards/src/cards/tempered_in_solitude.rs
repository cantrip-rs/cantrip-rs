use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control attacks alone, exile the top card of your library. You may play that card this turn" (CR 506.5,
/// 508.1m, 305.1): the trigger is for the only creature declared as an attacker, and the card may be played only this turn (CR 514.2).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ATTACKS_ALONE,
        library::exile_top_card_play_this_turn,
        "Whenever a creature you control attacks alone, exile the top card of your library. You may play that card this turn.",
    )],
    ..oracle::TEMPERED_IN_SOLITUDE
};
