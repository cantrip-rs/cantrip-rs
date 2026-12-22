use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Cinder Storm deals 7 damage to any target." (CR 115.1, 120.3): one target from the whole set a spell may take - either
/// player, or any creature, planeswalker or battle on either side - dealt the 7 damage the card fixes.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], effects::damage_first_target::<7>), ..oracle::CINDER_STORM };
