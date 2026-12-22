use cantrip_api::*;
use cantrip_mechanics::{damage_target, party, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals X damage to target creature or planeswalker, where X is the number of creatures in your
/// party" (CR 700.8a, CR 120.3): X is counted as the ability resolves (CR 608.2h), with this creature among those counted if it
/// is still there. An illegal target means nothing is dealt (CR 608.2b).
fn x_damage_by_party(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = party::size(g, item.controller);
    damage_target(g, item, 0, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        x_damage_by_party,
        "When this creature enters, it deals X damage to target creature or planeswalker, where X is the number of creatures in your party.",
    )
    .targets(&[targets::CREATURE_OR_PLANESWALKER])],
    ..oracle::THUNDERING_SPARKMAGE
};
