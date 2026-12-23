use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "Creatures your opponents control with power less than Baeloth Barrityl's power are goaded" (CR 701.15a): both powers as they
/// are whenever it is asked. The goader is Baeloth's controller (CR 701.15b).
fn weaker_creatures_of_your_opponents(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let creature = q.chars(id);
    creature.is(CardType::Creature) && q.controller(id) != asker.controller && creature.power < q.chars(asker.source).power
}

/// "Whenever a goaded attacking or blocking creature dies" (CR 700.4, 603.10a): goaded by anyone, and attacking or blocking, as
/// it last was on the battlefield.
fn goaded_fighting_creature_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::creature_dies(q, me.source, event)?;
    match event {
        Event::ZoneChange { old, .. } if q.was_goaded(*old) && (q.was_attacking(*old) || q.was_blocking(*old)) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, goaded_fighting_creature_dies),
        tokens::create_a_treasure,
        "Whenever a goaded attacking or blocking creature dies, you create a Treasure token.",
    )],
    goads: &[weaker_creatures_of_your_opponents],
    ..oracle::BAELOTH_BARRITYL_ENTERTAINER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
