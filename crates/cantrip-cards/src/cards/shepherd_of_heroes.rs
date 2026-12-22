use cantrip_api::*;
use cantrip_mechanics::{party, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, you gain 2 life for each creature in your party" (CR 700.8a): the party is counted as the ability
/// resolves (CR 608.2h).
fn gain_two_for_each_in_party(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = 2 * party::size(g, item.controller) as i32;
    g.gain_life(item.controller, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        gain_two_for_each_in_party,
        "When this creature enters, you gain 2 life for each creature in your party.",
    )],
    ..oracle::SHEPHERD_OF_HEROES
};
