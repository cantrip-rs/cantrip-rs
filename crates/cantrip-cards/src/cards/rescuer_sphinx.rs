use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "As this creature enters, you may return a nonland permanent you control to its owner's hand. If you do, this creature enters with a
/// +1/+1 counter on it" (CR 614.1c, 614.12a): chosen and returned while the Sphinx is still entering, with no trigger to respond to, so
/// only a permanent already on the battlefield can be chosen and the Sphinx can't be (the rulings).
fn may_return_a_nonland_permanent(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let you = entering.controller;
    let permanents = g.permanents_of(you);
    let rule = select::Selection::of(select::up_to(1), &[select::NONLAND]).called("nonland permanent");
    let chosen = choose::select(g, you, entering.object, Purpose::ReturnToHand, permanents, rule)?;
    if !chosen.is_empty() {
        g.return_to_hand(&chosen);
        entering.counters[CounterKind::PlusOne as usize] += 1;
    }
    Ok(())
}

/// "As this creature enters, you may return a nonland permanent you control to its owner's hand. If you do, this creature enters with a
/// +1/+1 counter on it."
pub static CARD: CardDef = CardDef { enters: Some(may_return_a_nonland_permanent), ..oracle::RESCUER_SPHINX };
