use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Outnumber deals damage to target creature equal to the number of creatures you control." (CR 120.1, 608.2h): counted as
/// the spell resolves (the ruling).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::damage_first_target_by_creatures_you_control),
    ..oracle::OUTNUMBER
};
