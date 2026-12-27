use cantrip_api::*;
use cantrip_mechanics::{library::exile_top_card_play_until_end_of_next_turn, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets Cleon, exile the top card of your library. You may play that card until
/// the end of your next turn." (CR 603.2, 601.2c, 611.2a). Double strike is the card's keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        exile_top_card_play_until_end_of_next_turn,
        "Heroic \u{2014} Whenever you cast a spell that targets Cleon, exile the top card of your library. You may play that card until the end of your next turn.",
    )],
    ..oracle::CLEON_MERRY_CHAMPION
};
