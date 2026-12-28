use cantrip_api::*;
use cantrip_mechanics::{library, replicate, same_name, select, targets};
use cantrip_oracle as oracle;

/// "Choose target permanent an opponent controls. Search that player's library for a card with the same name and put it onto the
/// battlefield under your control. Then that player shuffles." (CR 701.23, 201.2a, 110.2a): the search may find nothing (CR 701.23b),
/// and the library is shuffled either way. It is the library of the permanent's controller, whoever owns the permanent.
fn put_a_namesake_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let opponent = g.controller(permanent);
    let shown = library::searched_cards(g, opponent);
    let namesakes: Vec<ObjectId> = shown.iter().copied().filter(|&card| same_name(g, card, permanent)).collect();
    let rule = Selection::listed(select::up_to(1), &shown, namesakes);
    let found = library::search(g, you, opponent, item.object, SearchDestination::Battlefield, rule)?;
    g.put_all_onto_battlefield(&found.into_iter().map(|card| (card, you)).collect::<Vec<_>>())?;
    g.end_sentence();
    g.shuffle(opponent);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT_AN_OPPONENT_CONTROLS], put_a_namesake_onto_the_battlefield),
    kicker: multikicker(mana("{3}{U}")),
    abilities: &[replicate::trigger("Replicate {3}{U} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)")],
    ..oracle::MIMEOFACTURE
};
