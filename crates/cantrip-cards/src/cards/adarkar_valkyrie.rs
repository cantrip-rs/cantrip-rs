use cantrip_api::*;
use cantrip_mechanics::{delayed, targets, triggers};
use cantrip_oracle as oracle;

/// "When target creature other than this creature dies this turn" (CR 603.7a-c): a delayed ability about that creature for the rest of
/// the turn, whoever controls it as it dies.
fn watch_for_its_death(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    delayed::this_turn(g, item, creature);
    Ok(())
}

/// "Return that card to the battlefield under your control" (CR 603.7c, 400.7e): the card the creature became in the graveyard, if it
/// is still there, each card of a merged permanent together (CR 731.3c), under the control of the player who activated the ability (CR
/// 603.7d-e). A token has ceased to exist (the 2006-07-15 ruling).
fn return_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let cards: Vec<(ObjectId, PlayerId, bool)> = g.found_all_after_move(creature).into_iter().map(|card| (card, item.controller, false)).collect();
    if !cards.is_empty() {
        g.put_all_onto_battlefield_as(&cards)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        watch_for_its_death,
        "{T}: When target creature other than this creature dies this turn, return that card to the battlefield under your control.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    delayed: &[triggered(
        triggers::THIS_DIES,
        return_that_card,
        "When target creature other than this creature dies this turn, return that card to the battlefield under your control.",
    )],
    ..oracle::ADARKAR_VALKYRIE
};
