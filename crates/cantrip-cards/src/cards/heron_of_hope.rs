use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::replacements::GAIN_THAT_MUCH_LIFE_PLUS_ONE;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    replacements: &[GAIN_THAT_MUCH_LIFE_PLUS_ONE],
    abilities: &[ability(cost("{1}{W}"), effects::this_gains_lifelink, "{1}{W}: This creature gains lifelink until end of turn.")],
    ..oracle::HERON_OF_HOPE
};
