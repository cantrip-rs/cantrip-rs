use cantrip_api::*;
use cantrip_mechanics::{choose, connive_each, select, targets};
use cantrip_oracle as oracle;

/// "Each of X target creatures you control connive. You may have any number of them phase out." The targets still legal as this
/// resolves (CR 608.2b) connive one at a time, in the order their controller chooses (CR 701.50c). Which of them phase out is
/// chosen only once every one has connived (CR 608.2c, the ruling), from those still on the battlefield, and they phase out
/// together, with whatever is attached to them (CR 702.26b, 702.26g).
fn connive_then_phase_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    connive_each(g, &creatures, item.object)?;
    let there: Vec<ObjectId> = creatures.into_iter().filter(|&id| g.is_on_battlefield(id)).collect();
    let rule = select::cards(select::ANY_NUMBER).called("creature to phase out");
    let chosen = choose::select(g, item.controller, item.object, Purpose::Choose, there, rule)?;
    g.phase_out(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL.counted()], connive_then_phase_out), ..oracle::CHANGE_OF_PLANS };
