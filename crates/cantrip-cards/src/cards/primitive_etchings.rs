use cantrip_api::*;
use cantrip_mechanics::{effects, first_draw_reveal};
use cantrip_oracle as oracle;

/// "Reveal the first card you draw each turn" (CR 121.2, 701.20a) is `PlayRule::RevealFirstDraw`: the card is revealed as it is
/// drawn, with nothing on the stack. "Whenever you reveal a creature card this way, draw a card" (CR 603.2) is the
/// triggered ability; the card it draws is not the turn's first and is not revealed.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::RevealFirstDraw],
    abilities: &[triggered(
        first_draw_reveal::YOU_REVEAL_A_CREATURE_CARD_THIS_WAY,
        effects::draw_a_card,
        "Whenever you reveal a creature card this way, draw a card.",
    )],
    ..oracle::PRIMITIVE_ETCHINGS
};
