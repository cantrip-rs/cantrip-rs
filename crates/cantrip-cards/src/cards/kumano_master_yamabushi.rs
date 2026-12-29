use cantrip_api::*;
use cantrip_mechanics::replacements::CREATURES_DEALT_DAMAGE_BY_THIS_EXILED_INSTEAD_OF_DYING;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{R}: Kumano deals 1 damage to any target." and the static exile of a creature Kumano dealt damage to this turn (CR 120.3, 614.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{R}"), effects::damage_first_target::<1>, "{1}{R}: Kumano deals 1 damage to any target.").targets(&[targets::ANY])],
    replacements: &[CREATURES_DEALT_DAMAGE_BY_THIS_EXILED_INSTEAD_OF_DYING],
    ..oracle::KUMANO_MASTER_YAMABUSHI
};
