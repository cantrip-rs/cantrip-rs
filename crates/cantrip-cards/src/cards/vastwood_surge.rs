use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle" (CR 701.23): only
/// basic land cards, so a Gate is not found.
fn search_two_basic_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(2)).with(select::BASIC_LAND).called("basic land card");
    library::find_to_battlefield(g, item.controller, item.object, rule, true)?;
    Ok(())
}

/// "If this spell was kicked, put two +1/+1 counters on each creature you control" (CR 122.1, 608.2c): the creatures as it resolves.
fn two_counters_on_each_creature_if_kicked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let puts: Vec<(ObjectId, CounterKind, i32)> = creatures.into_iter().map(|id| (id, CounterKind::PlusOne, 2)).collect();
    if !puts.is_empty() {
        g.add_counters_together(&puts);
    }
    Ok(())
}

fn search_then_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    search_two_basic_lands(g, item)?;
    if item.kicked > 0 {
        g.end_sentence();
        two_counters_on_each_creature_if_kicked(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{4}")),
    spell: spell(&[], search_then_counters),
    ..oracle::VASTWOOD_SURGE
};
