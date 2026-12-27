use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gut Shot deals 1 damage to any target." ({R/P} is paid with {R} or 2 life.) One target from the whole set a spell may
/// take, taking 1 damage as the spell resolves.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], effects::damage_first_target::<1>), ..oracle::GUT_SHOT };
