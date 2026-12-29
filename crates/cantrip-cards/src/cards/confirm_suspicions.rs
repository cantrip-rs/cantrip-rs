use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Counter target spell. Investigate three times." (CR 701.6, 701.16a): the spell's controller
/// investigates three times, one after another, also when the target can't be countered. If the target has left the stack this does not
/// resolve and no Clue is made (CR 608.2b).
fn counter_and_investigate_three_times(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    for _ in 0..3 {
        tokens::investigate(g, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_and_investigate_three_times),
    ..oracle::CONFIRM_SUSPICIONS
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
