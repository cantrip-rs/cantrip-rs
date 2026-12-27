use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Put a +1/+1 counter on it and untap it. That creature gains haste until end of
/// turn." (CR 613.1b, 611.2a, 122.1, 701.26b, 702.10): the counter and the untap are one instruction. The counter stays on the creature
/// after the control ends. "It" is the creature taken, whatever would make it an illegal target by then; nothing at all if the
/// target was already illegal as the spell began to resolve (CR 608.2b).
fn take_and_count(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::EndOfTurn);
    g.end_sentence();
    instruction(g, |g| {
        g.add_counters(creature, CounterKind::PlusOne, 1);
        g.untap(creature);
    });
    g.end_sentence();
    cantrip_mechanics::haste_until_end_of_turn(g, item.object, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], take_and_count), ..oracle::MARK_OF_MUTINY };
