use cantrip_api::*;
use cantrip_mechanics::attach::attach_together;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Attach", "attach the targeted Equipment to {source}?", "Control of the Equipment doesn't change", "Attach", "Don't attach");

/// "You may attach any number of target Equipment to it" (CR 701.3a, 608.2b): all of the Equipment still a legal target, or
/// none (the ruling); "it" is this creature, and once it has left the battlefield nothing is attached (the ruling). One that
/// can't be attached to it stays where it is (CR 701.3b). Control of the Equipment doesn't change.
fn attach_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let equipment = targets::legal_objects(g, item);
    if equipment.is_empty() || !targets::permanent(g, item.object) {
        return Ok(());
    }
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        attach_together(g, &equipment, item.object)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        attach_equipment,
        "Whenever this creature enters or attacks, you may attach any number of target Equipment to it.",
    )
    .targets(&[targets::EQUIPMENT.between(0, TargetSpec::ANY_NUMBER)])],
    ..oracle::ARMORY_AUTOMATON
};
