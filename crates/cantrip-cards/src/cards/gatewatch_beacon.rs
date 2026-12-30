use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a planeswalker you control enters" (CR 603.6a): a planeswalker as it entered, this permanent itself if it was one.
fn a_planeswalker_you_control_enters(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.controller(*new) == q.controller(source) && q.chars(*new).is(CardType::Planeswalker) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "If this artifact has loyalty counters on it" (CR 603.4), asked as the ability triggers and as it resolves.
fn has_a_loyalty_counter(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::Loyalty) > 0
}

const MOVE_ONE: Question = Question::new("Move", "move a loyalty counter onto that planeswalker?", "", "Move one", "Don't move one");

/// "You may move a loyalty counter from this artifact onto that planeswalker." (CR 122.5): not asked once either of them has left.
fn may_move_a_loyalty_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(planeswalker) = item.subject else { return Ok(()) };
    if is_live(g, item.object) && is_live(g, planeswalker) && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MOVE_ONE))? {
        g.move_counters(item.object, planeswalker, CounterKind::Loyalty, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Loyalty as usize }, 3>),
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        triggered(
            when(EventMask::ZONE_CHANGE, a_planeswalker_you_control_enters),
            may_move_a_loyalty_counter,
            "Whenever a planeswalker you control enters, if this artifact has loyalty counters on it, you may move a loyalty counter from this artifact onto that planeswalker.",
        )
        .condition(has_a_loyalty_counter),
    ],
    ..oracle::GATEWATCH_BEACON
};
