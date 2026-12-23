use cantrip_api::*;
use cantrip_mechanics::{effects, library, partner_with, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of each player's library and put a fetch counter on each of them. Put a +1/+1 counter on Pako for each
/// noncreature card exiled this way" (CR 122.1, 608.2c, 701.13a): the cards leave together, and an empty library gives none. A land
/// card is a noncreature card.
fn fetch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tops = library::top_card_of_each_library(g);
    let exiled: Vec<ObjectId> = g.exile_all(&tops);
    effects::counters_on_each(g, &exiled, CounterKind::Fetch, 1);
    let noncreatures = exiled.iter().filter(|&&c| !g.chars(c).is(CardType::Creature)).count();
    g.add_counters(item.object, CounterKind::PlusOne, noncreatures as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Haldan, Avid Arcanist", "Partner with Haldan, Avid Arcanist"),
        triggered(
            triggers::THIS_ATTACKS,
            fetch,
            "Whenever Pako attacks, exile the top card of each player's library and put a fetch counter on each of them. Put a +1/+1 counter on Pako for each noncreature card exiled this way.",
        ),
    ],
    ..oracle::PAKO_ARCANE_RETRIEVER
};
