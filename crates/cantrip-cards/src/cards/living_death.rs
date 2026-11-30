use cantrip_api::*;
use cantrip_mechanics::graveyards;
use cantrip_oracle as oracle;

/// "Each player exiles all creature cards from their graveyard, then sacrifices all creatures they control, then puts all
/// cards they exiled this way onto the battlefield." Three instructions in the order written (CR 608.2c), each done by every
/// player at the same time (CR 101.4). The cards put onto the battlefield are the ones the first instruction exiled, as it
/// returned them: a creature sacrificed by the second stays in its graveyard, or wherever a replacement sent it instead. Each
/// card was exiled from its owner's graveyard (CR 400.3), so its owner is the player who exiled it and puts it onto the
/// battlefield, under their control (CR 110.2a). Every leaves- and enters-the-battlefield ability waits until the spell has
/// finished resolving (CR 603.3).
fn effect(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let in_graveyards: Vec<ObjectId> = graveyards::creature_cards_in_graveyards(g).collect();
    let exiled = g.exile_all(&in_graveyards);
    let creatures: Vec<(PlayerId, ObjectId)> = g.state().apnap()
        .flat_map(|player| g.permanents_of(player).into_iter().map(move |id| (player, id)))
        .filter(|&(_, id)| g.chars(id).is(CardType::Creature))
        .collect();
    g.sacrifice_each(&creatures);
    let returning: Vec<(ObjectId, PlayerId)> = exiled.into_iter().map(|card| (card, g.obj(card).owner)).collect();
    g.put_all_onto_battlefield(&returning)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::LIVING_DEATH };
