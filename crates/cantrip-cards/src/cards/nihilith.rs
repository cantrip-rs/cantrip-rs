use cantrip_api::*;
use cantrip_mechanics::{effects, suspend};
use cantrip_oracle as oracle;

const IN_EXILE: ZoneKinds = ZoneKinds::of(&[ZoneKind::Exile]);

const MAY_REMOVE: Question = Question::new(
    "Nihilith",
    "remove a time counter from {source}?",
    "Whenever a card is put into an opponent's graveyard",
    "Remove",
    "Don't",
);

/// "Whenever a card is put into an opponent's graveyard from anywhere" (CR 603.2, 603.2c): each card of its own, into the
/// graveyard of an opponent of this card's controller. A token is no card and a copy of a spell or of a card is not one either
/// (CR 111.7, 707.10; the ruling). "If this card is suspended" is the ability's condition (`suspend::suspended`, CR 603.4).
fn card_put_into_an_opponents_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Graveyard)
                && !q.obj(*new).token
                && !q.obj(*new).card_copy
                && q.state().opponents(me.controller).any(|p| p == to.player) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "You may remove a time counter from this card" (CR 117.3): asked of its controller, then one comes off if they say so.
fn may_remove_a_time_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_REMOVE))? {
        g.remove_counters(item.object, CounterKind::Time, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, card_put_into_an_opponents_graveyard).functions_in(IN_EXILE),
            may_remove_a_time_counter,
            "Whenever a card is put into an opponent's graveyard from anywhere, if this card is suspended, you may remove a time counter from this card.",
        )
        .condition(suspend::suspended),
        suspend::ability(mana("{1}{B}"), "Suspend 7\u{2014}{1}{B}"),
    ],
    suspend: Some(SuspendDef { count: 7, cost: mana("{1}{B}") }),
    ..oracle::NIHILITH
};
