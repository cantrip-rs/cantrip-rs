use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays_x, reveal_cost, targets};
use cantrip_oracle as oracle;

/// "Blue cards": blue read through the words of this creature's text (CR 612.2).
fn blue(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

/// "{2}, Reveal X blue cards from your hand, Sacrifice this creature: Counter target spell unless its controller pays {X}."
/// (CR 602.2, 107.3f, 118.12, 701.6a): X is the number revealed, and it is the amount the spell's controller is asked to pay.
fn counter_unless_pays_x_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_unless_pays_x(g, item, 0, item.x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(reveal_cost::reveal_x_cards(blue, "blue cards")).and(SACRIFICE_THIS),
        counter_unless_pays_x_effect,
        "{2}, Reveal X blue cards from your hand, Sacrifice this creature: Counter target spell unless its controller pays {X}.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::MARTYR_OF_FROST
};
