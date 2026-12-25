use cantrip_api::*;
use cantrip_mechanics::effects::{ask_may, gain_until_end_of_turn, return_what_it_became};
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::{choose, pump, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "Return",
    "return one of the attacking creatures that died?",
    "It enters tapped under its owner's control with a flying counter on it  ·  only once each turn",
    "Return one",
    "Don't return",
);

/// "Creatures you control with flying get +1/+1 and gain vigilance until end of turn" (CR 611.2c): the set is chosen once, as
/// this resolves, and all of it gets both.
fn flyers_get_one_and_vigilance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut flyers = g.permanents_of(item.controller);
    flyers.retain(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).keywords.has(Keyword::Flying));
    instruction(g, |g| {
        for id in flyers {
            pump(g, item.object, id, 1, 1);
            gain_until_end_of_turn(g, item.object, id, Keyword::Vigilance);
        }
    });
    Ok(())
}

/// "Whenever one or more attacking creatures you control die" (CR 603.2c, 603.10a, 700.4): asked of each creature of the batch,
/// Rinoa included, as it last was on the battlefield, and it keeps those that were attacking, the creatures to choose among. Not
/// at all once its controller has returned one with it this turn (CR 603.2h).
fn attacking_creature_you_control_dies_unless_done(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if done_this_turn(q, me) {
        return None;
    }
    triggers::creature_you_control_dies(q, me, event)?;
    match event {
        Event::ZoneChange { old, .. } if q.was_attacking(*old) => Fired::about(Target::Object(*old)),
        _ => None,
    }
}

/// "You may return one of them ... Do this only once each turn" (CR 603.2h, 608.2d): among those whose card is still where it
/// died (CR 400.7e; a token has none), by name. The limit is spent by a yes, not by the triggering, so a "no" leaves the turn
/// unspent, and a triggering that waited while another was done does nothing.
fn may_return_one_once_each_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut them = g.event_objects(item).to_vec();
    them.retain(|&died| !g.found_all_after_move(died).is_empty());
    if them.is_empty() || g.history().done_by(item) || !ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    g.note_done(item);
    let chosen = if them.len() > 1 {
        let names = them.iter().map(|&died| Label::Name(g.chars(died).card)).collect();
        choose::one_of(g, item.controller, item.object, names)? as usize
    } else {
        0
    };
    return_what_it_became(g, them[chosen], true, &[(CounterKind::Flying, 1)])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            flyers_get_one_and_vigilance,
            "At the beginning of combat on your turn, creatures you control with flying get +1/+1 and gain vigilance until end of turn.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, attacking_creature_you_control_dies_unless_done),
            may_return_one_once_each_turn,
            "Whenever one or more attacking creatures you control die, you may return one of them to the battlefield tapped under its owner's control with a flying counter on it. Do this only once each turn.",
        )
        .once_per_batch(),
    ],
    ..oracle::RINOA_ANGEL_WING
};
