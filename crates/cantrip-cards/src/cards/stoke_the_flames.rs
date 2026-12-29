use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Stoke the Flames deals 4 damage to any target." Convoke is the content JSON's `"convoke": true`; the damage is Cleansing Screech's.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<4>),
    ..oracle::STOKE_THE_FLAMES
};
