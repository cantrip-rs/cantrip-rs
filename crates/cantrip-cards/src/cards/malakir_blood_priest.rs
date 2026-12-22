use cantrip_api::*;
use cantrip_mechanics::{party, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, each opponent loses X life and you gain X life, where X is the number of creatures in your party"
/// (CR 119.3, CR 700.8a). X is counted as the ability resolves (CR 608.2h).
fn each_opponent_loses_party_size_and_you_gain_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = party::size(g, item.controller) as i32;
    g.each_opponent_loses_life(item.controller, x);
    g.gain_life(item.controller, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        each_opponent_loses_party_size_and_you_gain_it,
        "When this creature enters, each opponent loses X life and you gain X life, where X is the number of creatures in your party.",
    )],
    ..oracle::MALAKIR_BLOOD_PRIEST
};
