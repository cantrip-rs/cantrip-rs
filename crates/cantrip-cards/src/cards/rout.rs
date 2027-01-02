use cantrip_api::*;
use cantrip_mechanics::{effects, flash_cost};
use cantrip_oracle as oracle;

/// "You may cast this spell as though it had flash if you pay {2} more to cast it" (CR 601.2b, 601.2f, 702.8a) and "Destroy all
/// creatures. They can't be regenerated." (CR 701.8a, 701.19c).
pub static CARD: CardDef = CardDef {
    optional_cost: Some(flash_cost::OPTIONAL_COST),
    labels: flash_cost::LABELS,
    spell: spell(&[], effects::destroy_all_creatures_no_regen),
    ..oracle::ROUT
};
