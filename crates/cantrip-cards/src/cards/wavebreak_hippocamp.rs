use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::FIRST_SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN};
use cantrip_oracle as oracle;

/// "Whenever you cast your first spell during each opponent's turn, draw a card." (CR 603.2, 601.2i): a spell cast on a turn
/// before this arrived counts (the ruling of 2020-01-24).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        FIRST_SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN,
        |g, item| effects::draw(g, item, 1),
        "Whenever you cast your first spell during each opponent's turn, draw a card.",
    )],
    ..oracle::WAVEBREAK_HIPPOCAMP
};
