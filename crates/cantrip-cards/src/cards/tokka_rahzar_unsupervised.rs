use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever another nontoken creature you control leaves the battlefield" (CR 603.6c, 603.10a, 111.7): the shared leaves matcher
/// (dying counts too, CR 700.4) with a card-local filter that drops a token that left. Tokka & Rahzar prints it.
fn another_nontoken_creature_you_control_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).token => None,
        _ => triggers::another_creature_you_control_leaves(q, me, event),
    }
}

/// "Put a +1/+1 counter on Tokka & Rahzar and create a Treasure token" (CR 122.1, 111.10a): the counter goes on the source.
/// "This ability triggers only once each turn": `triggers_each_turn(1)` stops it after its first trigger this turn.
fn counter_and_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    tokens::create_a_treasure(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_nontoken_creature_you_control_leaves),
        counter_and_treasure,
        "Whenever another nontoken creature you control leaves the battlefield, put a +1/+1 counter on Tokka & Rahzar and create a Treasure token. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::TOKKA_RAHZAR_UNSUPERVISED
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
