use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Target enchantment or land (CR 115.1): either a permanent that is an enchantment or one that is a land.
fn enchantment_or_land(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ENCHANTMENT.filter)(q, asker, t) || (targets::LAND.filter)(q, asker, t)
}

/// "Destroy target enchantment or land." (CR 115.1, 701.8).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(enchantment_or_land)], effects::destroy_first_target),
    ..oracle::DESECRATION_PLAGUE
};
