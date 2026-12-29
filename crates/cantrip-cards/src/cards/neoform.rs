use cantrip_api::*;
use cantrip_mechanics::{history, library, select, targets};
use cantrip_oracle as oracle;

/// "Search your library for a creature card with mana value equal to 1 plus the sacrificed creature's mana value, put that card
/// onto the battlefield with an additional +1/+1 counter on it, then shuffle." (CR 608.2h, 701.23, 122.6a): the sacrificed
/// creature's mana value as it last was, a token that copies nothing being 0. The search may find nothing, and the library is
/// shuffled either way.
fn search_with_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let value = history::sacrificed_creatures_mana_value(g, item.object) + 1;
    let rule = select::CREATURE_CARD.with(select::mana_value_exactly(value));
    let found = library::search(g, you, you, item.object, SearchDestination::Battlefield, rule)?;
    if let Some(&card) = found.first() {
        g.put_onto_battlefield_with_counters(card, you, false, &[(CounterKind::PlusOne, 1)])?;
    }
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_with_a_counter),
    // "As an additional cost to cast this spell, sacrifice a creature." (CR 118.8, 601.2h)
    additional_cost: Some(sacrifice(1, targets::filters::creature)),
    ..oracle::NEOFORM
};
