use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, triggers::ward};
use cantrip_oracle as oracle;

const IN_EXILE: ZoneKinds = ZoneKinds::of(&[ZoneKind::Exile]);

/// "Whenever you remove a time counter from this card" (CR 122.1, 603.2): one taken off by its controller - their suspend trigger,
/// their spell or ability, a cost they pay - and not one an opponent removes.
fn you_remove_time_counters(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersRemoved { object, kind: CounterKind::Time, by, .. } if *object == me.source && *by == Some(me.controller) => Fired::PLAIN,
        _ => None,
    }
}

/// "Surveil 1" (CR 701.25a) for this card's controller.
fn surveil_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::surveil(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<3>("Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)"),
        triggered(
            when_asked(EventMask::COUNTERS, you_remove_time_counters).functions_in(IN_EXILE).each_counter(),
            surveil_one,
            "Whenever you remove a time counter from this card while it's exiled, surveil 1.",
        ),
        suspend::ability(mana("{1}{U}"), "Suspend 6\u{2014}{1}{U}"),
    ],
    suspend: Some(SuspendDef { count: 6, cost: mana("{1}{U}") }),
    ..oracle::WATCHER_OF_HOURS
};
