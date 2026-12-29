use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with mana value 3 or less. It can't be regenerated." (CR 701.8a, 701.19c, 608.2b): the target is any
/// controller's creature with mana value 3 or less, judged as it is chosen and again as the spell resolves (CR 115.1, 202.3, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::creature_with_mana_value_at_most::<3>)], effects::destroy_first_target_no_regen),
    ..oracle::SMOTHER
};
