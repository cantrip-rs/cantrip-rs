use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever a creature with power 4 or greater enters" (CR 603.6a): a creature under any player's control, its power read as it
/// is on the battlefield with the continuous effects that apply to it (CR 613.1), with the creature as the trigger's subject.
fn creature_with_power_four_or_more_enters(q: &dyn Query, _source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, to, .. } = event else { return None };
    let chars = q.chars(*new);
    if to.is(ZoneKind::Battlefield) && chars.is(CardType::Creature) && chars.power.is_some_and(|p| p >= 4) {
        Fired::about(Target::Object(*new))
    } else {
        None
    }
}

/// "Its controller draws a card" (CR 121.1): the controller of the entering creature, whoever that is, draws, not Kavu Lair's.
fn its_controller_draws_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let controller = {
        let q: &dyn Query = g;
        q.controller(creature)
    };
    g.draw(controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, creature_with_power_four_or_more_enters),
        its_controller_draws_a_card,
        "Whenever a creature with power 4 or greater enters, its controller draws a card.",
    )],
    ..oracle::KAVU_LAIR
};
