use cantrip_api::*;
use cantrip_mechanics::{attach::attach_first_target_to_second, targets};
use cantrip_oracle as oracle;

/// "Attach target Equipment to target creature." (CR 701.3a, 608.2b): whoever controls either; control of the Equipment
/// doesn't change.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::EQUIPMENT, targets::CREATURE], attach_first_target_to_second),
    ..oracle::MAGNETIC_THEFT
};
