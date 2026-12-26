use cantrip_api::*;
use cantrip_mechanics::manifest_dread::manifest_dread_object;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// Experimental Lab: "Manifest dread, then put two +1/+1 counters and a trample counter on that creature" (CR 701.62a, 122.1b,
/// 608.2c): on the face-down permanent the manifest made, all three at once; an empty library makes no creature to put them on.
fn manifest_dread_then_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = manifest_dread_object(g, item.controller, item.object)? else { return Ok(()) };
    g.end_sentence();
    g.add_counters_together(&[(creature, CounterKind::PlusOne, 2), (creature, CounterKind::Trample, 1)]);
    Ok(())
}

/// Staff Room: "Turn that creature face up or put a +1/+1 counter on it" (CR 608.2d, 708.8): the ability's controller chooses as it
/// resolves. A face-up creature can't be turned face up, so it gets the counter (CR 608.2d: no impossible choice); one that has left
/// the battlefield gets neither.
fn turn_that_creature_up_or_put_a_counter_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if !g.is_on_battlefield(creature) {
        return Ok(());
    }
    let card = item.ability.card;
    if g.obj(creature).face_down && choose::one_of(g, item.controller, item.object, vec![Label::Card(card, 0), Label::Card(card, 1)])? == 0 {
        g.turn_face_up(creature, item.controller);
    } else {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static EXPERIMENTAL_LAB: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_UNLOCK_THIS_LEFT_DOOR,
        manifest_dread_then_counters,
        "When you unlock this door, manifest dread, then put two +1/+1 counters and a trample counter on that creature.",
    )],
    ..oracle::EXPERIMENTAL_LAB
};

pub static STAFF_ROOM: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player_about_it),
        turn_that_creature_up_or_put_a_counter_on_it,
        "Whenever a creature you control deals combat damage to a player, turn that creature face up or put a +1/+1 counter on it.",
    )],
    labels: &["Turn it face up", "+1/+1 counter"],
    ..oracle::STAFF_ROOM
};

pub static CARD: CardDef = CardDef { split: Some((&EXPERIMENTAL_LAB, &STAFF_ROOM)), ..oracle::EXPERIMENTAL_LAB_STAFF_ROOM };

pub static EXTRA: &[&CardDef] = &[&EXPERIMENTAL_LAB, &STAFF_ROOM];
