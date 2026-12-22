use cantrip_api::*;
use cantrip_mechanics::{party, pump, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, it gets +1/+0 until end of turn for each creature in your party" (CR 700.8a, CR 611.2): the
/// party is counted as the trigger resolves, among creatures you control, this one included when it is a Warrior.
fn plus_one_for_each_in_party(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = party::size(g, item.controller) as i32;
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        plus_one_for_each_in_party,
        "Whenever this creature attacks, it gets +1/+0 until end of turn for each creature in your party.",
    )],
    ..oracle::GROTAG_BUG_CATCHER
};
