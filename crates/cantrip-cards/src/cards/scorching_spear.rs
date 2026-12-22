use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Scorching Spear deals 1 damage to any target." (CR 115.1, 120.3): one target from the whole set a spell may take - either
/// player, or any creature, planeswalker or battle on either side - taking 1 damage as the spell resolves, the amount fixed
/// by the card's text and scaled by nothing.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], effects::damage_first_target::<1>), ..oracle::SCORCHING_SPEAR };
