use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// "Separate all creature cards in your graveyard into two piles. Exile the pile of an opponent's choice and return the other to the
/// battlefield." You make the piles, either of which may be empty (CR 700.3a, 700.3d); you choose which opponent chooses (CR 608.2d);
/// the exiled pile leaves together, then the other enters together under your control (CR 101.4, 110.2a).
fn exile_one_pile_and_return_the_other(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures: Vec<ObjectId> = g.state().graveyard_cards(you).into_iter().filter(|&card| g.chars(card).is(CardType::Creature)).collect();
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let Some(opponent) = choose::player(g, you, item.object, opponents, "chooses which of the two piles is exiled; the other returns to the battlefield", 0)? else { return Ok(()) };
    let (first, second) = choose::separate(g, Some(you), item.object, creatures)?;
    let (exiled, returned) = choose::pile(g, opponent, item.object, first, second)?;
    g.exile_all(&exiled);
    let returned: Vec<(ObjectId, PlayerId)> = returned.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&returned)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], exile_one_pile_and_return_the_other), ..oracle::DEATH_OR_GLORY };
