use cantrip_api::*;
use cantrip_mechanics::{effects, party, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, scry X, where X is the number of creatures in your party" (CR 701.22, CR 700.8a): X is counted as
/// the ability resolves (CR 608.2h), with this creature among the creatures counted if it is still there.
fn scry_by_party(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = party::size(g, item.controller) as usize;
    effects::scry(g, item, x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        scry_by_party,
        "When this creature enters, scry X, where X is the number of creatures in your party.",
    )],
    ..oracle::CASCADE_SEER
};
