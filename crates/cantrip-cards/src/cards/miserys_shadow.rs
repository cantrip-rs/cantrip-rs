use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::replacements::OPPONENTS_CREATURES_EXILED_INSTEAD_OF_DYING;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}"), effects::this_gets::<1, 1>, "{1}: This creature gets +1/+1 until end of turn.")],
    replacements: &[OPPONENTS_CREATURES_EXILED_INSTEAD_OF_DYING],
    ..oracle::MISERYS_SHADOW
};
