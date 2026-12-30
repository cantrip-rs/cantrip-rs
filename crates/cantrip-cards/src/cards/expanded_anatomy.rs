use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on target creature. It gains vigilance until end of turn." (CR 122.1, 611.2a): the counters go on first
/// and stay when the keyword ends.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 2);
    g.end_sentence();
    effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Vigilance);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::EXPANDED_ANATOMY };
