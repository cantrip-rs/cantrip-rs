use cantrip_api::*;
use cantrip_mechanics::{effects, reveal_cost};
use cantrip_oracle as oracle;

/// "Red cards": red read through the words of this creature's text (CR 612.2).
fn red(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Red))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(reveal_cost::reveal_x_cards(red, "red cards")).and(SACRIFICE_THIS),
        // X is the number announced, whatever leaves the hand after the cost is paid (the ruling).
        |g, item| effects::damage_each_creature_without_flying_n(g, item, item.x),
        "{2}, Reveal X red cards from your hand, Sacrifice this creature: This creature deals X damage to each creature without flying.",
    )],
    ..oracle::MARTYR_OF_ASHES
};
