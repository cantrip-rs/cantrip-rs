use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays, party, targets};
use cantrip_oracle as oracle;

/// "Counter target noncreature spell unless its controller pays {1} plus an additional {1} for each creature in your party" (CR
/// 118.12a, CR 700.8a): the party is counted as the spell resolves, among creatures this spell's controller controls.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = party::size(g, item.controller);
    counter_unless_pays(g, item, 0, generic(1 + x))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONCREATURE_SPELL], effect),
    ..oracle::CONCERTED_DEFENSE
};
