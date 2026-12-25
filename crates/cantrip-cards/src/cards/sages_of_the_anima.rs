use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_mechanics::replacements::{instead_of_drawing, you_would_draw_a_card};
use cantrip_oracle as oracle;

/// "... instead reveal the top three cards of your library. Put all creature cards revealed this way into your hand and the rest on
/// the bottom of your library in any order" (CR 121.6, 701.20a, 401.4). None of these cards is drawn.
fn reveal_top_three_creatures_to_hand_instead(g: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    let _ = library::player_reveals_top_all_to_hand_rest_to_bottom_in_any_order(g, asker.controller, asker.source, 3, &|c| c.is(CardType::Creature));
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    // "If you would draw a card, instead reveal the top three cards of your library." (CR 121.6, 614.1a)
    replacements: &[replacement(
        ReplacementKind::Draw,
        you_would_draw_a_card,
        instead_of_drawing,
        "reveals the top three cards instead",
    )
    .then(reveal_top_three_creatures_to_hand_instead)],
    ..oracle::SAGES_OF_THE_ANIMA
};
