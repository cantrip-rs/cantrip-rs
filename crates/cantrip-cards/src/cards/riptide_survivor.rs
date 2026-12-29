use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, discard two cards, then draw three cards" (CR 708.8, 701.9a, 121.1).
fn discard_two_then_draw_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::discard_chosen(g, item.controller, item.object, 2)?;
    effects::draw(g, item, 3)
}

/// Morph {1}{U}{U} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{U}{U}")), "Morph {1}{U}{U}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        discard_two_then_draw_three,
        "When this creature is turned face up, discard two cards, then draw three cards.",
    )],
    ..oracle::RIPTIDE_SURVIVOR
};
