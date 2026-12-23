use cantrip_api::*;
use cantrip_mechanics::{library, suspend};
use cantrip_oracle as oracle;

/// "Exile cards from the top of your library until you exile a land card. Put that card onto the battlefield and the rest on
/// the bottom of your library in a random order. Exile Venture Forth with three time counters on it."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (exiled, land) = library::exile_until(g, you, None, &|q, card| q.chars(card).is(CardType::Land));
    if let Some(land) = land {
        g.put_onto_battlefield(land, you, false)?;
    }
    // "That card" is none of "the rest": one that can't enter the battlefield stays in exile (CR 101.2, 608.2c).
    let rest: Vec<ObjectId> = exiled.into_iter().filter(|&card| Some(card) != land).collect();
    library::rest_of_exiled_to_bottom_in_random_order(g, &rest);
    g.end_sentence();
    suspend::exile_with_time_counters(g, item.object, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[suspend::ability(mana("{1}{G}"), "Suspend 3\u{2014}{1}{G}")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{1}{G}") }),
    ..oracle::VENTURE_FORTH
};
