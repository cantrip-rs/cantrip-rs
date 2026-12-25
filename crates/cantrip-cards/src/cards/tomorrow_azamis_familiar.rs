use cantrip_api::*;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::replacements::{instead_of_drawing, you_would_draw_a_card};
use cantrip_mechanics::select;
use cantrip_oracle as oracle;

/// "... look at the top three cards of your library instead. Put one of those cards into your hand and the rest on the bottom of
/// your library in any order" (CR 121.6, 614.1a, 401.4): exactly one goes to the hand, undrawn, and the player orders the rest.
fn look_at_top_three_instead(g: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    let _ = library::look_at_top_select(g, asker.controller, asker.source, 3, select::cards(select::exactly(1)), false, Rest::BottomChosen);
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Draw,
        you_would_draw_a_card,
        instead_of_drawing,
        "looks at the top three cards instead",
    )
    .then(look_at_top_three_instead)],
    ..oracle::TOMORROW_AZAMIS_FAMILIAR
};
