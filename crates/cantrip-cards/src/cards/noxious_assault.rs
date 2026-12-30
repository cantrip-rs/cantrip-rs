use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers};
use cantrip_oracle as oracle;

/// "Creatures you control get +2/+2 until end of turn" (CR 611.2a): each creature this spell's controller controls as it resolves.
/// Then the delayed ability "whenever a creature blocks this turn" is set up on this spell (CR 603.7b).
fn pump_your_creatures_and_watch_for_blockers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::pump_creatures_where(g, item.object, |g, id| g.controller(id) == you, 2, 2);
    g.end_sentence();
    delayed::this_turn(g, item, item.object);
    Ok(())
}

/// "Its controller gets a poison counter" (CR 122.1f): the blocker is the subject, and its controller is read as this resolves, or as the
/// blocker was last on the battlefield if it has left (CR 608.2h).
fn its_controller_gets_a_poison_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(blocker) = item.subject.object() {
        let controller = g.controller(blocker);
        g.give_poison(controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], pump_your_creatures_and_watch_for_blockers),
    delayed: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::a_creature_blocks),
        its_controller_gets_a_poison_counter,
        "Whenever a creature blocks this turn, its controller gets a poison counter.",
    )],
    ..oracle::NOXIOUS_ASSAULT
};
