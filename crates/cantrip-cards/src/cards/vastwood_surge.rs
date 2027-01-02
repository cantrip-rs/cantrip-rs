use cantrip_api::*;
use cantrip_mechanics::{effects, library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle" (CR 701.23): only
/// basic land cards, so a Gate is not found.
fn search_two_basic_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(2)).with(select::BASIC_LAND).called("basic land card");
    library::find_to_battlefield(g, item.controller, item.object, rule, true)?;
    Ok(())
}

/// The search, then "if this spell was kicked, put two +1/+1 counters on each creature you control" (CR 122.1, 608.2c): the
/// creatures as it resolves.
fn search_then_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    search_two_basic_lands(g, item)?;
    if item.kicked > 0 {
        g.end_sentence();
        effects::counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{4}")),
    spell: spell(&[], search_then_counters),
    ..oracle::VASTWOOD_SURGE
};
