use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, scry X, where X is its power." X is the power it has as the ability resolves (CR 608.2h), or the
/// power it last had if it has left the battlefield (CR 113.7a); a power below 0 scries nothing.
fn scry_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = targets::power_or_last_known(g, item.object).max(0) as usize;
    effects::scry(g, item, x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, scry_its_power, "When this creature enters, scry X, where X is its power.")],
    ..oracle::SPOTTER_THOPTER
};
