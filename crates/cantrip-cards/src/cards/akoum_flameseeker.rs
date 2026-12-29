use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, lands, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Discard a card. If you do, draw a card" (CR 701.9, 608.2c): the controller chooses a card of their hand to discard, and the draw
/// follows only a card actually discarded; with an empty hand nothing is asked and nothing is drawn. Gristle Glutton prints the same
/// words after its blight cost.
fn discard_then_draw_if_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !discard_chosen(g, item.controller, item.object, 1)?.is_empty() {
        g.draw(item.controller, 1);
    }
    Ok(())
}

/// "Cohort — {T}, Tap an untapped Ally you control: Discard a card. If you do, draw a card." (CR 207.2c ability word, CR 602.2, 118.3):
/// the {T} taps this creature and the other cost taps an untapped Ally the controller controls; the source is already tapped by its
/// own {T}, so it never pays for itself (CR 602.2b). Boiling Rock Rioter taps an Ally the same way.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Ally) }>)),
        discard_then_draw_if_you_do,
        "Cohort — {T}, Tap an untapped Ally you control: Discard a card. If you do, draw a card.",
    )],
    ..oracle::AKOUM_FLAMESEEKER
};
