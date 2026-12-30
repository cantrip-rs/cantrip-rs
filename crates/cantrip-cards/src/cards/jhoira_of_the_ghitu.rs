use cantrip_api::*;
use cantrip_mechanics::suspend;
use cantrip_oracle as oracle;

/// "Exile a nonland card from your hand" (CR 118.3, 602.2b).
fn nonland_card(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    !q.chars(card).is(CardType::Land)
}

/// "Put four time counters on the exiled card. If it doesn't have suspend, it gains suspend." (CR 122.1, 702.62a, 607.2a): the
/// card the cost exiled, if it is still the object in exile (CR 400.7); a replacement effect may have sent it elsewhere.
fn suspend_the_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.history().ability_cost_objects(item.serial, CostPart(0)).find_map(|card| g.obj(card).became);
    let Some(card) = exiled.filter(|&card| g.obj(card).zone.is(ZoneKind::Exile) && g.obj(card).became.is_none()) else { return Ok(()) };
    g.add_counters(card, CounterKind::Time, 4);
    g.end_sentence();
    suspend::gains_suspend_if_it_lacks_it(g, item.object, card);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(exile_from_hand(1, nonland_card)),
        suspend_the_exiled_card,
        "{2}, Exile a nonland card from your hand: Put four time counters on the exiled card. If it doesn't have suspend, it gains suspend.",
    )],
    ..oracle::JHOIRA_OF_THE_GHITU
};
