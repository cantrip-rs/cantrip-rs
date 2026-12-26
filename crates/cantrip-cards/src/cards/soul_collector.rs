use cantrip_api::*;
use cantrip_mechanics::{morph, triggers};
use cantrip_oracle as oracle;

/// "Return that card to the battlefield under your control" (CR 400.7e): the card the creature became in the graveyard, if it is still there.
/// A token has ceased to exist by then (CR 704.5d). Every card of a merged creature comes back (CR 731.3c).
fn return_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(died) = item.subject else { return Ok(()) };
    let cards: Vec<(ObjectId, PlayerId)> = g
        .found_all_after_move(died)
        .into_iter()
        .filter(|&card| g.obj(card).zone.is(ZoneKind::Graveyard))
        .map(|card| (card, item.controller))
        .collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{B}{B}{B}")), "Morph {B}{B}{B}")],
    abilities: &[triggered(
        triggers::CREATURE_DEALT_DAMAGE_BY_THIS_DIES,
        return_that_card,
        "Whenever a creature dealt damage by this creature this turn dies, return that card to the battlefield under your control.",
    )],
    ..oracle::SOUL_COLLECTOR
};
