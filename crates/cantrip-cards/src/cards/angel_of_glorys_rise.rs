use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Exile all Zombies, then return all Human creature cards from your graveyard to the battlefield" (CR 608.2c): every Zombie on the
/// battlefield, whoever controls it, together (CR 406.1); then every Human creature card in the controller's graveyard as that is done,
/// together (CR 603.6a). Both types are words of the Angel's text (CR 612.2).
fn exile_zombies_then_return_humans(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let words = g.words(item.object);
    let (zombie, human) = (words.subtype(Subtype::Zombie), words.subtype(Subtype::Human));
    let zombies: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).has_subtype(zombie)).collect();
    g.exile_all(&zombies);
    g.end_sentence();
    let humans: Vec<(ObjectId, PlayerId)> = g
        .state()
        .graveyard_cards(you)
        .filter(|&card| g.chars(card).is(CardType::Creature) && g.chars(card).has_subtype(human))
        .map(|card| (card, you))
        .collect();
    g.put_all_onto_battlefield(&humans)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        exile_zombies_then_return_humans,
        "When this creature enters, exile all Zombies, then return all Human creature cards from your graveyard to the battlefield.",
    )],
    ..oracle::ANGEL_OF_GLORYS_RISE
};
