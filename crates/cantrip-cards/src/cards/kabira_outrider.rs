use cantrip_api::*;
use cantrip_mechanics::{party, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, target creature gets +1/+1 until end of turn for each creature in your party" (CR 700.8a,
/// CR 611.2): X is counted as the trigger resolves (CR 608.2h). An illegal target leaves the trigger unresolved (CR 608.2b).
fn plus_x_plus_x_by_party(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = party::size(g, item.controller) as i32;
    pump(g, item.object, creature, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        plus_x_plus_x_by_party,
        "When this creature enters, target creature gets +1/+1 until end of turn for each creature in your party.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::KABIRA_OUTRIDER
};
