use cantrip_api::*;
use cantrip_mechanics::replacements::{CREATURE_EXILED_INSTEAD_OF_DYING, exile_if_it_would_die};
use cantrip_mechanics::{history, targets, triggers};
use cantrip_oracle as oracle;

const COUNTERS: &str = "Whenever one or more other permanents phase out and whenever one or more other cards are put into exile from anywhere, put a time counter on The War Doctor.";

/// "Whenever one or more other permanents phase out" (CR 702.26b, 603.2c): anyone's, however many phase out together. What
/// phases out indirectly, attached to one that does, phases out too (CR 702.26g). Not as he phases out with them (his ruling of
/// 2023-10-13): the abilities are asked about the board before the event (CR 603.10b), so where he is now is read from his object.
fn others_phase_out(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::PhasedOut { permanent, .. } if *permanent != source && !q.obj(source).zone.is(ZoneKind::PhasedOut) => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever one or more other cards are put into exile from anywhere" (CR 603.2c, 406.2): any player's card from any zone. A
/// token is not a card (CR 108.2, 111.1), nor is a copy of a spell that exiles itself (CR 707.10, 707.10a).
fn other_cards_exiled(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, new, to, .. } if to.is(ZoneKind::Exile) && *old != source && q.obj(*new).is_card() => Fired::PLAIN,
        _ => None,
    }
}

fn a_time_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Time, 1);
    Ok(())
}

/// "It deals damage equal to the number of time counters on it to any target. If a creature dealt damage this way would die
/// this turn, exile it instead." The number is counted as the ability resolves, as he last was if he has left (CR 608.2h, 113.7a).
/// The replacement is on the creature actually dealt damage (CR 120.3, 614.1a).
fn burn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = g.obj(item.object).counters(CounterKind::Time).max(0) as u32;
    let before = g.history().head() as usize;
    cantrip_mechanics::damage_target(g, item, 0, amount);
    let dealt = history::permanents_dealt_damage_by(g.history(), item.object, before);
    g.end_sentence();
    instruction(g, |g| {
        for permanent in dealt {
            exile_if_it_would_die(g, item, 0, permanent);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(when(EventMask::PHASED_OUT, others_phase_out), a_time_counter, COUNTERS).once_per_batch(),
        triggered(when(EventMask::ZONE_CHANGE, other_cards_exiled), a_time_counter, COUNTERS).once_per_batch(),
        triggered(
            triggers::THIS_ATTACKS,
            burn,
            "Whenever The War Doctor attacks, it deals damage equal to the number of time counters on it to any target. If a creature dealt damage this way would die this turn, exile it instead.",
        )
        .targets(&[targets::ANY]),
    ],
    granted_replacements: &[CREATURE_EXILED_INSTEAD_OF_DYING.text("If a creature dealt damage this way would die this turn, exile it instead.")],
    ..oracle::THE_WAR_DOCTOR
};
