use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Massive Raid deals damage to any target equal to the number of creatures you control." (CR 608.2h, 120.3): counted as it resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target_by_creatures_you_control),
    ..oracle::MASSIVE_RAID
};
