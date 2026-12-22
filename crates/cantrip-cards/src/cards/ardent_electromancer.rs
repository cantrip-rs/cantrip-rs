use cantrip_api::*;
use cantrip_mechanics::{party, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, add {R} for each creature in your party" (CR 700.8a). It triggers on entering, so it is no mana
/// ability (CR 605.1b) and can be answered: the party is counted as the trigger resolves, and the red mana goes into your pool
/// (CR 106.4) for the rest of the phase.
fn add_r_for_each_in_party(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = party::size(g, item.controller);
    g.add_mana(item.controller, Mana::R, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        add_r_for_each_in_party,
        "When this creature enters, add {R} for each creature in your party.",
    )],
    ..oracle::ARDENT_ELECTROMANCER
};
