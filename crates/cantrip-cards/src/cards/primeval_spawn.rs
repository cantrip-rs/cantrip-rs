use cantrip_api::*;
use cantrip_mechanics::{choose, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "If this creature would enter and it wasn't cast or no mana was spent to cast it, exile it instead." (CR 614.1a, 614.12): any mana
/// spent on any of its costs will do (CR 601.2h, the ruling), and nothing was on one that wasn't cast.
fn exile_it_unless_paid_for(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let object = g.obj(entering.object);
    if object.spent.total() == 0 {
        entering.instead = Some(Zone::exile(object.owner));
    }
    Ok(())
}

/// "Exile the top ten cards of your library. You may cast any number of spells with total mana value 10 or less from among them without
/// paying their mana costs." (CR 608.2g, 118.9): as this resolves, and what isn't cast stays exiled.
fn exile_ten_and_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 10);
    let exiled: Vec<ObjectId> = g.exile_all(&top).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    g.end_sentence();
    choose::cast_any_number_free_within(g, you, item.object, exiled, 10, CastTerms::default(), |_| Purpose::CastFree)
}

// Vigilance, trample and lifelink are the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    enters: Some(exile_it_unless_paid_for),
    abilities: &[triggered(
        triggers::THIS_LEAVES,
        exile_ten_and_cast,
        "When this creature leaves the battlefield, exile the top ten cards of your library. You may cast any number of spells with total mana value 10 or less from among them without paying their mana costs.",
    )],
    ..oracle::PRIMEVAL_SPAWN
};
