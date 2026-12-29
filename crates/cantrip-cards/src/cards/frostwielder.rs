use cantrip_api::*;
use cantrip_mechanics::replacements::CREATURES_DEALT_DAMAGE_BY_THIS_EXILED_INSTEAD_OF_DYING;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: This creature deals 1 damage to any target." (CR 120.3): the ping is damage from this creature, so the static exile reads it.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to any target.").targets(&[targets::ANY])],
    replacements: &[CREATURES_DEALT_DAMAGE_BY_THIS_EXILED_INSTEAD_OF_DYING],
    ..oracle::FROSTWIELDER
};
