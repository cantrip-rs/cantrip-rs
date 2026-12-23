use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CounterIt", "counter the targeted spell?", "If you do, it is countered", "Counter it", "Let it resolve");

/// "When this creature enters, you may counter target spell." (CR 603.6a, 603.5, 701.6a): the spell is chosen as the trigger goes on
/// the stack. As it resolves, and only while that spell is still a legal target (CR 608.2b), its controller decides whether to counter it.
fn may_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.counter(spell);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, may_counter, "When this creature enters, you may counter target spell.").targets(&[targets::SPELL])],
    ..oracle::FRILLED_MYSTIC
};
