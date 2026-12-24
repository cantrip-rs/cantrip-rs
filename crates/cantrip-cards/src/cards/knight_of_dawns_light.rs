use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::replacements::GAIN_THAT_MUCH_LIFE_PLUS_ONE;
use cantrip_oracle as oracle;

// "If you would gain life, you gain that much life plus 1 instead." (CR 614.1a): the replacement adds 1 to every life gain you get.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{W}"), effects::this_gets::<1, 1>, "{1}{W}: This creature gets +1/+1 until end of turn.")],
    replacements: &[GAIN_THAT_MUCH_LIFE_PLUS_ONE],
    ..oracle::KNIGHT_OF_DAWNS_LIGHT
};
