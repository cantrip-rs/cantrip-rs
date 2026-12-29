use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter, a reach counter, and a deathtouch counter on target creature. Untap it." (CR 122.1a-b, 701.26b): the
/// three counters are put at once, then the creature is untapped, tapped or not.
fn three_counters_then_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters_together(&[
        (creature, CounterKind::PlusOne, 1),
        (creature, CounterKind::Reach, 1),
        (creature, CounterKind::Deathtouch, 1),
    ]);
    g.end_sentence();
    g.untap(creature);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], three_counters_then_untap), ..oracle::GIFT_OF_THE_VIPER };
