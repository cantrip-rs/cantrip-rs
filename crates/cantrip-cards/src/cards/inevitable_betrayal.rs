use cantrip_api::*;
use cantrip_mechanics::{library, select, suspend, targets};
use cantrip_oracle as oracle;

/// "Search target opponent's library for a creature card and put that card onto the battlefield under your control. Then that
/// player shuffles." (CR 701.23a, 701.23b, 110.2a): you search and may leave a creature card unfound; the library is shuffled
/// either way.
fn take_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let found = library::search(g, you, opponent, item.object, SearchDestination::Battlefield, select::CREATURE_CARD)?;
    g.put_all_onto_battlefield(&found.into_iter().map(|card| (card, you)).collect::<Vec<_>>())?;
    g.end_sentence();
    g.shuffle(opponent);
    Ok(())
}

/// It has no mana cost, so it can't be cast but by suspend (CR 202.1b, 702.62a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], take_a_creature),
    abilities: &[suspend::ability(mana("{1}{U}{U}"), "Suspend 3\u{2014}{1}{U}{U}")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{1}{U}{U}") }),
    ..oracle::INEVITABLE_BETRAYAL
};
