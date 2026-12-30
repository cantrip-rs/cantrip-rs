use cantrip_api::*;
use cantrip_mechanics::reveal_cost;
use cantrip_oracle as oracle;

/// "White cards": white read through the words of this creature's text (CR 612.2).
fn white(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::White))
}

/// "You gain three times X life": X is the number announced, whatever leaves the hand after the cost is paid (CR 107.3a, the
/// ruling of 2006-07-15).
fn gain_three_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 3 * item.x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(reveal_cost::reveal_x_cards(white, "white cards")).and(SACRIFICE_THIS),
        gain_three_x,
        "{1}, Reveal X white cards from your hand, Sacrifice this creature: You gain three times X life.",
    )],
    ..oracle::MARTYR_OF_SANDS
};
