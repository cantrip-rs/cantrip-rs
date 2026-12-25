use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_mechanics::replacements::{instead_of_drawing, you_would_draw_a_card};
use cantrip_oracle as oracle;

/// "... exile the top two cards of your library instead. You may play those cards this turn." (CR 121.6, 614.1a, 406.3): the
/// draw is replaced by exiling the top two cards, which may be played until the cleanup step (CR 514.2).
fn exile_top_two_cards_instead(g: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    library::exile_top_play_this_turn(g, asker.controller, 2);
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    // "If you would draw a card, exile the top two cards of your library instead. You may play those cards this turn." (CR 121.6, 614.1a)
    replacements: &[replacement(
        ReplacementKind::Draw,
        you_would_draw_a_card,
        instead_of_drawing,
        "exiles the top two cards of its controller's library instead",
    )
    .then(exile_top_two_cards_instead)],
    ..oracle::ERUTH_TORMENTED_PROPHET
};
