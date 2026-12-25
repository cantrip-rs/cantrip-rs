use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Reorder your graveyard at random. An opponent chooses a card at random in your graveyard. If it's a creature card, put it onto the
/// battlefield. Otherwise, exile it." (CR 404.2, 608.2c): the graveyard's order becomes a random one, then one of its cards is
/// drawn from the game's own generator. Which opponent draws it changes nothing, so nobody is asked. It is put onto the
/// battlefield under its owner's control, yours.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.reorder_graveyard_at_random(you);
    let graveyard = g.graveyard_of(you);
    let Some(card) = library::random_of(g, &graveyard) else { return Ok(()) };
    if g.chars(card).is(CardType::Creature) {
        g.put_onto_battlefield(card, you, false)?;
    } else {
        g.exile(card);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::SEARCH_FOR_SURVIVORS };
