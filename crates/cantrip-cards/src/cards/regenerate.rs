use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

/// "Regenerate target creature." (CR 701.19a): the shield for the creature, if it is still a legal target and still the same
/// permanent when the spell resolves (CR 400.7). The shield is used by the next destruction this turn.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], regenerate::target_effect), ..oracle::REGENERATE };
