use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::replacements::CREATURES_DEALT_DAMAGE_BY_THIS_EXILED_INSTEAD_OF_DYING;
use cantrip_oracle as oracle;

/// "{1}{R}: This creature gets +1/+0 until end of turn." and the static exile of a creature it dealt damage to this turn.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{R}"), effects::this_gets::<1, 0>, "{1}{R}: This creature gets +1/+0 until end of turn.")],
    replacements: &[CREATURES_DEALT_DAMAGE_BY_THIS_EXILED_INSTEAD_OF_DYING],
    ..oracle::INCENDIARY_ORACLE
};
