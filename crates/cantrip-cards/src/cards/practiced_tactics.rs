use cantrip_api::*;
use cantrip_mechanics::{damage_target, party, targets};
use cantrip_oracle as oracle;

/// "Practiced Tactics deals damage to that creature equal to twice the number of creatures in your party" (CR 120.3, 608.2h,
/// 700.8a): the party is counted as the spell resolves. A target no longer attacking or blocking is illegal, and nothing is
/// dealt (CR 608.2b).
fn twice_your_party(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let damage = 2 * party::size(g, item.controller);
    damage_target(g, item, 0, damage);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_OR_BLOCKING_CREATURE], twice_your_party),
    ..oracle::PRACTICED_TACTICS
};
