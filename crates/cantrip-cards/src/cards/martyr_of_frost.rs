use cantrip_api::*;
use cantrip_mechanics::{effects, reveal_cost, targets};
use cantrip_oracle as oracle;

/// "Blue cards": blue read through the words of this creature's text (CR 612.2).
fn blue(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(reveal_cost::reveal_x_cards(blue, "blue cards")).and(SACRIFICE_THIS),
        // X is the number revealed (CR 107.3f), and the amount the spell's controller is asked for.
        effects::counter_first_target_unless_pays_x,
        "{2}, Reveal X blue cards from your hand, Sacrifice this creature: Counter target spell unless its controller pays {X}.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::MARTYR_OF_FROST
};
