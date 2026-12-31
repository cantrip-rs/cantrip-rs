use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment. If that permanent was blue or black, draw a card." (CR 701.8a, 121.1).
///
/// The colors are those the permanent had as the spell resolved, before it was destroyed: it is gone afterwards, so its last
/// known colors are read first (CR 608.2h). If the target is no longer legal the spell does nothing (CR 608.2b), so no card is
/// drawn; an indestructible permanent that was blue or black still gets the card, the card depending on the color alone.
fn destroy_and_draw_if_blue_or_black(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(id) = targets::object(g, item, 0) else { return Ok(()) };
    let words = g.words(item.object);
    let named = ColorSet::of(words.color(Color::Blue)).with(words.color(Color::Black));
    let was_named = g.chars(id).colors.intersects(named);
    destroy_target(g, item, 0);
    g.end_sentence();
    if was_named {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], destroy_and_draw_if_blue_or_black),
    ..oracle::FILIGREE_FRACTURE
};
